//! Self-Updating GitHub Release Checker & SHA-256 Verified Installer Launcher (WinHTTP + BCrypt).
//! Supports both public and private GitHub repositories (via optional local PAT or PULSELUNE_GITHUB_TOKEN env).

use crate::config::{SharedState, UpdateInfo, APP_VERSION, GITHUB_REPO};
use serde::Deserialize;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::thread;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::Security::Cryptography::{
    BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
    BCryptHashData, BCryptOpenAlgorithmProvider, BCRYPT_ALG_HANDLE, BCRYPT_HASH_HANDLE,
    BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS, BCRYPT_SHA256_ALGORITHM,
};

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    #[serde(default)]
    url: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

/// Compare semantic versions including prerelease tags:
/// `3.1.0` > `3.1.0-rc.2` > `3.1.0-rc.1` > `3.1.0-beta.5` > `3.1.0-alpha.9` > `3.0.0`.
pub fn parse_version_key(s: &str) -> (u32, u32, u32, u8, u32) {
    let clean = s.trim().trim_start_matches(['v', 'V']);
    let (core, pre) = match clean.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (clean, None),
    };
    let mut parts = core.split('.');
    let major = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    match pre {
        None => (major, minor, patch, 4, 0),
        Some(tag) => {
            let low = tag.to_ascii_lowercase();
            let rank = if low.starts_with("rc") { 3 } else if low.starts_with("beta") { 2 } else if low.starts_with("alpha") { 1 } else { 0 };
            let num = low
                .rsplit('.')
                .next()
                .and_then(|p| p.parse().ok())
                .unwrap_or(0);
            (major, minor, patch, rank, num)
        }
    }
}

/// Strictly match `<64-hex>  <exact_filename>` (or single-file `.sha256` hash line).
fn verify_sha256_manifest(sum_txt: &str, expected_name: &str, actual_hex: &str) -> bool {
    let actual_lc = actual_hex.to_ascii_lowercase();
    let target_lc = expected_name.to_ascii_lowercase();
    for raw in sum_txt.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let Some(name) = parts.next() else { continue };
        let fname = name.trim_start_matches('*').rsplit(['/', '\\']).next().unwrap_or(name);
        if fname.eq_ignore_ascii_case(&target_lc) {
            return hash.eq_ignore_ascii_case(&actual_lc);
        }
    }
    false
}

fn effective_token(state: &SharedState) -> String {
    let cfg_tok = state.config.lock().unwrap().update_token.trim().to_string();
    if !cfg_tok.is_empty() {
        return cfg_tok;
    }
    std::env::var("PULSELUNE_GITHUB_TOKEN")
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn https_get(
    host: &str,
    path: &str,
    accept: &str,
    token: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    unsafe {
        let ua = HSTRING::from(format!("PulseLune-Studio/{APP_VERSION}"));
        let session = WinHttpOpen(
            &ua,
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen failed".to_string());
        }
        let _ = WinHttpSetTimeouts(session, 5_000, 5_000, 15_000, 30_000);
        let h_host = HSTRING::from(host);
        let connect = WinHttpConnect(session, &h_host, 443, 0);
        if connect.is_null() {
            let _ = WinHttpCloseHandle(session);
            return Err("WinHttpConnect failed".to_string());
        }
        let h_path = HSTRING::from(path);
        let req = WinHttpOpenRequest(
            connect,
            w!("GET"),
            &h_path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            let _ = WinHttpCloseHandle(connect);
            let _ = WinHttpCloseHandle(session);
            return Err("WinHttpOpenRequest failed".to_string());
        }
        let mut hdr_text = format!("Accept: {accept}\r\nX-GitHub-Api-Version: 2022-11-28\r\n");
        if !token.is_empty() && host.eq_ignore_ascii_case("api.github.com") {
            hdr_text.push_str(&format!("Authorization: Bearer {token}\r\n"));
        }
        let h_headers = HSTRING::from(hdr_text);
        if WinHttpSendRequest(req, Some(h_headers.as_wide()), None, 0, 0, 0).is_err()
            || WinHttpReceiveResponse(req, std::ptr::null_mut()).is_err()
        {
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(connect);
            let _ = WinHttpCloseHandle(session);
            return Err("GitHub network unreachable".to_string());
        }

        let mut status: u32 = 0;
        let mut slen: u32 = 4;
        let _ = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut c_void),
            &mut slen,
            std::ptr::null_mut(),
        );

        let mut body = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                break;
            }
            let chunk = (avail as usize).min(32768);
            let mut buf = vec![0u8; chunk];
            let mut read: u32 = 0;
            if WinHttpReadData(req, buf.as_mut_ptr() as *mut c_void, chunk as u32, &mut read)
                .is_err()
                || read == 0
            {
                break;
            }
            body.extend_from_slice(&buf[..read as usize]);
            if body.len() > max_bytes {
                let _ = WinHttpCloseHandle(req);
                let _ = WinHttpCloseHandle(connect);
                let _ = WinHttpCloseHandle(session);
                return Err("Response exceeded size limit".to_string());
            }
        }

        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(connect);
        let _ = WinHttpCloseHandle(session);

        if status != 200 {
            if status == 403 || status == 429 {
                return Err(format!("GitHub rate limit (HTTP {status}) — try again later"));
            }
            if status == 404 && token.is_empty() {
                return Err("HTTP 404 — for a private repo, configure a read-only GitHub token in Settings".to_string());
            }
            return Err(format!("HTTP {status}"));
        }
        Ok(body)
    }
}

pub fn sha256_hex(data: &[u8]) -> Option<String> {
    unsafe {
        let mut alg = BCRYPT_ALG_HANDLE::default();
        BCryptOpenAlgorithmProvider(
            &mut alg,
            BCRYPT_SHA256_ALGORITHM,
            None,
            BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS(0),
        )
        .ok()
        .ok()?;
        let mut hash = BCRYPT_HASH_HANDLE::default();
        if BCryptCreateHash(alg, &mut hash, None, None, 0).is_err() {
            let _ = BCryptCloseAlgorithmProvider(alg, 0);
            return None;
        }
        let ok1 = BCryptHashData(hash, data, 0).is_ok();
        let mut digest = [0u8; 32];
        let ok2 = ok1 && BCryptFinishHash(hash, &mut digest, 0).is_ok();
        let _ = BCryptDestroyHash(hash);
        let _ = BCryptCloseAlgorithmProvider(alg, 0);
        if !ok2 {
            return None;
        }
        Some(digest.iter().map(|b| format!("{b:02x}")).collect())
    }
}

fn split_https_url(url: &str) -> Option<(String, String)> {
    let rest = url.strip_prefix("https://")?;
    let idx = rest.find('/')?;
    Some((rest[..idx].to_string(), rest[idx..].to_string()))
}

pub fn check_for_updates_async(state: Arc<SharedState>) {
    {
        if let Ok(mut u) = state.update_info.lock() {
            if u.state == "checking" || u.state == "downloading" {
                return;
            }
            u.state = "checking".to_string();
            u.message = "Checking GitHub Releases…".to_string();
        }
    }

    let token = effective_token(&state);
    thread::spawn(move || {
        // Stable releases only (/releases/latest) so users are never offered alpha/RC builds.
        let path = format!("/repos/{GITHUB_REPO}/releases/latest");
        let parsed = https_get(
            "api.github.com",
            &path,
            "application/vnd.github+json",
            &token,
            524_288,
        )
        .and_then(|bytes| String::from_utf8(bytes).map_err(|_| "Invalid UTF-8".to_string()))
        .and_then(|txt| {
            serde_json::from_str::<GithubRelease>(&txt).map_err(|e| e.to_string())
        });

        let info = match parsed {
            Ok(rel) => {
                let latest = if !rel.draft && !rel.prerelease { Some(rel) } else { None };
                match latest {
                    Some(rel) => {
                        let cur = parse_version_key(APP_VERSION);
                        let lat = parse_version_key(&rel.tag_name);
                        let use_api_asset = !token.is_empty();
                        let pick_url = |a: &GithubAsset| {
                            if use_api_asset && !a.url.is_empty() {
                                a.url.clone()
                            } else {
                                a.browser_download_url.clone()
                            }
                        };
                        let installer_url = rel
                            .assets
                            .iter()
                            .find(|a| {
                                a.name.to_lowercase().contains("setup")
                                    && a.name.ends_with(".exe")
                            })
                            .or_else(|| rel.assets.iter().find(|a| a.name.ends_with(".exe")))
                            .map(pick_url)
                            .unwrap_or_default();
                        let sha256_url = rel
                            .assets
                            .iter()
                            .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
                            .or_else(|| {
                                rel.assets
                                    .iter()
                                    .find(|a| a.name.to_uppercase().contains("SHA256"))
                            })
                            .map(pick_url)
                            .unwrap_or_default();

                        if lat > cur && !installer_url.is_empty() {
                            UpdateInfo {
                                state: "available".to_string(),
                                current_version: format!("v{APP_VERSION}"),
                                latest_version: rel.tag_name.clone(),
                                release_url: rel.html_url,
                                installer_url,
                                sha256_url,
                                message: format!("New version {} available", rel.tag_name),
                            }
                        } else {
                            UpdateInfo {
                                state: "up_to_date".to_string(),
                                current_version: format!("v{APP_VERSION}"),
                                latest_version: rel.tag_name,
                                release_url: rel.html_url,
                                installer_url,
                                sha256_url,
                                message: format!("Up to date (v{APP_VERSION})"),
                            }
                        }
                    }
                    None => UpdateInfo {
                        state: "up_to_date".to_string(),
                        current_version: format!("v{APP_VERSION}"),
                        latest_version: String::new(),
                        release_url: format!("https://github.com/{GITHUB_REPO}/releases"),
                        installer_url: String::new(),
                        sha256_url: String::new(),
                        message: "No published releases found".to_string(),
                    },
                }
            }
            Err(e) => UpdateInfo {
                state: "error".to_string(),
                current_version: format!("v{APP_VERSION}"),
                latest_version: String::new(),
                release_url: format!("https://github.com/{GITHUB_REPO}/releases"),
                installer_url: String::new(),
                sha256_url: String::new(),
                message: format!("Update check failed: {e}"),
            },
        };

        if let Ok(mut u) = state.update_info.lock() {
            *u = info;
        }
    });
}

/// Quietly check GitHub Public Releases once shortly after startup (non-blocking).
pub fn check_for_updates_on_startup(state: Arc<SharedState>) {
    thread::spawn(move || {
        thread::sleep(std::time::Duration::from_secs(3));
        check_for_updates_async(state);
    });
}

/// Download the latest PulseLune-Studio-*-Setup.exe into %TEMP%, verify SHA-256 strictly,
/// and launch it only when idle (not streaming, screen-sharing, or in Panic Mode).
pub fn download_and_install_update_async(state: Arc<SharedState>) -> Result<(), String> {
    if state.streaming.load(std::sync::atomic::Ordering::Acquire) || crate::screen::is_active() {
        return Err("Stop active audio/screen sharing before installing an update".into());
    }
    if state.config.lock().unwrap().panic_active {
        return Err("Exit Panic Mode before installing an update".into());
    }
    let (installer_url, sha256_url, latest_ver) = {
        let mut u = state.update_info.lock().unwrap();
        if u.installer_url.is_empty() {
            return Err("Check for updates first".into());
        }
        if u.state == "downloading" || u.state == "installing" {
            return Ok(());
        }
        u.state = "downloading".to_string();
        u.message = format!("Downloading {}…", u.latest_version);
        (
            u.installer_url.clone(),
            u.sha256_url.clone(),
            u.latest_version.clone(),
        )
    };

    let token = effective_token(&state);
    thread::spawn(move || {
        let res: Result<(PathBuf, String), String> = (|| {
            if sha256_url.is_empty() {
                return Err("Release missing SHA256SUMS.txt — aborted for safety".into());
            }
            let (host, path) = split_https_url(&installer_url)
                .ok_or_else(|| "Invalid installer URL".to_string())?;
            let asset_name = path
                .rsplit('/')
                .next()
                .unwrap_or("Setup.exe")
                .split('?')
                .next()
                .unwrap_or("Setup.exe")
                .to_string();
            let bytes = https_get(
                &host,
                &path,
                "application/octet-stream",
                &token,
                60 * 1024 * 1024,
            )?;
            if bytes.len() < 50_000 || &bytes[0..2] != b"MZ" {
                return Err("Downloaded installer failed PE validation".to_string());
            }
            let actual = sha256_hex(&bytes).ok_or_else(|| "SHA-256 compute failed".to_string())?;
            let (sh, sp) = split_https_url(&sha256_url)
                .ok_or_else(|| "Invalid SHA256SUMS URL".to_string())?;
            let sum_bytes = https_get(&sh, &sp, "application/octet-stream", &token, 65_536)?;
            let sum_txt = String::from_utf8_lossy(&sum_bytes);
            if !verify_sha256_manifest(&sum_txt, &asset_name, &actual) {
                return Err(format!("SHA-256 mismatch for {asset_name} — update aborted for safety"));
            }

            let safe_ver: String = latest_ver
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
                .take(32)
                .collect();
            let dir = std::env::temp_dir().join("PulseLuneUpdate");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let dest = dir.join(format!("PulseLune-Studio-{safe_ver}-Setup.exe"));
            std::fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
            Ok((dest, asset_name))
        })();

        match res {
            Ok((exe_path, _asset_name)) => {
                // Refuse to launch elevated Setup that might close OBS mid-stream/recording!
                if state.obs_bridge_busy.load(std::sync::atomic::Ordering::Acquire) {
                    if let Ok(mut u) = state.update_info.lock() {
                        u.state = "error".to_string();
                        u.message = "OBS กำลังไลฟ์หรืออัดคลิปอยู่ — หยุดก่อนแล้วค่อยกดอัปเดต".to_string();
                    }
                    return;
                }
                if let Ok(mut u) = state.update_info.lock() {
                    u.state = "installing".to_string();
                    u.message = format!(
                        "SHA-256 verified! Updating to {latest_ver} (UAC prompt may appear)…"
                    );
                }
                let self_exe = std::env::current_exe()
                    .ok()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                let has_obs_plugin = std::path::Path::new(r"C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll").exists();
                let components = if has_obs_plugin { "gaming,streaming" } else { "gaming" };
                let setup_str = exe_path.display().to_string().replace('\'', "''");
                let self_str = self_exe.replace('\'', "''");
                let pid = std::process::id();
                // Wait for Sender to exit cleanly FIRST, run Setup elevated (-Verb RunAs),
                // preserve selected components, clean temp file, and relaunch Sender (with --tray)
                // even if UAC is cancelled or Setup fails!
                let ps_script = format!(
                    "for ($i=0;$i -lt 60;$i++){{ if (-not (Get-Process -Id {pid} -ErrorAction SilentlyContinue)){{ break }}; Start-Sleep -Milliseconds 150 }}; \
                     $ok = $false; \
                     try {{ \
                       $p = Start-Process -FilePath '{setup_str}' -Verb RunAs -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/COMPONENTS={components}' -Wait -PassThru; \
                       if ($p.ExitCode -eq 0) {{ $ok = $true }} \
                     }} catch {{}}; \
                     Remove-Item -LiteralPath '{setup_str}' -Force -ErrorAction SilentlyContinue; \
                     if ('{self_str}' -and (Test-Path -LiteralPath '{self_str}')) {{ \
                       Start-Process -FilePath '{self_str}' -ArgumentList '--tray' \
                     }}"
                );
                let spawned = Command::new("powershell.exe")
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-WindowStyle",
                        "Hidden",
                        "-Command",
                        &ps_script,
                    ])
                    .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
                    .spawn();
                if spawned.is_err() {
                    if let Ok(mut u) = state.update_info.lock() {
                        u.state = "error".to_string();
                        u.message = "Could not start elevated updater helper".to_string();
                    }
                    return;
                }
                let st_quit = state.clone();
                thread::spawn(move || {
                    thread::sleep(std::time::Duration::from_millis(900));
                    st_quit.streaming.store(false, std::sync::atomic::Ordering::Release);
                    crate::request_app_quit();
                });
            }
            Err(err) => {
                if let Ok(mut u) = state.update_info.lock() {
                    u.state = "error".to_string();
                    u.message = format!("Auto-update failed: {err}");
                }
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_orders_prereleases_and_stable_correctly() {
        assert!(parse_version_key("v1.0.0") > parse_version_key("v1.0.0-rc.2"));
        assert!(parse_version_key("v1.0.0-rc.2") > parse_version_key("v1.0.0-rc.1"));
        assert!(parse_version_key("v1.0.0-rc.1") > parse_version_key("v0.9.9"));
        assert!(parse_version_key("v1.1.0-rc.1") > parse_version_key("v1.0.0"));
        assert_eq!(parse_version_key("1.0.0-rc.1"), parse_version_key("v1.0.0-rc.1"));
    }

    #[test]
    fn bcrypt_sha256_matches_standard_vector() {
        assert_eq!(
            sha256_hex(b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
