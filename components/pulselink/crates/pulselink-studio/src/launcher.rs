//! Native Win32 launcher for PC-allowlisted Deck apps, folders, URLs, and system macros.
//! Zero `cmd.exe` / `powershell.exe` process spawns. Phone clients NEVER pass raw paths here;
//! callers look up targets strictly from the PC-owned `DeckLayout` or closed `sys:*` keys.

use std::path::Path;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_D, VK_ESCAPE, VK_LWIN,
    VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK, VK_OEM_PERIOD, VK_S, VK_SHIFT,
    VK_V, VK_VOLUME_MUTE,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn tap_vk(vk: VIRTUAL_KEY) {
    unsafe {
        keybd_event(vk.0 as u8, 0, Default::default(), 0);
        keybd_event(vk.0 as u8, 0, KEYEVENTF_KEYUP, 0);
    }
}

fn chord(mods: &[VIRTUAL_KEY], key: VIRTUAL_KEY) {
    unsafe {
        for m in mods {
            keybd_event(m.0 as u8, 0, Default::default(), 0);
        }
        keybd_event(key.0 as u8, 0, Default::default(), 0);
        keybd_event(key.0 as u8, 0, KEYEVENTF_KEYUP, 0);
        for m in mods.iter().rev() {
            keybd_event(m.0 as u8, 0, KEYEVENTF_KEYUP, 0);
        }
    }
}

pub fn execute_system_action(key: &str) -> Result<String, String> {
    match key {
        "media_play_pause" => {
            tap_vk(VK_MEDIA_PLAY_PAUSE);
            Ok("Play/Pause sent".into())
        }
        "media_next" => {
            tap_vk(VK_MEDIA_NEXT_TRACK);
            Ok("Next track sent".into())
        }
        "media_prev" => {
            tap_vk(VK_MEDIA_PREV_TRACK);
            Ok("Previous track sent".into())
        }
        "media_mute" => {
            tap_vk(VK_VOLUME_MUTE);
            Ok("Volume mute toggled".into())
        }
        "show_desktop" => {
            chord(&[VK_LWIN], VK_D);
            Ok("Show Desktop toggled".into())
        }
        "task_manager" => {
            chord(&[VK_CONTROL, VK_SHIFT], VK_ESCAPE);
            Ok("Task Manager opened".into())
        }
        "screenshot" => {
            chord(&[VK_LWIN, VK_SHIFT], VK_S);
            Ok("Snipping overlay opened".into())
        }
        "emoji_panel" => {
            chord(&[VK_LWIN], VK_OEM_PERIOD);
            Ok("Emoji panel toggled".into())
        }
        "clipboard_history" => {
            chord(&[VK_LWIN], VK_V);
            Ok("Clipboard history toggled".into())
        }
        _ => Err("Unknown system action".into()),
    }
}

fn shell_open(target: &str) -> Result<(), String> {
    let wtarget = to_wide(target);
    let rc = unsafe {
        ShellExecuteW(
            HWND(std::ptr::null_mut()),
            w!("open"),
            PCWSTR(wtarget.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if (rc.0 as isize) <= 32 {
        return Err(format!("ShellExecuteW failed (code {})", rc.0 as isize));
    }
    Ok(())
}

pub fn launch_local_target(kind: &str, target: &str) -> Result<String, String> {
    let t = target.trim();
    if t.is_empty() || t.contains('\0') {
        return Err("Target path or URL is empty".into());
    }
    match kind {
        "sys" => execute_system_action(t),
        "url" => {
            if !crate::deck::is_safe_http_url(t) {
                return Err("Only http:// and https:// URLs are allowed".into());
            }
            shell_open(t)?;
            Ok("URL opened".into())
        }
        "app" => {
            let p = Path::new(t);
            if !p.is_file() {
                return Err("Configured executable or file does not exist".into());
            }
            shell_open(t)?;
            Ok("Application launched".into())
        }
        "folder" => {
            let p = Path::new(t);
            if !p.is_dir() {
                return Err("Configured folder does not exist".into());
            }
            shell_open(t)?;
            Ok("Folder opened".into())
        }
        _ => Err("Unsupported launcher target kind".into()),
    }
}
