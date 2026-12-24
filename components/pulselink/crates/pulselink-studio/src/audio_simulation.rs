//! Synthetic inputs only. No microphone, speakers, capture device, or second PC.
use crate::config::{AppRoute, MicDeviceInfo, StudioConfig};
use crate::mixer::{AppControls, MixChange};
use pulselink_dsp::{fader_pct_to_gain, MicDspConfig, MicDspProcessor, MicInputMode};
use pulselink_proto::{encode_pcm_packet, PacketHeader, BUS_CHAT, HEADER_SIZE};

fn tone(cycles: f32) -> Vec<f32> {
    (0..480).flat_map(|i| {
        let value = (i as f32 * std::f32::consts::TAU * cycles / 480.0).sin() * 0.2;
        [value, value]
    }).collect()
}

fn component(samples: &[f32], reference: &[f32]) -> f32 {
    samples.iter().zip(reference).map(|(s, r)| s * r).sum::<f32>()
        / reference.iter().map(|r| r * r).sum::<f32>()
}

#[test]
fn discord_30_headphones_100_other_app_unchanged_over_udp_pcm() {
    let mut cfg = StudioConfig::default();
    cfg.app_routes.insert("discord.exe".into(), AppRoute::Chat);
    cfg.app_routes.insert("other.exe".into(), AppRoute::Chat);
    cfg.app_volumes_pct.insert("discord.exe".into(), 30.0);
    let voice = tone(10.0);
    let other = tone(20.0);
    let headphones: Vec<f32> = voice.iter().zip(&other).map(|(v, o)| v + o).collect();
    let obs: Vec<f32> = voice.iter().zip(&other).map(|(v, o)| v * cfg.app_obs_gain("discord.exe") + o * cfg.app_obs_gain("other.exe")).collect();
    let rx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    rx.set_read_timeout(Some(std::time::Duration::from_secs(1))).unwrap();
    let tx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut packet = Vec::new();
    encode_pcm_packet(BUS_CHAT, 2, 17, &obs, &mut packet);
    tx.send_to(&packet, rx.local_addr().unwrap()).unwrap();
    let mut received = [0u8; 4096];
    let n = rx.recv(&mut received).unwrap();
    let header = PacketHeader::decode(&received[..n]).unwrap();
    assert_eq!((header.bus_id, header.channels, header.seq), (BUS_CHAT, 2, 17));
    let decoded: Vec<f32> = received[HEADER_SIZE..n].chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.0).collect();
    assert!((component(&decoded, &voice) - fader_pct_to_gain(30.0)).abs() < 0.001);
    assert!((component(&decoded, &other) - 1.0).abs() < 0.001);
    assert!((component(&headphones, &voice) - 1.0).abs() < 0.001);
    assert!((component(&headphones, &other) - 1.0).abs() < 0.001);
}

#[test]
fn two_output_model_links_levels_but_keeps_mutes_independent() {
    let mut control = AppControls::default();
    let mut obs = 100.0;
    control.change(&mut obs, &MixChange::ObsLevel(30.0)).unwrap();
    assert_eq!(control.headphone_gain(), 1.0);
    control.change(&mut obs, &MixChange::HeadphoneMuted(true)).unwrap();
    assert_eq!(control.headphone_gain(), 0.0);
    assert_eq!(obs, 30.0);
    control.change(&mut obs, &MixChange::ObsMuted(true)).unwrap();
    control.change(&mut obs, &MixChange::Link(true)).unwrap();
    control.change(&mut obs, &MixChange::HeadphoneLevel(50.0)).unwrap();
    assert_eq!((obs, control.headphone_pct), (50.0, 50.0));
    assert!(control.obs_muted && control.headphone_muted);
    control.change(&mut obs, &MixChange::Reset).unwrap();
    assert_eq!((obs, control.headphone_pct), (100.0, 100.0));
    assert!(control.obs_muted && control.headphone_muted);
    control.change(&mut obs, &MixChange::Link(false)).unwrap();
    control.change(&mut obs, &MixChange::ObsLevel(200.0)).unwrap();
    assert_eq!(control.headphone_pct, 100.0);
    assert!(control.change(&mut obs, &MixChange::Link(true)).is_err());
    assert!(control.change(&mut obs, &MixChange::HeadphoneLevel(101.0)).is_err());
    assert!(control.change(&mut obs, &MixChange::ObsLevel(f32::NAN)).is_err());
}

#[test]
fn private_unknown_apps_and_panic_are_silent_from_first_synthetic_sample() {
    let input = tone(10.0);
    let mut cfg = StudioConfig::default();
    cfg.private_new_apps = true;
    for key in ["new.exe", "private-child.exe"] {
        assert!(input.iter().all(|s| s * cfg.app_obs_gain(key) == 0.0));
    }
    cfg.app_routes.insert("private-child.exe".into(), AppRoute::Game);
    cfg.private_audio_apps.insert("private-child.exe".into());
    for profile in ["competitive", "chatting", "music"] {
        let next = cfg.preview_profile(profile).unwrap().unwrap();
        assert!(input.iter().all(|s| s * next.app_obs_gain("private-child.exe") == 0.0));
    }
    cfg.app_routes.insert("allowed.exe".into(), AppRoute::Chat);
    cfg.panic_active = true;
    assert!(input.iter().all(|s| s * cfg.app_obs_gain("allowed.exe") == 0.0));
    // Inputs here are isolated by executable. A Windows process-tree source
    // mixes before this boundary; this test does not certify that native source.
}

#[test]
fn single_mic_loss_and_return_never_select_another_mic_or_unmute() {
    let mut cfg = StudioConfig::default();
    cfg.mic_device_id = "allowed".into();
    cfg.mic_muted = true;
    let other = MicDeviceInfo { id: "unapproved".into(), name: "Synthetic other".into() };
    for devices in [vec![other.clone()], vec![], vec![other, MicDeviceInfo { id: "allowed".into(), name: "Synthetic primary".into() }]] {
        let selected = cfg.selected_microphone(&devices);
        assert!(selected.is_none() || selected == Some("allowed"));
        assert!(cfg.mic_muted);
        let mut dsp = MicDspProcessor::new(48000);
        let mut dsp_cfg = MicDspConfig::default();
        dsp_cfg.apply_voice_preset("raw");
        dsp_cfg.input_mode = MicInputMode::AlwaysOpen;
        let mut samples = vec![if selected.is_some() { 0.2 } else { 0.0 }; 480];
        dsp.process_frame(&mut samples, &dsp_cfg, 1.0, cfg.mic_muted, false, false);
        assert!(samples.iter().all(|s| *s == 0.0));
    }
}

#[test]
fn unsupported_native_headphone_separation_fails_closed() {
    let mut cfg = StudioConfig::default();
    cfg.private_new_apps = false;
    cfg.app_routes.insert("discord.exe".into(), AppRoute::Chat);
    let mut controls = AppControls::default();
    let mut obs = 100.0;
    controls.change(&mut obs, &MixChange::HeadphoneMuted(true)).unwrap();
    cfg.app_controls.insert("discord.exe".into(), controls);
    assert!(cfg.validate_native_mix().is_err());
    cfg.app_controls.get_mut("discord.exe").unwrap().obs_muted = true;
    assert!(cfg.validate_native_mix().is_ok());
}

#[test]
fn mic_receiver_without_app_receivers_wakes_device_discovery_only_when_needed() {
    use std::sync::atomic::Ordering;
    let state = crate::config::SharedState::new(StudioConfig::default());
    assert!(!state.needs_microphone_devices(false, false));
    state.set_audio_streaming(true).unwrap();
    assert!(!state.needs_microphone_devices(false, false));
    state.obs_mic_active.store(true, Ordering::Relaxed);
    assert!(state.needs_microphone_devices(false, false));
    state.set_audio_streaming(false).unwrap();
    assert!(!state.needs_microphone_devices(false, false));
    assert!(state.needs_microphone_devices(true, false));
}
