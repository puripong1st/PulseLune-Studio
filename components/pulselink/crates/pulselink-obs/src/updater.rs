//! On-Demand GitHub Release Checker & SHA-256 Verified OBS Plugin Self-Updater (WinHTTP + BCrypt).
//! Zero network traffic on OBS boot — runs strictly when user clicks Check / Update inside Tools panel.

use crate::telemetry::{current_dll_path, host_exe_path, PLUGIN_VERSION};
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::ptr;
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE,
};
use windows_sys::Win32::Security::Cryptography::{
    BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
    BCryptHashData, BCryptOpenAlgorithmProvider, BCRYPT_SHA256_ALGORITHM,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, GW_OWNER,
    WM_CLOSE,
};

pub const GITHUB_REPO: &str = "puripong1st/PulseLune-Studio";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, Serialize)]
pub struct ObsUpdateStatus {
    pub state: String, // idle | checking | up_to_date | available | downloading | applying | error
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub dll_url: String,
    pub sha256_url: String,
    pub sha256_verified: bool,
    pub message: String,
}

impl Default for ObsUpdateStatus {
    fn default() -> Self {
        Self {
            state: "idle".to_string(),
            current_version: format!("v{PLUGIN_VERSION}"),
            latest_version: String::new(),
            release_url: format!("https://github.com/{GITHUB_REPO}/releases/latest"),
            dll_url: String::new(),
            sha256_url: String::new(),
            sha256_verified: false,
            message: String::new(),
        }
    }
}

static UPDATE_STATUS: OnceLock<Mutex<ObsUpdateStatus>> = OnceLock::new();

fn status_slot() -> &'static Mutex<ObsUpdateStatus> {
    UPDATE_STATUS.get_or_init(|| Mutex::new(ObsUpdateStatus::default()))
}

pub fn get_update_status() -> ObsUpdateStatus {
    status_slot()
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default()
}

#[allow(dead_code)]
pub fn is_update_busy() -> bool {
    status_slot()
        .lock()
        .map(|s| matches!(s.state.as_str(), "checking" | "downloading" | "applying"))
        .unwrap_or(false)
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn can_apply_update(
    sha256_verified: bool,
    signature_ok: bool,
    peer_compatible: bool,
    gaming: bool,
    streaming: bool,
    recording: bool,
    attempts_failed: u32,
) -> Result<(), &'static str> {
    if !sha256_verified { return Err("SHA-256 verification failed"); }
    if !signature_ok { return Err("Signature verification failed"); }
    if !peer_compatible { return Err("Sender/OBS version pair incompatible — rollback required"); }
    if gaming || streaming || recording { return Err("Deferring update while gaming, streaming, or recording"); }
    if attempts_failed >= 1 { return Err("Update aborted to prevent retry loop; inspect previous failure"); }
    Ok(())
}

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpSetTimeouts(
        hinternet: *mut c_void,
        n_resolve_timeout: i32,
        n_connect_timeout: i32,
        n_send_timeout: i32,
        n_receive_timeout: i32,
    ) -> i32;
}

pub fn parse_semver_key(s: &str) -> (u32, u32, u32, u8, u32) {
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
            let digits: String = low
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            let num = digits.parse().unwrap_or(0);
            (major, minor, patch, rank, num)
        }
    }
}

pub fn parse_semver(s: &str) -> (u32, u32, u32) {
    let k = parse_semver_key(s);
    (k.0, k.1, k.2)
}

fn verify_sha256_manifest(sum_txt: &str, expected_name: &str, actual_hex: &str) -> bool {
    let actual_lc = actual_hex.to_ascii_lowercase();
    for raw in sum_txt.lines() {
        let mut parts = raw.trim().split_whitespace();
        let Some(hash) = parts.next() else { continue };
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let Some(name) = parts.next() else { continue };
        let fname = name.trim_start_matches('*').rsplit(['/', '\\']).next().unwrap_or(name);
        if fname.eq_ignore_ascii_case(expected_name) {
            return hash.eq_ignore_ascii_case(&actual_lc);
        }
    }
    false
}

fn split_https_url(url: &str) -> Option<(String, String)> {
    let rest = url.strip_prefix("https://")?;
    let idx = rest.find('/')?;
    Some((rest[..idx].to_string(), rest[idx..].to_string()))
}

fn https_get(host: &str, path: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    unsafe {
        let ua = to_wide(&format!("PulseLune-OBS/{PLUGIN_VERSION}"));
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen failed".to_string());
        }

        let w_host = to_wide(host);
        let connect = WinHttpConnect(session, w_host.as_ptr(), 443, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err("WinHttpConnect failed".to_string());
        }

        let w_get = to_wide("GET");
        let w_path = to_wide(path);
        let req = WinHttpOpenRequest(
            connect,
            w_get.as_ptr(),
            w_path.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("WinHttpOpenRequest failed".to_string());
        }
        let _ = WinHttpSetTimeouts(req, 10_000, 10_000, 15_000, 30_000);

        let token = std::env::var("PULSELUNE_GITHUB_TOKEN").unwrap_or_default();
        let mut hdr_text = String::from("Accept: application/vnd.github+json\r\n");
        if !token.trim().is_empty() && host.eq_ignore_ascii_case("api.github.com") {
            hdr_text.push_str(&format!("Authorization: Bearer {}\r\n", token.trim()));
        }
        let headers = to_wide(&hdr_text);
        let sent = WinHttpSendRequest(
            req,
            headers.as_ptr(),
            (headers.len() - 1) as u32,
            ptr::null(),
            0,
            0,
            0,
        );
        if sent == 0 || WinHttpReceiveResponse(req, ptr::null_mut()) == 0 {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("GitHub unreachable".to_string());
        }

        let mut status: u32 = 0;
        let mut slen: u32 = 4;
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut status as *mut u32 as *mut c_void,
            &mut slen,
            ptr::null_mut(),
        );

        let mut body = Vec::new();
        let mut chunk_buf = [0u8; 32_768];
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                break;
            }
            let to_read = (avail as usize).min(chunk_buf.len()) as u32;
            let mut read: u32 = 0;
            if WinHttpReadData(
                req,
                chunk_buf.as_mut_ptr() as *mut c_void,
                to_read,
                &mut read,
            ) == 0
                || read == 0
            {
                break;
            }
            body.extend_from_slice(&chunk_buf[..read as usize]);
            if body.len() > max_bytes {
                WinHttpCloseHandle(req);
                WinHttpCloseHandle(connect);
                WinHttpCloseHandle(session);
                return Err("Response exceeded size limit".to_string());
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);

        if status != 200 {
            return Err(format!("HTTP {status}"));
        }
        Ok(body)
    }
}

pub fn sha256_hex(data: &[u8]) -> Option<String> {
    unsafe {
        let mut alg: *mut c_void = ptr::null_mut();
        if BCryptOpenAlgorithmProvider(&mut alg, BCRYPT_SHA256_ALGORITHM, ptr::null(), 0) != 0 {
            return None;
        }
        let mut hash: *mut c_void = ptr::null_mut();
        if BCryptCreateHash(alg, &mut hash, ptr::null_mut(), 0, ptr::null_mut(), 0, 0) != 0 {
            BCryptCloseAlgorithmProvider(alg, 0);
            return None;
        }
        let ok1 = BCryptHashData(hash, data.as_ptr(), data.len() as u32, 0) == 0;
        let mut digest = [0u8; 32];
        let ok2 = ok1 && BCryptFinishHash(hash, digest.as_mut_ptr(), digest.len() as u32, 0) == 0;
        BCryptDestroyHash(hash);
        BCryptCloseAlgorithmProvider(alg, 0);
        if !ok2 {
            return None;
        }
        Some(digest.iter().map(|b| format!("{b:02x}")).collect())
    }
}

/// Trigger asynchronous check against GitHub Releases (`puripong1st/PulseLink`).
pub fn check_for_updates_async() {
    {
        let Ok(mut s) = status_slot().lock() else {
            return;
        };
        if matches!(s.state.as_str(), "checking" | "downloading" | "applying") {
            return;
        }
        s.state = "checking".to_string();
        s.message = "Checking GitHub Releases...".to_string();
    }

    thread::spawn(|| {
        let path = format!("/repos/{GITHUB_REPO}/releases/latest");
        let parsed = https_get("api.github.com", &path, 262_144)
            .and_then(|bytes| String::from_utf8(bytes).map_err(|_| "Invalid UTF-8".to_string()))
            .and_then(|txt| serde_json::from_str::<GithubRelease>(&txt).map_err(|e| e.to_string()));

        let next = match parsed {
            Ok(rel) => {
                let cur = parse_semver_key(PLUGIN_VERSION);
                let lat = parse_semver_key(&rel.tag_name);
                let dll_url = rel
                    .assets
                    .iter()
                    .find(|a| a.name.eq_ignore_ascii_case("pulselune-obs.dll"))
                    .map(|a| a.browser_download_url.clone())
                    .unwrap_or_default();
                let sha256_url = rel
                    .assets
                    .iter()
                    .find(|a| a.name.to_uppercase().contains("SHA256"))
                    .map(|a| a.browser_download_url.clone())
                    .unwrap_or_default();

                if lat > cur && !dll_url.is_empty() {
                    ObsUpdateStatus {
                        state: "available".to_string(),
                        current_version: format!("v{PLUGIN_VERSION}"),
                        latest_version: rel.tag_name.clone(),
                        release_url: rel.html_url,
                        dll_url,
                        sha256_url,
                        sha256_verified: false,
                        message: format!("New version {} available", rel.tag_name),
                    }
                } else {
                    ObsUpdateStatus {
                        state: "up_to_date".to_string(),
                        current_version: format!("v{PLUGIN_VERSION}"),
                        latest_version: rel.tag_name,
                        release_url: rel.html_url,
                        dll_url,
                        sha256_url,
                        sha256_verified: false,
                        message: format!("Up to date (v{PLUGIN_VERSION})"),
                    }
                }
            }
            Err(e) => ObsUpdateStatus {
                state: "error".to_string(),
                current_version: format!("v{PLUGIN_VERSION}"),
                latest_version: String::new(),
                release_url: format!("https://github.com/{GITHUB_REPO}/releases/latest"),
                dll_url: String::new(),
                sha256_url: String::new(),
                sha256_verified: false,
                message: format!("Update check failed: {e}"),
            },
        };

        if let Ok(mut s) = status_slot().lock() {
            *s = next;
        }
    });
}

fn escape_ps_single(s: &str) -> String {
    s.replace('\'', "''")
}

/// Gracefully request OBS Studio main window to close via Win32 WM_CLOSE (no dirty crash warning!).
unsafe extern "system" fn close_own_top_window(hwnd: HWND, target_pid: LPARAM) -> BOOL {
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == target_pid as u32 && IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER) == 0 {
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
    }
    1
}

fn request_graceful_obs_close() {
    unsafe {
        let pid = GetCurrentProcessId();
        EnumWindows(Some(close_own_top_window), pid as LPARAM);
    }
}

/// Download `pulselink-obs.dll`, verify SHA-256 against `SHA256SUMS.txt`, stage safe swapper, and restart OBS.
pub fn download_and_apply_update_async() -> Result<(), String> {
    if crate::is_obs_busy_live() {
        return Err("OBS is currently streaming or recording — stop before updating plugin.".to_string());
    }
    let (dll_url, sha256_url, latest_ver) = {
        let mut s = status_slot().lock().map_err(|_| "lock failed".to_string())?;
        if s.dll_url.is_empty() {
            return Err("No update DLL URL available — click Check for Updates first".to_string());
        }
        if matches!(s.state.as_str(), "downloading" | "applying") {
            return Ok(());
        }
        s.state = "downloading".to_string();
        s.message = format!("Downloading pulselune-obs.dll ({})...", s.latest_version);
        (s.dll_url.clone(), s.sha256_url.clone(), s.latest_version.clone())
    };

    thread::spawn(move || {
        let res: Result<(String, String), String> = (|| {
            if sha256_url.is_empty() {
                return Err("Release missing SHA256SUMS.txt — update aborted for safety".to_string());
            }
            let (host, path) =
                split_https_url(&dll_url).ok_or_else(|| "Invalid DLL download URL".to_string())?;
            let asset_name = path
                .rsplit('/')
                .next()
                .unwrap_or("pulselune-obs.dll")
                .split('?')
                .next()
                .unwrap_or("pulselune-obs.dll");
            let bytes = https_get(&host, &path, 20 * 1024 * 1024)?;
            if bytes.len() < 50_000 || &bytes[0..2] != b"MZ" {
                return Err("Downloaded DLL failed PE header validation".to_string());
            }

            let actual_hash =
                sha256_hex(&bytes).ok_or_else(|| "BCrypt SHA-256 calculation failed".to_string())?;

            // Fail-closed exact-filename SHA-256 verification against SHA256SUMS.txt
            let (sh, sp) = split_https_url(&sha256_url)
                .ok_or_else(|| "Invalid SHA256SUMS URL".to_string())?;
            let sum_bytes = https_get(&sh, &sp, 65_536)
                .map_err(|e| format!("Failed to fetch SHA256SUMS.txt: {e}"))?;
            let sum_txt = String::from_utf8_lossy(&sum_bytes);
            if !verify_sha256_manifest(&sum_txt, asset_name, &actual_hash) {
                return Err(format!("SHA-256 mismatch for {asset_name} — update aborted for safety"));
            }

            let target_dll = current_dll_path()
                .ok_or_else(|| "Could not determine installed pulselune-obs.dll path".to_string())?;
            let obs_exe = host_exe_path()
                .ok_or_else(|| "Could not determine obs64.exe path".to_string())?;
            let obs_dir = obs_exe
                .parent()
                .unwrap_or_else(|| Path::new(r"C:\Program Files\obs-studio\bin\64bit"))
                .to_path_buf();

            let stage_dir = std::env::temp_dir().join("PulseLuneObsUpdate");
            std::fs::create_dir_all(&stage_dir).map_err(|e| e.to_string())?;
            let staged_dll = stage_dir.join("pulselune-obs.dll.new");
            std::fs::write(&staged_dll, &bytes).map_err(|e| e.to_string())?;

            let pid = unsafe { GetCurrentProcessId() };
            let ps_path = stage_dir.join("apply-obs-update.ps1");
            let elevated_ps = stage_dir.join("elevate-copy.ps1");
            let elevate_script = format!(
                "$ErrorActionPreference = 'Stop'\n$src = '{src}'\n$dst = '{dst}'\n$bak = \"$dst.bak\"\nif (Test-Path -LiteralPath $dst) {{ Copy-Item -LiteralPath $dst -Destination $bak -Force }}\nCopy-Item -LiteralPath $src -Destination $dst -Force\n",
                src = escape_ps_single(&staged_dll.display().to_string()),
                dst = escape_ps_single(&target_dll.display().to_string()),
            );
            std::fs::write(&elevated_ps, elevate_script).map_err(|e| e.to_string())?;
            let script = format!(
                r#"$ErrorActionPreference = 'Stop'
$obsPid = {pid}
$src = '{src}'
$dst = '{dst}'
$bak = "$dst.bak"
$elevPs = '{elev_ps}'
$obsExe = '{obs_exe}'
$obsDir = '{obs_dir}'

# 1. Wait cleanly for OBS Studio to exit and unlock pulselune-obs.dll (max 25s)
$exited = $false
for ($i = 0; $i -lt 100; $i++) {{
    if (-not (Get-Process -Id $obsPid -ErrorAction SilentlyContinue)) {{ $exited = $true; break }}
    Start-Sleep -Milliseconds 250
}}
if (-not $exited) {{
    Remove-Item -LiteralPath $src -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $elevPs -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force -ErrorAction SilentlyContinue
    exit 1
}}
Start-Sleep -Milliseconds 300

# 2. Backup existing DLL and replace atomically (auto-elevate via script file, no quote interpolation)
$copied = $false
try {{
    if (Test-Path -LiteralPath $dst) {{ Copy-Item -LiteralPath $dst -Destination $bak -Force }}
    Copy-Item -LiteralPath $src -Destination $dst -Force
    $copied = $true
}} catch {{
    try {{
        $p = Start-Process -FilePath 'powershell.exe' -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList @('-NoProfile','-ExecutionPolicy','Bypass','-File',$elevPs)
        if ($p.ExitCode -eq 0) {{ $copied = $true }}
    }} catch {{}}
}}
if (-not $copied -and (Test-Path -LiteralPath $bak)) {{
    try {{ Copy-Item -LiteralPath $bak -Destination $dst -Force }} catch {{}}
}}

# 3. Relaunch OBS Studio cleanly in its original working directory
if (Test-Path -LiteralPath $obsExe) {{
    Start-Process -FilePath $obsExe -WorkingDirectory $obsDir
}}

# 4. Cleanup staged files
Remove-Item -LiteralPath $src -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $elevPs -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force -ErrorAction SilentlyContinue
"#,
                pid = pid,
                src = escape_ps_single(&staged_dll.display().to_string()),
                dst = escape_ps_single(&target_dll.display().to_string()),
                elev_ps = escape_ps_single(&elevated_ps.display().to_string()),
                obs_exe = escape_ps_single(&obs_exe.display().to_string()),
                obs_dir = escape_ps_single(&obs_dir.display().to_string()),
            );
            std::fs::write(&ps_path, script).map_err(|e| e.to_string())?;

            Ok((ps_path.display().to_string(), actual_hash))
        })();

        match res {
            Ok((ps_script, _hash)) => {
                // Re-check live OBS status right before closing in case streaming started mid-download.
                if crate::is_obs_busy_live() {
                    if let Ok(mut s) = status_slot().lock() {
                        s.state = "error".to_string();
                        s.message = "Update paused: OBS started streaming or recording during download.".to_string();
                    }
                    return;
                }
                if let Ok(mut s) = status_slot().lock() {
                    s.state = "applying".to_string();
                    s.sha256_verified = true;
                    s.message = format!("SHA-256 verified! Restarting OBS to apply {latest_ver}...");
                }
                let _ = Command::new("powershell.exe")
                    .args([
                        "-NoProfile",
                        "-WindowStyle",
                        "Hidden",
                        "-ExecutionPolicy",
                        "Bypass",
                        "-File",
                        &ps_script,
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn();

                // Give the panel UI ~700 ms to show "Restarting OBS..." before sending WM_CLOSE to OBS
                thread::sleep(Duration::from_millis(700));
                request_graceful_obs_close();
            }
            Err(err) => {
                if let Ok(mut s) = status_slot().lock() {
                    s.state = "error".to_string();
                    s.message = err;
                }
            }
        }
    });

    Ok(())
}
