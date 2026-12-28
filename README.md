<div align="center">

<a href="https://github.com/puripong1st/PulseLune-Studio/releases/latest">
  <img src="assets/banner.svg" alt="PulseLune Studio v4.0.0 — Free Open-Source Dual-PC Streaming Suite for Windows and OBS Studio (No Capture Card, No VoiceMeeter)" width="100%" />
</a>

<h1>PulseLune Studio</h1>
<p><strong>Free, Open-Source Dual-PC Streaming Suite for Windows &amp; OBS Studio</strong></p>
<p>No Capture Card &bull; No VoiceMeeter &bull; No Virtual Audio Cables &bull; No Paid Stream Deck &bull; Pure Rust + Zero-Copy D3D11</p>

<p>
  <a href="README.md"><img src="https://img.shields.io/badge/English-Active-38bdf8?style=flat-square&labelColor=131a26" alt="English README" /></a>
  <a href="README.th.md"><img src="https://img.shields.io/badge/%E0%B8%A0%E0%B8%B2%E0%B8%A9%E0%B8%B2%E0%B9%84%E0%B8%97%E0%B8%A2-Read_Thai-22c55e?style=flat-square&labelColor=131a26" alt="คู่มือภาษาไทย" /></a>
</p>

<p>
  <a href="https://github.com/puripong1st/PulseLune-Studio/releases/latest"><img src="https://img.shields.io/github/v/release/puripong1st/PulseLune-Studio?style=for-the-badge&color=22c55e&label=Download" alt="Download Latest Release v4.0.0" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?style=for-the-badge" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/Windows-10%2F11%20x64-0284c7?style=for-the-badge&logo=windows" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/OBS%20Studio-30%20--%2033%2B-302E31?style=for-the-badge&logo=obsstudio" alt="OBS Studio 30-33+" />
  <img src="https://img.shields.io/badge/Built%20with-Rust-f97316?style=for-the-badge&logo=rust" alt="Built with Rust" />
</p>

<p>
  <a href="#-download-v400"><strong>Download v4.0.0</strong></a> &nbsp;&bull;&nbsp;
  <a href="#-feature-walkthrough">Feature Tour</a> &nbsp;&bull;&nbsp;
  <a href="#-whats-new-in-v400">What's New</a> &nbsp;&bull;&nbsp;
  <a href="#-comparison">Compare</a> &nbsp;&bull;&nbsp;
  <a href="#-measured-benchmarks">Benchmarks</a> &nbsp;&bull;&nbsp;
  <a href="#-3-step-quick-start">Quick Start</a> &nbsp;&bull;&nbsp;
  <a href="#-faq">FAQ</a> &nbsp;&bull;&nbsp;
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

> Local hotfix 4.0.1 passes local tests/build/preview checks; it has not been published or validated in a two-PC game test. PulseLune HTTP now uses **48380**, while PulseLink keeps **48280**. Update Sender and OBS plugin together, and reopen Deck/bookmark URLs with the new port. Existing screenshots and benchmark figures below describe earlier versions; see [phase 3.13](docs/phases/3.13-stream-smoothness-audit.md) for current evidence.


---

> [!IMPORTANT]
> **Built for Dual-PC Streaming Setups** — Run `PulseLune-Sender.exe` on your **Gaming PC** and `pulselune-obs.dll` inside **OBS Studio** on your **Streaming PC** over LAN or Wi-Fi.
> Single-PC streamers already have OBS Studio's built-in `Application Audio Capture (BETA)` and do not need PulseLune Studio.

**PulseLune Studio** replaces capture cards, NDI runtimes, VoiceMeeter + VB-Cable/VBAN, SonoBus, webcam bridges, and paid Stream Deck apps with **one free, MIT-licensed pure-Rust package** — keeping Gaming PC idle overhead at **`0.0000%` CPU** and **`25.2 MB` RAM**.

| Pillar | What It Replaces | Core Highlight |
|---|---|---|
| **GPU Zero-Copy Video** | Capture Card / DistroAV / NDI 6 | D3D11 `ID3D11VideoProcessor` → `H.264 / HEVC` over **`UDP XOR-FEC + PLI`**, `9.77 ms` 1080p60 Enc+Dec |
| **4-Bus Audio & Visual Mic Gate** | VoiceMeeter + VBAN / SonoBus / Virtual Cables | Native WASAPI per-app routing (`Game` / `Chat` / `Music` / `Mic`), `5 ms` frames, **`0.49 ms` `/api/meters`**, draggable **RNNoise** Noise Gate |
| **Mobile Stream Deck & OBS Control** | Elgato Stream Deck / Touch Portal | Built-in LAN `/deck` (6-digit PIN / QR) + on-demand OBS Control Center (`Tools → PulseLune Settings`) |
| **Privacy & Ultra-Low Overhead** | Manual scene hiding / heavy runtimes | **GPU ClearView Privacy Shield**, DPAPI (`PLDP1:`) token encryption, **`0.00%` idle CPU** |

---

## Feature Walkthrough

> *Screenshots below were captured from `v4.0.0` using **simulated live streaming telemetry** (`OBS Connected`, active `60 fps` stream, live audio levels) so every meter, status pill, and callout is easy to inspect.*

### 1. Real-Time 4-Bus Vertical Fader Console & Per-App WASAPI Router

Separate **Game**, **Chat (Discord)**, **Music / VOD**, and **Microphone** directly into OBS Studio with **zero virtual audio cables**. PulseLune's `v4.0.0` console polls a zero-lock **`GET /api/meters`** endpoint (`110 B`, `0.492 ms` avg RTT) and drives GPU-composited **`transform: scaleY()/scaleX()`** VU meters at **`45 ms`** while visible (`0 Hz` when hidden). Switch any app between buses with 1-click **4-segment pills** (`Game | Chat | Music | Private`) and keep **OBS Alerts Return** playing straight back to your gaming headphones without echo.

<img src="assets/screenshots/desktop-audio.png" alt="PulseLune Studio v4.0.0 real-time 4-bus vertical fader console with GPU VU meters and per-app 4-segment WASAPI audio router (no VoiceMeeter)" width="100%" />

---

### 2. Visual Draggable Mic Noise Gate & 1-Click AI RNNoise DSP

Stop guessing numeric decibel thresholds. Drag the **pre-gate Noise Gate handle** directly across the live **`-60..0 dB`** meter (with `-3 dB` hysteresis line and peak-hold tick) so you can see fan and keyboard noise even while the gate is closed. Click **`Auto-detect noise (2s)`** to calibrate automatically, enable **1-click AI RNNoise**, pick between `Raw` / `Broadcast` / `Crisp` voice cards, or tune live with zero disk I/O via `POST /api/mic/live`.

<img src="assets/screenshots/desktop-mic-gate.png" alt="PulseLune Studio v4.0.0 visual draggable pre-gate microphone noise gate (-60 to 0 dB), 2-second auto room-noise detector, and 1-click RNNoise suppression" width="100%" />

---

### 3. Zero-Copy D3D11 Screen Sharing & GPU ClearView Privacy Shield

Stream your gaming monitor or a single game window straight into OBS **without a capture card**. Color conversion (`BGRA → NV12`) and scaling run directly on the GPU (`ID3D11VideoProcessor`) into `MFCreateDXGISurfaceBuffer` (`H.264 / HEVC`, `ICodecAPI` LowLatency + BT.709), carried over **`PLKV` UDP + Adaptive XOR-FEC + PLI recovery** (with automatic TCP fallback). Draw **GPU ClearView Privacy Masks** live over banking, password, or chat areas without dropping Zero-Copy.

<img src="assets/screenshots/desktop-screen.png" alt="PulseLune Studio v4.0.0 Zero-Copy D3D11 screen sharing to OBS with UDP XOR-FEC and live GPU ClearView Privacy Mask canvas" width="100%" />

---

### 4. Control Center, 1-Click Settings & Guided Setup Wizard

Everything needed to connect both PCs and verify readiness sits cleanly in one **60:30:10 Obsidian** console (`0 blur`, `0 emoji`, offline `Sarabun` TH/EN fonts). Pick **`Stable Wi-Fi`**, **`Lowest-Latency LAN`**, or **`Ultra-Low Resource`** in one click, and keep technical codec/DSP/port options tucked neatly behind **Advanced Mode**.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-overview.png" alt="PulseLune Studio Control Center with 4-chip pre-live readiness bar, OBS LAN auto-discovery, Bridge controls, and quick 4-bus mixer" width="100%" /><br />
      <sub><strong>Control Center</strong> — 4-chip readiness, OBS discovery, Bridge &amp; Quick Mixer</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-settings.png" alt="PulseLune Studio Settings with 1-click Wi-Fi/LAN/Eco quick presets, Advanced Mode toggle, and GPU Privacy Shield" width="100%" /><br />
      <sub><strong>1-Click Settings</strong> — Quick Presets, Advanced Mode &amp; Privacy Shield</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="assets/screenshots/desktop-wizard.png" alt="PulseLune Studio 5-step setup wizard step 3 showing interactive microphone noise gate calibration" width="76%" /><br />
  <sub><strong>5-Step Guided Setup Wizard</strong> — Step 3 includes live pre-gate mic calibration &amp; silent headphone preview</sub>
</p>

---

### 5. Built-In Mobile Stream Deck (`/deck`) & Gaming PC Webcam Relay

Pair any phone or tablet over your home LAN with a **single-use 6-digit PIN or local SVG QR** — no subscription, no extra app install. Get an Elgato-style 6-key `Controls` grid, 4-channel vertical tactile mixer faders with live VU meters, OBS scene switching, Wake Lock, and an isolated **BRB** panic button. Relay your Gaming PC webcam into OBS with **Auto-LED-Off** whenever the source is hidden.

<table>
  <tr>
    <td align="center" width="23%">
      <img src="assets/screenshots/deck-mobile-keys.png" alt="PulseLune Mobile Stream Deck portrait keycap grid with Mic Toggle, Cam Privacy, Save Replay, Record, BRB, and Go Live" width="100%" /><br />
      <sub><strong>Deck · Keys</strong> (390×844)</sub>
    </td>
    <td align="center" width="23%">
      <img src="assets/screenshots/deck-mobile-mixer.png" alt="PulseLune Mobile Stream Deck vertical 4-bus tactile faders with live VU meters" width="100%" /><br />
      <sub><strong>Deck · Mixer</strong> (390×844)</sub>
    </td>
    <td align="center" width="54%">
      <img src="assets/screenshots/deck-landscape-844x390.png" alt="PulseLune Mobile Stream Deck landscape phone layout at 844x390" width="100%" /><br />
      <sub><strong>Deck · Landscape</strong> (844×390)</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="assets/screenshots/desktop-media-deck.png" alt="PulseLune Studio Camera and Mobile Deck settings with webcam relay, scoped QR permissions, and device management" width="84%" /><br />
  <sub><strong>Camera &amp; Deck Manager</strong> — Webcam relay, scoped QR permissions &amp; layout editor</sub>
</p>

---

### 6. Native OBS Studio Control Center (`Tools → PulseLune Settings`)

Zero idle overhead when closed — `obs_module_load()` spawns **zero background threads and zero sockets**. Open `Tools → PulseLune Settings` to create all 4-bus audio, screen, camera, and BRB sources in **1 click**, inspect live 60s **FPS / Decode / Frame Gap** graphs, check per-bus **RTT / Loss / ASRC drift**, adjust **Sync Offset**, and offload **RNNoise VoiceFX** onto the Streaming PC.

<img src="assets/screenshots/obs-plugin-overview.png" alt="PulseLune Studio OBS plugin Control Center showing 1-click Auto-Setup OBS Sources and 6-point pre-live readiness checklist" width="100%" />

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/obs-plugin-video.png" alt="PulseLune OBS plugin Video Smoothness tab with live 60-second FPS, Decode ms, and Max Frame Gap graph plus HW GPU telemetry" width="100%" /><br />
      <sub><strong>Video Smoothness</strong> — 60s FPS/Decode/Gap graph, HW GPU &amp; FEC/PLI counters</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/obs-plugin-audio.png" alt="PulseLune OBS plugin Audio 4-Bus tab showing RTT, loss, FEC, ASRC drift, inline Sync Offset, Return filter, and offloaded VoiceFX" width="100%" /><br />
      <sub><strong>Audio 4-Bus &amp; VoiceFX</strong> — RTT, ASRC drift, Sync Offset &amp; Streaming PC RNNoise</sub>
    </td>
  </tr>
</table>

---

## ✨ What's New in `v4.0.0`

- **Fixed "No Sound Entering" Root Causes:** Actionable Diagnostics Banner (`#ovAudioDiagBanner` / `#audioDiagBanner` + `last_error`), 1-click **`Unlock Audio Now`** (`POST /api/audio/unlock_privacy`) clearing Strict Privacy holds, UI-active standby wake + loopback wake, and non-RAW `IAudioClient` mic fallback.
- **PulseLink-Style Real-Time Meters:** Zero-lock stack-buffered **`GET /api/meters`** (`110 B`, **`0.492 ms`** warm avg), **4-Bus Vertical Fader Console** + live OBS Return bar, GPU `scaleY()/scaleX()` `rAF` ballistics (`45 ms` active / `0 Hz` hidden), `65 ms` peak envelopes, and Return `50 ms` timeout decay.
- **Visual Draggable Mic Noise Gate:** Pre-gate **`-60..0 dB`** `#vadBar` & `#wizVadBar` with `-3 dB` hysteresis, 3 room presets, **`Auto-detect noise (2s)`**, silent **`POST /api/mic_meter`**, zero-disk-I/O **`POST /api/mic/live`** (never overwrites `voice_preset`), 3 voice cards, 1-click RNNoise card, and click-to-bind PTT Key (including Mouse4/5).
- **Simplified Settings & Setup UX:** 1-click Quick Presets (`Stable Wi-Fi` / `Lowest-Latency LAN` / `Ultra-Low Resource`), persisted **Advanced Mode** toggle (`.adv-only`), per-app **4-segment route pills**, and OBS Tools zero-packet troubleshooting hint.

> [!TIP]
> **Upgrading from an older `settings.json`?** If `private_new_apps: true`, `mic_device_id: ""`, or `push_to_talk (N)` was saved previously, click **`Unlock Audio Now`**, select your microphone, and switch the input mode pill to **`Voice Activity`**.

See full history (`v3.5.0 → 0.3.0`) in **[`CHANGELOG.md`](CHANGELOG.md)**.

---

## 🆚 Comparison

| Feature | **PulseLune Studio `v4.0.0`** | **Capture Card ($150–$400)** | **DistroAV / NDI 6** | **VoiceMeeter + VBAN** | **SonoBus** | **Moonlight OBS + PulseLink** |
|---|---|---|---|---|---|---|
| **Price / License** | **Free · MIT** | $150–$400 hardware | Free (heavy runtime) | Donationware / paid | Free (audio only) | Free (GPLv3 + MIT, 2 repos) |
| **Capture Card Needed?** | **No** | Yes (VRR/DSC trade-offs) | No | Audio only | Audio only | No |
| **Zero-Copy GPU Video (H.264/HEVC)** | **Yes (D3D11 + `ICodecAPI`)** | HDMI hardware | CPU-heavy / NDI HX | No | No | **Yes** (D3D11VA) |
| **UDP Packet-Loss Protection** | **Yes (`PLKV` XOR-FEC + PLI)** | Cable | Wi-Fi sensitive | No video | Opus/PCM | Moonlight built-in |
| **Per-App 4-Bus Audio (No Virtual Cable)** | **Yes (Native WASAPI)** | No (1 mixed bus) | Extra routing | **Virtual cables required** | Virtual cables often needed | **Yes** (via PulseLink) |
| **Visual Draggable Mic Gate + RNNoise** | **Yes (`-60..0 dB` + 2s auto)** | No | No | Basic knob only | No | Via PulseLink |
| **Clock-Drift ASRC (8+ hr streams)** | **Yes (PI-ASRC)** | Hardware | Limited | Manual buffer | Adaptive | Jitter buffer |
| **Webcam Relay + Built-in Mobile Deck** | **Yes (`/deck`, QR/PIN)** | No | Separate NDI app | No | No | Webcam via PulseLink |
| **GPU Privacy Shield & Mask Canvas** | **Yes (`ClearView` 0-Copy)** | No | No | No | No | No |
| **Coexistence Ports** | `48380 / 48286 / 48300–48309` | N/A | Dynamic mDNS | `6980` UDP | Dynamic | `48200–48209` (no collision) |

> **Credit:** PulseLune Studio studies **[Moonlight OBS (`Paragon-Tweaks/moonlight-obs`)](https://github.com/Paragon-Tweaks/moonlight-obs)** as a low-latency video reference and builds upon **[PulseLink](https://github.com/puripong1st/PulseLink)** with dedicated non-colliding ports (`48300–48309`).

---

## 📊 Measured Benchmarks

Single-machine measurements on **Intel Core i5-12500H (12C/16T) · ~8 GB RAM · Intel UHD Graphics · Windows 11 Build 26200 · `libobs 33.0.3`**. Real two-PC gameplay benchmarks remain tracked in [`docs/two-pc-checklist.md`](docs/two-pc-checklist.md).

| Metric | Measured Result (`v4.0.0` / `v3.5.0`) | Notes |
|---|---:|---|
| **Gaming PC Idle CPU (5 s, 16 threads)** | **`0.0000%`** | `streaming=false`, `mic_meter=false`, `CLEAN_QUIT_RC=0` |
| **Gaming PC Idle RAM (Working Set)** | **`25.21 MB`** | Zero-blur 60:30:10 UI |
| **`GET /api/meters` Payload / RTT** | **`110 B` · `0.492 ms` avg** | Warm 20× keep-alive (`max=0.686 ms`), zero locks |
| **Audio Frame Size / Standby Mic RTT** | **`5 ms` · `0.155 ms`** | MTU-safe (`976 B`), kernel `recv_from` wake (`780×` vs `120.86 ms`) |
| **1080p60 H.264 Enc + Dec (`p50`)** | **`9.77 ms` total** | Enc `3.21 ms` + Dec `6.56 ms` (`150.9 fps` HW decode `v3.5.0`: `5.86 ms`) |
| **1440p60 H.264 Enc / Dec (`p50`)** | **`5.30 ms` / `9.16 ms`** | `is_hw=true`, `errs=0`, `drain_dropped=0` |
| **UDP XOR-FEC Recovery (Burst Test)** | **`32/32 ok:true`** | `500 KB` 4K IDR @ 2% loss recovered in `~300–377 µs` |
| **Unit Tests & OBS ABI** | **`95/95` (`0` warnings)** | `libobs 33.0.3` loads `[PulseLune] v4.0.0` (`4/4 OK`) |
| **Visual UI Audit (Headless Edge CDP)** | **`7/7` · `0` errors** | `0` horizontal overflow at `1280×800`, `1024×768`, `390×844` |

<details>
<summary><strong>Expand Full Video Matrix (720p–4K × 30–120 fps, Intel UHD)</strong></summary>

Reproduce via `python scripts/bench-video-matrix.py` (`--release`):

| Mode | Enc FPS (Emitted) | Enc p50/p95 ms | Mbps | Dec HW | Dec FPS | Dec p50/p95 ms | Drain | Status |
|---|---:|---:|---:|:---:|---:|---:|---:|:---:|
| `h264_1280x720_60` | `58.2` (`90/90`) | `6.06 / 8.13` | `8.7` | `True` | `152.7` | `6.32 / 8.63` | `0` | **PASS** |
| `h264_1280x720_120` | `113.6` (`120/120`) | `5.43 / 6.55` | `11.4` | `True` | `230.0` | `3.99 / 5.98` | `0` | **PASS** |
| `h264_1920x1080_60` | `58.4` (`90/90`) | `7.47 / 10.44` | `18.7` | `True` | `150.9` | `5.86 / —` | `0` | **PASS** |
| `h264_1920x1080_120` | `114.3` (`120/120`) | `6.28 / 8.20` | `25.2` | `True` | `162.6` | `5.93 / 9.47` | `0` | **PASS** |
| `h264_2560x1440_60` | `58.0` (`90/90`) | `5.30 / —` | `33.1` | `True` | `93.4` | `9.16 / —` | `0` | **PASS** |
| `h264_2560x1440_120` | `109.1` (`120/120`) | `9.01 / 10.04` | `41.8` | `True` | `118.9` | `8.07 / 9.97` | `0` | **PASS** |
| `h264_3840x2160_30` | `29.7` (`90/90`) | `21.22 / 23.03` | `45.1` | `True` | `58.2` | `16.09 / 28.81` | `0` | **PASS** |
| `h264_3840x2160_60` | `47.5` (`90/90`) | `20.80 / 24.02` | `42.0` | `True` | `53.5` | `17.60 / 28.74` | `0` | **HW-CAPPED** (iGPU) |
| `hevc_1920x1080_120` | `113.1` (`120/120`) | `2.94 / —` | — | — | — | — | — | **Enc PASS** (No OS HEVC Ext) |

*Note: This dev PC lacks Microsoft's HEVC Video Extensions, so PulseLune auto-negotiates `X-PulseLune-HEVC: 0` and streams Zero-Copy HW H.264 seamlessly. Discrete RTX/Radeon/Arc GPUs and PCs with HEVC Extensions support HEVC automatically.*
</details>

---

## ⬇️ Download `v4.0.0`

Download verified binaries from **[GitHub Releases](https://github.com/puripong1st/PulseLune-Studio/releases/latest)** (`MIT License`, free forever):

| File | Description | SHA-256 |
|---|---|---|
| **`PulseLune-Studio-4.0.0-Setup.exe`** | **Recommended** Windows installer (RadioButton role selector, auto-detects OBS, sets `Private & Public LocalSubnet` Firewall rules) | `a75a8a8cb6e7d598...` (`SHA256SUMS.txt`) |
| **`PulseLune-Sender.exe`** | Standalone Gaming PC app (`Screen` + `4-Bus Audio` + `Camera` + `Mobile Deck`) | `5f2a12ca3ecf1ff0...` (`SHA256SUMS.txt`) |
| **`pulselune-obs.dll`** | Native OBS Studio `30–33+` plugin (`Screen`, `Audio`, `Camera`, `Return`, `Control Center`) | `966752c11b517169...` (`SHA256SUMS.txt`) |
| **`PulseLune-Studio-4.0.0-source.zip`** | Clean packaged source archive | `500e4e992d8419a2...` (`SHA256SUMS.txt`) |
| **`THIRD-PARTY-NOTICES.txt`** | Bundled notices for 72 Rust dependencies | `ec9b0a5b22d9de59...` (`SHA256SUMS.txt`) |

> **System Requirements:** Windows 10 (`Build 20348+` for per-app WASAPI loopback) or Windows 11 x64 · OBS Studio `30–33+` on the Streaming PC · Trusted LAN or Wi-Fi.

---

## 🚀 3-Step Quick Start

1. **Install on Both PCs (Admin):** Close OBS Studio, run **`PulseLune-Studio-4.0.0-Setup.exe`** on your **Gaming PC** (*Gaming PC* role) and on your **Streaming PC** (*Streaming PC* role). The installer automatically configures **`LocalSubnet` Firewall rules** for both `Private` and `Public` home networks.
2. **1-Click OBS Auto-Setup (Streaming PC):** Open OBS Studio → **`Tools → PulseLune Settings`** → click **`Auto-Setup OBS Sources (1-Click)`**. It automatically detects your Gaming PC and creates `Screen`, `4-Bus Audio`, optional `Camera`, and `BRB` sources.
3. **Run the 5-Step Wizard (Gaming PC):** Launch **PulseLune Studio**, confirm your discovered OBS PC, drag the live **Mic Noise Gate** slider (or click `Auto-detect noise (2s)`), and optionally scan the QR code for **PulseLune Deck** on your phone.

---

<details>
<summary><strong>🏗️ System Architecture Diagram</strong></summary>

```mermaid
flowchart LR
  subgraph G["Gaming PC — PulseLune-Sender.exe (Rust · 0.00% idle CPU / 25.2 MB RAM)"]
    DX["DXGI Capture + ClearView GPU Privacy Shield"] --> ENC["D3D11 VideoProcessor -> H.264/HEVC 0-Copy"]
    WA["WASAPI 4-Bus Router + Visual Gate + RNNoise"] --> FEC["5 ms PCM + XOR-FEC (UDP 48300-48304)"]
    CAM["Webcam MJPEG Relay (Auto-LED-Off)"]
    UI["60:30:10 Console UI + /api/meters (0.49 ms) + Deck (:48380)"]
  end

  subgraph S["Streaming PC — OBS Studio 30-33+ (pulselune-obs.dll)"]
    DEC["D3D11/DXVA HW Decode + Custom Draw 0-Copy Ring"]
    ARX["Audio Receiver + PI Clock-Drift ASRC"]
    RET["Audio Return Filter (Alerts -> Headset)"]
    BR["OBS Control Bridge (TCP :48286 · PIN/DPAPI)"]
  end

  M["Phone / Tablet — /deck (LAN QR + 6-digit PIN)"]

  ENC -- "PLKV UDP + XOR-FEC + PLI (TCP :48380 fallback)" --> DEC
  FEC -- "48 kHz PCM + DTX" --> ARX
  RET -- "UDP :48303 (Zero-Echo)" --> WA
  CAM -- "TCP :48380 /stream/cam" --> DEC
  UI <-- "PIN-paired JSON" --> BR
  M <-- "HTTP LAN / Bearer Token" --> UI
```
</details>

<details>
<summary><strong>🔒 Security, Privacy &amp; Firewall Port Reference</strong></summary>

- **Windows DPAPI (`PLDP1:`):** Tokens, optional GitHub PAT, `obs_bridge.json`, and paired Deck credentials are encrypted at rest per Windows user.
- **Hardened LAN Pairing:** 6-digit PINs ride in the URL fragment (`#pin=`), 5 invalid guesses trigger a **30 s lockout**, commands enforce `15 s` TTL + replay dedup + CSRF `Host`/`Origin` checks + fail-closed Panic/Mute overrides.
- **Fail-Closed Privacy:** Mic mute blocks PCM instantly even if config save fails; GPU ClearView blanks sensitive windows before encoding.

| PC / Direction | Protocol &amp; Port (`LocalSubnet`, `Private,Public`) | Purpose |
|---|---|---|
| Gaming PC (in) | `TCP 48380` | Video/Camera streams, Studio UI &amp; Mobile Deck (`/deck`) |
| Gaming PC (in) | `UDP 48303` | OBS Audio Return (alerts/TTS → Gaming PC headphones) |
| Gaming PC (in) | `UDP 48309` | LAN auto-discovery (`SO_REUSEADDR`) |
| Gaming PC (in) | `UDP` (`PulseLune-Sender.exe`) | Ephemeral `PLKR` / `PLI` video recovery control |
| Streaming PC (in) | `TCP 48286` | OBS Control Bridge (PIN-paired JSON) |
| Streaming PC (in) | `UDP 48300–48302, 48304` | `Game` (`48300`), `Chat` (`48301`), `Mic` (`48302`), `Music` (`48304`) |
| Streaming PC (in) | `UDP 48309` + `obs64.exe` | Auto-discovery + ephemeral `PLKV` video shards |
</details>

<details>
<summary><strong>❓ Frequently Asked Questions (FAQ)</strong></summary>

### Can I stream Dual-PC into OBS without a capture card or VoiceMeeter?
Yes. PulseLune Studio streams GPU Zero-Copy D3D11 video (`H.264`/`HEVC` over `UDP XOR-FEC`) and splits per-app audio natively with Windows WASAPI Process Loopback into 4 OBS buses — no capture card, VoiceMeeter, VB-Cable, or SonoBus needed.

### Is PulseLune Studio a free alternative to VoiceMeeter + VBAN, SonoBus, NDI, and Stream Deck?
Yes. It combines video streaming, 4-bus per-app audio routing, a visual draggable RNNoise mic noise gate, webcam relay, and a built-in LAN Mobile Stream Deck (`/deck`) in one MIT-licensed package.

### Why is no sound entering OBS after installing or upgrading?
Check the red Diagnostics Banner on Home or Audio. If `Keep new apps private` (Strict Privacy) is turned on, click **`Unlock Audio Now`**. Make sure a microphone is selected and its mode pill is set to **`Voice Activity`** (not `Push to talk`). Also check `Tools → PulseLune Settings → Audio 4-Bus` in OBS for zero-packet hints and ensure both PCs allow `LocalSubnet` UDP ports `48300–48304`.

### How does the visual microphone noise gate differ from a standard threshold box?
PulseLune measures **pre-gate `mic_input_db` (`-60..0 dB`)** so fan and keyboard noise remain visible even when the gate is closed. Drag the orange handle directly on the meter, use the `-3 dB` hysteresis line to stop chatter, or click **`Auto-detect noise (2s)`**.

### Will PulseLune Studio conflict with Moonlight OBS or PulseLink?
No. PulseLune Studio uses dedicated ports (`48380 / 48286 / 48300–48309`) that do not collide with PulseLink (`48280 / 48200–48209`) and never modifies or removes Moonlight OBS.

### Why does Windows SmartScreen warn when opening the installer?
Release binaries are currently **unsigned** (no commercial code-signing certificate yet). Always verify downloads against `SHA256SUMS.txt` on the release page.

### What honest limitations apply right now?
- Full physical two-PC gaming session (`192.168.1.39 ↔ 192.168.1.41`), real microphone, real webcam, and real phone testing remain open on [`docs/two-pc-checklist.md`](docs/two-pc-checklist.md).
- Mobile Deck LAN traffic uses **plain HTTP** — use strictly on trusted private home networks (never port-forward to the internet).
- When no microphone is selected (`mic_device_id == ""`), `run_mic_loop` sleeps `500 ms` between retry attempts (affecting UDP `48302` diagnostic probe latency until a mic is chosen).
</details>

<details>
<summary><strong>🛠️ Build from Source</strong></summary>

Requires **Windows 10/11 x64**, **Rust / Cargo**, **Python 3**, and **Inno Setup 6**.

```powershell
git clone https://github.com/puripong1st/PulseLune-Studio.git
cd PulseLune-Studio

# Run Rust unit tests (95/95 tests, 0 warnings)
cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline

# Build release binaries, THIRD-PARTY-NOTICES.txt, source.zip, Setup.exe & SHA256SUMS.txt
.\scripts\build.ps1

# Verify OBS plugin ABI exports via libobs
python scripts/test-obs.py --plugin dist/stage/obs/pulselune-obs.dll
```
</details>

---

## Documentation, Credits & License

- **[คู่มือภาษาไทย (`README.th.md`)](README.th.md)** &bull; **[Changelog (`CHANGELOG.md`)](CHANGELOG.md)** &bull; **[Two-PC Checklist (`docs/two-pc-checklist.md`)](docs/two-pc-checklist.md)** &bull; **[Handoff (`HANDOFF.md`)](HANDOFF.md)** &bull; **[Glossary (`GLOSSARY.md`)](GLOSSARY.md)**
- Built with appreciation for **[PulseLink](https://github.com/puripong1st/PulseLink)** (`LICENSE-PulseLink.txt`), **[Moonlight OBS](https://github.com/Paragon-Tweaks/moonlight-obs)** (`LICENSE-Moonlight.txt`), **OBS Studio**, **nnnoiseless (RNNoise)**, and **Sarabun** (`assets/LICENSE-Sarabun.txt`). All 72 Rust dependency notices are bundled in `THIRD-PARTY-NOTICES.txt`.
- Licensed under the **[MIT License](LICENSE)**.
