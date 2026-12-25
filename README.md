<div align="center">

<a href="https://github.com/puripong1st/PulseLune-Studio/releases/latest">
  <img src="assets/banner.svg" alt="PulseLune Studio — Free Open-Source Dual-PC Streaming Suite for Windows & OBS Studio" width="100%" />
</a>

<h1>PulseLune Studio</h1>
<p><strong>Free, Open-Source All-in-One Dual-PC Streaming Suite for Windows &amp; OBS Studio</strong></p>
<p>No Capture Card &bull; No VoiceMeeter &bull; No Virtual Audio Cables &bull; No Elgato Stream Deck Needed &bull; Pure Rust + Zero-Copy D3D11</p>

<p>
  <a href="README.md"><img src="https://img.shields.io/badge/English-Active-38bdf8?style=flat-square&labelColor=131a26" alt="English README" /></a>
  <a href="README.th.md"><img src="https://img.shields.io/badge/%E0%B8%A0%E0%B8%B2%E0%B8%A9%E0%B8%B2%E0%B9%84%E0%B8%97%E0%B8%A2-Read_Thai-22c55e?style=flat-square&labelColor=131a26" alt="คู่มือภาษาไทย" /></a>
</p>

<p>
  <a href="https://github.com/puripong1st/PulseLune-Studio/releases/latest"><img src="https://img.shields.io/github/v/release/puripong1st/PulseLune-Studio?style=for-the-badge&color=22c55e&label=Download" alt="Latest Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?style=for-the-badge" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/Windows-10%2F11%20x64-0284c7?style=for-the-badge&logo=windows" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/OBS%20Studio-30%20--%2033%2B-302E31?style=for-the-badge&logo=obsstudio" alt="OBS Studio 30-33+" />
  <img src="https://img.shields.io/badge/Built%20with-Rust-f97316?style=for-the-badge&logo=rust" alt="Built with Rust" />
</p>

<p>
  <a href="#-download"><strong>Download v3.3.0</strong></a> &nbsp;&bull;&nbsp;
  <a href="#-screenshots">Screenshots</a> &nbsp;&bull;&nbsp;
  <a href="#-why-pulselune-studio">Comparison</a> &nbsp;&bull;&nbsp;
  <a href="#-measured-benchmarks">Benchmarks</a> &nbsp;&bull;&nbsp;
  <a href="#-quick-start">Quick Start</a> &nbsp;&bull;&nbsp;
  <a href="#-faq">FAQ</a> &nbsp;&bull;&nbsp;
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

---

> [!IMPORTANT]
> **Built for Dual-PC Streaming Setups** — Run `PulseLune-Sender.exe` on your **Gaming PC** and `pulselune-obs.dll` inside **OBS Studio** on your **Streaming PC** over your home LAN or Wi-Fi.
> Single-PC streamers already have OBS Studio's built-in `Application Audio Capture (BETA)` and do not need PulseLune Studio.

## What is PulseLune Studio?

**PulseLune Studio** is a **free, MIT-licensed Dual-PC streaming suite for Windows and OBS Studio** that replaces stacks of capture cards, NDI runtimes, virtual audio cables, VoiceMeeter routing, and paid mobile deck apps with one lightweight pure-Rust package:

- **Zero-Copy D3D11 GPU Video (`H.264 / HEVC`):** Converts BGRA to NV12 and scales directly on the GPU (`ID3D11VideoProcessor`) into `MFCreateDXGISurfaceBuffer` (`ICodecAPI` CBR + LowLatency + BT.709 limited-range), streaming directly as **`VIDEO_FORMAT_NV12`** into OBS.
- **UDP Video + Adaptive XOR-FEC + PLI Recovery:** Custom MTU-safe `PLKV` shards (`k=4` Wi-Fi / `k=8` LAN) eliminate TCP head-of-line blocking, with automatic TCP fallback on strict firewalls.
- **4-Bus Per-App Audio + Clock-Drift ASRC:** Separates `Game`, `Chat`, `Music / VOD`, and `Mic` via Windows WASAPI Process Loopback with zero virtual audio drivers, pure-Rust **RNNoise** noise suppression, zero-echo OBS **Audio Return** (alerts/TTS back to gaming headphones), and zero-alloc PI **Clock-Drift ASRC** for 8+ hour streams.
- **Built-in Mobile Stream Deck (`/deck`):** Pair any phone or tablet over LAN with a single-use **6-digit PIN / local SVG QR** — Elgato-style keycap grid, 4-channel vertical tactile faders, live OBS scene switching, Wake Lock, and an isolated **Panic BRB** button.
- **GPU ClearView Privacy Shield & DPAPI Security:** Automatically blanks banking/password/2FA/sensitive windows on the GPU (`ID3D11DeviceContext1::ClearView`) without dropping Zero-Copy, draws custom privacy masks/crop regions live, and encrypts tokens/credentials with **Windows DPAPI (`PLDP1:`)**.
- **60:30:10 Obsidian Broadcast Console:** Zero-blur, zero-emoji dark UI (`#090C12` / `#131A26` / `#38BDF8`) sharing one stylesheet across desktop and mobile, keeping Gaming PC idle usage at **`0.044%` CPU** and **`19.88 MiB` RAM**.

---

## ✨ What's New in `v3.3.0`

- **UX/UI Usability Overhaul (`63.0 → 100.0 / 100` verified):** Instant auto-save on toggles/dropdowns/presets (including camera privacy blackout), sticky unsaved bar + `beforeunload` warning for text/numeric inputs (incl. Deck Editor discard/reload), Pre-Live 4-chip readiness bar, global `TH | EN` toggle + `?` keyboard shortcuts dialog, single stateful Mic toggle button, unity 100% slider ticks + `12px` `0% / 100% / 200%` scale above fold, per-app search/filter + stale app removal with Undo toast, 1-click recommended settings confirmation, and `485`-key bilingual `l10n.js` parity (`0` duplicates).
- **Smart 6-Key Mobile Deck (`schema: 2`):** Consolidated 12 duplicate opposite buttons into a clean 6-key `Controls` (`3×2` `fit-6` on portrait & landscape with zero clipping) + 4-key `Presets` page, distinct icons, clickable `Sender`/`OBS` status sheet with Unpair, and smart confirmations for `Record`/`Live`.
- **High-Resolution 60fps Frame Pacing:** Replaced coarse `std::thread::sleep` in `screen.rs` with Windows `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` monotonic deadline pacing and tuned `h264_mf.rs` `CODECAPI_AVEncCommonQualityVsSpeed` from `65` → `40` for lower iGPU encode time.
- **Clean Repo & Lean Binary (`v3.2.2` rolled in):** Removed 251 unused/non-product files from GitHub (`381 → 130` tracked files) and dead embedded routes in `server.rs` while preserving `LICENSE-Moonlight.txt` and `LICENSE-PulseLink.txt`.

Read prior releases (`v3.2.2` → `0.3.0`) in **[`CHANGELOG.md`](CHANGELOG.md)**.

---

## 📸 Screenshots

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-overview.png" alt="PulseLune Studio Control Center — Dual-PC OBS Host Discovery, Bridge Pairing & Quick 4-Bus Mixer" width="100%" /><br />
      <sub><strong>Control Center</strong> — Single OBS host discovery, Bridge PIN pairing &amp; Quick Mixer</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-audio.png" alt="PulseLune Studio Audio & Mixer — Balanced 2-pane 4-bus mixer, RNNoise mic DSP and per-app WASAPI router" width="100%" /><br />
      <sub><strong>Audio &amp; Mixer (2-Pane Desk)</strong> — 4 buses, Mic DSP &amp; per-app OBS/Headphone split</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-screen.png" alt="PulseLune Studio Display Sharing — Zero-Copy D3D11 GPU H.264/HEVC, UDP XOR-FEC and Privacy Mask canvas" width="100%" /><br />
      <sub><strong>Screen Sharing</strong> — Speed presets, Codec/UDP+FEC controls &amp; live Privacy Mask preview</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-media-deck.png" alt="PulseLune Studio Camera & Mobile Deck — Webcam relay, QR permissions and paired devices" width="100%" /><br />
      <sub><strong>Camera &amp; PulseLune Deck</strong> — Webcam relay, scoped QR permissions &amp; layout editor</sub>
    </td>
  </tr>
</table>

<div align="center">
<table>
  <tr>
    <td align="center" width="24%">
      <img src="assets/screenshots/deck-mobile-keys.png" alt="PulseLune Deck mobile portrait keycap grid with semantic green and red LED indicators" width="100%" /><br />
      <sub><strong>Mobile Deck · Keys</strong> (390×844)</sub>
    </td>
    <td align="center" width="24%">
      <img src="assets/screenshots/deck-mobile-mixer.png" alt="PulseLune Deck mobile vertical tactile 4-channel audio faders with VU meters" width="100%" /><br />
      <sub><strong>Mobile Deck · Mixer</strong> (390×844)</sub>
    </td>
    <td align="center" width="52%">
      <img src="assets/screenshots/deck-landscape-844x390.png" alt="PulseLune Deck landscape phone layout at 844x390 with zero bottom-bar clipping" width="100%" /><br />
      <sub><strong>Mobile Deck · Landscape</strong> (844×390)</sub>
    </td>
  </tr>
</table>
</div>

---

## 🆚 Why PulseLune Studio?

Most Dual-PC streamers combine **2–4 separate tools** (a capture card or NDI runtime, VoiceMeeter + VB-Cable/VBAN, a webcam bridge, and a Stream Deck app). PulseLune Studio consolidates the entire stack into one free, open-source Windows + OBS package:

| Capability | **PulseLune Studio `v3.3.0`** | **Capture Card ($150–$400)** | **DistroAV / NDI 6** | **VoiceMeeter + VBAN** | **Moonlight OBS + PulseLink** |
|---|---|---|---|---|---|
| **Price / License** | **Free · MIT** | $150–$400 hardware | Free (heavy runtime) | Donationware / paid packs | Free (GPLv3 + MIT, 2 repos) |
| **Capture Card Required?** | **No** | Yes (can affect VRR/DSC) | No | No (audio only) | No |
| **Zero-Copy GPU Video (H.264/HEVC)** | **Yes (D3D11 + `ICodecAPI`)** | Hardware HDMI | CPU-heavy / NDI HX | No | **Yes** (Moonlight D3D11VA) |
| **UDP Video Packet-Loss FEC** | **Yes (`PLKV` XOR-FEC + PLI)** | N/A (HDMI cable) | Sensitive on Wi-Fi | No video | Moonlight built-in |
| **Per-App 4-Bus Audio (No Virtual Cables)** | **Yes (Native WASAPI)** | No (1 mixed HDMI bus) | Needs extra routing/OBS | **Requires virtual cables** | **Yes** (via PulseLink) |
| **Clock-Drift ASRC (8+ hr streams)** | **Yes (zero-alloc PI-ASRC)** | Hardware | Limited | Manual buffer tuning | Via PulseLink jitter buffer |
| **Built-in RNNoise + OBS Alerts Return** | **Yes** | No | No | Basic gate only | Via PulseLink |
| **Gaming PC Webcam → OBS Relay** | **Yes** | No | Separate NDI Webcam | No | Via PulseLink |
| **Built-in Mobile Stream Deck (QR/PIN)** | **Yes (`/deck`, faders + scenes)** | No | No | No | No (external app needed) |
| **GPU Privacy Shield & Mask Canvas** | **Yes (`ClearView` 0-Copy)** | No | No | No | No |
| **Dedicated Port Range (Coexistence)** | `48280 / 48286 / 48300–48309` | N/A | mDNS / dynamic | `6980` UDP | `48200–48209` (no collision) |

> **Credit:** PulseLune Studio studies **[Moonlight OBS (`Paragon-Tweaks/moonlight-obs`)](https://github.com/Paragon-Tweaks/moonlight-obs)** as an upstream low-latency reference and builds on the **[PulseLink](https://github.com/puripong1st/PulseLink)** pure-Rust audio/webcam architecture. PulseLune keeps dedicated ports (`48300–48309`) so it never collides with PulseLink or removes Moonlight.

---

## 📊 Measured Benchmarks

Measured on the development machine (**Intel Core i5-12500H 12C/16T · ~8 GB RAM · Intel UHD Graphics · Windows 11 Build 26200 · `libobs 33.0.3`**). Results are single-machine measurements; real two-PC gaming benchmarks remain pending on [`docs/two-pc-checklist.md`](docs/two-pc-checklist.md).

| Metric | `v3.1.0` | **`v3.2.0` / `v3.2.1`** | Change |
|---|---:|---:|---|
| **Idle Working Set (RAM, 5 s)** | `24.24 MiB` | **`19.88 MiB`** | **−18.0%** |
| **Idle Private Bytes (5 s)** | `5.08 MiB` | **`3.74 MiB`** | **−26.4%** |
| **Idle CPU (16 logical cores)** | `0.0314%` | **`0.0443%`** | `< 0.05%` |
| **1080p `CPU_bgra_to_nv12` fallback** | `66.34 ms/frame` | **`52.22 ms/frame`** | **−21.3%** |
| **1080p `GPU_0copy_VP + QSV` encode** | `11.63 ms/frame` | **`10.75 ms/frame`** | **−7.6%** (~4.86× faster vs CPU) |
| **3 s `udp-fec` (`h264-gpu-0copy`)** | `103 frames / 31.5 fps / 8.07 Mbps` | **`135 frames / 53.1 fps / 10.49 Mbps`** (`gpu0c=True`) | **+68.6% FPS** |
| **Rust Unit Tests** | `86/86` | **`87/87` (`0` warnings)** | All pass |
| **UI Validation (`l10n.js` / Edge)** | `430–487` keys | **`485` keys (`0` dups) · 6 viewports** | Zero blur / zero emoji |

---

## 🏗️ Architecture

```mermaid
flowchart LR
  subgraph G["Gaming PC — PulseLune-Sender.exe (Rust · 19.9 MiB idle)"]
    DX["DXGI Capture + ClearView GPU Privacy Shield"] --> ENC["D3D11 VideoProcessor -> H.264/HEVC 0-Copy"]
    WA["WASAPI 4-Bus Router + RNNoise + Mic DSP"] --> FEC["Audio XOR-FEC (UDP 48300-48304)"]
    CAM["Webcam MJPEG Relay (Auto-LED-Off)"]
    UI["60:30:10 Console UI + Mobile Deck (:48280)"]
  end

  subgraph S["Streaming PC — OBS Studio 30-33+ (pulselune-obs.dll)"]
    DEC["Media Foundation HW Decode -> NV12 BT.709"]
    ARX["Audio Receiver + PI Clock-Drift ASRC"]
    RET["Audio Return Filter (OBS Alerts -> Headset)"]
    BR["OBS Control Bridge (TCP :48286 · PIN/DPAPI)"]
  end

  M["Phone / Tablet — /deck (LAN QR + 6-digit PIN)"]

  ENC -- "PLKV UDP + XOR-FEC + PLI (TCP :48280 fallback)" --> DEC
  FEC -- "48 kHz PCM + DTX" --> ARX
  RET -- "UDP :48303 (Zero-Echo)" --> WA
  CAM -- "TCP :48280 /stream/cam" --> DEC
  UI <-- "PIN-paired JSON" --> BR
  M <-- "HTTP LAN / Bearer Token" --> UI
```

---

## ⬇️ Download

Get `v3.3.0` binaries from **[GitHub Releases](https://github.com/puripong1st/PulseLune-Studio/releases/latest)** (`MIT License`, free forever):

| File | Purpose | Verification |
|---|---|---|
| **`PulseLune-Studio-3.3.0-Setup.exe`** | Recommended Windows installer (Obsidian Dark · 3 visual role cards · auto-detects OBS · Firewall setup) | See `SHA256SUMS.txt` on release |
| **`PulseLune-Sender.exe`** | Standalone Gaming PC app (Screen + 4-Bus Audio + Camera + Mobile Deck host) | See `SHA256SUMS.txt` on release |
| **`pulselune-obs.dll`** | Native OBS Studio `30–33+` plugin (Screen, Audio, Camera, Return Filter & Control Bridge) | See `SHA256SUMS.txt` on release |
| **`PulseLune-Studio-3.3.0-source.zip`** | Clean packaged source snapshot (no AI/unused files) | See `SHA256SUMS.txt` on release |
| **`THIRD-PARTY-NOTICES.txt`** | Bundled notices for 72 dependencies | See `SHA256SUMS.txt` on release |

> **System Requirements:** Windows 10 (`Build 17763+` / `20348+` for per-app WASAPI loopback) or Windows 11 x64 · OBS Studio `30–33+` on the Streaming PC · Same trusted LAN or Wi-Fi network.

---

## 🚀 Quick Start

1. **Install on Both PCs:** Close OBS Studio, run **`PulseLune-Studio-3.3.0-Setup.exe`** on your **Gaming PC** (select *Gaming PC*) and on your **Streaming PC** (select *Streaming PC*). The installer sets up `profile=private` Windows Firewall rules automatically and removes any legacy `bin\64bit\pulselune-obs.dll`.
2. **Add OBS Sources (Streaming PC):** Open OBS Studio and add:
   - **`PulseLune Screen Receiver`** — enter your Gaming PC IPv4 (port `48280`).
   - **`PulseLune Audio Receiver`** — add one per bus (`Game`, `Chat`, `Music`, `Mic`) with your Gaming PC IP.
   - *(Optional)* **`PulseLune Camera Receiver`** and the **`PulseLune Audio Return`** filter on your Alert Box browser source.
3. **Complete the 5-Step Setup Wizard (Gaming PC):** Launch **PulseLune Studio**, pick your discovered OBS PC (port `48309`), test Screen & Mic, optionally enable Camera, and scan the QR code to open **PulseLune Deck** on your phone.

*Upgrading from `v2.3.2+`?* Open PulseLune Studio — the built-in silent auto-updater downloads from GitHub Releases, verifies `SHA256SUMS.txt` via Windows BCrypt, and updates automatically.

---

## 🔒 Security, Privacy & Ports

- **Windows DPAPI (`PLDP1:`):** Pairing tokens, optional GitHub PAT, `obs_bridge.json`, and paired Deck credentials are encrypted at rest per Windows user.
- **Hardened Mobile Pairing:** Pairing PINs travel in the URL fragment (`#pin=`), never printed in plain text on Wizard Step 5; 5 failed guesses trigger a **30 s lockout**; commands enforce `abs_diff` TTL (`15 s`), replay deduplication, scoped permissions, CSRF `Host`/`Origin` checks, and Panic override.
- **Fail-Closed Privacy:** Mic mute blocks PCM output immediately even if disk save fails; Privacy Shield blanks sensitive windows on the GPU before encoding.

| Direction / PC | Protocol & Port | Purpose |
|---|---|---|
| Gaming PC (in, `Private`) | `TCP 48280` | Video/Camera streams, local Studio UI & Mobile Deck (`/deck`) |
| Gaming PC (in, `Private`) | `UDP 48303` | OBS Audio Return (alerts/TTS → Gaming PC headphones) |
| Gaming PC (in, `Private`) | `UDP 48309` | LAN auto-discovery (`SO_REUSEADDR`) |
| Gaming PC (in, `Private`) | `UDP` (`PulseLune-Sender.exe`) | Ephemeral `PLKR`/`PLI` video recovery control |
| Streaming PC (in, `Private`) | `TCP 48286` | OBS Control Bridge (PIN-paired JSON) |
| Streaming PC (in, `Private`) | `UDP 48300–48302, 48304` | `Game` (`48300`), `Chat` (`48301`), `Mic` (`48302`), `Music` (`48304`) |
| Streaming PC (in, `Private`) | `UDP 48309` + `obs64.exe` | Auto-discovery + ephemeral `PLKV` video shards |

---

## ❓ FAQ

### Can I stream Dual-PC into OBS without a capture card or VoiceMeeter?
Yes. PulseLune Studio captures desktop/window/region video with GPU Zero-Copy D3D11 (`H.264`/`HEVC` over `UDP + XOR-FEC`) and splits per-app audio natively with Windows WASAPI Process Loopback into 4 OBS audio buses — no capture card, VoiceMeeter, or virtual audio drivers needed.

### Does PulseLune Studio include a free Stream Deck alternative?
Yes. Open **`Camera & Deck → Generate QR / PIN`** to pair any phone or tablet on your LAN at `/deck`. You get an Elgato-style keycap grid, 4-channel vertical tactile mixer faders with VU meters, live OBS scene switching, Wake Lock, and an isolated Panic BRB button — zero subscriptions or extra apps.

### Will PulseLune Studio interfere with PulseLink or Moonlight OBS?
No. PulseLune Studio uses dedicated ports (`48300–48304` audio, `48309` discovery, `48286` OBS Bridge) and never removes the Moonlight plugin or PulseLink files.

### Why does Windows SmartScreen warn when opening the installer?
Release binaries are currently **unsigned** (no commercial code-signing certificate yet). Always verify downloads against `SHA256SUMS.txt` on the release page.

### What is NOT fully certified yet?
Please review **[`docs/two-pc-checklist.md`](docs/two-pc-checklist.md)** honestly before going live:
- Full physical two-PC gaming session (`192.168.1.39 ↔ 192.168.1.41`), real microphone, real webcam, and real phone testing remain open.
- Mobile Deck LAN traffic uses **plain HTTP** (trusted private home networks only — do not expose ports to the internet).
- Per-app Windows process-tree audio is held when privacy defaults apply until isolated native inputs are verified.

---

## 🛠️ Build from Source

Requires **Windows 10/11 x64**, **Rust / Cargo**, **Python 3**, and **Inno Setup 6**.

```powershell
git clone https://github.com/puripong1st/PulseLune-Studio.git
cd PulseLune-Studio

# Run Rust unit tests (87 tests, 0 warnings)
cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline

# Build release binaries, THIRD-PARTY-NOTICES.txt, source.zip, Setup.exe & SHA256SUMS.txt
.\scripts\build.ps1

# Verify OBS plugin exports via libobs
python scripts/test-obs.py --plugin dist/stage/obs/pulselune-obs.dll
```

---

## 📚 Documentation & Project Governance

- **[Thai Guide (`README.th.md`)](README.th.md)** · **[Changelog (`CHANGELOG.md`)](CHANGELOG.md)** · **[Two-PC Checklist (`docs/two-pc-checklist.md`)](docs/two-pc-checklist.md)**
- **[Design System (`design-system/pulselune-studio/MASTER.md`)](design-system/pulselune-studio/MASTER.md)** · **[Handoff (`HANDOFF.md`)](HANDOFF.md)** · **[Glossary (`GLOSSARY.md`)](GLOSSARY.md)**

## Credits & License

- Built on open-source concepts and components from **[PulseLink](https://github.com/puripong1st/PulseLink)** (`LICENSE-PulseLink.txt`), **[Moonlight OBS](https://github.com/Paragon-Tweaks/moonlight-obs)** (`LICENSE-Moonlight.txt`), **OBS Studio**, **nnnoiseless (RNNoise)**, and **Sarabun** (`assets/LICENSE-Sarabun.txt`).
- All 72 Rust dependency notices are packaged in `THIRD-PARTY-NOTICES.txt`.
- Licensed under the **[MIT License](LICENSE)**.
