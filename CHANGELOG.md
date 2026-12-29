# Changelog — PulseLune Studio

All notable changes to **PulseLune Studio** are documented here.
See [README.md](README.md) (English) or [README.th.md](README.th.md) (ภาษาไทย) for overview, benchmarks, and setup guides.

---

## `v4.1.7` — 2026-12-29 ([Phase 3.34](docs/phases/3.34-production-dual-pc-hardening.md)) · *Local Build (ยังไม่ publish)*

- **OBS Tools Panel (`tools_panel.rs`):** แก้ wrong-window focus bug จาก OBS log จริง (`reuse_existing && html_served`), เพิ่ม `launching` guard, ปรับ accept loop sleep `2 → 25 ms`, เพิ่ม `GET /api/logs/export` และปุ่มดาวน์โหลดใน `tools_ui.html`
- **Adaptive LAN UDP Benchmark (`net_bench.rs`, `control_bridge.rs`, `win_rt.rs`):** ไล่ระดับ `10..200 Mbps` (micro-batching ลบเพดาน `80 µs`), congestion stop, baseline RTT/bufferbloat, `reached_test_ceiling`, `validate_capacity_context` invalidate ค่าเก่าเมื่อเปลี่ยน adapter/IP/peer/TTL, `RCVBUF=4 MB`, 64-bit `seen_bitmap`, `query_link_for_peer()` แยก Ethernet/Wi-Fi/VPN/Virtual + `location_services_denied`, redact SSID ใน `query_windows_net_health()`
- **Smart ABR / FEC / Protocol (`pulselink-proto`, `screen.rs`):** `PLKS.session_id`, `VKIND_PONG` แยกจาก `take_window_stats()`, wrapping `last_fb_seq` + consume-once (แก้ 1 loss ตัด ABR 8 รอบ), anti-spiral `adaptive_fec_k`, `UdpVideoFecAssembler` restart/duplicate/stale-eviction guards, LAN `measured_capacity_bps()` ceiling, exponential PLI backoff (`pli_suppressed`)
- **Frame Accounting & Gaming PC Perf (`screen.rs`, `nvenc.rs`, `h264_mf.rs`, `cursor.rs`):** แก้ `capture_deadline()` busy-spin (`120 Hz` 6 ms timeout & Monitor-2 cursor wake), `EnqueueOutcome` post-socket-send accounting, stale P-frame drop `>45 ms`, แก้ `direct_hw` crop+ABR, เก็บ `NvencEncoder.pic_buf` + `SetMultithreadProtected(true)` + คืน `force_idr`, `std::mem::swap` ใน `h264_mf.rs`, cache `D3DCompile` ด้วย `OnceLock`
- **OBS Receiver & Audio Sync (`screen_zerocopy.rs`, `video_decoder.rs`, `audio.rs`, `pulselink-dsp`, `lib.rs`):** `GpuJitterFifo` วัด jitter deviation, หยุด flush บน normal GOP KF, KF input timeout `>= 80 ms`, retry `MF_E_TRANSFORM_STREAM_CHANGE`, `audio.rs` `SILENT` resampler phase + `BUS_RETURN` peer check/QoS/`Option<u32>`, `ClockDriftAsrc::process_i16_f32`, `JitterFecReceiver` underrun/overrun/resync counters
- **Persistent Rotating Logs & Dashboard (`video_log.rs`, `server.rs`, `ui/index.html`):** `BufWriter` rotating `3×4 MB`, emit-time `unix_ms`/`mono_ms`/`log_seq`, sub-ms `p50_us`/`p95_us`/`p99_us`, redaction, 5 export endpoints (`sender`, `network`, `audio`, `obs`, `bundle` `.zip` pure-Rust), แสดง `"ยังไม่มีข้อมูล"` เมื่อยังไม่วัด

## `v4.1.6` — 2026-12-29 ([Phase 3.33](docs/phases/3.33-obs-tools-panel-launch-fix.md)) · *Local Build*

- เพิ่ม OBS logging (`log_info`/`log_warn`), แก้ `ObsFrontendAddToolsMenuItemFn` ABI, เพิ่ม `html_served` check + browser fallback Edge → Chrome → `ShellExecuteW` รองรับ `obs64.exe` `RUNASADMIN`

## `v4.1.5` — 2026-12-29 ([Phase 3.32](docs/phases/3.32-wifi-pacing-and-pli-freeze-fix.md))

- **P0 Network Optimization แก้อาการกระตุกหนักจาก Logs `v4.1.4`:**
  - **OBS `screen_zerocopy.rs`:** หยุดล้าง `DecodeQueue` แบบเดาล่วงหน้าบน `expire_stale()` / `take_pli()` (ไม่ค้าง `0.35–4.0 s` ตอน PLI อยู่ใน backoff), รีเซ็ต `pli_backoff_ms` เฉพาะ clean keyframe, ปรับ `SO_RCVBUF = 512 KB` บน Wi-Fi
  - **Receiver Feedback (`PLKS` 64 B) & `VKIND_PING`:** ส่งสถิติ `rx_kbps`, `rx_fps`, `decode_fps`, `loss_ppm`, `burst_loss`, `ooo_packets`, `jitter_us`, `rtt_us`, `fec_recovered`, `fec_unrecoverable`, `incomplete_frames`, `decode_queue_delay_us`, `pli_reason` จาก OBS → Sender ทุก `250 ms`
  - **Smart ABR (`screen.rs`):** ห้ามลด bitrate จาก PLI เดี่ยว / `decoder_error` / `startup`, อิง `measured_capacity_bps()` ลบ audio `2.5 Mbps` + FEC + headroom, ฟื้นตัวเร็ว `3–5 s` พร้อม hysteresis, รักษา FPS ก่อนลดความละเอียด, เคารพ manual bitrate & `adaptive=false`
  - **Wi-Fi Micro-Burst Pacing & Adaptive FEC:** Wi-Fi pace ตั้งแต่ `n > 8` (`pace_every = 4`, P-frame `<= 25%` slot `80..220 µs`, IDR `75%` slot `150..450 µs`), `SO_SNDBUF = 512 KB`, `pli_cd` `300/200 ms`, `adaptive_fec_k()` ลด overhead บน Wi-Fi เสถียรจาก ~33% (`k=4`) → ~12.5% (`k=8`)
  - **Real LAN UDP Benchmark & Network Dashboard (`net_bench.rs`, `control_bridge.rs`, `ui/index.html`, `l10n.js`):** เพิ่มปุ่มทดสอบความเร็วภายใน LAN (ยกเลิกได้, ห้ามรันอัตโนมัติขณะไลฟ์, แยกจาก Internet Upload), `iphlpapi` fallback อ่าน `link_speed_mbps` บน Win11 25H2, กราฟ 60 วินาที `<canvas>`, ปุ่มเลือกค่าแนะนำอัตโนมัติ, ส่งออก Network Logs (`/api/logs/network`), และขยาย OBS Tools UI แสดง `RX/Decode FPS`, `Loss/Jitter`, `FEC Rec/Unrec`, `PLI/Reason`, `hevc_probe_reason`
- ยังต้องทดสอบสองเครื่องจริง (`192.168.1.39 ↔ 192.168.1.41`) เพื่อยืนยันเกณฑ์ 15 นาที (`>=114 FPS`, `A/V <=40 ms`, `P95 <=100 ms`)

## `v4.1.4` — 2026-12-29 ([Phase 3.29](docs/phases/3.29-wizard-step-reset-fix.md), [Phase 3.30](docs/phases/3.30-dxgi-cadence-and-120fps-telemetry.md))

- **แก้ตัวช่วยตั้งค่า (First-Run Wizard) เด้งกลับขั้น 1:** เรียก `showWizard(1)` เฉพาะตอนเปิดหน้าครั้งแรก (`firstInit`) ไม่รีเซ็ตกลับขั้น 1 เมื่อ `refresh(true)` หรือ `/api/meters` ตรวจพบการเปลี่ยน `config_version` ระหว่างกดถัดไปที่ขั้น 2/3/4
- **DXGI Capture Cadence 120 FPS & False `over_budget` Fix (`screen.rs`, `video_log.rs`):** สำรอง headroom `2 ms` ให้ `AcquireNextFrame` (`6 ms` ที่ 120 Hz / `14 ms` ที่ 60 Hz), คง phase ของ slot ตอน idle timeout เพื่อกัน spin/drift, และวัด `over_budget` / `Pacing::observe` จากเวลาประมวลผลจริง (`tick - dxgi_wait`) ไม่รวมเวลารอเฟรมต้นทาง (ไม่มีการสร้างเฟรมซ้ำ)
- **Telemetry แยกสาเหตุละเอียด (`video_log.rs`, `screen.rs`, `screen_zerocopy.rs`, `telemetry.rs`):** เพิ่ม `monitor_hz` (`EnumDisplaySettingsW`), `fps_detail.{source_fps, capture_fps, encode_fps, send_fps, cursor_emitted_fps}`, `cursor_only_emitted` / `cursor_only_skipped`, `timing.enqueue_wait`, `timing.processing`, `cadence_state`, และแยก `rx_fps` กับ decode `fps` ฝั่ง OBS
- **Wi-Fi Auto 1080p120 & HEVC Decode Probe:** ขยายเพดาน Wi-Fi Auto `>=90 fps` ถึง 4 ขั้น (`26 Mbps` เมื่อสัญญาณสะอาดและใช้บิตเรตสูง), เพิ่ม `hevc_decode_probe_on_adapter()` ตรวจบน `IDXGIAdapter1` จริงของ OBS, แยกเหตุผล (`dxva_hevc_main_missing` / `hevc_mft_open_failed`), retry ได้หลัง 30 วินาที และ log สาเหตุเมื่อ `peer_hevc=false`
- **คู่มือติดตั้ง/จับคู่/ตั้งค่าแบบแยกเครื่องพร้อมภาพประกอบ:** เพิ่มคู่มือไทยแยกฝั่งเครื่องเล่นเกม (`docs/guides/gaming-pc-setup-th.md`) และฝั่งเครื่องสตรีม (`docs/guides/streaming-pc-setup-th.md`) ตั้งแต่หน้าติดตั้ง Install
- ยังไม่ยืนยันเกมเคลื่อนไหวต่อเนื่อง 15 นาทีสองเครื่องจริง (`>=114 FPS`, `A/V <=40 ms`, `P95 <=100 ms`) หลังติดตั้ง `v4.1.4`

## `v4.1.3` — 2026-12-29 ([Phase 3.28](docs/phases/3.28-stream-and-moonlight.md))

- หน้าแรกเครื่องเกมแจ้งเมื่อพบหน้าต่าง Moonlight ให้กดปิดได้ หรือหยุดแหล่งภาพ Moonlight ผ่าน OBS Bridge ที่จับคู่แล้วเมื่อไม่ได้ไลฟ์หรือบันทึก
- ปรับจังหวะจับภาพ 60/120 FPS และเพิ่มเพดาน Wi-Fi Auto แบบค่อยเป็นค่อยไปเมื่อสัญญาณดีและใช้บิตเรตสูง โดยคงค่าที่กำหนดเอง
- เพิ่มปุ่มเลื่อนเสียงเร็วขึ้นทีละ 10 ms ต่อช่อง และสั่งปิดหน้าต่างควบคุมเฉพาะของปลั๊กอินเมื่ออัปเดตหรือปิด OBS หลังโหลดรุ่นนี้แล้ว
- ยังไม่ได้ยืนยัน 120 FPS และ A/V sync ด้วยสองเครื่องจริง

## `v4.1.2` — 2026-12-29 (Phase 3.27 — Alt-Tab Flicker, Gaming FPS Drop, Audio Latency & Twitch Chat Fix)

- **Fix Primary Monitor Flicker on Alt-Tab to Monitor 2 (`screen.rs`):** Guarded `last_gpu_tex` with `last_gpu_valid` + `last_cursor_drawn` (`should_emit_cursor_only_frame`) so leaving Monitor 1 emits at most one clean erase frame and invalidates cache — zero stale frames re-emitted.
- **Cut Gaming PC GPU/UI Overhead (`screen.rs`, `audio.rs`, `ui/index.html`):** Skips full-frame `CopyResource` while cursor is hidden (true 0-copy during fullscreen gaming), relaxes `refresh_privacy_rects` (`250 → 500 ms`) and `enumerate_audio_apps()` while streaming (`1500 → 3500 ms`), and throttles `/api/meters` polling (`overview: 45 → 150 ms`, `audio: 45 → 80 ms`, other/lite: `→ 250 ms`).
- **Lower Audio Delay & Explicit Loopback Errors (`audio.rs`):** Lowers WASAPI process loopback buffer from `20 ms → 10 ms` (with `20 ms` fallback), allows `PerAppRouted` mode to drain up to `4` queued frames on backlog, and reports `IncludePid` failures into `state.last_error`.
- **Twitch Chat URL Normalization & HTTP LAN Fallback (`ui/deck.html`, `ui/index.html`):** Accepts plain usernames, `twitch.tv/<user>` (with or without `https://`), `/popout/<user>/chat`, or `/embed/<user>/chat`; sets `referrerpolicy="strict-origin-when-cross-origin"`; detects plain-HTTP LAN hosts where Twitch CSP blocks inline iframes and renders a 1-tap **Open Twitch Chat (Popout)** + **Open on OBS PC** card.
- **Verification:** `check_ui_v410.py` PASS, `TWITCH_URL_TESTS_OK`, `cargo test --workspace --offline` `161 passed, 0 failed, 4 ignored, 0 warnings`, Inno `6.7.3` `6.094 s`, `libobs 33.0.3` 4/4 `v4.1.2` `Clean shutdown`. See [phase 3.27](docs/phases/3.27-alt-tab-flicker-and-audio-latency-fix.md).

---

## `v4.1.1` — 2026-12-29 (Phase 3.26 — OBS Control Center Speed & Smoothness)

- **Non-Blocking Cached `SceneHealthSnapshot` (`tools_panel.rs`):** `/api/state` returns cached scene health immediately and refreshes asynchronously every `4 s` off OBS's Qt UI thread (pre-warmed on open; invalidated immediately after `Auto-Setup`, `Cleanup`, or `Panic BRB`).
- **HTTP/1.1 `keep-alive` + `TCP_NODELAY` + Static Asset Caching (`tools_panel.rs`):** Reuses persistent sockets for initial font/icon loads and `1 s` polls instead of 11 `Connection: close` TCP handshakes; caches `.woff2`/icons/manifest with `private, max-age=86400, immutable` (`/` and `/api/*` remain `no-store`); tightens accept poll sleep `10 → 2 ms` (still `0.0%` CPU when panel is closed).
- **Cached Network Link Type (`telemetry.rs`):** Replaces per-second Win32 `GetBestInterface`/`GetIfEntry` calls with `cached_obs_link_type()` (`30 s` TTL).
- **Instant Window Refocus & Lean Edge Flags (`tools_panel.rs`):** Re-clicking `Tools → PulseLune Settings` focuses the existing window via `FindWindowW` + `ShowWindow`/`SetForegroundWindow` instead of spawning a second `msedge.exe`; adds `--disable-background-networking --no-default-browser-check --disable-component-update --disable-sync`; faster icon binding (`50 ms` poll).
- **Diffed DOM Updates (`tools_ui.html`):** Signature diffing skips redundant rebuilds for `#preflightList`, `#videoCards`, `#audioList`, and `<canvas>`.
- **Verification:** `pulselink-obs` `42 passed, 0 failed, 1 ignored, 0 warnings` (incl. keep-alive & static cache test), Inno `6.7.3` `3.485 s`, `libobs 33.0.3` 4/4 `v4.1.1` `Clean shutdown`. Local OBS DLL updated (`e7826932...`). See [phase 3.26](docs/phases/3.26-obs-panel-snappiness.md).

---

## `v4.1.0` — 2026-12-29 (Phase 3.25 — 4-Tab Deck, 3-Col Visual Editor, App Launcher & Stream Chat)

- **4-Tab Mobile Deck (`ui/deck.html`):** Bottom nav upgraded to `PulseLune` · `มิกเซอร์` (Mixer) · `แอป` (Apps) · `แชท` (Chat) + fixed `BRB` button. OBS Scenes remain 1 tap away inside `PulseLune`. Supports custom `Columns × Rows` (`1–6 × 1–4`), nested Deck Folders (`nav_folder:` / `back`), and crisp inline SVG icons.
- **3-Column UR-DECK-Style Visual Deck Editor (`ui/index.html`, `ui/glass.css`):** Full Obsidian Dark modal editor — Left: searchable Action Palette · Center: live phone bezel preview with Pages/Folders & grid sizing · Right: Button Inspector (TH/EN labels, SVG icon grid, color swatches, `Sender`/`OBS`/`Both` target, permission, confirm, path/URL) + **Stream Chat Channel Manager** + sanitized Export/Import JSON.
- **PC-Allowlisted Native Launcher (`launcher.rs`, `control_bridge.rs`, `server.rs`):** Zero `cmd.exe`/`powershell.exe` spawns — native Win32 `ShellExecuteW` + `keybd_event` on both Gaming PC (`Sender`) and Streaming PC (`OBS` via authenticated `"launch_local"` bridge op). Phone clients send only `launch_btn:<id>` / `open_chat_pc:<id>`. Gated by new **`apps`** permission (**OFF by default** for new QR/devices). Clean empty state with zero pre-seeded apps or channels.
- **Multi-Channel Stream Chat (`แชท` tab):** Save Twitch / YouTube / Kick / custom `http(s)` popout chat URLs (auto-appends Twitch `parent=` for embed iframe) + 1-tap **`Open tab`** and **`Open on OBS PC`** fallback buttons.
- **Schema 3 Backwards Compatibility (`deck.rs`):** Existing Schema 2 layouts and pairing records load cleanly with safe defaults.
- **Verification:** JS/SVG check PASS, `cargo test --workspace --offline` `161 passed, 0 failed, 4 ignored, 0 warnings`, Inno `6.7.3` `3.453 s`, `libobs 33.0.3` 4/4 `v4.1.0`, live E2E `js_errors: []`, `idle 0.0% CPU`. See [phase 3.25](docs/phases/3.25-deck-editor-apps-and-chat.md).

---

## `v4.0.12` — 2026-12-29 (Phase 3.24 — OBS FPS Sync & Status Badge Fix)

- **`screen_zerocopy.rs`:** Raised `skip_output` threshold from `!q.items.is_empty()` to `q.items.len() >= 3` so bunched Wi-Fi arrivals no longer self-drop half of OBS's decoded frames.
- **`tools_ui.html`:** Separated `ช้า (SW)` / `Slow (SW)` from `FPS ต่ำ` / `Low FPS` when `HW GPU` is active, and auto-cleared stale `"Failed to fetch"` on reconnect.
- See [phase 3.24](docs/phases/3.24-obs-fps-sync-and-badge-fix.md).

---

## `v4.0.11` — 2026-12-29 (Phase 3.23 — GPU Zero-Copy Mouse Cursor Compositor)

- Added `cursor.rs` — restores hardware mouse cursor via `GetFramePointerShape` (`MONOCHROME` / `COLOR` / `MASKED_COLOR`), `last_gpu_tex` static-desktop cache, HLSL quad via `d3dcompiler_47.dll`, and CPU blend fallback (0 new dependencies).
- See [phase 3.23](docs/phases/3.23-gpu-cursor-compositor.md).

---

## `v4.0.10` — 2026-12-29 (Phase 3.22 — Anti-Stall Wi-Fi & PLI Backoff)

- Eliminated periodic 2–4 min stalls and PLI/FEC storms: `WlanStreamingGuard` disables/restores `wlan_intf_opcode_background_scan_enabled`, exponential PLI backoff (`350→700→1200 ms` Wi-Fi / `220→440→880 ms` LAN), `stale_limit 320 ms`, Wi-Fi auto cap `28→18 Mbps`, dynamic keyframe pacing `75%`, sender PLI cooldown `500 ms` Wi-Fi, and NVENC `vbvBufferSize` 1.5 frames.
- See [phase 3.22](docs/phases/3.22-anti-stall-wifi-pli-backoff.md).

---

## `v4.0.9` — 2026-12-29 (Phase 3.21 — Direct NVENC D3D11 Zero-Copy)

- Added `nvenc.rs` loading `nvEncodeAPI64.dll` directly (bypassing Media Foundation `0xC00D715F MF_E_GRL_VERSION_TOO_LOW` on RTX 3060).
- Verified on real **RTX 3060** hardware: `encoder_backend: "nvenc_d3d11"`, `gpu_path: true`, `60 fps: 59.7–60.6`, `enc 1.86–1.93 ms`.
- See [phase 3.21](docs/phases/3.21-nvenc-direct-and-stable-fps.md).

---

## `v4.0.8` — 2026-12-29 (Phase 3.20 — GPU Recovery & Updater UX)

- Improved GPU fallback diagnostics, clean tray/quit lifecycle, and OBS updater/plugin visibility.
- See [phase 3.20](docs/phases/3.20-gpu-recovery.md).

---

## `v4.0.7` — 2026-12-29

- บันทึกสถิติ DXGI การเข้ารหัสและการส่งภาพแบบหมุนเวียนในเครื่องเกม เพิ่มปุ่มส่งออก Logs ในหน้าตั้งค่า
- [วิธีเก็บและอ่านผล](docs/phases/3.19-sender-diagnostics.md) และ [ผลทดสอบ 32 ชุด](docs/video-matrix-4.0.6.md)

## `v4.0.6` — 2026-12-29

- ปรับจังหวะรับภาพเมื่อเข้ารหัสแบบ asynchronous ให้เคารพ FPS ที่เลือก และใช้ช่วงเวลาเฟรมจริงของ OBS เพื่อลดการแปลงภาพซ้ำ
- แก้โหมด Wi-Fi/LAN แยกสัญญาณเครือข่ายแต่ละแหล่ง และแสดงอัตราส่ง UDP รวม FEC คู่กับบิตเรตภาพ
- ผ่าน 144 tests และทดสอบปลั๊กอินกับ libobs 33.0.3 ในเครื่อง ยังไม่มีผลยืนยัน 120 FPS สองเครื่อง ดู [รายละเอียด](docs/phases/3.18-frame-pacing.md)

## `v4.0.5` — 2026-12-28

- **Port สถาปัตยกรรมความลื่นจาก `moonlight-obs-main` (เฟส 3.17):**
  - `screen_zerocopy.rs`: เพิ่ม **`GpuJitterFifo`** (60-sample p95 inter-arrival jitter, slew `+0.5/-0.2 ms/tick`, adaptive delay `2–20 ms`, 6-slot GPU ring, reserve ทุก queued+latched slot), ข้าม redundant `VideoProcessorBlt` สำหรับ `>= 90 fps` ที่ห่าง `< 6.6 ms` และขยาย RX queue threshold `4 → 6`
  - `d3d11_zerocopy.rs`: เพิ่ม `last_crop` cache, `pending_frames` harvest, `D3D11_QUERY_EVENT` prime (`flags=0`) + 64 spins + bounded `DONOTFLUSH` poll (`250..2000 us`) และคืน `Deferred` เมื่อ GPU ยังวาดไม่เสร็จ
- **Async HW Pipeline & Wi-Fi Bitrate (รวมจาก `v4.0.4`, เฟส 3.16):**
  - `h264_mf.rs` + `screen.rs`: เปิด `async_pipeline` (poll สั้น `1–3 ms` + pre-poll `enc.poll_output()` ก่อน `AcquireNextFrame`), ขยาย `vbv` เป็น 4 เฟรม (`256 KB..1 MB`), `GOP = fps * 2`, ขยาย Wi-Fi default bitrate เป็น `(px_fps / 8).clamp(6M, 28M) * 0.85 (HEVC)` (`1080p60 ≈ 13.2–15.6 Mbps`, `1080p120 ≈ 23.8–28.0 Mbps`) และเร่ง ABR recovery `+0.05 → +0.10`
- **ผลตรวจในเครื่อง:** JS `node --check` `PASS`, `142` Rust tests (`0 failed / 0 warnings`, `--locked`), build/Inno `6.7.3` `0 warnings`, `libobs 33.0.3` `v4.0.5` 4/4 `PASS`, live E2E/preview/UI `PASS`, idle `0.1942% CPU / 21.52 MiB WS` · ดู [เฟส 3.17](docs/phases/3.17-moonlight-jitter-fifo-and-gpu-fence.md) และ [เฟส 3.16](docs/phases/3.16-async-pipeline-and-wifi-bitrate-tuning.md)

---

## `v4.0.3` — 2026-12-28 (local hotfix, unreleased)

- **แก้ NVENC/RTX 3060 fallback ลง CPU JPEG และแสดงสาเหตุจริงบน UI:**
  - `h264_mf.rs`: รองรับ `MFT_ENUM_FLAG_SYNCMFT` เพิ่มจาก async HW MFT, ลอง `d3d11=true` ข้ามทุก candidate ก่อนตก `d3d11=false`, activate MFT ใหม่ต่อรอบ `[(true,true),(false,true),(false,false)]`, เพิ่ม minimal media type + `GetInputAvailableType` NV12 fallback, เก็บ error 3 รายการแรกไว้ใน `Err(...)`, และให้ `probe_and_benchmark_h264()` ทดสอบ D3D11 zero-copy texture ก่อนเมื่อ `d3d_bound == true`
  - `ui/index.html`: เพิ่ม `#hwFallbackNote` แสดง `sc.hw_fallback_reason`, แก้ `hwProbeSummary` แสดง `FAIL(<probe_error>)` / `DETECTED` แทน `OK` เทียมเมื่อ `benchmarked == false`, จัดรูปแบบ FPS `.toFixed(1)` และแก้ข้อความ `v4.0.1 → v4.0.3`
  - `tools_ui.html`: แก้ `paceBadge` ให้แสดงสีแดง `ช้า (SW)` / `Slow (SW)` เมื่อเป็น `JPEG` หรือ `!is_hw_decoder` หรือ `fps < 28`
- **ผลตรวจในเครื่อง:** JS `node --check` `PASS`, `140` Rust tests (`0 failed / 0 warnings`, `--locked`), `hw_h264_probe_runs_without_panic` `0.1 ms` D3D11 zero-copy, FEC `32/32`, Decode HW `4/4` (`errs=0, drain=0`), build/Inno `6.7.3` `0 warnings`, `libobs 33.0.3` `v4.0.3` 4/4 `PASS`, live E2E/preview/UI `PASS`, idle `0.3105% CPU / 21.48 MiB WS` · ยังรอทดสอบจริงบน `RTX 3060` สองเครื่อง · ดู [เฟส 3.15](docs/phases/3.15-nvenc-rtx3060-jpeg-fallback-fix.md)

---

## `v4.0.2` — 2026-12-28 (local hotfix, unreleased)

- **แก้อาการ FPS ตัน ~30 FPS / หลุดลง CPU JPEG:**
  - `h264_mf.rs`: ขยาย `MAX_INPUT_TOKENS = 8`, เพิ่ม `MAX_CONSECUTIVE_UNFED = 4` + `classify_submission` (เลิกฆ่า HW encoder ทันทีเมื่อ timeout เฟรมเดียว), cold-start `120 ms` 2 เฟรมแรก, `should_exit_submit_wait` (early-exit บน token เฉพาะช่วง priming ไม่ตัด steady-state ทิ้งกลางคัน), `wait_us(250)`
  - `screen.rs`: เพิ่ม `HW_FALLBACK_REASON` ใน `screen::status()`, แยก `is_capture_device_error`, เพิ่ม `select_hw_codec` (HEVC fail → HW H.264), `update_encoder_bitrate` cooldown 4s กัน reopen storm, คง encoder `d3d_bound == false` ใน sysmem HW H.264 (`need_jpeg = hw_disabled || want_codec.is_none()`), deadline-based UDP pacing budget `<= frame_dur / 3`
  - `video_decoder.rs`: ขยาย `MAX_DECODER_INPUT_TOKENS = 8` และ break ทันทีช่วง priming เมื่อ `fed && (skip_copy || need_input_tokens > 0)`
- **ผลตรวจในเครื่อง:** `140` Rust tests (`0 failed / 0 warnings`, `--locked`), `1080p60` `PASS` (`54.8 fps / 86/90 / p50 4.45 ms`, Dec HW `149.3 fps`), `1080p90` `80.5 fps`, `1080p120` `89.0 fps` (Dec HW `142.9 fps`, ขณะ `obs64.exe` แชร์ Intel UHD), build/Inno `6.7.3` `0 warnings`, `libobs 33.0.3` 4/4 `PASS`, live E2E/preview/UI `PASS`, idle `0.0583% CPU / 21.27 MiB WS` · ดู [เฟส 3.14](docs/phases/3.14-fps-cap-and-hw-encoder-fix.md)

---

## `v4.0.1` — 2026-12-28 (local hotfix, unreleased)

- แก้ PulseLink HTTP collision ด้วยพอร์ต PulseLune 48380, schema/OBS default-port migration และตรวจตัวตนก่อนเปิด UI
- รวม preview hotfix 3.12 ในแผน build/package ใหม่; รักษาคิวเสียง/encoder ให้มีขอบเขต แก้ OBS CPU fallback และย้าย return discovery/QoS ออกจาก audio callback
- Adaptive ใช้ bitrate ที่กรอกเป็นเพดาน ลด bitrate ก่อนความละเอียด คง FPS เป้าหมาย มีเหตุผลแสดงใน UI และไม่ทับค่าที่บันทึก
- แก้ updater Sender/OBS เรื่องชื่อ asset ที่ใช้ API URL, HTTP response ขาดช่วง, checksum, role และ helper process; ไม่ข้ามการตรวจ hash
- สถานะ: ผ่าน 135 Rust tests, build/package, OBS smoke และ live preview/UI ในเครื่องแล้ว ยังไม่ release; ผลสองเครื่อง/game p99/video latency/A-V ยังไม่ผ่านการวัดจริง ดู [เฟส 3.13](docs/phases/3.13-stream-smoothness-audit.md)

---
## `v4.0.0` — 2026-12-25 (Audio Fix, Real-Time PulseLink-Style Meters, Visual Mic Gate & UX Overhaul)

- **No-Sound Fixes (`config.rs`, `main.rs`, `audio.rs`, `server.rs`, `index.html`):**
  - Added actionable Audio Diagnostics Banners (`#ovAudioDiagBanner` / `#audioDiagBanner`) surfacing `last_error`, Panic, Standby, and Strict Privacy holds.
  - Added 1-click **`POST /api/audio/unlock_privacy`** (`unlock_audio_privacy_to`) clearing `private_new_apps`, `private_audio_apps`, and `AppRoute::Private` holds cleanly.
  - Updated `in_standby` to keep capture/meters live while Studio UI is open (`&& !state.is_ui_active()`), added `src.ip().is_loopback()` to desktop standby wake, and added a non-RAW `IAudioClient` fallback for mics rejecting RAW mode.
- **PulseLink-Style Real-Time Meters (`server.rs`, `audio.rs`, `ui/index.html`, `ui/glass.css`):**
  - Added zero-lock stack-buffered **`GET /api/meters`** (`110 B`, **`0.492 ms`** warm avg RTT, does not call `mark_ui_active()`), relaxing `/api/state` polling to `2000 ms`.
  - Replaced horizontal bars with a **4-Bus Vertical Fader Console** + live OBS Return bar using GPU-composited `transform: scaleY()/scaleX()` (`45 ms` active / `0 Hz` hidden), single-writer `65 ms` peak envelopes, and Return `50 ms` timeout decay.
- **Visual Draggable Mic Noise Gate (`ui/index.html`, `server.rs`, `config.rs`, `audio.rs`):**
  - Added **`#vadBar` & `#wizVadBar`** driven by pre-gate `mic_input_db` (`-60..0 dB`) with `-3 dB` hysteresis, peak-hold tick, 3 room presets, **`Auto-detect noise (2s)`**, silent **`POST /api/mic_meter`**, and zero-disk-I/O **`POST /api/mic/live`** (preserves `voice_preset`).
  - Added 3 voice cards, 1-click RNNoise card, 3 input mode pills, and click-to-bind PTT Key (incl. Mouse4/5).
- **Simplified Settings & OBS UX (`ui/index.html`, `ui/l10n.js`, `tools_ui.html`):**
  - Added Settings 1-click Quick Presets (`Stable Wi-Fi` / `Lowest-Latency LAN` / `Ultra-Low Resource`), persisted **Advanced Mode** toggle (`.adv-only`), per-app **4-segment route pills**, zero-packet troubleshooting hints in `tools_ui.html`, and 191 unique TH/EN `l10n.js` keys (`0` duplicates, `0` emoji, `0` blur).
- **Verification:** `95/95` Rust unit tests (`0` warnings), `scripts/build.ps1` + Inno Setup 6.7.3 (`0` warnings), `libobs 33.0.3` `[PulseLune] v4.0.0` 4/4 OK, `IDLE_5S = 0.0000% CPU / 25.21 MB RAM`, `CLEAN_QUIT_RC=0`, `7/7` Headless Edge CDP screenshots (`0` JS errors / `0` overflow).

---

## `v3.5.0` — 2026-12-25 (All-Pipeline Ultra Zero-Latency)

- **Screen Receiver (`d3d11_zerocopy.rs`, `screen_zerocopy.rs`, `video_decoder.rs`):** Upgraded to `OBS_SOURCE_CUSTOM_DRAW` + 8-slot `D3D11_RESOURCE_MISC_SHARED` `BGRA8` ring → `gs_texture_open_shared`, split 3 threads (Net RX / Decode+VP / Render), DXGI adapter LUID match, DXVA HEVC pre-probe, safe `GS_DYNAMIC` / `ASYNC_VIDEO` fallback.
- **Screen Sender (`h264_mf.rs`, `screen.rs`):** GPU `source_rect` zero-copy for Window/Region, transient non-cached `ID3D11VideoProcessorInputView` + `Flush()` (2×–8× faster than `CopyResource` on Intel UHD), restored `if fed && produced`, `Drop` `FLUSH -> END_STREAMING` (fixes QSV HEVC hang).
- **Audio & Mic (`audio.rs`, `pulselink-dsp`, `pulselink-obs`):** Default **`frame_ms = 5`** (`976 B` MTU-safe), `VoiceFX` before `asrc`, negative-feedback ASRC sign fix, `OnceLock<RnnModel>`, `AUDCLNT_STREAMOPTIONS_RAW` + `IAudioClient3`, MMCSS `"Pro Audio"`, kernel `sock.recv_from(120 ms)` standby wake (**`120.861 → 0.155 ms`**, `780×` faster).
- **Network / QoS (`pulselink-proto/src/win_rt.rs`, `lib.rs`):** `WlanStreamingGuard`, `QosFlowGuard` (`qWave` DSCP), interleaved XOR-1 (`MTU_1392`), `expire_stale`, empty-heartbeat PLI.
- **Verification:** `94/94` tests (`0` warnings), `32/32` Encode Matrix `0` hangs, `16/16` H.264 Decode Matrix `is_hw=true, errs=0, drain_dropped=0`, `UDP FEC 32/32 ok:true`.

---

## `v3.4.6` — 2026-12-25 (Moonlight-Grade Low-Latency Video Pipeline)

- **OBS Receiver & Async MFT (`pulselink-obs/src/lib.rs`, `video_decoder.rs`):** Enabled `obs_source_set_async_unbuffered(source, true)`, stopped `last_ts_ns += 1 ms` ratchet, lowered UDP `SO_RCVBUF` `4 MB → 1 MB`, drained full UDP queue, enabled `CODECAPI_AVLowLatencyMode`, single-drop PLI (`220 ms`), and `START_OF_STREAM` after `flush()`.
- **Sender (`h264_mf.rs`, `screen.rs`):** Configured `ICodecAPI` before+after type negotiation, `GOP <= 60`, `QualityVsSpeed=0`, `need_input_tokens <= 1`, UDP `SO_SNDBUF 256 KB`, TCP `write_timeout 150 ms`, Wi-Fi bitrate cap.
- **Measured (`i5-12500H`):** `1080p60` Enc `3.21 ms` (−57%) + Dec `6.56 ms` = **`9.77 ms` total**.

---

## `v3.4.5` — 2026-12-25 (Connection Reliability & Public/Private Firewall Fix)

- **Firewall (`installer/PulseLune.iss`):** Expanded Windows Firewall rules to `LocalSubnet` across both **`Private,Public`** profiles (fixes `Public` Wi-Fi blocking TCP `48286` and UDP `48300–48304`).
- **Connection & Diagnostics (`companion.rs`, `obs_bridge.rs`, `screen.rs`, `control_bridge.rs`, `telemetry.rs`, `tools_panel.rs`, `ui/index.html`):** Unified `obs_stream_authorized`, fixed `state.companion.obs_connected` UI mismatch, added clock-skew auto-resync (`server_time_ms`), fixed Moonlight duplicate audio polarity check, multi-threaded `tools_panel.rs`, and added `Test Connection` + `Copy Firewall Fix` buttons on both PCs.

---

## `v3.4.4` — 2026-12-25 (Installer Visual Layout, Thai Label & Wrapping Fixes)

- **Windows Installer (`installer/PulseLune.iss`):**
  - Fixed `SummaryLabel` vertical clipping/overlap under `AdvCheck` and horizontal overflow on `All-in-One` by adding a `TBevel` divider, splitting multi-line TH/EN summaries and leftover-file notices cleanly with `%n`, and dynamically computing heights via `EstimateWrappedLines` + `RelayoutRolePage`.
  - Fixed Thai subtitle mismatch (`"ต่อไป"` → `"ถัดไป"` to match `Thai.isl` Next button) and sized `NextStepsPage.MsgLabel` cleanly so completion text never clips.
  - Verified visually with 7 DPI-aware screenshots (`780×599`, including worst-case 4-line leftover-file warnings) across TH and EN (`RolePage`, `wpReady`, `NextStepsPage`).

---

## `v3.4.3` — 2026-12-25 (Hotfix: Installer `{app}` Constant Init Crash)

- **Windows Installer (`installer/PulseLune.iss`):**
  - Replaced `ExpandConstant('{app}')` in `UpdateRoleSummary` and `UpdateReadyMemo` with `CurrentAppDir` (reads `WizardForm.DirEdit.Text` or falls back to `{autopf}\PulseLune Studio`), fixing the startup runtime error *"An attempt was made to expand the 'app' constant before it was initialized"* on `v3.4.2`.
  - Tightened vertical spacing on `RolePage` (`Hint*` 24 px, `SummaryLabel` 50 px, smaller gaps) for comfortable DPI margin above `AdvCheck`.

---

## `v3.4.2` — 2026-12-25 (Installer RadioButton Role Selector & Live Install Preview)

- **Windows Installer (`installer/PulseLune.iss`):**
  - Replaced instant-advance `bsCommandLink` buttons on `RolePage` with 3 explicit `TNewRadioButton` options (`Gaming PC` / `Streaming PC` / `All-in-One`) and a live summary label showing exactly which binary will and will not be installed, plus leftover-file notices when the opposite binary already exists on disk.
  - Added `UsePreviousSetupType=no` and `UsePreviousTasks=no` so Inno Setup never silently restores an older install's role over the current choice.
  - Read `SelectedRole` directly from `.Checked` state on leaving `RolePage` (and synced `ApplyRole` even when Advanced mode is checked), prevented continuing with zero components selected on `wpSelectComponents`, and added an explicit *"What will be installed"* block and docs/uninstaller folder line to `UpdateReadyMemo`.

---

## `v3.4.1` — 2026-12-25 (OBS Window Logo, Scrollbar Removal & Installer Role/OBS Launch Fixes)

- **OBS Control Center Icon & Scrollbars (`tools_panel.rs`, `tools_ui.html`):**
  - Embedded `pulselune.ico` and `pulselune-mark.png`; served `/favicon.ico`, `/icon.png`, and `/manifest.webmanifest`; added dedicated `--user-data-dir`, `--window-size=1140,800`, `--no-first-run`, `--disable-background-mode`, `CREATE_NO_WINDOW`, and a one-shot `WM_SETICON` setter so Edge `--app` titlebar and taskbar immediately display the PulseLune logo.
  - Added `color-scheme: dark`, switched `.shell` from `100vh/100vw` to `100dvh/100%`, hid right/bottom scrollbar chrome (`scrollbar-width: none` / `::-webkit-scrollbar { display: none }`), and tightened Overview spacing so all 6 readiness items + footer fit above the fold even with the Moonlight warning banner active.
  - Extended `tools_panel::tests::on_demand_panel_enforces_token_and_closes_cleanly` with `/favicon.ico` and `/manifest.webmanifest` assertions (fixed binary-safe `read_to_end` in test helper).
- **Windows Installer (`installer/PulseLune.iss`):**
  - Fixed `ApplyRole` to explicitly uncheck the opposite component (`gaming,!streaming` / `!gaming,streaming`) and sync `TypesCombo.ItemIndex`, preventing role summary mismatches.
  - Fixed OBS launch failure by adding `WorkingDir: "{code:GetObsDir}"` + `runasoriginaluser` to `LaunchObs` (and `WorkingDir: "{app}"` + `runasoriginaluser` to `LaunchSender`), adding Registry/WOW6432Node/Steam OBS detection (`DetectObsInstall`), filtering virtual adapters in `QueryNetworkOnce`, and showing exact install destination paths in `UpdateReadyMemo`.

---

## `v3.4.0` — 2026-12-25 (Hardware-First Zero-Stutter Video · HEVC Auto-Negotiation · Redesigned OBS Control Center)

- **OBS Hardware-First Video Decoder (`video_decoder.rs`, `obs/src/lib.rs`, `pulselink-obs/Cargo.toml`):**
  - Creates D3D11 device + `IMFDXGIDeviceManager` + `MFT_MESSAGE_SET_D3D_MANAGER` so sync DXVA2/D3D11VA and Async HW MFTs decode on the GPU (`OPENED_DECODER: codec=H264 is_hardware=true`, `drain_dropped=0`).
  - Supports `MF_TRANSFORM_ASYNC_UNLOCK=1` + `IMFMediaEventGenerator` + `DecHiResTimer` (`400 us`), `GetBufferByIndex(0)`, `IMFDXGIBuffer` → reusable staging readback, `IMF2DBuffer::Lock2D`, and full-plane `copy_nv12_plane`.
  - Fixed standalone `pulselink-obs` feature gating (`Win32_Graphics_Dxgi_Common`, `Win32_Security`).
  - Added `hevc_decode_supported()` lazy probe so OBS sends `X-PulseLune-HEVC: 0` when Windows lacks HEVC Video Extensions (instead of blindly advertising `1` and causing black/frozen streams at `1440p+` or `1080p90+`).
  - Raised receiver thread priority (`THREAD_PRIORITY_ABOVE_NORMAL`), UDP drain cap `512 → 2048`, smart PLI (`drop_streak >= 2`, `280 ms` cooldown), and strictly monotonic OBS `ts_ns`.
- **Sender & Protocol Smoothness (`h264_mf.rs`, `screen.rs`, `server.rs`, `pulselink-proto`):**
  - Fixed 8× byte-unit bug in `CODECAPI_AVEncCommonBufferSize`, switched to `OPTIMAL_SPEED`, `QualityVsSpeed=15`, `MaxNumRefFrame=1`, H.264 Level 5.2, 6-slot NV12 ring, `direct_view_cache`, `MfHiResTimer` (`500 us`), and max 1 frame per `submit_sample`.
  - Eliminated `AcquireNextFrame` double-wait aliasing, added `CoInitializeEx`, LAN burst pacing (`65 Mbps` LAN / `22 Mbps` Wi-Fi cap), graceful `hevc` → `h264` HW fallback when `prefer_hevc == false`, and always bumped `config_version` on `/api/screen/config`.
  - Upgraded `pulselink-proto` `MAX_POOL` `512 → 2048`, max in-flight frames `4 → 6`, and top-level `xor_slice_u64` (`500 KB @ 2% loss` recovered in `~300 us`).
- **Redesigned OBS Studio Plugin Control Center (`tools_panel.rs`, `tools_ui.html`, `obs_source_properties`):**
  - Replaced legacy 93 KB Win32 GDI dialog with an **on-demand `127.0.0.1:48287` loopback + Edge/Chrome `--app` console** (zero idle overhead on `obs_module_load()`, 128-bit `BCryptGenRandom` token, `Host`/`Origin` guard, auto-shutdown `1.2 s` after close / `30 s` idle, `obs_ui_prefs.json`).
  - 60:30:10 Obsidian UI (`0 blur`, `0 emoji`, offline `Sarabun` TH/EN, 5 tabs: `Overview`, `Video Smoothness` with live 60s Canvas 2D graph, `Audio 4-Bus` with inline Sync Offset & Offloaded VoiceFX, `Bridge & Deck`, `Diagnostics` with Firewall PowerShell copy & `.txt` export).
  - Upgraded pure-C-ABI `obs_source_properties` (OBS 30–34+): ports in `bus_preset`, dynamic `custom_port` visibility, `jitter_ms` slider with ` ms` suffix, tooltips, and `OBS_TEXT_INFO` transport notes.
- **Repeatable Matrix Benchmarks & README Gallery:**
  - Added `#[ignore]` `bench_encode_matrix`, `bench_decode_matrix`, `bench_udp_fec_burst`, and `scripts/bench-video-matrix.py` (`720p–4K × 30–120 fps` real results: `1440p120` H.264 `109.1 enc / 118.9 dec fps`, `4K30` H.264 `29.7 enc / 58.2 dec fps`, `4K60` honestly marked `HW-CAPPED` on Intel UHD).
  - Added 3 OBS plugin screenshots (`obs-plugin-overview.png`, `obs-plugin-video.png`, `obs-plugin-audio.png`) to `README.md` and `README.th.md`.

---

## `v3.3.0` — 2026-12-25 (UX/UI Usability Overhaul · Smart 6-Key Deck · High-Res 60fps Frame Pacing)

- **UX/UI Usability Overhaul (Desktop `index.html`, `glass.css`, `l10n.js`, `server.rs`):**
  - **Persistence & Safety:** Instant auto-save for all switches, dropdowns, and presets (including camera `Enable`, `Mirror`, and `Privacy blackout`), sticky `#dirtyBar` (`Save changes / Discard`) for text/numeric inputs + `beforeunload` warning, `can_undo` button state, and confirmation dialogs for `Revoke`, `Unpair`, and `Clear masks`.
  - **Onboarding & Navigation:** Global `TH | EN` toggle + `?` keyboard shortcuts dialog + skip link, Pre-Live 4-chip readiness bar, single stateful Mic toggle (`#micToggleBtn`), self-IP copy/rescan/install hint in Wizard Step 1, neutral `192.168.1.50` placeholders + `checkNotSelfIp()`, Wizard Step 5 skip + 120s QR countdown.
  - **Mixer, Screen & Camera Polish:** Mic card above fold on `1280×800`, Profile rename/delete, slider active fill + 100% unity tick + double-click reset + `%` suffixes, per-app search/`Running apps only`/stale `.exe` removal (`POST /api/app_remove`), `WIDTH_TO_P` fixing `Up to 1080p`, always-visible `#drawTools` + window refresh + sparkline axis + capture timestamp, camera disabled preview when hidden/off, Settings search bar + `running_exes` datalist + 1-click recommended settings.
  - **Clean Bilingual Dictionary:** Cleaned `l10n.js` (`485` unique keys, `0` duplicates, `0` missing HTML/JS keys) and fixed Deck RBAC (`set_bus_muted` checks `mixer` for Game/Chat/Music and `audio` for Mic), `mic_selected` status on Mobile Deck, `Cam Off` idle state, and desktop-only `.ico-sm`/`.ico-xs` classes so mobile touch targets stay `≥44px`.
- **Smart 6-Key Mobile Deck (`deck.rs`, `deck.html`):**
  - Replaced 12 duplicate opposite buttons with `schema: 2` Smart Deck: Page 1 **`Controls`** (6 keys: `Mic Toggle`, `Cam Privacy`, `Save Replay`, `Record`, `BRB Scene`, `Go Live` — `3×2` `fit-6` on portrait & landscape with zero clipping) and Page 2 **`Presets`** (4 keys: `Gaming`, `Chatting`, `Mute Game`, `Stop Share`).
  - Distinct icons across all 10 keys, clickable `Sender`/`OBS` status sheet with **Unpair / Sign out**, smart confirmations on `Record`/`Live`, throttled `70 ms` vertical faders with unity ticks + double-click reset, `Enter` submit on PIN/device name, and double-buzz error haptics.
- **High-Resolution 60fps Frame Pacing (`screen.rs`, `h264_mf.rs`):**
  - Replaced coarse `std::thread::sleep` with Windows `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` monotonic deadline pacing (`next_frame_at += frame_dur`).
  - Lowered `CODECAPI_AVEncCommonQualityVsSpeed` from `65` → `40` to cut iGPU encode time.

---

## `v3.2.2` — 2026-12-24 (Repository Cleanup · Dead Routes Removed · Lean Source & Binary)

- **Repository Cleanup (381 → 130 tracked files):** Untracked `.agents/` and `skills-lock.json` (added to `.gitignore`), removed unbuilt `components/moonlight/` reference copy (preserving `LICENSE-Moonlight.txt`), removed legacy `components/pulselink/assets/`, removed unused `ui/{lune.svg, mark.svg, i18n/th.json, i18n/en.json}`, removed `scripts/fetch-moonlight-dependency.ps1`, and updated `scripts/package-source.py` to exclude AI tooling and include `README.th.md`, `CHANGELOG.md`, `LICENSE`, and `design-system`.
- **Smaller Sender Binary:** Removed dead embedded assets and HTTP routes (`/lune.svg`, `/mark.svg`, `/i18n/th.json`, `/i18n/en.json`) from `server.rs`.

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
