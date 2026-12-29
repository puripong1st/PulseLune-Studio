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
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE, WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_LOCATION,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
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
    pub dll_name: String,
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
            dll_name: String::new(),
            sha256_url: String::new(),
            sha256_verified: false,
            message: String::new(),
        }
    }
}

static UPDATE_STATUS: OnceLock<Mutex<ObsUpdateStatus>> = OnceLock::new();
static LAST_CHECK_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn last_update_error_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(std::path::PathBuf::from(base).join("PulseLuneStudio").join("last_update_error.txt"))
}

fn read_last_update_error() -> Option<String> {
    let p = last_update_error_path()?;
    let txt = std::fs::read_to_string(&p).ok()?;
    let trimmed = txt.trim().to_string();
    let _ = std::fs::remove_file(&p);
    (!trimmed.is_empty()).then_some(trimmed)
}

fn status_slot() -> &'static Mutex<ObsUpdateStatus> {
    UPDATE_STATUS.get_or_init(|| {
        let mut st = ObsUpdateStatus::default();
        if let Some(err) = read_last_update_error() {
            st.state = "error".to_string();
            st.message = err;
        }
        Mutex::new(st)
    })
}

/// On-demand check triggered strictly when user opens `Tools -> PulseLune Settings` (zero work on OBS boot).
pub fn check_for_updates_if_stale() {
    let now = crate::telemetry::uptime_ms();
    let last = LAST_CHECK_MS.load(std::sync::atomic::Ordering::Relaxed);
    let busy = is_update_busy();
    if busy {
        return;
    }
    if last == 0 || now.saturating_sub(last) >= 600_000 {
        check_for_updates_async();
    }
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

fn split_https_url(url: &str) -> Option<(String, String)> {
    if url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\' || c == '#') { return None; }
    let rest = url.strip_prefix("https://")?;
    let idx = rest.find('/')?;
    let host = rest[..idx].to_ascii_lowercase();
    if !matches!(host.as_str(), "api.github.com" | "github.com" | "release-assets.githubusercontent.com"
        | "objects.githubusercontent.com" | "github-releases.githubusercontent.com") { return None; }
    Some((host, rest[idx..].to_string()))
}

fn asset_download_url(asset: &GithubAsset, authenticated: bool) -> Result<String, String> {
    let url = if authenticated && !asset.url.is_empty() { &asset.url } else { &asset.browser_download_url };
    let (host, path) = split_https_url(url).ok_or_else(|| "Invalid release asset URL".to_string())?;
    let valid_origin = (host == "api.github.com" && path.starts_with(&format!("/repos/{GITHUB_REPO}/releases/assets/")))
        || (host == "github.com" && path.starts_with(&format!("/{GITHUB_REPO}/releases/download/")));
    if !valid_origin { return Err("Release asset URL is outside the configured repository".into()); }
    Ok(url.clone())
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
        if !self.0.is_null() { unsafe { WinHttpCloseHandle(self.0); } }
    }
}

fn validate_http_body(expected: Option<u32>, actual: usize, limit: usize) -> Result<(), String> {
    if actual > limit { return Err("Response exceeded size limit".into()); }
    if expected.is_some_and(|len| len as usize != actual) { return Err("Incomplete HTTP response".into()); }
    Ok(())
}

fn https_get(host: &str, path: &str, accept: &str, token: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    let mut url = format!("https://{host}{path}");
    if token.chars().any(char::is_control) { return Err("Invalid GitHub token format".into()); }
    for _ in 0..6 {
        let (host, path) = split_https_url(&url).ok_or_else(|| "Invalid HTTPS update URL".to_string())?;
        unsafe {
            let ua = to_wide(&format!("PulseLune-OBS/{PLUGIN_VERSION}"));
            let session = HttpHandle(WinHttpOpen(ua.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                ptr::null(), ptr::null(), 0));
            if session.0.is_null() { return Err("WinHttpOpen failed".into()); }
            let _ = WinHttpSetTimeouts(session.0, 5_000, 5_000, 15_000, 30_000);
            let w_host = to_wide(&host);
            let connect = HttpHandle(WinHttpConnect(session.0, w_host.as_ptr(), 443, 0));
            if connect.0.is_null() { return Err("WinHttpConnect failed".into()); }
            let get = to_wide("GET");
            let w_path = to_wide(&path);
            let req = HttpHandle(WinHttpOpenRequest(connect.0, get.as_ptr(), w_path.as_ptr(),
                ptr::null(), ptr::null(), ptr::null(), WINHTTP_FLAG_SECURE));
            if req.0.is_null() { return Err("WinHttpOpenRequest failed".into()); }
            let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
            if WinHttpSetOption(req.0, WINHTTP_OPTION_REDIRECT_POLICY, (&policy as *const u32).cast(), 4) == 0 {
                return Err("Could not configure safe update redirects".into());
            }
            let hdr_text = request_headers(&host, accept, token);
            let headers = to_wide(&hdr_text);
            if WinHttpSendRequest(req.0, headers.as_ptr(), (headers.len() - 1) as u32,
                ptr::null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(req.0, ptr::null_mut()) == 0 {
                return Err("GitHub network unreachable".into());
            }
            let mut status = 0u32;
            let mut size = 4u32;
            if WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                ptr::null(), (&mut status as *mut u32).cast(), &mut size, ptr::null_mut()) == 0 {
                return Err("Missing HTTP response status".into());
            }
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                let mut location = [0u16; 8192];
                let mut len = (location.len() * 2) as u32;
                if WinHttpQueryHeaders(req.0, WINHTTP_QUERY_LOCATION, ptr::null(),
                    location.as_mut_ptr().cast(), &mut len, ptr::null_mut()) == 0 {
                    return Err("Missing or oversized update redirect".into());
                }
                let chars = location.iter().position(|&c| c == 0).unwrap_or(location.len());
                url = String::from_utf16(&location[..chars]).map_err(|_| "Invalid update redirect".to_string())?;
                if url.starts_with('/') && !url.starts_with("//") { url = format!("https://{host}{url}"); }
                continue;
            }
            if status != 200 { return Err(format!("HTTP {status}")); }
            let mut content_len = 0u32;
            size = 4;
            let expected = if WinHttpQueryHeaders(req.0, WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
                ptr::null(), (&mut content_len as *mut u32).cast(), &mut size, ptr::null_mut()) != 0 {
                Some(content_len)
            } else { None };
            if expected.is_some_and(|n| n as usize > max_bytes) { return Err("Response exceeded size limit".into()); }
            let mut body = Vec::new();
            let mut buf = [0u8; 32768];
            loop {
                let mut avail = 0u32;
                if WinHttpQueryDataAvailable(req.0, &mut avail) == 0 { return Err("HTTP response interrupted".into()); }
                if avail == 0 { break; }
                let mut read = 0u32;
                let to_read = (avail as usize).min(buf.len()) as u32;
                if WinHttpReadData(req.0, buf.as_mut_ptr().cast(), to_read, &mut read) == 0 {
                    return Err("HTTP download interrupted".into());
                }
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

fn release_update_status(rel: GithubRelease, current: &str, authenticated: bool) -> Result<ObsUpdateStatus, String> {
    let mut status = ObsUpdateStatus {
        current_version: format!("v{current}"), latest_version: rel.tag_name.clone(),
        release_url: rel.html_url.clone(), ..ObsUpdateStatus::default()
    };
    if rel.draft || rel.prerelease || parse_semver_key(&rel.tag_name) <= parse_semver_key(current) {
        status.state = "up_to_date".into();
        status.message = format!("Up to date (v{current})");
        return Ok(status);
    }
    let dll = rel.assets.iter().find(|a| a.name.eq_ignore_ascii_case("pulselune-obs.dll"))
        .ok_or_else(|| "Release missing pulselune-obs.dll".to_string())?;
    let checksum = rel.assets.iter().find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        .ok_or_else(|| "Release missing SHA256SUMS.txt".to_string())?;
    status.dll_name = dll.name.clone();
    status.dll_url = asset_download_url(dll, authenticated)?;
    status.sha256_url = asset_download_url(checksum, authenticated)?;
    status.state = "available".into();
    status.message = format!("New version {} available", rel.tag_name);
    Ok(status)
}

/// Trigger an on-demand stable release check for PulseLune Studio.
pub fn check_for_updates_async() {
    {
        let Ok(mut s) = status_slot().lock() else {
            return;
        };
        if matches!(s.state.as_str(), "checking" | "downloading" | "applying") {
            return;
        }
        LAST_CHECK_MS.store(crate::telemetry::uptime_ms().max(1), std::sync::atomic::Ordering::Relaxed);
        s.state = "checking".to_string();
        s.message = "Checking GitHub Releases...".to_string();
    }

    thread::spawn(|| {
        let path = format!("/repos/{GITHUB_REPO}/releases/latest");
        let token = std::env::var("PULSELUNE_GITHUB_TOKEN").unwrap_or_default();
        let token = token.trim();
        let parsed = https_get("api.github.com", &path, "application/vnd.github+json", token, 524_288)
            .and_then(|bytes| String::from_utf8(bytes).map_err(|_| "Invalid UTF-8".to_string()))
            .and_then(|txt| serde_json::from_str::<GithubRelease>(&txt).map_err(|e| e.to_string()));

        let next = parsed.and_then(|rel| release_update_status(rel, PLUGIN_VERSION, !token.is_empty()))
            .unwrap_or_else(|e| ObsUpdateStatus {
                state: "error".into(), message: format!("Update check failed: {e}"),
                ..ObsUpdateStatus::default()
            });

        if let Ok(mut s) = status_slot().lock() {
            *s = next;
        }
    });
}

fn escape_ps_single(s: &str) -> String {
    s.replace('\'', "''")
}

fn build_obs_replace_script(src: &str, dst: &str, expected_hash: &str) -> String {
    let src = escape_ps_single(src);
    let dst = escape_ps_single(dst);
    format!(r#"$ErrorActionPreference = 'Stop'
function Get-UpdateFileHash([string]$LiteralPath) {{
    $stream = [IO.File]::OpenRead($LiteralPath)
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try {{ [BitConverter]::ToString($algorithm.ComputeHash($stream)).Replace('-', '') }}
    finally {{ $algorithm.Dispose(); $stream.Dispose() }}
}}
$src = '{src}'
$dst = '{dst}'
$nonce = [Guid]::NewGuid().ToString('N')
$tmp = "$dst.$nonce.new"
$bak = "$dst.$nonce.bak"
$rollback = "$dst.$nonce.rollback"
$originalHash = $null
$createdNew = $false
try {{
    if (Test-Path -LiteralPath $dst) {{ $originalHash = (Get-UpdateFileHash -LiteralPath $dst) }}
    Copy-Item -LiteralPath $src -Destination $tmp -ErrorAction Stop
    if ((Get-UpdateFileHash -LiteralPath $tmp) -ne '{expected_hash}') {{ throw 'Staged DLL SHA-256 changed' }}
    # The verified sibling is on the destination volume; Replace keeps the old DLL as backup atomically.
    if ($originalHash) {{ [IO.File]::Replace($tmp, $dst, $bak, $true) }}
    else {{ [IO.File]::Move($tmp, $dst); $createdNew = $true }}
    if ((Get-UpdateFileHash -LiteralPath $dst) -ne '{expected_hash}') {{ throw 'Installed DLL SHA-256 mismatch' }}
}} catch {{
    $failure = $_
    if ($originalHash -and (Test-Path -LiteralPath $bak)) {{
        try {{
            if ((Get-UpdateFileHash -LiteralPath $bak) -ne $originalHash) {{ throw 'Invalid rollback backup' }}
            Copy-Item -LiteralPath $bak -Destination $rollback -ErrorAction Stop
            if (Test-Path -LiteralPath $dst) {{ [IO.File]::Replace($rollback, $dst, [NullString]::Value, $true) }}
            else {{ [IO.File]::Move($rollback, $dst) }}
            if ((Get-UpdateFileHash -LiteralPath $dst) -ne $originalHash) {{ throw 'Rollback verification failed' }}
        }} catch {{ throw 'Atomic update rollback failed; preserve the backup for manual recovery' }}
    }} elseif ($createdNew -and (Test-Path -LiteralPath $dst)) {{
        Remove-Item -LiteralPath $dst -Force
    }}
    throw $failure
}} finally {{
    Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $rollback -Force -ErrorAction SilentlyContinue
}}
"#)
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

fn build_obs_launcher_script(
    pid: u32,
    src: &str,
    dst: &str,
    elev_ps: &str,
    obs_exe: &str,
    obs_dir: &str,
    err_log: &str,
) -> String {
    format!(
        r#"$ErrorActionPreference = 'Stop'
$obsPid = {pid}
$src = '{src}'
$dst = '{dst}'
$elevPs = '{elev_ps}'
$obsExe = '{obs_exe}'
$obsDir = '{obs_dir}'
$errLog = '{err_log}'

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

# 2. Run exactly the same verified atomic transaction, elevating only for access denied.
$copied = $false
$errMsg = ''
try {{
    & $elevPs
    $copied = $true
}} catch {{
    $cause = $_.Exception
    while ($cause.InnerException) {{ $cause = $cause.InnerException }}
    if ($cause -is [UnauthorizedAccessException]) {{
        try {{
            $p = Start-Process -FilePath 'powershell.exe' -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList @('-NoProfile','-ExecutionPolicy','Bypass','-File',('"' + $elevPs + '"'))
            if ($p.ExitCode -eq 0) {{ $copied = $true }} else {{ $errMsg = "Update failed (exit $($p.ExitCode))" }}
        }} catch {{
            $errMsg = 'Update cancelled or elevation denied'
        }}
    }} else {{
        $errMsg = 'Update failed during atomic DLL replacement'
    }}
}}
if (-not $copied -and $errLog) {{
    try {{
        $errParent = Split-Path -Parent $errLog
        if (-not (Test-Path -LiteralPath $errParent)) {{ New-Item -ItemType Directory -Force -Path $errParent | Out-Null }}
        Set-Content -LiteralPath $errLog -Value $errMsg -Encoding UTF8
    }} catch {{}}
}} elseif ($copied -and $errLog) {{
    Remove-Item -LiteralPath $errLog -Force -ErrorAction SilentlyContinue
}}

# 3. Relaunch OBS Studio visibly in its original working directory
if (Test-Path -LiteralPath $obsExe) {{
    Start-Process -FilePath $obsExe -WorkingDirectory $obsDir -WindowStyle Normal
}}

# 4. Cleanup staged files
Remove-Item -LiteralPath $src -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $elevPs -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force -ErrorAction SilentlyContinue
"#,
        pid = pid,
        src = escape_ps_single(src),
        dst = escape_ps_single(dst),
        elev_ps = escape_ps_single(elev_ps),
        obs_exe = escape_ps_single(obs_exe),
        obs_dir = escape_ps_single(obs_dir),
        err_log = escape_ps_single(err_log),
    )
}

/// Download `pulselink-obs.dll`, verify SHA-256 against `SHA256SUMS.txt`, stage safe swapper, and restart OBS.
pub fn download_and_apply_update_async() -> Result<(), String> {
    if crate::is_obs_busy_live() {
        return Err("OBS is currently streaming or recording — stop before updating plugin.".to_string());
    }
    let (dll_url, dll_name, sha256_url, latest_ver) = {
        let mut s = status_slot().lock().map_err(|_| "lock failed".to_string())?;
        if s.dll_url.is_empty() || s.dll_name.is_empty() {
            return Err("No update DLL URL available — click Check for Updates first".to_string());
        }
        if matches!(s.state.as_str(), "checking" | "downloading" | "applying") {
            return Ok(());
        }
        s.state = "downloading".to_string();
        s.sha256_verified = false;
        s.message = format!("Downloading pulselune-obs.dll ({})...", s.latest_version);
        (s.dll_url.clone(), s.dll_name.clone(), s.sha256_url.clone(), s.latest_version.clone())
    };

    thread::spawn(move || {
        let res: Result<(String, String), String> = (|| {
            if sha256_url.is_empty() {
                return Err("Release missing SHA256SUMS.txt — update aborted for safety".to_string());
            }
            let (host, path) =
                split_https_url(&dll_url).ok_or_else(|| "Invalid DLL download URL".to_string())?;
            let asset_name = &dll_name;
            let token = std::env::var("PULSELUNE_GITHUB_TOKEN").unwrap_or_default();
            let token = token.trim();
            let bytes = https_get(&host, &path, "application/octet-stream", token, 20 * 1024 * 1024)?;
            if bytes.len() < 50_000 || &bytes[0..2] != b"MZ" {
                return Err("Downloaded DLL failed PE header validation".to_string());
            }

            let actual_hash =
                sha256_hex(&bytes).ok_or_else(|| "BCrypt SHA-256 calculation failed".to_string())?;

            // Fail-closed exact-filename SHA-256 verification against SHA256SUMS.txt
            let (sh, sp) = split_https_url(&sha256_url)
                .ok_or_else(|| "Invalid SHA256SUMS URL".to_string())?;
            let sum_bytes = https_get(&sh, &sp, "application/octet-stream", token, 65_536)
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

            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "Invalid system time".to_string())?.as_nanos();
            let stage_dir = std::env::temp_dir().join(format!("PulseLuneObsUpdate-{}-{nonce}", std::process::id()));
            std::fs::create_dir_all(&stage_dir).map_err(|e| e.to_string())?;
            let staged_dll = stage_dir.join("pulselune-obs.dll.new");
            std::fs::write(&staged_dll, &bytes).map_err(|e| e.to_string())?;

            let pid = unsafe { GetCurrentProcessId() };
            let ps_path = stage_dir.join("apply-obs-update.ps1");
            let elevated_ps = stage_dir.join("elevate-copy.ps1");
            let elevate_script = build_obs_replace_script(
                &staged_dll.display().to_string(), &target_dll.display().to_string(), &actual_hash);
            std::fs::write(&elevated_ps, elevate_script).map_err(|e| e.to_string())?;
            let err_log = last_update_error_path()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            let script = build_obs_launcher_script(
                pid,
                &staged_dll.display().to_string(),
                &target_dll.display().to_string(),
                &elevated_ps.display().to_string(),
                &obs_exe.display().to_string(),
                &obs_dir.display().to_string(),
                &err_log,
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
                let spawned = Command::new("powershell.exe").env_remove("PSModulePath")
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
                if spawned.is_err() {
                    if let Ok(mut s) = status_slot().lock() {
                        s.state = "error".into();
                        s.message = "Could not start OBS updater helper; OBS was left running".into();
                    }
                    return;
                }

                // Give the panel UI ~700 ms to show "Restarting OBS..." before sending WM_CLOSE to OBS
                thread::sleep(Duration::from_millis(700));
                if crate::is_obs_busy_live() {
                    if let Ok(mut s) = status_slot().lock() {
                        s.state = "error".into();
                        s.message = "Update paused: OBS became busy before restart; OBS was left running.".into();
                    }
                    return; // The helper times out without touching the installed DLL.
                }
                crate::tools_panel::dismiss_for_update();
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

#[cfg(test)]
mod update_regression_tests {
    use super::*;

    fn release_fixture() -> GithubRelease {
        serde_json::from_value(serde_json::json!({
            "tag_name": "v9.0.0", "html_url": "https://github.com/puripong1st/PulseLune-Studio/releases/tag/v9.0.0",
            "assets": [
                {"name": "PulseLune-Studio-9.0.0-Setup.exe", "browser_download_url": "https://github.com/puripong1st/PulseLune-Studio/releases/download/v9.0.0/PulseLune-Studio-9.0.0-Setup.exe"},
                {"name": "pulselune-obs.dll", "url": "https://api.github.com/repos/puripong1st/PulseLune-Studio/releases/assets/123", "browser_download_url": "https://github.com/puripong1st/PulseLune-Studio/releases/download/v9.0.0/pulselune-obs.dll"},
                {"name": "SHA256SUMS.txt", "url": "https://api.github.com/repos/puripong1st/PulseLune-Studio/releases/assets/124", "browser_download_url": "https://github.com/puripong1st/PulseLune-Studio/releases/download/v9.0.0/SHA256SUMS.txt"}
            ]
        })).unwrap()
    }

    #[test]
    fn obs_update_selects_plugin_and_preserves_api_asset_filename() {
        let public = release_update_status(release_fixture(), "4.0.0", false).unwrap();
        assert_eq!(public.state, "available");
        assert!(public.dll_url.ends_with("/pulselune-obs.dll"));
        let private = release_update_status(release_fixture(), "4.0.0", true).unwrap();
        assert!(private.dll_url.ends_with("/123"));
        assert_eq!(private.dll_name, "pulselune-obs.dll");
        assert!(private.sha256_url.ends_with("/124"));
        let hash = "a".repeat(64);
        assert!(verify_sha256_manifest(&format!("{hash}  pulselune-obs.dll\n"), &private.dll_name, &hash));
    }

    #[test]
    fn obs_update_check_requires_manifest_and_stable_plugin_release() {
        let mut rel = release_fixture();
        rel.assets.retain(|a| a.name != "SHA256SUMS.txt");
        assert!(release_update_status(rel, "4.0.0", false).is_err());
        let mut rel = release_fixture();
        rel.assets.retain(|a| a.name != "pulselune-obs.dll");
        assert!(release_update_status(rel, "4.0.0", false).is_err());
        let mut rel = release_fixture();
        rel.prerelease = true;
        let status = release_update_status(rel, "4.0.0", false).unwrap();
        assert_ne!(status.state, "available");
        assert!(status.dll_url.is_empty());
        let mut rel = release_fixture();
        rel.draft = true;
        assert_ne!(release_update_status(rel, "4.0.0", false).unwrap().state, "available");
    }

    #[test]
    fn obs_update_urls_reject_untrusted_origins_and_never_forward_api_token() {
        for bad in ["http://github.com/a", "https://github.com.evil.test/a", "https://api.github.com@evil.test/a", "https://github.com:443/a", "https://github.com/a\r\nHeader:x", "https://github.com/a#fragment"] {
            assert!(split_https_url(bad).is_none(), "{bad:?}");
        }
        assert!(split_https_url("https://release-assets.githubusercontent.com/a?signature=x").is_some());
        assert!(request_headers("api.github.com", "application/octet-stream", "fixture-token").contains("Authorization:"));
        for host in ["github.com", "release-assets.githubusercontent.com", "objects.githubusercontent.com"] {
            assert!(!request_headers(host, "application/octet-stream", "fixture-token").contains("fixture-token"));
        }
        let mut rel = release_fixture();
        rel.assets[1].browser_download_url = "https://github.com/other/repo/releases/download/v9.0.0/a.dll".into();
        assert!(release_update_status(rel, "4.0.0", false).is_err());
    }

    #[test]
    fn obs_update_http_body_rejects_truncated_and_oversized_responses() {
        assert!(validate_http_body(Some(100), 99, 200).is_err());
        assert!(validate_http_body(None, 201, 200).is_err());
        assert!(validate_http_body(Some(100), 100, 200).is_ok());
        assert!(validate_http_body(None, 100, 200).is_ok());
    }

    #[test]
    fn obs_update_manifest_rejects_wrong_filename_mismatch_and_duplicate_entries() {
        let hash = "a".repeat(64);
        let good = format!("{hash}  pulselune-obs.dll\n");
        assert!(verify_sha256_manifest(&good, "pulselune-obs.dll", &hash));
        assert!(!verify_sha256_manifest(&good, "123", &hash));
        assert!(!verify_sha256_manifest(&good, "pulselune-obs.dll", &"b".repeat(64)));
        assert!(!verify_sha256_manifest(&(good.clone() + &good), "pulselune-obs.dll", &hash));
    }
    #[test]
    fn obs_launcher_reopens_obs_visibly_and_records_error() {
        let script = build_obs_launcher_script(1234, "new.dll", "dst.dll", "elev.ps1", "obs64.exe", "obs", "err.txt");
        assert!(script.contains("Start-Process -FilePath $obsExe -WorkingDirectory $obsDir -WindowStyle Normal"));
        assert!(!script.contains("-FilePath $obsExe -WorkingDirectory $obsDir -WindowStyle Hidden"));
        assert!(script.contains("Set-Content -LiteralPath $errLog"));
    }

    #[test]
    fn obs_atomic_helper_preserves_original_on_bad_hash_and_post_replace_failure() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("PulseLune-atomic-fixture-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("fixture-new.dll");
        let dst = dir.join("fixture-installed.dll");
        let script_path = dir.join("fixture-transaction.ps1");
        let old = b"MZ fixture original plugin bytes";
        let new = b"MZ fixture updated plugin bytes";
        std::fs::write(&src, new).unwrap();
        std::fs::write(&dst, old).unwrap();
        let run = |script: &str| {
            std::fs::write(&script_path, script).unwrap();
            let output = Command::new("powershell.exe").env_remove("PSModulePath").args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(&script_path).creation_flags(CREATE_NO_WINDOW).output().unwrap();
            let diagnostic = String::from_utf8_lossy(&output.stderr)
                .replace(&dir.display().to_string(), "<fixture>");
            (output.status.success(), diagnostic)
        };
        let bad_hash = build_obs_replace_script(&src.display().to_string(), &dst.display().to_string(), &"0".repeat(64));
        assert!(!run(&bad_hash).0);
        assert_eq!(std::fs::read(&dst).unwrap(), old);
        let script = build_obs_replace_script(&src.display().to_string(), &dst.display().to_string(), &sha256_hex(new).unwrap());
        let (success, diagnostic) = run(&script);
        assert!(success, "atomic helper failed: {diagnostic}");
        assert_eq!(std::fs::read(&dst).unwrap(), new);
        let backups: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "bak")).collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(std::fs::read(&backups[0]).unwrap(), old);
        std::fs::write(&dst, old).unwrap();
        // Fault injection changes only this fixture; execute the production rollback after a real atomic Replace.
        let fail_after_commit = script.replacen(
            "    if ((Get-UpdateFileHash -LiteralPath $dst) -ne",
            "    throw 'fixture failure after atomic replace'\n    if ((Get-UpdateFileHash -LiteralPath $dst) -ne", 1);
        assert_ne!(fail_after_commit, script);
        let (unexpected_success, rollback_diagnostic) = run(&fail_after_commit);
        assert!(!unexpected_success, "fault injection unexpectedly succeeded");
        assert_eq!(std::fs::read(&dst).unwrap(), old, "rollback failed: {rollback_diagnostic}");
        assert_eq!(std::fs::read(&backups[0]).unwrap(), old);
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            assert!(!path.extension().is_some_and(|e| e == "new" || e == "rollback"));
        }
        let resolved = dir.canonicalize().unwrap();
        assert_eq!(resolved.parent(), Some(std::env::temp_dir().canonicalize().unwrap().as_path()));
        assert!(resolved.file_name().unwrap().to_string_lossy().starts_with("PulseLune-atomic-fixture-"));
        std::fs::remove_dir_all(&resolved).unwrap();
    }

}
