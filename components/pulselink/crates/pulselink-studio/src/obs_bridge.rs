//! On-demand TCP+JSON client for the PulseLune OBS Control Bridge (port 48286).
//!
//! Zero background threads, zero polling, ~0.00% idle CPU on the Gaming PC.
//! Connections open strictly when the user or PulseLune Deck invokes an OBS command.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const IO_TIMEOUT: Duration = Duration::from_millis(1800);
static REQ_SEQ: AtomicU64 = AtomicU64::new(1);

fn resolve_addr(clean_host: &str, port: u16) -> Result<std::net::SocketAddr, String> {
    if let Ok(ip) = clean_host.parse::<std::net::IpAddr>() {
        return Ok(std::net::SocketAddr::new(ip, port));
    }
    let addrs: Vec<_> = (clean_host, port)
        .to_socket_addrs()
        .map_err(|e| format!("Invalid OBS bridge address: {e}"))?
        .collect();
    addrs
        .into_iter()
        .next()
        .ok_or_else(|| "Unable to resolve OBS bridge address".to_string())
}

pub fn call_bridge(host: &str, port: u16, payload: serde_json::Value) -> Result<serde_json::Value, String> {
    let clean_host = host.trim();
    if clean_host.is_empty() || clean_host.eq_ignore_ascii_case("auto") {
        return Err("No OBS host IP configured for Control Bridge".into());
    }
    let addr = resolve_addr(clean_host, port)?;
    let mut stream = TcpStream::connect_timeout(&addr, IO_TIMEOUT)
        .map_err(|e| format!("Cannot reach OBS Control Bridge ({addr}): {e}"))?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));

    let mut line = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
    line.push(b'\n');
    stream.write_all(&line).map_err(|e| format!("Bridge send failed: {e}"))?;

    let mut resp = String::new();
    let n = BufReader::new(stream)
        .take(64 * 1024)
        .read_line(&mut resp)
        .map_err(|e| format!("Bridge read failed: {e}"))?;
    if n == 0 {
        return Err("OBS Control Bridge closed connection".into());
    }
    serde_json::from_str(resp.trim()).map_err(|e| format!("Invalid bridge response: {e}"))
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
    let ts = crate::deck::now_unix_ms();
    obj.insert("request_id".into(), serde_json::json!(format!("pl-{ts}-{seq}")));
    obj.insert("issued_at_ms".into(), serde_json::json!(ts));
    let val = call_bridge(host, port, extra)?;
    if val["ok"].as_bool() != Some(true) {
        return Err(val["error"].as_str().unwrap_or("OBS command failed").to_string());
    }
    Ok(val)
}
