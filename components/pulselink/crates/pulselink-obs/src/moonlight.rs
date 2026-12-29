//! Explicit, authenticated Moonlight disconnect. All libobs calls run on the UI thread.
use super::{control_bridge::BridgeStatusSnapshot, ObsApi, ObsFrontendApi};
use std::ffi::{c_void, CStr};

struct Source {
    ptr: *mut c_void,
    release: unsafe extern "C" fn(*mut c_void),
    keep_active: bool,
    can_quit_host: bool,
}
impl Drop for Source {
    fn drop(&mut self) {
        unsafe {
            (self.release)(self.ptr);
        }
    }
}

struct Scan<'a> {
    api: &'a ObsApi,
    found: bool,
    video_possible: bool,
    targets: Vec<Source>,
    failed: bool,
}

unsafe extern "C" fn inspect(param: *mut c_void, source: *mut c_void) -> bool {
    let scan = &mut *(param as *mut Scan);
    let api = scan.api;
    if source.is_null() {
        return true;
    }
    let id = (api.obs_source_get_id.unwrap())(source);
    if id.is_null() || CStr::from_ptr(id).to_bytes() != b"moonlight_source" {
        return true;
    }
    scan.found = true;
    let settings = (api.obs_source_get_settings.unwrap())(source);
    if settings.is_null() {
        scan.failed = true;
        return false;
    }
    let host = (api.obs_data_get_string)(settings, b"host_uuid\0".as_ptr().cast());
    let paired = !host.is_null() && *host != 0;
    let behavior = (api.obs_data_get_int)(settings, b"hidden_behavior\0".as_ptr().cast());
    let policy = (api.obs_data_get_int)(settings, b"disconnect_policy\0".as_ptr().cast());
    (api.obs_data_release.unwrap())(settings);
    let showing = (api.obs_source_showing.unwrap())(source);
    if paired && (showing || behavior == 0) {
        scan.video_possible |= api
            .obs_source_get_width
            .is_some_and(|width| width(source) > 0);
        let ptr = (api.obs_source_get_ref.unwrap())(source);
        if ptr.is_null() {
            scan.failed = true;
            return false;
        }
        scan.targets.push(Source {
            ptr,
            release: api.obs_source_release.unwrap(),
            keep_active: behavior == 0,
            can_quit_host: policy != 0,
        });
    }
    true
}

unsafe fn scan(api: &ObsApi) -> Option<Scan<'_>> {
    api.obs_source_get_id?;
    api.obs_source_get_settings?;
    api.obs_data_release?;
    api.obs_source_showing?;
    api.obs_source_get_ref?;
    api.obs_source_release?;
    let mut result = Scan {
        api,
        found: false,
        video_possible: false,
        targets: Vec::new(),
        failed: false,
    };
    (api.obs_enum_sources?)(inspect, (&mut result as *mut Scan).cast());
    (!result.failed).then_some(result)
}

pub(super) unsafe fn status(api: &ObsApi, out: &mut BridgeStatusSnapshot) {
    if let Some(state) = scan(api) {
        out.moonlight_found = state.found;
        out.moonlight_video_possible = state.video_possible;
        out.moonlight_needs_stop = !state.targets.is_empty();
    }
}

struct Hide<'a> {
    scan: &'a Scan<'a>,
    hidden: usize,
    failed: bool,
}

unsafe extern "C" fn hide(_scene: *mut c_void, item: *mut c_void, param: *mut c_void) -> bool {
    let state = &mut *(param as *mut Hide);
    let api = state.scan.api;
    if item.is_null() || !(api.obs_sceneitem_visible.unwrap())(item) {
        return true;
    }
    if (api.obs_sceneitem_is_group.unwrap())(item) {
        (api.obs_sceneitem_group_enum_items.unwrap())(item, hide, param);
        return true;
    }
    let source = (api.obs_sceneitem_get_source.unwrap())(item);
    if state.scan.targets.iter().any(|t| t.ptr == source) {
        if (api.obs_sceneitem_set_visible.unwrap())(item, false) {
            state.hidden += 1;
        } else {
            state.failed = true;
        }
    }
    true
}

fn safe_to_stop(streaming: bool, recording: bool, can_quit_host: bool) -> Result<(), String> {
    if streaming || recording {
        return Err(
            "OBS is streaming or recording. Stop output before disconnecting Moonlight.".into(),
        );
    }
    if can_quit_host {
        return Err(
            "Moonlight may quit the game. Select Keep Host App Running in Moonlight first.".into(),
        );
    }
    Ok(())
}

pub(super) unsafe fn stop(
    api: &ObsApi,
    fe: &ObsFrontendApi,
    scenes: &[*mut c_void],
) -> Result<(usize, usize), String> {
    let state = scan(api).ok_or("Moonlight detection unavailable")?;
    let streaming = fe
        .obs_frontend_streaming_active
        .ok_or("Streaming status unavailable")?;
    let recording = fe
        .obs_frontend_recording_active
        .ok_or("Recording status unavailable")?;
    safe_to_stop(
        streaming(),
        recording(),
        state.targets.iter().any(|s| s.can_quit_host),
    )?;
    if state.targets.is_empty() {
        return Ok((0, 0));
    }
    let update = api.obs_source_update.ok_or("Source update unavailable")?;
    let create = api.obs_data_create.ok_or("Settings unavailable")?;
    let set = api.obs_data_set_int.ok_or("Settings unavailable")?;
    let release = api.obs_data_release.ok_or("Settings unavailable")?;
    let scene_from = api
        .obs_scene_from_source
        .ok_or("Scene access unavailable")?;
    let items = api.obs_scene_enum_items.ok_or("Scene access unavailable")?;
    let showing = api.obs_source_showing.ok_or("Visibility unavailable")?;
    if api.obs_sceneitem_get_source.is_none()
        || api.obs_sceneitem_set_visible.is_none()
        || api.obs_sceneitem_visible.is_none()
        || api.obs_sceneitem_is_group.is_none()
        || api.obs_sceneitem_group_enum_items.is_none()
    {
        return Err("Scene visibility controls unavailable".into());
    }
    let patch = create();
    if patch.is_null() {
        return Err("Could not create Moonlight settings".into());
    }
    set(patch, b"hidden_behavior\0".as_ptr().cast(), 1);
    let mut updated = 0;
    for target in &state.targets {
        if target.keep_active {
            update(target.ptr, patch);
            updated += 1;
        }
    }
    release(patch);
    let mut ctx = Hide {
        scan: &state,
        hidden: 0,
        failed: false,
    };
    for &source in scenes {
        if source.is_null() || !showing(source) {
            continue;
        }
        let scene = scene_from(source);
        if !scene.is_null() {
            items(scene, hide, (&mut ctx as *mut Hide).cast());
        }
    }
    if ctx.failed || (updated == 0 && ctx.hidden == 0) {
        return Err(
            "Moonlight may still be visible. Check open projectors and scene visibility.".into(),
        );
    }
    Ok((ctx.hidden, updated))
}

#[test]
fn protect_live_output_and_host_game() {
    assert!(safe_to_stop(false, false, false).is_ok());
    assert!(safe_to_stop(false, false, true).is_err());
    assert!(safe_to_stop(true, false, false).is_err());
    assert!(safe_to_stop(false, true, false).is_err());
}
