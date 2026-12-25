//! On-demand TCP+JSON client for the PulseLune OBS Control Bridge (port 48286).
//!
//! Zero background threads, zero polling, ~0.00% idle CPU on the Gaming PC.
//! Connections open strictly when the user or PulseLune Deck invokes an OBS command.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(1000);
const IO_TIMEOUT: Duration = Duration::from_millis(1800);
static REQ_SEQ: AtomicU64 = AtomicU64::new(1);
/// Compensates cross-PC wall-clock skew (`server_time_ms - local_time_ms`) learned from `hello`/`pair`.
static SERVER_CLOCK_OFFSET_MS: AtomicI64 = AtomicI64::new(0);

fn resolve_addrs(clean_host: &str, port: u16) -> Result<Vec<SocketAddr>, String> {
    if let Ok(ip) = clean_host.parse::<std::net::IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    let mut addrs: Vec<SocketAddr> = (clean_host, port)
        .to_socket_addrs()
        .map_err(|e| format!("Invalid OBS bridge address: {e}"))?
        .collect();
    if addrs.is_empty() {
        return Err("Unable to resolve OBS bridge address".to_string());
    }
    // Prefer IPv4 first because Control Bridge listens on 0.0.0.0 (Windows resolves `localhost` -> `::1` first).
    addrs.sort_by_key(|a| if a.is_ipv4() { 0u8 } else { 1u8 });
    Ok(addrs)
}

fn update_clock_offset(resp: &serde_json::Value) {
    if let Some(srv_ms) = resp["server_time_ms"].as_u64() {
        let local_ms = crate::deck::now_unix_ms();
        let diff = (srv_ms as i128) - (local_ms as i128);
        if diff.abs() < 86_400_000 * 365 {
            SERVER_CLOCK_OFFSET_MS.store(diff as i64, Ordering::Relaxed);
        }
    }
}

pub fn adjusted_unix_ms() -> u64 {
    let local = crate::deck::now_unix_ms() as i128;
    let off = SERVER_CLOCK_OFFSET_MS.load(Ordering::Relaxed) as i128;
    (local + off).max(0) as u64
}

pub fn classify_bridge_error(err: &str) -> &'static str {
    let low = err.to_ascii_lowercase();
    if low.contains("no obs host ip") || low.contains("not configured") {
        "unconfigured"
    } else if low.contains("ip ของเครื่องนี้เอง") || low.contains("self") {
        "self_ip"
    } else if low.contains("10061") || low.contains("refused") {
        "refused"
    } else if low.contains("10060") || low.contains("timed out") || low.contains("timeout") {
        "timeout"
    } else if low.contains("clock skew") || low.contains("expired or invalid timestamp") {
        "clock_skew"
    } else if low.contains("unauthorized") || low.contains("not paired") {
        "auth_invalid"
    } else if low.contains("invalid obs bridge address") || low.contains("resolve") {
        "dns"
    } else {
        "bad_response"
    }
}

pub fn call_bridge(host: &str, port: u16, payload: serde_json::Value) -> Result<serde_json::Value, String> {
    let clean_host = host.trim();
    if clean_host.is_empty() || clean_host.eq_ignore_ascii_case("auto") {
        return Err("No OBS host IP configured for Control Bridge".into());
    }
    let addrs = resolve_addrs(clean_host, port)?;
    let mut last_err = String::new();
    let mut stream_opt = None;
    let mut connected_addr = addrs[0];
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
            Ok(s) => {
                connected_addr = addr;
                stream_opt = Some(s);
                break;
            }
            Err(e) => {
                last_err = format!("Cannot reach OBS Control Bridge ({addr}): {e}");
            }
        }
    }
    let mut stream = stream_opt.ok_or(last_err)?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));

    let mut line = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
    line.push(b'\n');
    stream
        .write_all(&line)
        .map_err(|e| format!("Bridge send failed ({connected_addr}): {e}"))?;

    let mut resp = String::new();
    let n = BufReader::new(stream)
        .take(64 * 1024)
        .read_line(&mut resp)
        .map_err(|e| format!("Bridge read failed ({connected_addr}): {e}"))?;
    if n == 0 {
        return Err("OBS Control Bridge closed connection".into());
    }
    let parsed: serde_json::Value =
        serde_json::from_str(resp.trim()).map_err(|e| format!("Invalid bridge response: {e}"))?;
    update_clock_offset(&parsed);
    Ok(parsed)
}

pub fn pair_with_pin(host: &str, port: u16, pin: &str, sender_name: &str) -> Result<serde_json::Value, String> {
    let val = call_bridge(
        host,
        port,
        serde_json::json!({
            "op": "pair",
            "pin": pin.trim(),
            "sender_name": sender_name,
        }),
    )?;
    if val["ok"].as_bool() != Some(true) {
        return Err(val["error"].as_str().unwrap_or("Pairing rejected").to_string());
    }
    Ok(val)
}

pub fn auto_pair_local(port: u16, sender_name: &str) -> Result<serde_json::Value, String> {
    let val = call_bridge(
        "127.0.0.1",
        port,
        serde_json::json!({
            "op": "auto_pair_local",
            "sender_name": sender_name,
        }),
    )?;
    if val["ok"].as_bool() != Some(true) {
        return Err(val["error"].as_str().unwrap_or("Local auto-pair rejected").to_string());
    }
    Ok(val)
}

pub fn send_authed(
    host: &str,
    port: u16,
    token: &str,
    op: &str,
    mut extra: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if token.trim().is_empty() {
        return Err("OBS Control Bridge is not paired yet".into());
    }
    let obj = extra.as_object_mut().ok_or("extra payload must be object")?;
    obj.insert("op".into(), serde_json::json!(op));
    obj.insert("token".into(), serde_json::json!(token));
    let seq = REQ_SEQ.fetch_add(1, Ordering::Relaxed);
    let ts = adjusted_unix_ms();
    obj.insert("request_id".into(), serde_json::json!(format!("pl-{ts}-{seq}")));
    obj.insert("issued_at_ms".into(), serde_json::json!(ts));
    let val = call_bridge(host, port, extra.clone())?;
    if val["ok"].as_bool() != Some(true) {
        let err_msg = val["error"].as_str().unwrap_or("OBS command failed").to_string();
        // Auto-resync clock offset once via hello on clock-skew rejection, then retry cleanly.
        if classify_bridge_error(&err_msg) == "clock_skew" {
            if let Ok(h) = call_bridge(host, port, serde_json::json!({"op": "hello"})) {
                if h["server_time_ms"].is_u64() {
                    let retry_ts = adjusted_unix_ms();
                    let retry_seq = REQ_SEQ.fetch_add(1, Ordering::Relaxed);
                    let mut retry_extra = extra;
                    if let Some(robj) = retry_extra.as_object_mut() {
                        robj.insert("request_id".into(), serde_json::json!(format!("pl-{retry_ts}-{retry_seq}")));
                        robj.insert("issued_at_ms".into(), serde_json::json!(retry_ts));
                    }
                    let rv = call_bridge(host, port, retry_extra)?;
                    if rv["ok"].as_bool() == Some(true) {
                        return Ok(rv);
                    }
                    return Err(rv["error"].as_str().unwrap_or("OBS command failed").to_string());
                }
            }
        }
        return Err(err_msg);
    }
    Ok(val)
}
