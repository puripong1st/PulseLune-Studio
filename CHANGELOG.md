# Changelog — PulseLune Studio

All notable changes to **PulseLune Studio** are documented here.
See [README.md](README.md) (English) or [README.th.md](README.th.md) (ภาษาไทย) for overview, benchmarks, and setup guides.

---

## `v3.2.1` — 2026-12-24 (60:30:10 UI Redesign · 21 UI/UX Audit Fixes · New README & SEO)

- **60:30:10 Obsidian + Electric Sky Design System:** Consolidated all UI surfaces across Desktop (`index.html`) and Mobile Deck (`deck.html`) onto a single shared `/glass.css` stylesheet (`60%` `#090C12` / `#0C111A`, `30%` `#131A26` / `#1B2434` / `#2F3E56` / `#597193`, `10%` `#38BDF8` + semantic `#22C55E` Live / `#F59E0B` Warn / `#EF4444`–`#DC2626` Danger). Removed forked tokens in `deck.html` and off-palette purple (`#A855F7`).
- **WCAG Contrast & Accessibility:** Verified `≥3.12:1` interactive borders (`#597193`), `≥4.66:1` subtle text (`#94A3B8`) even on tinted pills, `5.63–6.27:1` dark-surface danger icons (`#F87171`), `≥44px` touch hit targets across Mobile Deck, explicit `aria-label` attributes, interactive `<button>` wizard stepper, and in-app Obsidian `<dialog>` confirmations replacing native `confirm()`.
- **Critical Bug Fixes:**
  - Fixed Silent Audio Model dialog (`renderAudioModel`) to read effective `response.peaks[i].obs` so Panic Mute correctly displays `0%`.
  - Fixed EN translation collision where `"ปิด"`/`"เปิด"` inverted Mute/Live toggles into `"Close"`/`"Open"`.
  - Fixed Mobile Deck landscape (`844×390`) `@media` rule ordering and footer height (`60px`) so Panic BRB and tabs are no longer clipped.
  - Fixed Desktop Console responsive layouts at `390×844`, `844×390`, and narrow split (`781–840px`), and replaced the unbalanced 3-column Audio grid with a crisp 2-pane desktop layout.
  - Added `inFlight` guard and `3000 ms` abort timeout to `deck.html` `sync()`.
- **Major & Minor Polish:** Exposed `camera.privacy_muted` in `/api/deck/state`; fixed semantic Deck LEDs (Recording / Mic Muted / Camera Privacy = Red, Active Scene / Mic Live = Green); protected unsaved form edits from polling/tab resets; preserved `custom` voice presets in Wizard Step 3; consolidated primary OBS Host IP onto Overview; fixed `ovStartAllBtn` IP desync; hid raw `#pin=` text from Wizard Step 5; upgraded Deck editor with icon/color/reorder/action validation; updated `WEB_MANIFEST` `#090c12`; expanded TH→EN `l10n.js` to 588 unique keys (0 duplicates).
- **Documentation & Assets:** Split bilingual docs into `README.md` (EN) + `README.th.md` (TH), moved version history into `CHANGELOG.md`, added `assets/banner.svg`, `assets/social-preview.png`, and fresh `v3.2.1` screenshots.

---

## `v3.2.0` — 2026-12-24 (Full 6-Agent Audit · GPU ClearView Privacy · DPAPI Security · Resource Cuts)

- **Privacy Shield & GPU Zero-Copy:** Drew Obsidian `#070B12` privacy masks directly on GPU (`ID3D11DeviceContext1::ClearView`) without dropping Zero-Copy, Per-Monitor V2 DPI, skipped `DWMWA_CLOAKED`, checked `exe` before `title`, ASCII word-boundary matching, and added Privacy Shield Settings UI.
- **Security Hardening:** Windows DPAPI (`PLDP1:`) encryption for tokens/PAT/`obs_bridge.json`/Deck devices, moved pairing PIN to `#pin=` URL fragment, 5-try PIN lockout (30 s cooldown), `abs_diff` future-TTL + recursive `macro` validation, CSRF `Host`/`Origin` checks, fixed `/api/preflight/network` self-deadlock, fixed XSS in `renderRules`.
- **Resource Reduction (measured vs `v3.1.0`):**
  - Working Set (RAM): `24.24 MiB` → **`19.88 MiB`** (−18.0%)
  - Private Bytes: `5.08 MiB` → **`3.74 MiB`** (−26.4%)
  - 1080p `CPU_bgra_to_nv12`: `66.34 ms/frame` → **`52.22 ms/frame`** (−21.3%)
  - 1080p `GPU_0copy_VP+QSV`: `11.63 ms/frame` → **`10.75 ms/frame`** (−7.6%)
  - 3s `udp-fec` (`h264-gpu-0copy`): `103 frames / 31.5 fps / 8.07 Mbps` → **`135 frames / 53.1 fps / 10.49 Mbps` (`gpu0c=True`)**
- **Deck Pro & UI Polish:** TH/EN on mobile (`/l10n.js`), `/fonts/*` over LAN + `keep-alive`, permission checkboxes, saved paired devices, multi-page Deck editor + live `s.layout` sync, Live Canvas Mask/Crop drag preview + per-mask delete, working `lite_mode`, shortcuts (`Ctrl+Shift+M`, `1–5`, `Esc`), opt-in `StreamVoiceFxEngine` on OBS `BUS_MIC`, `PLKH(0xFE)->PLKP`.
- **Verification:** `node --check` 4/4 (`487` keys, `0` dups), `cargo test` **87/87 (0 warnings)**, Release & Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS**.

---

## `v3.1.0` — 2026-12-24 (4-Agent Deep Audit · BT.709/NV12 Video · Safe Exit & Updater · Dark Installer)

- Enabled `ICodecAPI` (CBR + LowLatency + B-Frame=0 + `QualityVsSpeed=65` + `ForceKeyFrame`), locked BT.709 limited-range end-to-end, delivered `VIDEO_FORMAT_NV12` directly into OBS (eliminating `1088 vs 1080` chroma shift and CPU `nv12_to_rgba`), 3-surface NV12 ring buffer, Smart Auto Bitrate (`~24.8 Mbps` LAN / `~13.8 Mbps` Wi-Fi + `VCTRL_FLAG_WIFI`), separated privacy scan from `c.frame()`.
- Fixed hot loops & hangs: `shard_pool` in `UdpVideoFecAssembler`, removed mutex/DNS from RT audio thread, cached `obs_bridge` 2 s in `/api/deck/state`, added `GET /api/deck/layout`, bounded `control_bridge` workers, gated `MFEnumDeviceSources` & `CreateToolhelp32Snapshot`, fixed `URL.createObjectURL` leak, signature-diff rendering in `deck.html`.
- Single-instance mutex, graceful shutdown (`WM_CLOSE` / `WM_QUERYENDSESSION`), Stable Releases only, exact-filename SHA-256 fail-closed updater with `.bak` rollback and live-stream guard.
- Obsidian Dark Inno Setup 6.7.3 installer with 3 visual role cards (`bsCommandLink`), OBS auto-detection, role-scoped Firewall rules, and legacy `bin\64bit` cleanup.
- **Verification:** `cargo test` **86/86 (0 warnings)**, `1080p` `CPU 66.34 ms` → `GPU 0-copy 11.63 ms` (~5.7×), `libobs 33.0.3` **PASS**, Idle 5s `0.0314% CPU`, `24.24 MiB WS`, `5.08 MiB Private`.

---

## `v3.0.0` — 2026-12-24 (Precision Broadcast Console · 5-Step Wizard · Mobile Deck · Low-Latency Video)

- Complete OLED `#090C12` redesign (zero `backdrop-filter: blur()`, zero emoji): `216px` Left Rail, `48px` Top Telemetry Bar, `52px` Bottom Console Bar.
- Fullscreen 5-Step First-Run Setup Wizard (`OBS → Screen → Mic → Camera → Deck QR`).
- Pro Hardware Mobile Deck (`/deck`): Elgato-style keycap grid, Vertical Tactile Mixer with full-height VU meters, live OBS Scenes tab, Wake Lock, isolated `BRB`.
- Set `MF_LOW_LATENCY = 1` in decoder, 2×2 quad `nv12_to_rgba`, zero-queue UDP drain loop, default `60 FPS`.
- **Verification:** `cargo test` **86/86 (0 warnings)**, `libobs 33.0.3` **PASS**, Sustained 3s `udp-fec` `frames=98`, `kbps=3081`, `h264-hw`.

---

## `v2.4.0` — 2026-12-24 (UDP Keyframe Drop Fix · 3-Step Onboarding · All-Scene Dedup)

- Enlarged kernel UDP buffers (`2 MB` send / `4 MB` receive), burst pacing every 16 datagrams, retried `WSAEWOULDBLOCK` instead of dropping TCP sessions, ignored ICMP `10054`.
- Added 3-step guided setup (`#guidedSetup`) and `cleanup_duplicate_pulselune_sources()` across all scenes including `PulseLune BRB`.
- **Verification:** `cargo test` **86/86**, Sustained 3s E2E `plkv_rx=810/827`, `frames=55`, `h264-gpu-0copy`, `gpu_zero_copy=True`.

---

## `v2.3.2` — 2026-12-24 (Public & Free MIT Release · Silent In-App Auto-Updater)

- Published repository publicly under **MIT License** (retaining `LICENSE-PulseLink.txt`, `LICENSE-Moonlight.txt`, `LICENSE-Sarabun.txt`, and `THIRD-PARTY-NOTICES.txt`).
- Silent in-app auto-updater via public GitHub Releases + BCrypt `SHA256SUMS.txt` verification.
- Added Self-IP mistake guard and clearer `10061` connection-refused diagnostics.

---

## `v2.3.1` — 2026-12-24 (UDP+XOR-FEC+PLI · Audio Clock-Drift ASRC · Dedicated Ports)

- **Phase 2.2B:** MTU-safe `PLKV` UDP video shards + adaptive XOR-FEC (`k=4` Wi-Fi / `k=8` LAN) + `PLKR/PLI` keyframe recovery with automatic TCP fallback.
- **Phase 2.2C:** Zero-allocation PI `ClockDriftAsrc` (±2000 ppm, ±0.45 frame unity deadband) preventing drift over 8+ hour streams.
- Dedicated ports `48300–48304` / `48309` (auto-migrating from `48200–48209`) so PulseLune never collides with PulseLink; `SO_REUSEADDR` 3-way LAN auto-discovery; duplicate-source prevention & cleanup button; clean `/api/quit`.

---

## `v2.2.0` — 2026-12-24 (True Zero-Copy D3D11 GPU Video Pipeline)

- `ID3D11VideoProcessor` BGRA→NV12 color conversion & scaling directly into `MFCreateDXGISurfaceBuffer` on shared `IMFDXGIDeviceManager` (**Zero CPU Readback**).
- 1080p debug benchmark on i5-12500H / Intel UHD: `43.36 ms/frame` CPU → **`9.49 ms/frame` GPU 0-copy** (~4.6× faster).
- Added `auto` / `hevc` / `h264` / `jpeg` codec selector, `60 / 90 / 120 FPS`, `0–100 Mbps` manual bitrate, and `X-PulseLune-HEVC: 1` negotiation.

---

## `v2.1.0` — 2026-12-24 (Deck Touch Mixer · Visual Crop/Mask · Pro Audio Readouts)

- Touch faders (0–200%), live VU meters, Wake Lock, haptics, health bar, and smart polling on Mobile Deck.
- Interactive Privacy Mask / Crop drawing canvas, inline SVG FPS/Mbps sparkline, 1-click `/api/preflight/live`, real app icons, dBFS / Peak-Hold / CLIP readouts, Deck button customizer.

---

## `v2.0.0` — 2026-12-24 (Major Production Release)

- Zero-Copy D3D11 + HW H.264/HEVC encode/decode (Intel QSV Annex-B emit in `1.2 ms`) with CPU JPEG fallback.
- OBS Control Bridge (`TCP 48286`), 60-Second Setup Wizard, pure-local SVG QR Deck, Stream Hub Tools panel, Auto-Pilot & Self-Heal, Offloaded VoiceFX, 250 ms cached Privacy Shield, 9:16 ClipWall.
- Bilingual Obsidian Dark installer (`Thai.isl` + `Default.isl`, 0 warnings).

---

## `2.0.0-alpha.1` → `0.3.0` (Pre-v2 Milestones)

- **`2.0.0-alpha.1`:** Initial Phases 2.1 / 2.2 / 2.3 implementation (80/80 tests, pure idle `0.0455% CPU`).
- **`1.0.0-rc.3` (Phase A):** Native OBS Control Bridge (`48286`), 60-Second Setup Wizard, pure-local SVG QR (`ui/qr.js`), Panic BRB across both PCs (72/72 tests).
- **`1.0.0-rc.1`:** Fail-closed mic mute, dual-side silent audio model, display/window/region capture, GPU encoder probing, native PulseLune Deck with PIN/QR & permissions, `ReplayBuffer`, recovery timeline, Inno Setup role installer + `THIRD-PARTY-NOTICES.txt` (66/66 tests).
- **`0.3.1`:** Removed external UR-DECK export, added per-app privacy defaults & corrupt-settings guard.
- **`0.3.0`:** Initial Windows x64 prototype (`PulseLune Screen Receiver`, Audio/Camera receivers, `libobs 33.0.3` load check).
