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
    WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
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

fn select_release_assets(rel: &GithubRelease) -> Result<(&GithubAsset, &GithubAsset), String> {
    let expected = format!("PulseLune-Studio-{}-Setup.exe", rel.tag_name.trim_start_matches(['v', 'V']));
    let setup = rel.assets.iter().find(|a| a.name.eq_ignore_ascii_case(&expected)).ok_or_else(|| "Release missing PulseLune Studio Setup installer".to_string())?;
    let checksum = rel.assets.iter().find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .ok_or_else(|| "Release missing SHA256SUMS.txt".to_string())?;
    Ok((setup, checksum))
}

fn asset_download_url(asset: &GithubAsset, authenticated: bool) -> Result<String, String> {
    let url = if authenticated && !asset.url.is_empty() { &asset.url } else { &asset.browser_download_url };
    let (host, path) = split_https_url(url).ok_or_else(|| "Invalid release asset URL".to_string())?;
    let valid_origin = (host == "api.github.com" && path.starts_with(&format!("/repos/{GITHUB_REPO}/releases/assets/")))
        || (host == "github.com" && path.starts_with(&format!("/{GITHUB_REPO}/releases/download/")));
    if !valid_origin { return Err("Release asset URL is outside the configured repository".to_string()); }
    Ok(url.clone())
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
    if actual_hex.len() != 64 || !actual_hex.bytes().all(|b| b.is_ascii_hexdigit()) { return false; }
    let mut found = None;
    for line in sum_txt.lines() {
        let mut parts = line.trim().split_whitespace();
        let Some(hash) = parts.next() else { continue };
        let Some(name) = parts.next() else { continue };
        // Manifest paths are accepted only for their exact basename, never partial hash matches.
        let filename = name.trim_start_matches('*').rsplit(['/', '\\']).next().unwrap_or(name);
        if filename.eq_ignore_ascii_case(expected_name) {
            if found.is_some() || parts.next().is_some() || hash.len() != 64
                || !hash.bytes().all(|b| b.is_ascii_hexdigit()) { return false; }
            found = Some(hash.eq_ignore_ascii_case(actual_hex));
        }
    }
    found.unwrap_or(false)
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

fn request_headers(host: &str, accept: &str, token: &str) -> String {
    let mut headers = format!("Accept: {accept}\r\nX-GitHub-Api-Version: 2022-11-28\r\n");
    if host == "api.github.com" && !token.is_empty() {
        headers.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    headers
}

struct HttpHandle(*mut c_void);
impl Drop for HttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() { unsafe { let _ = WinHttpCloseHandle(self.0); } }
    }
}

fn validate_http_body(expected: Option<u32>, actual: usize, limit: usize) -> Result<(), String> {
    if actual > limit { return Err("Response exceeded size limit".into()); }
    if expected.is_some_and(|len| len as usize != actual) {
        return Err("Incomplete HTTP response".into());
    }
    Ok(())
}

fn https_get(
    host: &str,
    path: &str,
    accept: &str,
    token: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    let mut url = format!("https://{host}{path}");
    if token.chars().any(char::is_control) { return Err("Invalid GitHub token format".into()); }
    for _ in 0..6 {
        let (host, path) = split_https_url(&url).ok_or_else(|| "Invalid HTTPS update URL".to_string())?;
        unsafe {
            let ua = HSTRING::from(format!("PulseLune-Studio/{APP_VERSION}"));
            let session = HttpHandle(WinHttpOpen(&ua, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(), PCWSTR::null(), 0));
            if session.0.is_null() { return Err("WinHttpOpen failed".into()); }
            let _ = WinHttpSetTimeouts(session.0, 5_000, 5_000, 15_000, 30_000);
            let connect = HttpHandle(WinHttpConnect(session.0, &HSTRING::from(&host), 443, 0));
            if connect.0.is_null() { return Err("WinHttpConnect failed".into()); }
            let req = HttpHandle(WinHttpOpenRequest(connect.0, w!("GET"), &HSTRING::from(&path),
                PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE));
            if req.0.is_null() { return Err("WinHttpOpenRequest failed".into()); }
            // Follow redirects ourselves so an API token can never follow an asset to a CDN.
            WinHttpSetOption(Some(req.0), WINHTTP_OPTION_REDIRECT_POLICY,
                Some(&WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_ne_bytes()))
                .map_err(|_| "Could not configure safe update redirects".to_string())?;
            let hdr_text = request_headers(&host, accept, token);
            let headers = HSTRING::from(hdr_text);
            WinHttpSendRequest(req.0, Some(headers.as_wide()), None, 0, 0, 0)
                .and_then(|_| WinHttpReceiveResponse(req.0, std::ptr::null_mut()))
                .map_err(|_| "GitHub network unreachable".to_string())?;
            let mut status = 0u32;
            let mut size = 4u32;
            WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(), Some((&mut status as *mut u32).cast()), &mut size, std::ptr::null_mut())
                .map_err(|_| "Missing HTTP response status".to_string())?;
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                let mut location = [0u16; 8192];
                let mut len = (location.len() * 2) as u32;
                WinHttpQueryHeaders(req.0, WINHTTP_QUERY_LOCATION, PCWSTR::null(),
                    Some(location.as_mut_ptr().cast()), &mut len, std::ptr::null_mut())
                    .map_err(|_| "Missing or oversized update redirect".to_string())?;
                let chars = location.iter().position(|&c| c == 0).unwrap_or(location.len());
                url = String::from_utf16(&location[..chars]).map_err(|_| "Invalid update redirect".to_string())?;
                if url.starts_with('/') && !url.starts_with("//") { url = format!("https://{host}{url}"); }
                continue;
            }
            if status != 200 {
                return Err(match status {
                    403 | 429 => format!("GitHub rate limit or access denied (HTTP {status})"),
                    404 => "HTTP 404 — release or asset unavailable; private repositories require read access".into(),
                    _ => format!("HTTP {status}"),
                });
            }
            let mut content_len = 0u32;
            size = 4;
            let expected = WinHttpQueryHeaders(req.0, WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(), Some((&mut content_len as *mut u32).cast()), &mut size, std::ptr::null_mut())
                .ok().map(|_| content_len);
            if expected.is_some_and(|n| n as usize > max_bytes) { return Err("Response exceeded size limit".into()); }
            let mut body = Vec::new();
            let mut buf = [0u8; 32768];
            loop {
                let mut avail = 0u32;
                WinHttpQueryDataAvailable(req.0, &mut avail).map_err(|_| "HTTP response interrupted".to_string())?;
                if avail == 0 { break; }
                let mut read = 0u32;
                let to_read = (avail as usize).min(buf.len()) as u32;
                WinHttpReadData(req.0, buf.as_mut_ptr().cast(), to_read, &mut read)
                    .map_err(|_| "HTTP download interrupted".to_string())?;
                if read == 0 { return Err("Incomplete HTTP response".into()); }
                if body.len() + read as usize > max_bytes { return Err("Response exceeded size limit".into()); }
                body.extend_from_slice(&buf[..read as usize]);
            }
            validate_http_body(expected, body.len(), max_bytes)?;
            return Ok(body);
        }
    }
    Err("Too many update redirects".into())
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
    if url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\' || c == '#') { return None; }
    let rest = url.strip_prefix("https://")?;
    let idx = rest.find('/')?;
    let host = rest[..idx].to_ascii_lowercase();
    if !matches!(host.as_str(), "api.github.com" | "github.com" | "release-assets.githubusercontent.com"
        | "objects.githubusercontent.com" | "github-releases.githubusercontent.com") { return None; }
    Some((host, rest[idx..].to_string()))
}

fn release_update_info(rel: GithubRelease, current: &str, authenticated: bool) -> Result<UpdateInfo, String> {
    let mut info = UpdateInfo {
        current_version: format!("v{current}"), latest_version: rel.tag_name.clone(),
        release_url: rel.html_url.clone(), ..UpdateInfo::default()
    };
    if rel.draft || rel.prerelease || parse_version_key(&rel.tag_name) <= parse_version_key(current) {
        info.state = "up_to_date".into();
        info.message = format!("Up to date (v{current})");
        return Ok(info);
    }
    let (setup, checksum) = select_release_assets(&rel)?;
    info.installer_name = setup.name.clone();
    info.installer_url = asset_download_url(setup, authenticated)?;
    info.sha256_url = asset_download_url(checksum, authenticated)?;
    info.state = "available".into();
    info.message = format!("New version {} available", rel.tag_name);
    Ok(info)
}

pub fn check_for_updates_async(state: Arc<SharedState>) {
    {
        if let Ok(mut u) = state.update_info.lock() {
            if matches!(u.state.as_str(), "checking" | "downloading" | "installing") {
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

        let info = parsed.and_then(|rel| release_update_info(rel, APP_VERSION, !token.is_empty()))
            .unwrap_or_else(|e| UpdateInfo {
                state: "error".into(), current_version: format!("v{APP_VERSION}"),
                release_url: format!("https://github.com/{GITHUB_REPO}/releases"),
                message: format!("Update check failed: {e}"), ..UpdateInfo::default()
            });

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

fn build_sender_update_script(pid: u32, setup: &str, sender: &str, components: &str, expected_hash: &str) -> String {
    let setup = setup.replace('\'', "''");
    let sender = sender.replace('\'', "''");
    let role = if components == "gaming,streaming" { "both" } else { "gaming" };
    format!(r#"$ErrorActionPreference = 'Stop'
function Get-UpdateFileHash([string]$LiteralPath) {{
    $stream = [IO.File]::OpenRead($LiteralPath)
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try {{ [BitConverter]::ToString($algorithm.ComputeHash($stream)).Replace('-', '') }}
    finally {{ $algorithm.Dispose(); $stream.Dispose() }}
}}
$senderPid = {pid}
$setup = '{setup}'
$sender = '{sender}'
$exited = $false
for ($i = 0; $i -lt 120; $i++) {{
    if (-not (Get-Process -Id $senderPid -ErrorAction SilentlyContinue)) {{ $exited = $true; break }}
    Start-Sleep -Milliseconds 250
}}
# Never invoke Setup while the Sender still owns AppMutex.
if (-not $exited) {{ exit 1 }}
try {{
    if ((Get-UpdateFileHash -LiteralPath $setup) -ne '{expected_hash}') {{ throw 'Staged installer SHA-256 changed' }}
    $p = Start-Process -FilePath $setup -Verb RunAs -WindowStyle Hidden -ArgumentList @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/TASKS=firewall','/COMPONENTS={components}','/ROLE={role}') -Wait -PassThru
}} catch {{}} finally {{
    Remove-Item -LiteralPath $setup -Force -ErrorAction SilentlyContinue
    if ($sender -and (Test-Path -LiteralPath $sender)) {{
        Start-Process -FilePath $sender -WindowStyle Normal
    }}
}}
"#)
}

fn sender_update_blocked(state: &SharedState) -> bool {
    state.obs_bridge_busy.load(std::sync::atomic::Ordering::Acquire)
        || state.streaming.load(std::sync::atomic::Ordering::Acquire)
        || crate::screen::is_active()
        || state.config.lock().unwrap().panic_active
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
    let (installer_url, installer_name, sha256_url, latest_ver) = {
        let mut u = state.update_info.lock().unwrap();
        if u.installer_url.is_empty() || u.installer_name.is_empty() {
            return Err("Check for updates first".into());
        }
        if matches!(u.state.as_str(), "checking" | "downloading" | "installing") {
            return Ok(());
        }
        u.state = "downloading".to_string();
        u.message = format!("Downloading {}…", u.latest_version);
        (
            u.installer_url.clone(),
            u.installer_name.clone(),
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
            // API asset URLs end in numeric IDs; the checksum must use the metadata filename.
            let asset_name = installer_name.clone();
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
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "Invalid system time".to_string())?.as_nanos();
            let dir = std::env::temp_dir().join(format!("PulseLuneUpdate-{}-{nonce}", std::process::id()));
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let dest = dir.join(format!("PulseLune-Studio-{safe_ver}-Setup.exe"));
            std::fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
            Ok((dest, actual))
        })();

        match res {
            Ok((exe_path, actual_hash)) => {
                // Refuse to launch elevated Setup that might close OBS mid-stream/recording!
                if sender_update_blocked(&state) {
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
                let plugin_dir = std::env::var_os("PROGRAMDATA").map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
                    .join(r"obs-studio\plugins\pulselune-obs");
                let has_obs_plugin = plugin_dir.join("pulselune-obs.dll").exists()
                    || plugin_dir.join(r"bin\64bit\pulselune-obs.dll").exists();
                let components = if has_obs_plugin { "gaming,streaming" } else { "gaming" };
                let setup_str = exe_path.display().to_string();
                let self_str = self_exe;
                let pid = std::process::id();
                // Wait for Sender to exit cleanly FIRST, run Setup elevated (-Verb RunAs),
                // preserve selected components, clean temp file, and reopen the visible Sender
                // even if UAC is cancelled or Setup fails!
                let ps_script = build_sender_update_script(pid, &setup_str, &self_str, components, &actual_hash);
                let spawned = Command::new("powershell.exe").env_remove("PSModulePath")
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
                    if sender_update_blocked(&st_quit) {
                        if let Ok(mut u) = st_quit.update_info.lock() {
                            u.state = "error".into();
                            u.message = "Update paused: sharing, OBS, or Panic Mode became active before restart.".into();
                        }
                        return; // The helper will time out while Sender retains AppMutex.
                    }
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
    fn release_fixture() -> GithubRelease {
        serde_json::from_value(serde_json::json!({
            "tag_name": "v9.0.0", "html_url": "https://github.com/puripong1st/PulseLune-Studio/releases/tag/v9.0.0",
            "assets": [
                {"name": "PulseLune-Sender.exe", "browser_download_url": "https://github.com/puripong1st/PulseLune-Studio/releases/download/v9.0.0/PulseLune-Sender.exe"},
                {"name": "Other-Setup.exe", "browser_download_url": "https://github.com/puripong1st/PulseLune-Studio/releases/download/v9.0.0/Other-Setup.exe"},
                {"name": "PulseLune-Studio-9.0.0-Setup.exe", "url": "https://api.github.com/repos/puripong1st/PulseLune-Studio/releases/assets/123", "browser_download_url": "https://github.com/puripong1st/PulseLune-Studio/releases/download/v9.0.0/PulseLune-Studio-9.0.0-Setup.exe"},
                {"name": "SHA256SUMS.txt", "url": "https://api.github.com/repos/puripong1st/PulseLune-Studio/releases/assets/124", "browser_download_url": "https://github.com/puripong1st/PulseLune-Studio/releases/download/v9.0.0/SHA256SUMS.txt"}
            ]
        })).unwrap()
    }

    #[test]
    fn update_release_selects_matching_setup_and_exact_checksum_asset() {
        let info = release_update_info(release_fixture(), "4.0.0", false).unwrap();
        assert_eq!(info.state, "available");
        assert_eq!(info.installer_name, "PulseLune-Studio-9.0.0-Setup.exe");
        assert!(info.installer_url.ends_with(&info.installer_name));
        assert!(info.sha256_url.ends_with("/SHA256SUMS.txt"));
        let mut rel = release_fixture();
        rel.assets.retain(|a| !a.name.ends_with("-Setup.exe") || a.name.starts_with("Other"));
        assert!(release_update_info(rel, "4.0.0", false).is_err());
    }

    #[test]
    fn authenticated_update_keeps_metadata_filename_for_numeric_api_asset_url() {
        let info = release_update_info(release_fixture(), "4.0.0", true).unwrap();
        assert!(info.installer_url.ends_with("/123"));
        let hash = "a".repeat(64);
        let manifest = format!("{hash}  {}\n", info.installer_name);
        assert!(verify_sha256_manifest(&manifest, &info.installer_name, &hash));
        assert!(!verify_sha256_manifest(&manifest, "123", &hash));
    }

    #[test]
    fn update_check_rejects_missing_manifest_and_nonstable_releases() {
        let mut rel = release_fixture();
        rel.assets.retain(|a| a.name != "SHA256SUMS.txt");
        assert!(release_update_info(rel, "4.0.0", false).is_err());
        let mut rel = release_fixture();
        rel.prerelease = true;
        let info = release_update_info(rel, "4.0.0", false).unwrap();
        assert_ne!(info.state, "available");
        assert!(info.installer_url.is_empty());
        let mut rel = release_fixture();
        rel.draft = true;
        assert_ne!(release_update_info(rel, "4.0.0", false).unwrap().state, "available");
    }

    #[test]
    fn update_urls_and_redirect_headers_keep_token_on_github_api_only() {
        for bad in ["http://github.com/a", "https://github.com.evil.test/a", "https://api.github.com@evil.test/a", "https://github.com:443/a", "https://github.com/a\r\nHeader:x", "https://github.com/a#fragment"] {
            assert!(split_https_url(bad).is_none(), "{bad:?}");
        }
        assert!(split_https_url("https://release-assets.githubusercontent.com/a?signature=x").is_some());
        assert!(request_headers("api.github.com", "application/octet-stream", "fixture-token").contains("Authorization:"));
        for host in ["github.com", "release-assets.githubusercontent.com", "objects.githubusercontent.com"] {
            assert!(!request_headers(host, "application/octet-stream", "fixture-token").contains("fixture-token"));
        }
        let mut rel = release_fixture();
        rel.assets[2].browser_download_url = "https://github.com/other/repo/releases/download/v9.0.0/a.exe".into();
        assert!(release_update_info(rel, "4.0.0", false).is_err());
    }

    #[test]
    fn update_http_body_rejects_truncated_and_oversized_responses() {
        assert!(validate_http_body(Some(100), 99, 200).is_err());
        assert!(validate_http_body(None, 201, 200).is_err());
        assert!(validate_http_body(Some(100), 100, 200).is_ok());
        assert!(validate_http_body(None, 100, 200).is_ok());
    }

    #[test]
    fn update_manifest_requires_exact_filename_and_unambiguous_hash() {
        let hash = "a".repeat(64);
        let good = format!("{hash}  PulseLune-Studio-9.0.0-Setup.exe\n");
        assert!(verify_sha256_manifest(&good, "PulseLune-Studio-9.0.0-Setup.exe", &hash));
        assert!(!verify_sha256_manifest(&good, "PulseLune-Sender.exe", &hash));
        assert!(!verify_sha256_manifest(&good, "PulseLune-Studio-9.0.0-Setup.exe", &"b".repeat(64)));
        assert!(!verify_sha256_manifest(&(good.clone() + &good), "PulseLune-Studio-9.0.0-Setup.exe", &hash));
    }

    #[test]
    fn sender_update_helper_waits_for_mutex_owner_and_preserves_role() {
        let script = build_sender_update_script(1234, r"C:\'fixture\setup.exe", r"C:\'fixture\sender.exe", "gaming,streaming", &"a".repeat(64));
        let abort = script.find("if (-not $exited) { exit 1 }").unwrap();
        let launch = script.find("Start-Process -FilePath $setup").unwrap();
        assert!(abort < launch);
        assert!(script.contains("/ROLE=both"));
        assert!(script.contains("/COMPONENTS=gaming,streaming"));
        assert!(script.contains("/TASKS=firewall"));
        assert!(script.contains("Start-Process -FilePath $sender -WindowStyle Normal"));
        assert!(!script.contains("--tray"));
        assert!(script.contains("Get-UpdateFileHash -LiteralPath $setup"));
        assert!(script.contains(r"C:\''fixture"));
        let gaming = build_sender_update_script(1234, "setup.exe", "sender.exe", "gaming", &"a".repeat(64));
        assert!(gaming.contains("/ROLE=gaming"));
    }

    #[test]
    fn sender_update_rechecks_busy_state_after_download_before_quit() {
        use std::sync::atomic::Ordering;
        let state = SharedState::new(crate::config::StudioConfig::default());
        assert!(!sender_update_blocked(&state));
        state.streaming.store(true, Ordering::Release);
        assert!(sender_update_blocked(&state));
        state.streaming.store(false, Ordering::Release);
        state.obs_bridge_busy.store(true, Ordering::Release);
        assert!(sender_update_blocked(&state));
        state.obs_bridge_busy.store(false, Ordering::Release);
        state.config.lock().unwrap().panic_active = true;
        assert!(sender_update_blocked(&state));
        state.config.lock().unwrap().panic_active = false;
        assert!(!sender_update_blocked(&state));
    }

}
