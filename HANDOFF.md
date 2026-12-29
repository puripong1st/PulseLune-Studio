# PulseLune Studio · จุดเริ่มสำหรับ AI ผู้รับช่วง

**ล่าสุด 2026-12-29** [3.34](docs/phases/3.34-production-dual-pc-hardening.md) **เผยแพร่ [`v4.1.7`](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.1.7) (Latest) แล้ว** (`ab94be2` / tag `v4.1.7`, 6 assets ตรวจ SHA-256 ตรง 100%) — Production Dual-PC Hardening ต่อยอดจาก `3.33`: แก้ **`Tools → PulseLune Settings` wrong-window focus bug** ที่พบใน OBS log `16-12-14.txt` (+ `launching` guard, `25 ms` accept wait, `GET /api/logs/export`), **`capture_deadline()` busy-spin**, **`PLKS` seq dedup + consume-once** (แก้ 1 loss ตัด ABR 8 รอบ), **`VKIND_PONG`**, **anti-spiral `adaptive_fec_k`**, **`EnqueueOutcome` post-socket-send accounting**, **`direct_hw` crop+ABR**, **`nvenc`/`h264_mf`/`cursor` alloc & leak fixes**, **Adaptive LAN UDP Benchmark `10..200 Mbps`** (ไม่มี 80 µs cap, congestion stop, bufferbloat, `reached_test_ceiling`, `validate_capacity_context`, `4 MB RCVBUF`, 64-bit `seen_bitmap`), **`win_rt::query_link_for_peer`** (Ethernet/Wi-Fi/VPN/Virtual/Location off) + **redact SSID**, **`GpuJitterFifo` jitter deviation + หยุด GOP KF flush + KF wait `>=80 ms`**, **persistent rotating `BufWriter` logs (`3×4 MB`, `lost_log_records`, emit-time `unix_ms`/`mono_ms`/`log_seq`, sub-ms `p50/p95/p99`, redaction)** + **5 export endpoints incl. pure-Rust `.zip`**, **`audio.rs` `SILENT` phase + `BUS_RETURN` peer check/QoS/`Option<u32>` + `ClockDriftAsrc` f32**, **สำรองและปรับ OBS Profile `Untitled` `120 → 60 FPS`** (`dist/backups/phase-3.34-obs/basic.ini.pre334`) · ผ่าน **`177 tests` (`0 warnings`: `8 DSP + 45 OBS + 13 proto + 111 Sender`)**, Inno `6.7.3` **`5.625 s`**, **`libobs 33.0.3` 4/4 `v4.1.7` `Clean shutdown`**, **`test-stream-smoothness.py --ui --logs` PASS** (`js_errors: []`, `packets: 1476`), live **`/api/net/metrics` + `/api/logs/audio` + `/api/logs/bundle` (`PK\x03\x04`)** · Setup `02bd2d917d...` · รายงาน: [2026-12-29-v4.1.7-chatgpt-handoff.md](docs/reports/2026-12-29-v4.1.7-chatgpt-handoff.md) · ค้าง: UAC ติดตั้ง `v4.1.7` ทั้ง 2 เครื่อง (`pulselune-obs.dll` เดิม `v4.1.6`, Gaming PC `192.168.1.39` `v4.1.5`) + ทดสอบเกม 15 นาทีจริง + Flash/Beep A/V sync

**ก่อนหน้า 2026-12-29** [3.33](docs/phases/3.33-obs-tools-panel-launch-fix.md) **`v4.1.6` (local — ยังไม่ commit/release)** — แก้ `Tools → PulseLune Settings` เปิดไม่ขึ้นใน OBS (พบ `obs64.exe` ตั้ง `~ RUNASADMIN` + ไม่มี log/fallback): เพิ่ม `log_info`/`log_warn` ใน `lib.rs` และ `tools_panel.rs`, แก้ signature `ObsFrontendAddToolsMenuItemFn`, เพิ่ม `html_served` + `IsWindowVisible`/`IsIconic` guard, ย้ายการเปิด browser ออกนอก OBS UI thread, ถอด `CREATE_NO_WINDOW` กับ GUI browser, เพิ่ม fallback Edge → Chrome → `ShellExecuteW("open", url)` (รองรับ elevated stub exit 0) · ผ่าน **174 tests (`0 warnings`)**, Inno `6.7.3` (`5.094 s`), **ล้างโฟลเดอร์ `C:\ProgramData\obs-studio\plugins\pulselune-obs\` และติดตั้ง `pulselune-obs.dll` `v4.1.6` ใหม่สะอาดแล้ว** (`a59fdcf4...`, `MATCH=True`, ลบ `.bak` 4 ไฟล์, สำรอง `v4.1.5` ที่ `dist/backups/phase-3.33-pre/`, **ไม่แตะ** `pulselink-obs.dll` `F24220DA...`), `libobs 33.0.3` **4/4 `v4.1.6` `Clean shutdown`** · ค้าง: ผู้ใช้เปิด OBS กด `Tools → PulseLune Settings` เพื่อยืนยันผลจริง (หากไม่ขึ้นให้นำบรรทัด `[PulseLune]` จาก OBS log มาวิเคราะห์ต่อ) และพบรายการถอนติดตั้งเก่า `PulseLune Studio 3.4.3` (HKCU) ค้างแยกจาก `4.1.5` (HKLM)

**ก่อนหน้า 2026-12-29** [3.32](docs/phases/3.32-wifi-pacing-and-pli-freeze-fix.md) **เผยแพร่ [`v4.1.5`](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.1.5) (Latest) แล้ว** (`2780bf6` / tag `v4.1.5`, 6 assets ตรวจ SHA-256 ตรงครบ) + **อัปเดตปลั๊กอิน OBS ในเครื่องเป็น `v4.1.5` แล้ว (`d9a9c241...`, สำรอง `.pre415.bak`, `libobs 33.0.3` 4/4 `Clean shutdown`)** — P0 Network Optimization ครบ 10 ข้อ (`PLKS` 64 B feedback, `VKIND_PING`, Smart ABR ฟื้น `3–5 s`, Wi-Fi P-frame pacing `n>8`, Adaptive FEC `k=4/6/8/16`, ไม่ล้าง `DecodeQueue` บน `expire_stale`/`take_pli`, `net_bench.rs` + `control_bridge`, `iphlpapi` fallback `685 Mbps`, Network Dashboard `#netDashPanel` + `<canvas>` 60s) · ผ่าน **173 tests (0 warnings)**, Inno `6.7.3` `6.516 s` (0 warnings), `test-stream-smoothness.py --ui --logs` PASS (`idle 0.0% CPU`) · รายงาน ChatGPT: [2026-12-29-v4.1.5-chatgpt-handoff.md](docs/reports/2026-12-29-v4.1.5-chatgpt-handoff.md) · ค้าง: อัปเดตเครื่องเกม (`192.168.1.39`) เป็น `v4.1.5` + ทดสอบเกม 15 นาทีสองเครื่องจริง (ปิด `RustDesk` ชั่วคราวตอนวัด)

**ก่อนหน้า 2026-12-29** [3.31](docs/phases/3.31-release-4.1.4-and-setup-guides.md) **เผยแพร่ [`v4.1.4`](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.1.4) (Latest) แล้ว** (tag `v4.1.4` / `4e4a1e8`, 6 assets ตรวจ SHA-256 ตรงครบ) — รวม [3.29](docs/phases/3.29-wizard-step-reset-fix.md) Wizard fix + [3.30](docs/phases/3.30-dxgi-cadence-and-120fps-telemetry.md) DXGI 120 FPS cadence/telemetry/HEVC probe + คู่มือไทยแยกเครื่องพร้อมภาพ 20 ภาพ ([docs/guides/README.md](docs/guides/README.md)) · ผ่าน 167 tests, `libobs 33.0.3` 4/4 `v4.1.4`, `test-stream-smoothness.py --ui --logs` PASS (`idle 0.0% CPU`) · **ติดตั้ง OBS DLL `v4.1.4` ในเครื่องนี้แล้ว (`e5ff1c75...`, สำรอง `.pre414.bak`, `libobs 33.0.3` 4/4 `Clean shutdown`)** · ค้าง: อัปเดตเครื่องเกม (`192.168.1.39`) + ทดสอบเกม 15 นาทีสองเครื่องจริง


## [สถานะล่าสุด 3.27](docs/phases/3.27-alt-tab-flicker-and-audio-latency-fix.md)
2026-12-29 `v4.1.2` แก้ 4 อาการจริงจากเครื่องเกมและ Deck: (1) แก้จอกระพริบตอนพับจอไปจอ 2 ใน `screen.rs` (`last_gpu_valid` + `last_cursor_drawn` + `should_emit_cursor_only_frame` ไม่ส่งเฟรมค้างเก่า), (2) ลดภาระเครื่องเกมและ GPU (`0-copy` เมื่อเมาส์ซ่อน, `EnumWindows` `250→500 ms`, `enumerate_audio_apps` `1500→3500 ms`, `/api/meters` `45→150 ms` overview / `45→80 ms` audio / `100→250 ms` อื่น ๆ), (3) ลดดีเลย์เสียงใน `audio.rs` (process loopback buffer `20→10 ms` พร้อม fallback `20 ms`, `PerAppRouted` drain สูงสุด `4` เฟรม, รายงาน error `IncludePid`), (4) แก้แชท Twitch บน Deck (`deck.html` / `index.html`: แปลง username / `twitch.tv/<user>` / `/popout/` / `/embed/`, เปลี่ยน `referrerpolicy="strict-origin-when-cross-origin"`, และการ์ด `#chatLanNotice` เปิด Popout/บนคอมสตรีมเมื่อเปิดผ่าน `http://<LAN-IP>`). ผ่านในเครื่อง (`check_ui_v410.py` PASS, `TWITCH_URL_TESTS_OK`, `cargo test --workspace --offline` 161 passed / 0 failed / 4 ignored / 0 warnings, Inno `6.7.3` `6.094 s`, `libobs 33.0.3` 4/4 `v4.1.2` `Clean shutdown`). Setup SHA-256 `ca4a7c48f4fabbd5b6e6ab177d30b5980808c8d3bdbcc9fda85ff8e563433956`, Sender `a2058034cd757624447fe8b2eb3c0d84171c3e53c1875ac62f63d8de99e74bea`, OBS DLL `56ad72b12ebf401a11e85230fac4da2a64e7f8f7d41ff9d45ec21495d65590ca`. กำลัง commit/tag/publish Release `v4.1.2`; OBS DLL ในเครื่องยังเป็น `v4.1.1` (`e7826932...`). ข้อจำกัด: รอทดสอบจริงบน RTX 3060 สองเครื่อง.

## [ประวัติ 3.26](docs/phases/3.26-obs-panel-snappiness.md)
2026-12-29 `v4.1.1` เร่งความเร็วและความลื่นหน้าต่างปลั๊กอิน OBS (`Tools → PulseLune Settings`): ย้าย `inspect_obs_scene_health()` ไป refresh async (cache 4s, `/api/state` ไม่บล็อก Qt UI thread แล้ว), เพิ่ม HTTP/1.1 `keep-alive` + `TCP_NODELAY` + `Cache-Control: private, max-age=86400, immutable` บน static fonts/icons, แคช `cached_obs_link_type()` 30s, ดึงหน้าต่างเดิมขึ้นหน้าสุดแทน spawn Edge ซ้ำ + lean Edge flags, และ diffed DOM ใน `tools_ui.html`. ผ่านในเครื่อง (`pulselink-obs` 42 passed / 0 warnings, Inno `6.7.3` `3.485 s`, `libobs 33.0.3` 4/4 `v4.1.1`), **Released บน GitHub**, และ **ติดตั้ง DLL ฝั่ง OBS ในเครื่องผ่าน UAC แล้ว (`MATCH=True`)**. Setup SHA-256 `c2711f0ca6a895a5ba151d16d6d1764521da51ff69248a9c4750a55573b76736`, OBS DLL `e7826932ac8b6927c390f3ad094417c3520efe5dee8a61ae0e4b580a1333f572`.

## [ประวัติ 3.25](docs/phases/3.25-deck-editor-apps-and-chat.md)
2026-12-29 `v4.1.0` ยกระดับ PulseLune Deck ครบชุด: มือถือ 4 แท็บ (`PulseLune` | `มิกเซอร์` | `แอป` | `แชท` + `BRB`), Visual Deck Editor 3 คอลัมน์สไตล์ UR-DECK ใน Studio (Action Palette + live Phone Bezel Grid + Inspector & Stream Chat Manager + Export/Import JSON), ตัวเปิดโปรแกรม/โฟลเดอร์/URL/System Macro แบบ native Win32 (`launcher.rs` + OBS Bridge `"launch_local"`, zero shell spawn, PC-owned allowlist, `apps` permission ปิดเป็นค่าเริ่มต้น), และรองรับ Schema 2→3. ผ่านในเครื่อง (`index.html`/`deck.html`/`tools_ui.html` JS+SVG OK, `cargo test` 0 failed / 0 warnings, Inno `6.7.3` `3.453 s`, `libobs 33.0.3` 4/4 `v4.1.0`, live E2E `js_errors: []`, `idle 0.0% CPU`). Setup SHA-256 `2df79b9bbe80a9c70cc9b7bb24e53a1760cd50e5fd4497832f85ef8492239603`. ข้อจำกัด: รอทดสอบมือถือจริง + ข้าม 2 เครื่องจริง + UAC อัปเดต DLL ในเครื่อง.

## [ประวัติ 3.24](docs/phases/3.24-obs-fps-sync-and-badge-fix.md)
2026-12-29 `v4.0.12` แก้ฝั่ง OBS `screen_zerocopy.rs` (`skip_output` จาก `!q.items.is_empty()` → `q.items.len() >= 3` กันตัด FPS เองครึ่งหนึ่งตอนแพ็กเก็ต Wi-Fi มาติดกัน), `tools_ui.html` (แยกป้าย `ช้า (SW)` ออกจาก `FPS ต่ำ` บน `HW GPU`, ล้าง `Failed to fetch` อัตโนมัติบน `#statusLine`). ผ่านในเครื่อง (`tools_ui.html` JS OK, `pulselink-obs` 41 passed, Inno `6.7.3` `3.422 s`, `libobs 33.0.3` 4/4 `v4.0.12`). Setup SHA-256 `1c8fc41e26ad9fba02f6d4036b12028b02923d15043b53a32e0f60a537d42f52`.

## [ประวัติ 3.23](docs/phases/3.23-gpu-cursor-compositor.md)
2026-12-29 `v4.0.11` คืนเมาส์ Cursor แบบ GPU zero-copy (`cursor.rs` — ดึง `GetFramePointerShape` ครบ `MONOCHROME`/`COLOR`/`MASKED_COLOR`, แคช `last_gpu_tex` ให้เมาส์ขยับลื่นแม้เดสก์ท็อปนิ่ง, HLSL quad 20 บรรทัด via `d3dcompiler_47.dll`, 0 deps ใหม่, CPU blend fallback). Released (`157 passed`, `libobs 33.0.3` 4/4, live E2E `gpu_path=true, idle 0.0% CPU`).

## [ประวัติ 3.22](docs/phases/3.22-anti-stall-wifi-pli-backoff.md)
2026-12-29 `v4.0.10` แก้กระตุกทุก 2–4 นาทีและ PLI/FEC storm: `WlanStreamingGuard` ปิด/คืน `wlan_intf_opcode_background_scan_enabled = 2`, OBS `screen_zerocopy.rs`+`lib.rs` เพิ่ม exponential PLI backoff (`350→700→1200 ms` Wi-Fi / `220→440→880 ms` LAN) + `stale_limit 320 ms` + ลบ PLI spam ระหว่างรอ IDR, Sender ลด Wi-Fi auto cap `28→18 Mbps` + ABR ไต่กลับช้า (`+0.05` / 6 clean windows) + dynamic keyframe pacing `75%` + PLI cooldown `500 ms` Wi-Fi + `vbvBufferSize` 1.5 เฟรม + แก้ false `over_budget`. Released & local OBS DLL updated (`c6ef147f...`).

## [ประวัติ 3.21](docs/phases/3.21-nvenc-direct-and-stable-fps.md)
2026-12-29 `v4.0.9` เพิ่ม Direct NVENC backend (`nvenc.rs`, dynamic load `nvEncodeAPI64.dll` ไม่ผ่าน MF/GRL เพื่อเลี่ยง `0xC00D715F` บน RTX 3060; ยืนยันบน RTX 3060 จริง `encoder_backend: "nvenc_d3d11", gpu_path: true, 60fps 59.7–60.6, enc 1.86–1.93 ms`).

## [ประวัติ 3.20](docs/phases/3.20-gpu-recovery.md)
2026-12-29 `v4.0.8` ผ่านชุดทดสอบในเครื่องครบ (**154 passed, 0 failed, 0 warnings**), `scripts/build.ps1` + Inno `6.7.3` (`Setup` SHA-256 `68d2ad0c541b880005f8ac8c004d13b96167074b59fa053e9cfd8aa2170ab5e4`), `libobs 33.0.3` **4/4** (`v4.0.8`, `Clean shutdown`), `test-stream-smoothness.py --preview --ui --logs --check-update` PASS (`gpu_path: true`, `js_errors: []`), `/api/ui/lifecycle` SSE quit PASS (`EXIT_RC=0`). เผยแพร่ GitHub Release `v4.0.8` และอัปเดต DLL OBS ในเครื่องผ่าน UAC แล้ว (ผล RTX 3060 จริงพบ `0xC00D715F` → ต่อยอดในเฟส `3.21`)

## [ประวัติ 3.19](docs/phases/3.19-sender-diagnostics.md)
2026-12-29 เผยแพร่ [v4.0.7](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.0.7) แล้วที่ 58f5154 ตรวจ GitHub SHA256 ทั้ง 6 ไฟล์ตรงและ tag ตรง. Setup b21eb9259dd222c2cc901ae86391a11d47c29485465ecd2b2a1dcafc3f2b0627. หลังปล่อยทันที Sender เห็น 4.0.6 ชั่วคราว ต่อมา API latest เห็น 4.0.7 และทดสอบ Sender 4.0.6 จาก Release ที่ยืนยัน hash ในโปรไฟล์แยกได้ state available 4.0.7 (dist/validation/phase-3.19-from406.txt). ไม่ติดตั้งจริง. ขั้นต่อไปเล่นเกม 1080p60 สองเครื่องและส่งออก Logs พร้อม OBS Stats ช่วงมีอาการ. ย้อนด้วย v4.0.6

### ผลก่อนเผยแพร่
2026-12-29 3.19 ผ่านในเครื่อง 4.0.7 · cargo 146 ผ่าน ข้าม 4, Inno 6.7.3, python scripts/test-obs.py 4/4 clean shutdown, python scripts/test-stream-smoothness.py --preview --ui --logs --check-update ซ้ำผ่าน Edge ดาวน์โหลด JSONL จาก loopback จริง 4026 packets 4 samples ไม่พบ IP หรือ token ใน fixture. ครั้งแรก timeout ไม่ยืนยันสาเหตุ. หลังทดสอบ idle 3.014s CPU 0% WS 162.5MiB รวมผลเปิด encoder แล้ว ไม่เทียบกับ idle เริ่มใหม่. หลักฐาน dist/validation/phase-3.19-{tests,build,smoke,live2}.txt. ยังไม่ยืนยันสองเครื่อง/ไลฟ์จริง. ย้อนด้วย 4.0.6. ขั้นต่อไปตรวจ Release และเก็บไฟล์จากเกมจริง

## [ประวัติ 3.18](docs/phases/3.18-frame-pacing.md)
2026-12-29 เฟส 3.18 · 4.0.6 ทดสอบในเครื่องแล้ว ยังไม่ release หรือติดตั้ง. ปรับ OBS จริง basic.ini OutputCX/CY 1920/1080 RescaleFilter 0 RescaleRes 1920x1080 และ streamEncoder.json TU7 คง CBR 6000 keyint 2 B0 อ่านกลับผ่าน. ย้อนโดยปิด OBS คืนเฉพาะ video และ streamEncoder ตาม dist/backups/phase-3.18-obs/original.json. python scripts/test-obs.py 4/4 clean shutdown และ python scripts/test-stream-smoothness.py --preview --ui ผ่าน 3 แหล่ง js_errors ว่าง idle 3s 0.1301% CPU WS 33.51 MiB. เก็บ log และ mkv ใน dist/validation/obs-qa-yj978uht ลบเฉพาะสำเนา bin/core/data. ผลจำลอง 24s ไม่ยืนยัน Twitch หรือสองเครื่อง ต้องติดตั้ง 4.0.6 ทั้งคู่ ทดสอบ 1080p60 15 นาทีแยก Moonlight และ PulseLune แล้วตรวจ OBS Stats, เน็ต, เกม p99 และ A/V. source.zip เป็น snapshot ตอน build ก่อนบันทึกผลสุดท้าย

## ประวัติ · 2026-12-28 · เฟส 3.17 · `v4.0.5` ผ่านในเครื่อง / ยังไม่ release
- รวมงานแก้กระตุกครบทั้งสองฝั่งจาก `v4.0.3` (แก้ RTX 3060 NVENC JPEG fallback — ผู้ใช้ยืนยันดีขึ้น/หลุดจาก CPU JPEG แล้ว), `v4.0.4` (Async HW Encode Pipeline + pre-poll + Wi-Fi bitrate `13.2–28 Mbps` + VBV 4 เฟรม + ABR recovery `+0.10`), และ `v4.0.5` (port จากโค้ดจริง `moonlight-obs-main`: **`GpuJitterFifo`** 60-sample p95 / slew `+0.5/-0.2 ms` / `2–20 ms` / reserve ทุก slot, **`D3D11_QUERY_EVENT` prime+poll fence + `Deferred` harvest + `last_crop` cache**, **redundant `VideoProcessorBlt` throttle** สำหรับ `>= 90 fps`, RX queue threshold `6`)
- ตรวจจริง `v4.0.5`: JS `node --check` `PASS`, Rust **142 passed** (`DSP 8 / OBS 38 / proto 12 / Sender 84`, `0 failed`, `4 ignored`, `0 warnings`, `--locked`), build + Inno Setup `6.7.3` `BUILD_RC=0` (`0 warnings`, `13.297 s`), `libobs 33.0.3` `OBS_SMOKE_RC=0` (`v4.0.5`, 4/4, `Clean shutdown`), live E2E/preview/UI/update check `LIVE_E2E_RC=0` (`js_errors=[]`, inner 3s idle `0.0324% CPU / 32.56 MiB WS`), idle 5.03 s `0.1942% CPU / 21.52 MiB WS / 5.08 MiB private / 0 writes`
- ตัวติดตั้ง local: `dist/PulseLune-Studio-4.0.5-Setup.exe` (`6e0850c05c03344c5ff56277df7c708435208ce0da1962b45e16597e832897ee`); manifest ล่าสุดที่ `dist/stage/SHA256SUMS.txt`; รายละเอียดใน [เฟส 3.17](docs/phases/3.17-moonlight-jitter-fifo-and-gpu-fence.md) และ [เฟส 3.16](docs/phases/3.16-async-pipeline-and-wifi-bitrate-tuning.md); rollback ที่ `dist/backups/phase-3.17-start/`
- ขั้นต่อไป: ปิด OBS แล้วติดตั้ง `dist/PulseLune-Studio-4.0.5-Setup.exe` ทั้งเครื่องเกม (`192.168.1.39`, RTX 3060) และเครื่องสตรีม (`192.168.1.41`), ซ่อน `Moonlight Source` ที่เปิดซ้อนบน Wi-Fi และทดสอบเปรียบเทียบ FPS/Bitrate/ความลื่นจริง

## ประวัติเดิม · 2026-12-28 · เฟส 3.15 · `v4.0.3` ผ่านในเครื่อง / ยังไม่ release
- หลักฐานจากภาพผู้ใช้ `v4.0.2`: เครื่องเกม `192.168.1.39` (`NVIDIA GeForce RTX 3060`, `2 จอพร้อมใช้`) ตั้ง `ลื่นสุด (1080p·120fps)` แต่ส่งออกเป็น **`JPEG · 25.3–25.7 fps · 38.3–43.3 Mbps`** ขณะที่เครือข่ายปกติ (`95/100 · RTT 5.5 ms · Loss 0.0% · Bridge TCP 48286 OK`) และ `ตรวจ GPU` ขึ้น `H.264:OK · HEVC:OK` (จริง ๆ `detected_hw_mft=true` แต่ `benchmarked=false`) ส่วน OBS `192.168.1.41` รับ `JPEG SW CPU 20.7 fps / 17.74 ms / PLI=0 / Drop=0`
- แก้ใน `v4.0.3`:
  - `h264_mf.rs`: รองรับ `MFT_ENUM_FLAG_SYNCMFT` เพิ่มจาก async, ลอง `d3d11=true` ข้ามทุก candidate ก่อนตก `d3d11=false`, activate MFT ใหม่ต่อรอบ `[(true,true),(false,true),(false,false)]`, fallback ลบ level/profile/color attrs และดึง NV12 จาก `GetInputAvailableType(0, i)`, เก็บ error 3 รายการแรก และแก้ `probe_and_benchmark_h264()` ทดสอบ D3D11 zero-copy texture ก่อนเมื่อ `d3d_bound == true`
  - `ui/index.html`: เพิ่ม `#hwFallbackNote` แสดง `sc.hw_fallback_reason`, แก้ `hwProbeSummary` แสดง `FAIL(<probe_error>)` / `DETECTED` แทน `OK` เทียม, จัดรูปแบบ FPS `.toFixed(1)`, อัปเดต string `v4.0.1 → v4.0.3`
  - `tools_ui.html`: แก้ `paceBadge` ให้แสดงสีแดง `ช้า (SW)` / `Slow (SW)` เมื่อเป็น `JPEG` หรือ `!v.is_hw_decoder` หรือ `v.fps < 28`
- ตรวจจริง `v4.0.3` (Intel UHD ขณะ `obs64.exe` PID `5000` ยังเปิดอยู่, `3D 53–60% / CPU 41%`): JS `node --check` `PASS`, Rust **140 passed** (`DSP 8 / OBS 36 / proto 12 / Sender 84`, `0 failed`, `4 ignored`, `0 warnings`, `--locked`), `hw_h264_probe_runs_without_panic` `openable=true, ms=Some(0.1), bytes=Some(202), err=None`, FEC `32/32 ok:true`, Decode HW `4/4 is_hw:true, errs=0, drain=0`, `1080p30` `31.0 fps PASS` / `1080p60` `39.1 fps` (Dec `103.9 fps`) / `1080p90` `38.2 fps` / `1080p120` `35.2 fps` (contention สูงกว่ารอบ `v4.0.2`), build + Inno Setup `6.7.3` `BUILD_RC=0` (`0 warnings`, `17.766 s`), `libobs 33.0.3` `OBS_SMOKE_RC=0` (`v4.0.3`, 4/4, `Clean shutdown`), live E2E/preview/UI/update check `LIVE_E2E_RC=0` (`js_errors=[]`), idle 5.03 s `0.3105% CPU / 21.48 MiB WS / 5.07 MiB private / 0 writes`
- ตัวติดตั้ง local: `dist/PulseLune-Studio-4.0.3-Setup.exe` (`98e57ced38e45bd58d8f5fd15ae9c5851d935b6a102c186d77dba43ed406a2ce`); manifest ล่าสุดที่ `dist/stage/SHA256SUMS.txt`; รายละเอียดใน [เฟส 3.15](docs/phases/3.15-nvenc-rtx3060-jpeg-fallback-fix.md); rollback ที่ `dist/backups/phase-3.15-start/`
- ขั้นต่อไป: ปิด OBS แล้วติดตั้ง `dist/PulseLune-Studio-4.0.3-Setup.exe` ทั้งเครื่องเกม (`192.168.1.39`, RTX 3060) และเครื่องสตรีม (`192.168.1.41`); หากยังตก `JPEG` ให้เก็บข้อความ **`HW Fallback:`** บนแท็บหน้าจอและ **`H.264:FAIL(...)`** ใต้ `ตั้งค่า → ตรวจ GPU → รายละเอียดเชิงเทคนิค`; แนะนำปิด `Moonlight Source` ซ้ำซ้อนบน Wi-Fi และตรวจ [สองเครื่อง](docs/two-pc-checklist.md) 15 นาที

## ประวัติเดิม · 2026-12-28 · เฟส 3.14 · `v4.0.2` ผ่านในเครื่อง / ยังไม่ release
- แก้อาการ FPS ตัน ~30 FPS ใน `v4.0.1` (`h264_mf.rs`, `screen.rs`, `video_decoder.rs`): ขยาย `MAX_INPUT_TOKENS = 8`, ทน transient unfed ได้ 3 ครั้ง (`classify_submission`), เพิ่ม cold-start `120 ms` + steady-state wait (`should_exit_submit_wait`), เพิ่ม `HW_FALLBACK_REASON` ใน `screen::status()`, แยก `is_capture_device_error`, `select_hw_codec` ให้ HEVC fail ตกไป HW H.264, `update_encoder_bitrate` cooldown 4s กัน reopen storm, `d3d_bound == false` ไป sysmem HW H.264 ไม่ตก CPU JPEG, deadline-based UDP pacing `<= frame_dur / 3` และแก้ OBS decoder priming tokens (`8`)
- หลักฐานสดก่อนแก้ (`192.168.1.41` OBS `33.0.3` ↔ `192.168.1.39:48380` `v4.0.1` wifi): Wi-Fi RX `70–100.31 Mbps` (`7,194–10,164 UDP pkt/s`), `obs64` CPU `181.3%–193.7%`, GPU VideoDecode `15.3%` — พิสูจน์ว่าหลุดจาก HW H.264/HEVC ลง CPU JPEG (~30 FPS)
- ตรวจจริง `v4.0.2`: Rust **140 passed** (`DSP 8 / OBS 36 / proto 12 / Sender 84`, `0 failed`, `4 ignored`, `0 warnings`, `--locked`), build + Inno Setup `6.7.3` (`5.828 s`, `0 warnings`), `libobs 33.0.3` โหลด `v4.0.2` ผ่าน 4/4 + `Clean shutdown`, live E2E/preview/UI/migration/identity/update check **`LIVE_E2E_RC=0`** (`js_errors=[]`), idle 5.03 s **`0.0583% CPU` / `21.27 MiB WS` / `4.87 MiB private` / `0 writes`**
- Benchmark `1080p` บน Intel UHD ขณะ `obs64.exe` ยังรันอยู่: FEC `32/32 ok:true` · `1080p30` Enc `30.2 fps` (`90/90`) / Dec HW `73.8 fps` (`PASS`) · `1080p60` Enc `54.8 fps` (`86/90`, p50 `4.45 ms`) / Dec HW `149.3 fps` (`PASS`) · `1080p90` Enc `80.5 fps` (`115/120`, p50 `6.07 ms`) / Dec HW `126.6 fps` (`PASS`) · `1080p120` Enc `89.0 fps` (`113/120`, p50 `7.07 ms`) / Dec HW `142.9 fps` (`PASS`, `errs=0, drain=0`)
- ตัวติดตั้ง local: `dist/PulseLune-Studio-4.0.2-Setup.exe` (SHA-256 `8cd3b97b6ed792fb392c2990ab45e5c010baabeb3827e3b6dbf6f82e626f916f`); manifest ล่าสุดที่ `dist/stage/SHA256SUMS.txt`; รายละเอียดใน [เฟส 3.14](docs/phases/3.14-fps-cap-and-hw-encoder-fix.md); rollback ที่ `dist/backups/phase-3.14-start/`
- ขั้นต่อไป: ปิด OBS แล้วติดตั้ง `dist/PulseLune-Studio-4.0.2-Setup.exe` ทั้งเครื่องเกม (`192.168.1.39`) และเครื่องสตรีม (`192.168.1.41`) พร้อมปิด `Moonlight Source` ซ้ำซ้อนตอนทดสอบบน Wi-Fi แล้วตรวจ [สองเครื่อง](docs/two-pc-checklist.md) 15 นาที

## ประวัติเดิม · 2026-12-28 · เฟส 3.13 · 4.0.1 ผ่านในเครื่อง / ยังไม่ release
- แก้พอร์ตชน PulseLink (HTTP ใหม่ 48380), identity guard, preview 3.12 ที่ยังไม่อยู่ใน installer, คิวภาพ/เสียง, OBS fallback/Return callback และ adaptive bitrate ceiling พร้อมสวิตช์/เหตุผล
- แก้ updater ทั้ง Sender/OBS รวม API asset filename, checksum/HTTP, helper environment, busy/ROLE/firewall และ atomic DLL replacement/verified rollback
- ตรวจจริง: Rust 135 passed / 0 failed / ignored 4 / 0 warnings; release + Inno 6.7.3 ผ่าน; libobs 33.0.3 โหลด plugin v4.0.1 ผ่าน 4/4; live binary preview display/region/window + Wizard/Screen UI ผ่าน, JS errors [] และ persistence/migration ผ่าน
- ตัวติดตั้ง local: `dist/PulseLune-Studio-4.0.1-Setup.exe`; source archive และ SHA256SUMS อยู่ใน dist/stage ตาม [ผลเฟส 3.13](docs/phases/3.13-stream-smoothness-audit.md) ตรวจ manifest ล่าสุดก่อนส่ง ไม่ใช้ hash v4.0.0
- เครื่องเกมออนไลน์: อ่าน v4.0.0, audio frame 10 ms, UDP diagnostic 15/15 ตอบ แต่ยังไม่ได้ติดตั้ง 4.0.1 และ WinRM/SMB ปิด จึงยังไม่มีผล game p99/video latency/A-V 15 นาทีของแพตช์ใหม่
- Live updater check ตอบ up_to_date จาก current v4.0.1 / latest v4.0.0 ถูกต้อง ยังไม่ publish จึงยังไม่มี 4.0.1 ผ่าน online updater; actual UAC/installed upgrade ยังไม่ทดสอบ
- ฮาร์ดแวร์ทดสอบฝั่งสตรีม: i5-12500H / Intel UHD driver 30.0.101.1660 / RAM ~8 GB / Windows 26200 ไม่อ้างผลฮาร์ดแวร์เครื่องเกมหรือ CPU gains จาก idle 5 วินาที
- รักษางาน 3.12 ที่ค้างอยู่ ไม่มี commit/push/tag ไม่แก้ original projects, installed OBS/scenes หรือ user settings; rollback snapshot รวม source และ binaries เดิมที่ `dist/backups/phase-3.13-start/`
- ขั้นต่อไป: ติดตั้ง 4.0.1 ทั้ง Sender/OBS ด้วยบทบาทของแต่ละเครื่อง แล้วตรวจ [สองเครื่อง](docs/two-pc-checklist.md) บน LAN 1080p60 15 นาที ตามเป้า game p99 +ไม่เกิน5%, video p95 <=100ms, A/V <=40ms
## ประวัติเดิม · 2026-12-25 · **เฟส `3.12`** (แก้ปุ่มดูตัวอย่างหน้าจอจอดำ / พิกัด Privacy Mask & Crop / ตัวอย่างกล้องค้าง)

- **สาเหตุจริงที่ตรวจพบ:**
  1. `Capture::frame()` ใน `screen.rs` ไม่ข้าม DXGI wake รอบแรก (`LastPresentTime == 0 && AccumulatedFrames == 0`) และไม่มี GDI fallback → `POST /api/screen/preview` คืนภาพ **ดำล้วน `(0, 0, 0)`** (`9,747 B`, `576,000` พิกเซลดำ) ทุกครั้ง
  2. UI `#sourceDrawCanvas` บันทึกพิกัด `960 px` ลงพิกัดจอจริง `1920 px+` ตรง ๆ (ผิดสเกล 2×), ส่ง `source_kind: "region"` ตอนดูตัวอย่างทำให้ครอปซ้อน/400, ใช้ค่า `state.config.screen` เก่าแทนค่าในฟอร์ม (`window`/`display`), กลืน error JSON, และ `loadDisplays()` ไม่เรียก `renderStatus(state)` ทำให้ `#start` ค้าง disabled
  3. `serve_mjpeg_preview()` ตอบ `HTTP 200` ค้างไม่รู้จบเมื่อปิดกล้องหรือไม่มีเว็บแคมในระบบ และ UI ไม่รอเฟรมแรก / ไม่กลับภาพตาม `mirror`
- **สิ่งที่แก้ไข (ไม่ bump version / ไม่ rebuild installer):**
  - `components/pulselink/crates/pulselink-studio/src/screen.rs`: ข้าม DXGI wake รอบแรก, เก็บ `last_source_size`, เพิ่ม `PreviewFrame` + `finalize_preview_bgra_to_jpeg()` + GDI fallback (`capture_preview_gdi_jpeg`) พร้อม RAII guards และ 2 unit tests
  - `components/pulselink/crates/pulselink-studio/src/server.rs`: เพิ่ม `send_with_headers()` ส่ง `X-PulseLune-Source-Width/Height` & `X-PulseLune-Preview-Backend`, คืน `409 Conflict` ทันทีเมื่อปิดกล้อง/privacy blackout/panic, ปิด MJPEG stream เมื่อมี `last_error` หลัง `1800 ms` และเพิ่ม unit test `cam_preview_returns_409_when_disabled`
  - `components/pulselink/ui/index.html` & `ui/l10n.js`: แก้ `#wizPreviewScreenBtn`, `#reqScreenPreviewBtn`, `loadDisplays()`, `loadWindowSources()`, 1:1 coordinate scaling บน `#sourceDrawCanvas`, `syncCamMirror()`, `togglePreview(on, reason)` และเพิ่มคำแปล EN 4 รายการ
  - Build & stage: `components/pulselink/target/release/PulseLuneSender.exe` → `dist/stage/sender/PulseLune-Sender.exe`
- **ผลตรวจจริง (`i5-12500H / Win11 Build 26200 / \\.\DISPLAY1 1920×1200`):**
  - Static UI: `vm.Script` PASS, `ids=371/371`, `l10nKeys=557/557`, `dups=[]`, `hasBlur=false`, `hasEmoji=false`
  - Unit tests: `cargo test --workspace --offline` **98/98 (`0` warnings)** (`8 DSP + 23 OBS + 12 proto + 55 Sender`)
  - Release build: `cargo build --release --locked -p pulselink-studio` **`0` warnings**
  - Live API & Pixel E2E: `1_DISPLAY` `200 image/jpeg` `53,382 B` (`960×600`, `hdr=1920×1200`, `dxgi`, `uniq64x40=511`, `160 ms`); `2_MASK` `px_masked_20_20=(8,11,18)`; `3_WINDOW(Antigravity.exe)` `200` `50,863 B` (`960×574`, `hdr=1920×1149`); `4_PANIC_BLOCK` `500`; `5_CAM_DISABLED` `409` (`12 ms`); `6_CAM_NO_HW` ปิดใน `1911 ms`; `CLEAN_QUIT_RC=0`
  - Headless Edge CDP: Wizard Step 2 + Screen Tab (`startDisabled=false`, `sampleColors=183`, `maxVal=255`) + Region Mode + Window Mode ผ่านครบ, `JS_ERRORS: []`
- **ข้อจำกัดที่โปร่งใส:** ไม่มีเว็บแคมจริงต่ออยู่ในเครื่องนี้ · ยังไม่ได้ rebuild `PulseLune-Studio-*-Setup.exe` / bump version / release · ดูรายละเอียดที่ [docs/phases/3.12-screen-camera-preview-fix.md](docs/phases/3.12-screen-camera-preview-fix.md)

---

## ประวัติเดิม · 2026-12-25 · **`v4.0.0`** (แก้เสียงไม่เข้า + หลอดเสียง/เฟดเดอร์เรียลไทม์แบบ PulseLink + Noise Gate ลากสด + UX/UI ตั้งค่าง่าย)

- **สิ่งที่แก้ไขหลัก (4 ด้าน):**
  1. **แก้เสียงไม่เข้า (`config.rs`, `main.rs`, `audio.rs`, `server.rs`):** ปรับ `in_standby` ให้หลอดและเสียงทำงานเมื่อ UI เปิด (`&& !state.is_ui_active()`), เพิ่ม `src.ip().is_loopback()` ใน desktop standby wake, เพิ่ม non-RAW `IAudioClient` fallback สำหรับไมค์ USB/virtual ที่ปฏิเสธ RAW mode, เพิ่ม **`POST /api/audio/unlock_privacy`** (`unlock_audio_privacy_to`) ปลดล็อก Strict Privacy / `private_audio_apps` / `AppRoute::Private` ได้ใน 1 คลิก และแสดง **`#ovAudioDiagBanner` + `#audioDiagBanner`** (พร้อม `last_error`) ชัดเจน
  2. **หลอดเสียง/เฟดเดอร์เรียลไทม์แบบ PulseLink (`server.rs`, `audio.rs`, `ui/index.html`, `ui/glass.css`):** เพิ่ม zero-lock stack-buffered **`GET /api/meters`** (`110 B`, ไม่เรียก `mark_ui_active()`), `65 ms` peak envelopes + Return `50 ms` timeout decay, **4-Bus Vertical Fader Console** + live OBS Return bar, GPU-composited `transform: scaleY()/scaleX()` (`45 ms` poll เฉพาะตอนดูแท็บ / `0 Hz` เมื่อซ่อน), ผ่อน `/api/state` เป็น `2000 ms`
  3. **Mic Noise Gate ลากสด (`ui/index.html`, `server.rs`, `config.rs`, `audio.rs`):** เพิ่ม **`#vadBar` + `#wizVadBar`** อิง pre-gate `mic_input_db` (`-60..0 dB`) พร้อมเส้น `-3 dB` hysteresis, peak-hold tick, 3 room presets, ปุ่ม `"วัดเสียงห้องอัตโนมัติ (2 วิ)"`, silent meter-only **`POST /api/mic_meter`**, zero-disk-I/O **`POST /api/mic/live`** (ไม่ทับ `voice_preset`), 3 voice cards, 1-click RNNoise card, 3 input mode pills, click-to-bind PTT Key (รวม Mouse4/5)
  4. **UX/UI ตั้งค่าง่าย (`ui/index.html`, `ui/glass.css`, `ui/l10n.js`, `tools_ui.html`):** Settings **1-Click Quick Presets**, สวิตช์ **โหมดขั้นสูง (Advanced Mode)** (`.adv-only`), per-app 4-segment route pills (`เกม | แชต | เพลง | ส่วนตัว`), `frame_ms = 5 ms (แนะนำ · หน่วงต่ำสุด)`, `tools_ui.html` zero-packet troubleshooting hint, `l10n.js` 191 unique keys (`0` dups, `0` emoji, `0` blur)
- **ผลตรวจจริง (`i5-12500H / 16 threads / Win11 Build 26200 / libobs 33.0.3`):**
  - Static UI: `node --check` PASS (`index.html`, `deck.html`, `tools_ui.html`), `L10N_KEYS=191 UNIQUE=191 DUPS=[]`, `INDEX_IDS=371 UNIQUE=371 DUPS=[]`, `ZERO_BLUR_OK`, `ZERO_EMOJI_OK`
  - Unit Tests: `cargo test --workspace --offline` **95/95 (`0` warnings)** (`8 DSP + 23 OBS + 12 proto + 52 Sender`, แก้ `Host: 127.0.0.1:{addr.port()}` ใน `api_meters_and_live_mic_and_unlock_privacy`)
  - Build & OBS: `scripts/build.ps1` + Inno Setup `6.7.3` **`0` warnings** · `libobs 33.0.3` **`[PulseLune] v4.0.0` PASS (4/4, `Clean shutdown`)**
  - Live Loopback E2E (isolated `LOCALAPPDATA`): `VERSION=4.0.0`, `FRAME_MS=5`, `GET /api/meters` `110 B` (`avg=0.492 ms / max=0.686 ms` warm keep-alive), `POST /api/mic_meter` `fl=256/0`, `POST /api/mic/live` (`-31.5 dB / +4.0 dB`, คง `voice_preset=broadcast`), `POST /api/audio/unlock_privacy` (`fl=128`, `testgame.exe → game`), **5 s idle `0.0000% CPU / 25.21 MB RAM`**, **`CLEAN_QUIT_RC=0`**; UDP `PLKH(0xFE) -> PLKP` ตอบครบทั้ง 5 พอร์ต `48300..48304` (หมายเหตุ: `48300` หลัง worker init เหลือ `9.1–9.8 ms`; `48302` รอ `290–500 ms` เพราะไม่มีไมค์ในระบบจึงติด `sleep(500 ms)` retry backoff)
  - Visual & Responsive UI (Headless Edge CDP): **`0` JS errors / `0` overflow** ครบ **7/7 ภาพ** (`1280×800` Wizard Step 3 + Overview Diagnostics + Audio Simple/Advanced + Settings Simple, `1024×768` Audio, `390×844` Mobile Audio)
- **SHA-256 (`dist/stage/SHA256SUMS.txt`):** Setup `a75a8a8cb6e7d5983e808c31c970430f156c93f05f2ac5a816bde17bdef48a1f`, Source `500e4e992d8419a249bc4748e7623aa50011cffa74d3d49f86917dcfd4a572a5`, Sender `5f2a12ca3ecf1ff083cde7685ac88e5e4e3c907bea51618f6431165c66687670`, OBS DLL `966752c11b517169b94a98270a451c59886c3574524d2afb46a7836eca81bca0`, Notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ข้อจำกัดที่โปร่งใส & หมายเหตุสำคัญสำหรับผู้ใช้:**
  - `settings.json` เดิมบนเครื่องผู้ใช้มี `private_new_apps: true`, `mic_device_id: ""`, และโปรไฟล์ `competitive` ตั้ง `push_to_talk (N)` — หลังอัปเดตให้กด `"ปลดล็อกให้เสียงเข้าทันที"`, เลือกไมค์, และเปลี่ยนโหมดไมค์เป็น `"จับเสียงพูด"`
  - ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`) พร้อมไมค์/กล้องจริงหลังติดตั้ง Admin ทั้งสองเครื่อง · ไบนารียัง unsigned · ดูรายละเอียดที่ [docs/phases/3.10-audio-fix-realtime-meters-and-ux.md](docs/phases/3.10-audio-fix-realtime-meters-and-ux.md)
- **เอกสาร & ภาพประกอบ (`3.11`, 2026-12-25):** อัปเกรด `README.md` (EN), `README.th.md` (TH), `CHANGELOG.md` (`v4.0.0/v3.5.0/v3.4.6/v3.4.5`), `assets/banner.svg`, `assets/social-preview.png`, และภาพหน้าจอชี้จุดเด่น **`v4.0.0` ครบ 26 ภาพ (13 EN + 13 TH)** + ตรวจลิงก์/รูป `28 imgs / 15 links / 0 errors` + อัปเดต GitHub About/20 SEO Topics/Release notes (ไม่สร้าง tag ใหม่) ดู [docs/phases/3.11-readme-visual-showcase-and-seo.md](docs/phases/3.11-readme-visual-showcase-and-seo.md)

---

## ประวัติเดิม · 2026-12-25 · **`v3.5.0`** (All-Pipeline Ultra Zero-Latency — Screen D3D11 Zero-Copy Custom Draw, Audio/Mic 5 ms MTU-Safe, Camera Drain, WLAN/qWave QoS)

- **ตรวจสอบครบ 6 ด้าน + Regression Audit (14 จุด) + แก้ 3 บั๊กจริงจาก benchmark/E2E สด:**
  1. **Screen Receiver (`d3d11_zerocopy.rs`, `screen_zerocopy.rs`, `video_decoder.rs`):** อัปเกรดเป็น **`OBS_SOURCE_CUSTOM_DRAW` + 8-slot `D3D11_RESOURCE_MISC_SHARED` `BGRA8` ring → `gs_texture_open_shared`**, แยก 3 เธรด (Net RX / Decode+VP / OBS Render), DXGI adapter LUID match, DXVA HEVC pre-probe, safe `GS_DYNAMIC` / `ASYNC_VIDEO` fallback
  2. **Screen Sender (`h264_mf.rs`, `screen.rs`):** GPU `source_rect` zero-copy สำหรับ Window/Region, transient non-cached `ID3D11VideoProcessorInputView` + `Flush()` (เร็วกว่า `CopyResource` **2×–8×** บน Intel UHD; ใช้ 3-slot `bgra_copy_ring` เฉพาะตอนมี privacy mask), คืน `if fed && produced`, `Drop` แบบ `FLUSH -> END_STREAMING` (แก้ QSV HEVC hang), `set_bitrate`, `CleanPoint`, `SO_SNDBUF=1MB`, smooth IDR pacing, `ABOVE_NORMAL`
  3. **Game Audio & Mic (`audio.rs`, `pulselink-dsp`, `pulselink-obs`):** ค่าเริ่มต้น **`frame_ms = 5` (`976 B` MTU-safe)**, **`VoiceFX` ก่อน `asrc`**, negative-feedback ASRC sign + boundary interp, `OnceLock<RnnModel>`, `AUDCLNT_STREAMOPTIONS_RAW` + `IAudioClient3`, MMCSS `"Pro Audio"` + `SO_RCVBUF=32KB`, drain-before-pop 64 pkts, RFC 3550 `jitter_us`, และ **แก้ `run_mic_engine` `sleep(120 ms)` → kernel `recv_from(120 ms)` ลด Mic RTT `120.861 → 0.155 ms` (`780×`)**
  4. **Camera & Server (`camera.rs`, `server.rs`, `obs_bridge.rs`, `pulselink-obs`):** `MF_LOW_LATENCY`, `NV12>YUY2`, `SO_SNDBUF/RCVBUF=128KB`, `try_lock` config snapshot, coalesced TCP write, non-blocking TCP JPEG drain + `50 ms` timeout + wakeable waits, `obs_bridge` `350/700 ms`
  5. **Network/WLAN/QoS (`pulselink-proto/src/win_rt.rs`, `lib.rs`):** `WlanStreamingGuard` (opcode `3`), `QosFlowGuard` (`qWave` DSCP Voice/AV), interleaved XOR-1 (`VSHARD_FLAG_INTERLEAVED`) + `MTU_1392`, `expire_stale`, empty-heartbeat PLI
- **ผลตรวจจริง:** `cargo test --workspace --offline` **94/94 (`0` warnings)** · JS/`l10n.js` PASS · `scripts/build.ps1` + Inno Setup 6.7.3 **`0` warnings** · `libobs 33.0.3` **`[PulseLune] v3.5.0` PASS (4/4)** · `32/32` Encode Matrix `0` hangs · `16/16` H.264 Decode Matrix **`is_hw=true, errs=0, drain_dropped=0`** (`1080p60 Dec 5.86 ms / 150.9 fps`, `1440p60 Enc 5.30 ms + Dec 9.16 ms`) · `UDP FEC 32/32 ok:true` · Live E2E: `VERSION=3.5.0`, `CONFIG_FRAME_MS=5`, `game=0.520 ms`, **`mic=0.155 ms`**, `IDLE=0.0781% CPU (16 threads) / 27.14 MB RAM`, `CLEAN_QUIT_RC=0`
- **SHA-256 (`dist/stage/SHA256SUMS.txt`):** Setup `0a8a402a0ac427642351c30b76ffc72299be22bf9e41b6610e3c0cfaf01c29ca`, Source `2a8d321e51950171d90208df724c3f1d170dcd2509d539669b9a54918328747d`, Sender `749de5f60b5c07a30213417f652a1d5c6a992bb443658a4a0d21c851630690a5`, OBS DLL `99a0da9a8c0e1185a82055bb544bae02ccd4b950e194ae675653c9f3161983ec`, Notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ข้อจำกัดที่โปร่งใส:** ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`) พร้อมไมค์/กล้องจริงหลังติดตั้ง Admin ทั้งสองเครื่อง · ดูรายละเอียดที่ [docs/phases/3.9-all-pipeline-ultra-zero-latency.md](docs/phases/3.9-all-pipeline-ultra-zero-latency.md)

---

## ประวัติเดิม · 2026-12-25 · **`v3.4.6`** (Moonlight-Grade Low-Latency Video Pipeline — Enc+Dec `1080p60 p50 = 9.77 ms`!)

- **สาเหตุจริงที่ภาพดีเลย์ 1–2 วินาที (เทียบกับ `moonlight-obs-main`):**
  1. **OBS Receiver:** `SO_RCVBUF = 4 MB` + `break` หลังเฟรมแรกใน thread เดียวกับ decode (ค้าง 1.0–3.3 s), **ไม่เรียก `obs_source_set_async_unbuffered(source, true)`** + `last_ts_ns += 1 ms` ratchet (ค้าง 100–950+ ms), Async MFT `decode_annexb_nv12` หยุดที่ output แรก (ค้าง FIFO 250–1,000+ ms), ขาด `CODECAPI_AVLowLatencyMode`, `flush()` ไม่ส่ง `START_OF_STREAM` ซ้ำ, single-drop PLI ถูกกลบ
  2. **Gaming PC Sender:** `submit_sample` ทิ้ง `METransformHaveOutput` เมื่อ `produced == true`, `need_input_tokens <= 4`, `45 ms` wait, `ICodecAPI` ตั้ง **หลัง** `SetOutputType`/`SetInputType`, `GOP = 120`, `QualityVsSpeed = 15`, `SO_SNDBUF = 2 MB` (UDP) + TCP `write_timeout = 1200 ms`, Wi-Fi bitrate สูงเกินจน AP bufferbloat (`obs_on_wifi` เริ่ม `false`)
  3. **Protocol:** `UdpVideoFecAssembler` in-flight `6 → 4`
- **ผลวัดจริง (`--release`, Intel UHD / `i5-12500H`):**
  - **`H.264 1080p60`:** Enc `p50` `7.47 →` **`3.21 ms` (−57%)** · Dec `p50` `7.63 →` **`6.56 ms` (`145.1 fps`, `0 errs`, `0 drain`)** · **รวม `p50 = 9.77 ms`**
  - **`H.264 1440p60`:** Enc `p50` `12.84 →` **`3.74 ms` (−71%)** · Dec `p50` **`9.74 ms` (`97.6 fps`, `0 errs`)**
  - **`H.264 4K30`:** Enc `p50` `21.22 →` **`5.59 ms` (−74%)** · Dec `p50` **`19.68 ms` (`45.6 fps`, `0 errs`)**
- **ผลตรวจ:** `cargo test --workspace --offline` **88/88 (`0` warnings)** · `scripts/build.ps1` + Inno Setup 6.7.3 **`0` warnings** · `libobs 33.0.3` **`[PulseLune] v3.4.6` PASS** · 16/16 H.264 decode matrix **`errs=0, drain_dropped=0, is_hw=true`**
- **SHA-256 (`dist/stage/SHA256SUMS.txt`):** Setup `29476550d68a93faf758dcd59b64b480322d6fe0ee773a951cddf9899e46828a`, Sender `b1a474d5bb867fc8c527a6389e81ba1d78d783816a1c903cf44e5b3c4cddaf25`, OBS DLL `39bf47bcf69b530ec7579f8556752a2068c988f528d6fa95fd1c2f960d0905bf`
- ดูรายละเอียดที่ [docs/phases/3.8-zero-lag-video-pipeline.md](docs/phases/3.8-zero-lag-video-pipeline.md)

---

## ประวัติเดิม · 2026-12-25 · **`v3.4.5`** (Full Connection & Firewall Fix — 4-Agent Audit + 88/88 Tests + Live E2E Verified)

- **สาเหตุจริงที่เชื่อมต่อไม่ได้ (ตรวจทั้งเครื่องจริง `192.168.1.41` และโค้ด):**
  1. เครือข่าย `true_home5G_0df 5` เป็น **`Public`** แต่กฎ Firewall เดิม (`PulseLune.iss` `v3.4.4`) เปิดเฉพาะ **`profile=private`** → บล็อก TCP `48286` และ UDP `48300–48304` ขาเข้า (ยืนยันสดด้วย `GET /api/net/health`: `any_public=True, has_public_rule=False, firewall_risk=True`)
  2. `ui/index.html` อ่าน `state.companion?.obs_connected` ซึ่งไม่มีใน `/api/state` → ป้าย `wizReachBadge` ติดค้าง `"ยังติดต่อไม่ได้"` ตลอดกาล
  3. `screen.rs::peer_authorized` ไม่ตรงกับ `server.rs::obs_stream_authorized` ในโหมด `auto` (คืน `HTTP 403` เงียบ ๆ), `screen::serve_slot_ex` ไม่มี TCP keepalive/same-peer takeover (คืน `409`), ภาพนิ่ง >1.8 s หลุด TCP fallback ผิดพลาด
  4. `control_bridge.rs` ตัดคำสั่งหาก clock skew >15 s (ยังไม่ส่ง `server_time_ms`), `resolve_obs_bridge_target` fallback เป็น `127.0.0.1`, `obs_bridge.rs` ลองเฉพาะ DNS แรก (`::1` ก่อน `127.0.0.1`), และ `handle_obs_status` ทิ้ง error เมื่อ `!paired`
  5. `telemetry.rs::ensure_sender_discovery()` ดักพอร์ตสุ่มแต่ไม่มี unicast reply, ขาด `SIO_UDP_CONNRESET`, `manual_ip` ไม่อัปเดต `DISCOVERED_SENDER_IP`, `probe_tcp_studio()` นับ `403` เป็น `OK`, และ **Moonlight duplicate audio check กลับขั้ว** (`Stereo=0`, `Disabled=3`)
- **สิ่งที่แก้ไขใน `v3.4.5`:** แก้ครบทั้ง 4 crate (`pulselink-proto`, `pulselink-studio`, `pulselink-obs`, `ui/`) และ `installer/PulseLune.iss` (กฎ Firewall `LocalSubnet` รองรับ `Private,Public` แยกชื่อ rule ชัด + `obs64.exe` UDP, แก้ `QueryNetworkOnce`, ปุ่ม `"ทดสอบการเชื่อมต่อ"` & `"คัดลอกคำสั่งแก้ไข Firewall"` ทั้งสองฝั่ง, multi-thread `tools_panel.rs`, clock-skew auto-resync, unified `obs_stream_authorized`)
- **ผลตรวจ:** JS/l10n PASS (`138` keys, `0` dups) · `cargo test --workspace --offline` **88/88 (`0` warnings)** · `scripts/build.ps1` + Inno Setup 6.7.3 **`0` warnings** · `libobs 33.0.3` **`[PulseLune] v3.4.5` PASS** · Live Loopback E2E **`PASS` (`CLEAN_QUIT_RC=0`, `PREFLIGHT_NET score=100`, `obs_connected=True`)**
- **SHA-256 (`dist/stage/SHA256SUMS.txt`):** Setup `0cf243901f25ef8264c737f4c74b8592eaf05f929237043edcc719e230c590ee`, Sender `dfe18d303da64f592e3fc732d9614af6c472e5c48ed8b5b45b200890c7899518`, OBS DLL `9e1860bedffefcb938155603e15538a50482f9e4ecfab09da0f076caddc2ce46`
- **ขั้นตอนถัดไป:** ปิด OBS แล้วรัน `dist/PulseLune-Studio-3.4.5-Setup.exe` (Admin) **ทั้งเครื่องสตรีม (`192.168.1.41`) และเครื่องเกม (`192.168.1.39`)**, กด `ลบ Source ซ้ำ` ใน OBS Tools, แล้วทดสอบเชื่อม 2 เครื่องจริง ดูรายละเอียดที่ [docs/phases/3.7-connection-reliability-and-firewall-fix.md](docs/phases/3.7-connection-reliability-and-firewall-fix.md)

---

## ประวัติเดิม · 2026-12-25 · **`v3.4.4`** (Installer Visual Layout & Clipping Fixes — 7/7 Screenshot Verified)

- **Installer (`installer/PulseLune.iss`):** แก้ `SummaryLabel` ทับ `AdvCheck` และข้อความ `All-in-One` ล้นขอบขวาด้วย `TBevel` + `EstimateWrappedLines` + `RelayoutRolePage` + `%n` line breaks, แก้ `"ต่อไป"` → `"ถัดไป"` และตั้งขนาด `NextStepsPage.MsgLabel` เต็มพื้นที่; ตรวจภาพหน้าจอจริง DPI-aware `780×599` ครบ **7/7 ภาพ** (รวมกรณีคำเตือน 4 บรรทัดเต็ม) ทั้ง TH/EN

---

## ประวัติเดิม · 2026-12-25 · **`v3.4.3`** (Hotfix: Installer `{app}` Init Error)

- **Installer (`installer/PulseLune.iss`):** เพิ่ม `CurrentAppDir` แทน `ExpandConstant('{app}')` ใน `UpdateRoleSummary` และ `UpdateReadyMemo` แก้ `Runtime error: An attempt was made to expand the "app" constant before it was initialized` ใน `v3.4.2` พร้อมกระชับระยะห่างแนวตั้งใน `RolePage`

---

## ประวัติเดิม · 2026-12-25 · **`v3.4.2`** (Installer RadioButton Role Selector & Live Install Preview)

- **Installer (`installer/PulseLune.iss`):** เปลี่ยนหน้าเลือกบทบาทจากปุ่มกระโดดหน้า (`bsCommandLink`) เป็น **3 `TNewRadioButton`** (`RbGaming`, `RbStream`, `RbBoth`) พร้อม `SummaryLabel` แสดงสดว่าจะติดตั้งอะไร/ไม่ติดตั้งอะไร (และเตือนหากพบไฟล์เก่าของอีกบทบาทค้างอยู่บนเครื่อง), เพิ่ม `UsePreviousSetupType=no` + `UsePreviousTasks=no`, อ่าน `SelectedRole` ตรงจาก `.Checked` ตอนออกจาก `RolePage`, กันไม่ให้กดผ่าน `wpSelectComponents` แบบเลือก 0 component และเพิ่มหัวข้อ *"สิ่งที่จะติดตั้งจริง"* กับโฟลเดอร์เอกสาร/ตัวถอนการติดตั้งใน `UpdateReadyMemo`

---

## ประวัติเดิม · 2026-12-25 · **`v3.4.1`** (OBS Window Logo + Zero Scrollbars + Installer Role/OBS Launch Fixes)

- **OBS Control Center (`tools_panel.rs`, `tools_ui.html`):** ฝัง `pulselune.ico` + `pulselune-mark.png`, เพิ่ม `/favicon.ico`, `/icon.png`, `/manifest.webmanifest`, `--user-data-dir`, `--window-size=1140,800`, one-shot `WM_SETICON`, `color-scheme: dark`, `100dvh/100%`, ซ่อนแถบเลื่อนขวา/ล่าง และปรับระยะห่างหน้า `ภาพรวม` พอดีจอแม้มีแถบเตือน Moonlight
- **Installer (`installer/PulseLune.iss`):** แก้ `ApplyRole` (`gaming,!streaming` / `!gaming,streaming` + sync `TypesCombo`), เพิ่ม `WorkingDir` + `runasoriginaluser` สำหรับเปิด `obs64.exe` และ `PulseLune-Sender.exe`, ตรวจหา OBS จาก default + Registry + Steam, กรอง virtual adapter ใน `QueryNetworkOnce` และแสดงพาธปลายทางจริงในหน้าสรุป
- ดูประวัติรุ่นก่อนหน้า (`v3.4.0` ด้านล่าง และ `docs/phases/3.6-video-lag-fix-and-obs-ui-redesign.md`)

---

## ประวัติเดิม · 2026-12-25 · **`v3.4.0`** (Hardware-First Zero-Stutter Video + HEVC Auto-Negotiation + Redesigned OBS Control Center + OBS Screenshots in README)

**PulseLune Studio `v3.4.0`** เสร็จสมบูรณ์ (**0 warnings, 0 errors, 88/88 tests passed + 4 ignored benches, `libobs 33.0.3` PASS, `verify_obs_ui.py` PASS `0 JS errors / 0 overflow / 0 blur / 0 emoji`, Release `720p–4K × 30–120 fps` Matrix Benchmarked**):
- **แก้ภาพแชร์จอใน OBS แลคทุกระดับความละเอียด/FPS (`video_decoder.rs`, `h264_mf.rs`, `screen.rs`, `server.rs`, `pulselink-proto`, `obs/src/lib.rs`):**
  - OBS **D3D11/DXVA Hardware Decode** (`IMFDXGIDeviceManager` + `MFT_MESSAGE_SET_D3D_MANAGER` + Async HW MFT + `DecHiResTimer(400us)` + `GetBufferByIndex(0)` + reusable staging texture + `IMF2DBuffer::Lock2D` + full-plane `copy_nv12_plane`) → `OPENED_DECODER: codec=H264 is_hardware=true`
  - **HEVC Auto-Negotiation:** พบจากการรัน `bench_decode_matrix` ว่าเครื่องนี้ไม่มี Microsoft HEVC Video Extensions (`No Hevc decoder MFT found`) แต่ปลั๊กอินเดิมส่ง `X-PulseLune-HEVC: 1` เสมอ → เพิ่ม `hevc_decode_supported()` lazy probe + fallback `hevc → h264` HW ใน `screen.rs` เพื่อไม่ให้ค้าง/จอดำที่ `1440p+` หรือ `1080p90+`
  - แก้ `CODECAPI_AVEncCommonBufferSize` 8× byte bug, `OPTIMAL_SPEED`, `QualityVsSpeed=15`, `MaxNumRefFrame=1`, H.264 Level 5.2, NV12 ring `6`, `direct_view_cache`, `MfHiResTimer(500us)`, 1 frame/submit, ตัด double-wait `AcquireNextFrame`, `CoInitializeEx`, LAN burst pacing (`65 Mbps` cap), bump `config_version` ทุกครั้ง, `MAX_POOL=2048`, in-flight `6`, `xor_slice_u64`, `THREAD_PRIORITY_ABOVE_NORMAL`, UDP drain `2048`, Smart PLI (`drop_streak >= 2`, `280 ms`), monotonic `ts_ns`, และเพิ่ม `Win32_Graphics_Dxgi_Common` + `Win32_Security` ใน `pulselink-obs/Cargo.toml`
- **ออกแบบหน้าต่างปลั๊กอิน OBS Studio ใหม่ทั้งหมด (`tools_panel.rs`, `tools_ui.html`, `obs_source_properties`):**
  - **On-Demand `127.0.0.1:48287` + Edge/Chrome `--app`:** 0 threads / 0 sockets ตอน `obs_module_load()`, Token `BCryptGenRandom`, `Host`/`Origin` guard, ปิดเอง `1.2s`/`30s`, `obs_ui_prefs.json`, 60:30:10 Obsidian, 5 แท็บ (`ภาพรวม`, `วิดีโอ & ความลื่น` กราฟ 60 วิ, `เสียง 4-Bus` Sync inline + VoiceFX, `จับคู่ & Deck`, `ตรวจระบบ` + Firewall PS + `.txt`)
  - อัปเกรด pure-C-ABI **`obs_source_properties`** (OBS 30–34+: ports in `bus_preset`, dynamic `custom_port`, slider `jitter_ms` + ` ms`, tooltips, `OBS_TEXT_INFO`)
  - เพิ่มภาพหน้าต่างปลั๊กอิน OBS 3 ภาพใน `assets/screenshots/` (`obs-plugin-{overview,video,audio}.png`) และแกลเลอรีใน `README.md` / `README.th.md`
- **ผลวัดจริง (`--release`, `i5-12500H / 8 GB / Intel UHD / Win11 Build 26200`):**
  - **UDP XOR-FEC (`500 KB @ 2% loss, fec_k=8`):** enc `191–304 us`, recover `9` shards ใน `300–377 us`, `ok=true`
  - **H.264:** `720p120` `113.6/230.0 fps` · `1080p60` `58.4/129.1 fps` · `1080p120` `114.3/162.6 fps` · `1440p60` `58.3/117.0 fps` · `1440p120` `109.1/118.9 fps` · `4K30` `29.7/58.2 fps` (ทุกโหมด `drain=0`, `is_hw=true`) · `4K60/90/120` `HW-CAPPED` (`47.5–50.3 / 53.5–63.9 fps`)
  - **HEVC:** Enc ผ่านครบถึง `1440p120` (`111.4 fps`) และ `4K30` (`30.0 fps`); Decode `OPEN_FAIL` เพราะเครื่องไม่มี OS HEVC Ext
- **ผลตรวจ:** `cargo test --workspace --offline` **88/88 (`0` warnings)** (`6 DSP + 23 OBS + 8 proto + 51 Sender`), `scripts/build.ps1` + Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS** (`[PulseLune] v3.4.0`), `verify_obs_ui.py` **PASS**
- **ดูรายละเอียด:** [docs/phases/3.6-video-lag-fix-and-obs-ui-redesign.md](docs/phases/3.6-video-lag-fix-and-obs-ui-redesign.md) · `dist/stage/SHA256SUMS.txt` · `scripts/bench-video-matrix.py`
- **ข้อจำกัดที่โปร่งใส:** ต้องรัน `PulseLune-Studio-3.4.0-Setup.exe` แบบ **UAC Admin** ทั้งสองเครื่อง (OBS บนเครื่องพัฒนานี้เคยโหลด **`v3.2.0`** ค้างอยู่!); ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`), ไมค์/กล้อง/มือถือจริง และการ์ดจอแยก/เครื่องที่มี HEVC Extensions

---

## ประวัติเดิม · 2026-12-25 · **`v3.3.0`** (UX/UI `63.0 → 100.0/100` + Smart 6-Key Deck + High-Res 60fps Timer + Repo/Disk Cleanup `8.96 GB`)

**PulseLune Studio `v3.3.0`** เสร็จสมบูรณ์ (**0 warnings, 0 errors, 87/87 tests passed, `libobs 33.0.3` PASS, 6-Viewport Headless Edge Audit PASS, independent `UX/UI Usability Evaluator` `100.0 / 100` Verified, `8.96 GB` local disk reclaimed**):
- **UX/UI Usability Overhaul (`63.0 → 90.0 → 98.0 → 100.0 / 100`, `+37.0` คะแนน):**
  - ครบ 10/10 ทั้ง 10 หมวด: Onboarding (`wizReachBadge`, optional Bridge PIN, `Copy IP`/`Rescan`, `TH|EN`, QR countdown), Workflow (`rcObs`/`rcMic`/`rcAudio`/`rcBridge` readiness bar, single `micToggleBtn`, `WIDTH_TO_P` `1080p`), Copy/TH-EN (`l10n.js` **`485` unique keys, `0` dups, `0` EN leaks**, `mic_selected` บน Mobile Deck), Audio (Mic + Voice preset + 4 buses + `12px` `0%/100%/200%` scale เหนือ fold `1280×800`, `saveMic` คง preset เมื่อไม่แก้ DSP, `rm-app` Undo toast, profile Rename/Delete, `can_undo`), Screen/Mask (`Undo last`, always-visible `#drawTools`), Camera/Deck (`Cam Off` ไม่ติดแดงเมื่อปิดกล้อง, `deck.rs` RBAC `set_bus_muted` + `mixer_only` unit test, Smart 6-Key `Controls` + 4-Key `Presets` `fit-6` ไร้ตัดขอบ), Error/Feedback (`#dirtyBar` + `beforeunload` + `dirty.deck` + `dirtyDiscardBtn` reset `editLayout`), Visual 60:30:10 (clean `48px` unity detent tick), A11y/Touch (`.ico-sm`/`.ico-xs` ให้มือถือขยาย `>=44px`, landscape `.page-pill` `44px`, `?` shortcuts), Settings (`applyRecBtn` สรุปยืนยันก่อนปรับและคง `fps` บน LAN)
- **High-Res 60fps Frame Pacing (`screen.rs`, `h264_mf.rs`):** เปลี่ยนจาก `std::thread::sleep` เป็น `ScreenHiResTimer` (`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`) monotonic deadline (`next_frame_at += frame_dur`) และลด `QualityVsSpeed` `65 → 40`
- **Repo & Disk Cleanup (รวมเฟส 3.4 / `v3.2.2`):** Git tracked `381 → 130` ไฟล์ (นำ `.agents/`, `skills-lock.json`, `components/moonlight/`, `components/pulselink/assets/`, `lune.svg`, `mark.svg`, `ui/i18n/` และ dead routes ใน `server.rs` ออก, คง `LICENSE-Moonlight.txt` และ `LICENSE-PulseLink.txt`); ล้าง `target/debug` (`8.66 GB`) + `dist/` เก่า (`309.48 MB`) = คืนพื้นที่ **`8.96 GB`**
- **ผลตรวจจริง:** `check_ui.js` PASS (`485` keys, `0` dups, `0` blur, `0` emoji), `cargo test --workspace --offline` **87/87 (0 warnings)**, `scripts/build.ps1` + Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS** (`[PulseLune] v3.3.0`), `verify_ui_6vp.py` **`ALL_6VP_AND_SCREENSHOTS_PASSED`**, Evaluator **`100.0 / 100`**
- **ดูรายละเอียด:** [docs/phases/3.5-ux-100-and-60fps-pacing.md](docs/phases/3.5-ux-100-and-60fps-pacing.md) · [docs/phases/3.4-repo-cleanup-and-local-update.md](docs/phases/3.4-repo-cleanup-and-local-update.md) · SHA-256 อยู่ที่ `dist/stage/SHA256SUMS.txt` และหน้า GitHub Release `v3.3.0`
- **ข้อจำกัดที่โปร่งใส:** ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`), ไมค์จริง, กล้องจริง, มือถือจริง (LAN plain HTTP) และวัดเทียบ 60fps หลังใช้ Hi-Res timer ใน [`docs/two-pc-checklist.md`](docs/two-pc-checklist.md); ไบนารียัง unsigned (ตรวจผ่าน `SHA256SUMS.txt`)

---

## ประวัติเดิม · 2026-12-24 · **`v3.2.1`** (60:30:10 UI Redesign + 21 UI/UX Audit Fixes + Bilingual README/SEO/Assets)

**PulseLune Studio `v3.2.1`** เสร็จสมบูรณ์ (**0 warnings, 0 errors, 87/87 tests passed, `libobs 33.0.3` PASS, 6-Viewport Headless Edge Audit PASS + Visual Screenshot Check PASS**):
- **60:30:10 Obsidian + Electric Sky (`design-system/pulselune-studio/MASTER.md`, `ui/glass.css`, `ui/deck.html`, `deck.rs`):** ยุบสีเหลือชุดเดียวทั้ง Desktop และ Mobile Deck (`60%` `#090C12` / `#0C111A`, `30%` `#131A26` / `#1B2434` / `#2F3E56` / `#597193`, `10%` `#38BDF8` + `#22C55E` / `#F59E0B` / `#F87171`–`#DC2626`) ลบสีม่วง `#A855F7`/`#8B5CF6` ออกทั้งหมด และตรวจ WCAG จริง (`≥3.12:1` borders, `≥4.66:1` subtle text, `5.63–6.27:1` dark-surface danger icons)
- **แก้ครบทั้ง 21 รายการจาก UI/UX Audit (`index.html`, `deck.html`, `glass.css`, `l10n.js`, `server.rs`):**
  - Critical: `renderAudioModel()` อ่าน `peaks[i].obs` (Panic แสดง `OBS 0%`), แยกคำแปล `"ปิดเสียง"`/`"ปิดแอพ"`/`"เปิดอยู่"` ไม่ชน `"Close"`/`"Open"`, แก้ `.shell` ใน `deck.html` เป็น `flex-direction: column` (ไม่ยืดแถบล่างตอน `#healthBar` ซ่อน) + จัด `@media` ให้ `844×390` ชนะ `min-width:768px`, รองรับ Desktop ครบ 6 Viewports (`1280×800`, `1180×720`, `1024×768`, `781×720`, `390×844`, `844×390`), เพิ่ม `inFlight` + timeout `3 s` ให้ `deck.html` `sync()`
  - Major/Minor: ส่ง `camera.privacy_muted` ใน `/api/deck/state`, สี active LED (REC/Mute/Privacy = แดง, Active Scene/Unmuted = เขียว), dirty-form guard กัน poll/เปลี่ยนแท็บเขียนทับฟอร์ม, รักษา `custom` preset ใน Wizard Step 3, รวมจุดแก้ IP หลักไว้ที่ Overview + แก้ `ovStartAllBtn` desync, ซ่อน `#pin=` ดิบใน Wizard Step 5, ปรับ Audio Tab เป็น 2 คอลัมน์สมดุล, ปุ่มสัมผัส Deck `≥44px`, `<dialog>` confirm ในแอพแทน `confirm()`, Deck editor เพิ่ม icon/color/up-down/action validation, `WEB_MANIFEST` `#090c12`, ขยาย `l10n.js` เป็น **590 unique keys (`0` dups)**, แก้ปุ่ม `"ยกเลิกสิทธิ์"` และข้อความตัวอย่างกล้องพักอยู่
- **Documentation, Visual Assets & SEO:** แยก **`README.md` (EN)** + **`README.th.md` (TH)**, ย้ายประวัติรุ่นไป **`CHANGELOG.md`**, สร้าง **`assets/banner.svg`**, **`assets/social-preview.png` (`1280×640`)**, และถ่ายภาพหน้าจอสด **`v3.2.1`** ลง **`assets/screenshots/`** 7 ภาพ (Desktop 4 + Mobile Portrait 2 + Landscape `844×390` 1)
- **ผลตรวจจริง:** `check_ui.js` PASS (`590` keys, `0` dups, `0` blur, `0` emoji, `255`/`55` unique IDs), `cargo test --workspace --offline` **87/87 (0 warnings)**, `scripts/build.ps1` + Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS**, `verify_ui_6vp.py` **`ALL_6VP_AND_SCREENSHOTS_PASSED`** (`MANIFEST_OK #090c12`, `DECK_CAMERA_PRIVACY_OK`, `SIMULATE_PANIC_OK`, `EN_LABELS Quit/Mute/Live`, `wakeH/langH/muteKey=44px`, `brbBottom=837/844` & `385/390`)
- **SHA-256 (`v3.2.1`):** ดู `dist/stage/SHA256SUMS.txt` · source.zip `7611fabbfc65c893a17e73c3cbfe5fa23afda507e8fae0f0a0f5de0d5430422a`, Sender `1d4a55bd361891f907b1bf659dc97a24c0a469e99b0f81153f2d6d82d6d8ae70`, OBS DLL `b981ba0e16ffd14f0c1d5af69c232613769ed02e4459ae730c863ffc078b5e52`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ดูรายละเอียด:** [docs/phases/3.3-ui-603010-audit-and-readme-seo.md](docs/phases/3.3-ui-603010-audit-and-readme-seo.md)
- **ข้อจำกัดที่โปร่งใส:** ยังต้องทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`), ไมค์จริง, กล้องจริง, มือถือจริง (LAN plain HTTP); ไม่ได้ force-kill `PulseLune-Sender.exe` (PID `9652`) ที่เปิดอยู่; ไบนารียัง unsigned (ตรวจผ่าน `SHA256SUMS.txt`)

---

## ประวัติเดิม · 2026-12-24 · **`v3.2.0`** (Full 6-Agent System Audit Fixes + GPU ClearView Privacy Masks + DPAPI Security + Resource Reduction + Deck Pro & Live Mask Editor)

**PulseLune Studio `v3.2.0`** เสร็จสมบูรณ์ (**0 warnings, 0 errors, 87/87 tests passed, `libobs 33.0.3` PASS, Sustained 3s `h264-gpu-0copy` `53.1 fps` / `10.49 Mbps` `gpu0c=True` E2E PASS, OBS DLL deployed on `192.168.1.41`, Headless Edge CDP 10/10 screenshots checked**):
- **Privacy & GPU Zero-Copy (`h264_mf.rs`, `screen.rs`, `privacy_shield.rs`, `main.rs`, `camera.rs`):** วาดกรอบปิดบัง Obsidian `#070B12` บน GPU (`ID3D11DeviceContext1::ClearView`) ไม่หลุด Zero-Copy, Per-Monitor V2 DPI, ข้าม `DWMWA_CLOAKED`, ตรวจ `exe_name` ก่อน `title_len`, ASCII word-boundary matching, และ `clear_for_privacy()` ฝั่งกล้อง
- **Security Hardening (`config.rs`, `control_bridge.rs`, `deck.rs`, `server.rs`, `updater.rs`):** **Windows DPAPI (`PLDP1:`)** สำหรับ tokens/PAT/`obs_bridge.json`/Deck devices, PIN ใน URL fragment **`#pin=`**, **5-try PIN lockout (30 s cooldown)**, `abs_diff` future-TTL + trimmed `request_id`, `CMD_TTL_MS = 15 s`, recursive `macro` validation, CSRF `Host`/`Origin`, rejection-sampled PIN, แยก `elevate-copy.ps1` กัน quote injection, ซ่อน `paired_deck_devices` จาก `/api/state`, fail-closed corrupt `settings.json`, ล้าง cache `obs_bridge` + single-flight `DECK_OBS_POLLING`, **แก้ self-deadlock `/api/preflight/network`**, แก้ XSS `renderRules`
- **CPU / RAM / GPU / Wakeup Cuts (`pulselink-dsp`, `pulselink-proto`, `audio.rs`, `camera.rs`, `video_decoder.rs`, `obs/lib.rs`, `server.rs`):** Lazy `DenoiseState` + `reset_privacy_state()`, `ClockDriftAsrc` deadband relax + forward interp, 24/32-bit int PCM decode, `last_peer_ip` zero-alloc, `LocalMicMonitor` 2s cooldown, `CaptureWorker::Drop`, `Condvar` park บนกล้อง/OBS receiver เมื่อซ่อน, `release_buffers()`, `PLKH(0xFE)->PLKP`, opt-in `StreamVoiceFxEngine` ใน `BUS_MIC`, `obs_module_ver() = 30<<24`, LAN `keep-alive` + `/fonts/*` + `/l10n.js`
- **UI & Deck Upgrades (`index.html`, `deck.html`, `glass.css`, `l10n.js`, `qr.js`):** `/api/screen/sources`, Live Canvas Mask/Crop drag preview + ลบทีละกรอบ + preserve masks, Privacy Shield Settings UI, Deck permission checkboxes, Multi-page Deck editor + live `s.layout` sync + TH/EN (`l10n.js`), real persisted `lite_mode` (1500 ms poll), `rtt_avg_ms`, ปิดกล้องตัวอย่างเมื่อสลับแท็บ/ซ่อนหน้า, คีย์ลัด (`Ctrl+Shift+M`, `1–5`, `Esc`), QR Rule 3, WCAG AA contrast (`#dc2626`, `#8594a8`), แก้ `.pair > .field + .field` alignment
- **ผลตรวจจริงเทียบ `v3.1.0`:**
  - `node --check` ผ่าน 4/4, `l10n.js` **487 keys / 0 dups**, 0 `backdrop-filter: blur()`, 0 emoji
  - `cargo test --workspace --offline`: **87/87 (0 warnings)** (`6 DSP + 22 OBS + 8 proto + 51 Sender`)
  - `1080p BENCHMARK`: `CPU_bgra_to_nv12` `66.34 ms` → **`52.22 ms`** (−21.3%) | `GPU_0copy_VP+QSV` `11.63 ms` → **`10.75 ms`** (−7.6%)
  - `scripts/build.ps1` + Inno Setup 6.7.3: **0 warnings, 0 errors**, `libobs 33.0.3` **PASS** (deploy `192.168.1.41` `match=True`)
  - **Idle 5s (`48380`):** `cpu=0.0443%` (16 logical), **`ws=19.88 MiB`** (vs `24.24 MiB`, **−18.0%**), **`private=3.74 MiB`** (vs `5.08 MiB`, **−26.4%**)
  - **Sustained 3s `udp-fec`:** **`frames=135, fps=53.1, kbps=10490, codec=h264-gpu-0copy, gpu0c=True, udp_pkts=2981, 3.52 MB`** (vs `103 frames / 31.5 fps / 8069 kbps` ใน `v3.1.0`, **+68.6% FPS**)
- **SHA-256 (`v3.2.0`):** Setup `7666eed8c1c3e146eaebb3f3e971d759aa5881ae1b3dcd5f93d7d91e1b735e72`, source.zip `a2c589668900070d635c703ec13bce8e6194de3554fba27e49d79be7a2729ad0`, Sender `bfd192d50c36e1f52a0c3175e9e3c4243116cb4a8a9f180d4ae66d6d1651590a`, OBS DLL `8da80ec1ef9fe8613618553ccc3626b7cefc44f21fe1c2b6ca9b03cf15ec3cb3`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **สำรองก่อนแก้:** `dist/backups/v3.2.0-start/` · ดูรายละเอียดที่ [docs/phases/3.2-full-audit-fixes-and-upgrades.md](docs/phases/3.2-full-audit-fixes-and-upgrades.md)
- **ข้อจำกัดที่โปร่งใส:** ยังต้องทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`), ไมค์จริง, กล้องจริง, มือถือจริงบน LAN (plain HTTP ไม่ใช่ TLS); `PulseLune-Sender.exe` รุ่นเก่า (`v1.0.0-rc.1`, PID `11448`, idle) ยังเปิดอยู่บนเครื่องนี้ จึงไม่ force-kill; ไบนารียัง unsigned (ตรวจผ่าน `SHA256SUMS.txt`)

---

## ประวัติเดิม · 2026-12-24 · **`v3.1.0`** (4-Agent Deep Audit Fixes: Sharp BT.709/ICodecAPI/NV12 Video + Zero-Loop/Leak/Freeze + Safe Graceful Exit & Fail-Closed Updater + Obsidian Dark 3-Card Installer)

**PulseLune Studio `v3.1.0`** เสร็จสมบูรณ์ (**0 warnings, 0 errors, 86/86 tests passed, `libobs 33.0.3` PASS, Sustained 3s `h264-gpu-0copy` `gpu0c=True` E2E PASS, OBS DLL deployed on `192.168.1.41`**):
- **ภาพคมชัดระดับ Moonlight & จบกระตุก 4 Hz (`h264_mf.rs`, `video_decoder.rs`, `screen.rs`, `pulselink-proto`, `pulselink-obs/src/lib.rs`):**
  - เปิด **`ICodecAPI`** (CBR, `CommonLowLatency`, `RealTime`, `BPictureCount=0`, `GOPSize`, `QualityVsSpeed=65`, `CommonBufferSize`, `CABAC`) + แก้ `request_keyframe()` ส่ง `CODECAPI_AVEncVideoForceKeyFrame` + รักษา **`CAM_FLAG_KEYFRAME`** ข้าม `vshard_flags_to_cam`
  - ล็อก **BT.709 limited-range** ทั้งต้นทาง-ปลายทาง + **3-surface NV12 ring buffer** + cache `bgra_copy_view` + **2×2 quad-average chroma** บน CPU fallback + แยก `enumerate_privacy_rects` ออกจาก `c.frame()` (จบปัญหาตกจาก zero-copy ทุก 250 ms และเลิก encode CPU JPEG ทิ้งเปล่า!)
  - แก้ **`video_decoder.rs`** อ่าน `MF_MT_MINIMUM_DISPLAY_APERTURE` + `MF_MT_DEFAULT_STRIDE` + `IMF2DBuffer::Lock2D` (แก้ `1088 vs 1080` chroma bleed/shift!), ส่ง **`VIDEO_FORMAT_NV12`** ตรงเข้า OBS (`bt709_video_params()` — **0 CPU `nv12_to_rgba`!**), Handle `MF_E_NOTACCEPTING`, และแก้ COM drop order bug (`_teardown: MfComGuard` ท้าย struct!)
  - **Smart Auto Bitrate:** LAN `~24.8 Mbps` (1080p60) / `~42 Mbps` (1080p120) · Wi-Fi `~13.8 Mbps` + `VCTRL_FLAG_WIFI` (`fec_k=4` ทันทีถ้าเครื่องใดเครื่องหนึ่งต่อ Wi-Fi!) + แก้ `FPS_X10`/`KBPS` ให้อัปเดตบน zero-copy path
  - **Zero per-shard heap alloc:** เพิ่ม `shard_pool` ใน `UdpVideoFecAssembler` และเลิก `.collect()` ใน `JitterFecReceiver::try_recover_pair`
- **แก้ลูปทำงานหนัก / เครื่องช้า / ค้าง (`audio.rs`, `camera.rs`, `server.rs`, `control_bridge.rs`, `tools_panel.rs`, `ui/index.html`, `ui/deck.html`):**
  - ลบ mutex/DNS ออกจาก `ret_filter_audio` RT audio thread, จำกัด `control_bridge` worker สูงสุด 8 + bounded `stop_bridge()` กัน OBS ค้างตอนปิด
  - Cache `obs_bridge` 2s ใน `/api/deck/state` (หยุดถล่ม OBS Qt UI thread 2×/วิ!) + แก้shape `{ reachable, status }` + เพิ่ม **`GET /api/deck/layout`** (ที่เดิม 404!) + ตอบ `503` เมื่อชน 32 workers
  - ไม่ถือ `icon_cache.lock()` ข้าม GDI/disk read, gate `MFEnumDeviceSources` (กล้องปิดไม่สแกนทุก 5 วิ) & `CreateToolhelp32Snapshot` (0 game rules = 0 scan)
  - แก้ `URL.createObjectURL` leak ใน Wizard, signature-diff `renderKeys()`/`renderScenes()` และ `faderRo.observe` ครั้งเดียวใน `deck.html` (poll `750 ms`), และใส่ `BUSY` guard + `IsWindow` check + ใช้ `is_obs_on_wifi()` ใน `tools_panel.rs`
- **ออกจากโปรแกรมสะอาด & Auto-Updater Fail-Closed (`main.rs`, `studio/updater.rs`, `obs/updater.rs`):**
  - Single-instance mutex (`Local\PulseLuneStudioSingleInstance`) เปิดซ้ำจะเด้งหน้าต่างเดิมแทนแจ้งพอร์ตชน + Graceful shutdown (`WM_CLOSE`, `WM_QUERYENDSESSION`, `WM_ENDSESSION`, `ID_QUIT`)
  - Stable Releases only (`/releases/latest`), SemVer เต็มรูปแบบ (`alpha`/`beta`/`rc`), `WinHttpSetTimeouts`, คืน error หากเกิน `max_bytes`, **Fail-Closed exact-filename SHA-256**
  - `studio/updater.rs`: `CREATE_NO_WINDOW`, `-Verb RunAs` ใน `try/catch`, ส่ง `/COMPONENTS=` & `--tray`, ห้ามปิด OBS ขณะไลฟ์/อัดคลิป, ลบ temp file และ relaunch เดิมถ้า UAC ยกเลิก/พลาด; `ui/index.html` แสดง `#updateBanner` เมื่อ `error` ด้วย; `obs/updater.rs`: `.bak` rollback + ตรวจ `is_obs_busy_live()` + แก้ `PulseLink-OBS` เป็น `PulseLune-OBS`
- **ตัวติดตั้ง `.exe` ใหม่ (`installer/PulseLune.iss` + `scripts/build.ps1`, Inno Setup 6.7.3):**
  - **`WizardStyle=modern dark`** + การ์ดปุ่มใหญ่ 3 บทบาท **`bsCommandLink`** + ตรวจ OBS แนะนำอัตโนมัติ + ซ่อน `wpSelectComponents`/`wpSelectDir` หลังติ๊กขั้นสูง + สรุป IP/`Private|Public`/Firewall ใน `UpdateReadyMemo` + `--tray` บน autostart + role-scoped Firewall + ล้าง `bin\64bit\pulselune-obs.dll` & `0.1.0-source.zip` เก่า + ปุ่มเปิด Sender/OBS/Network Settings หลังติดตั้งเสร็จ; `build.ps1` เช็กครบ 5 เวอร์ชันและสร้าง `SHA256SUMS.txt` อัตโนมัติ
- **ผลตรวจจริง:**
  - `node --check` ผ่าน (`index.html`, `deck.html`), `cargo test --workspace --offline` **86/86 (0 warnings)**
  - `1080p BENCHMARK`: `CPU_bgra_to_nv12 = 66.34 ms/frame` → **`GPU_0copy_VP+QSV = 11.63 ms/frame` (~5.7× เร็วขึ้น, `emitted=8/8`, `err=None`)**
  - `scripts/build.ps1` + Inno Setup 6.7.3: **0 warnings, 0 errors**, `libobs 33.0.3` **PASS** (deploy `192.168.1.41` `match=True`)
  - **Live E2E (`48380`):** `VERSION_OK: 3.1.0`, `DECK_LAYOUT_GET_200: OK`, `DECK_STATE_BRIDGE_SHAPE_OK`, **`IDLE_5S: cpu=0.0314% ws=24.24MiB private=5.08MiB`**, **Sustained 3s `udp-fec`: `tcp_eof=False`, `plkv_rx=3208`, `kf_shards=184`, `frames=103`, `fps=31.5`, `kbps=8069`, `codec=h264-gpu-0copy`, `gpu0c=True`, `err=''`**, `CLEAN_QUIT_RC=0`
- **SHA-256 (`v3.1.0`):** Setup `97c5f246b483d2e1f4a689ba40c4c8223a24d3e28a24d7ba2de74295565f9fe5`, source.zip `b100c67cff2f7d4631b9e3ec744fbc4c10ef66cd64086709eee6cd040bf8a4fc`, Sender `57aae8db0c9f50cb0c30d759c42846fec8a5ca9c569bc151f5c65f63f4393817`, OBS DLL `530a77790a3583116c622b5a721e5a81426c51f577dd174d4a81eff8048053af`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **สำรองก่อนแก้:** `dist/backups/v3.1.0-start/` · **ข้อจำกัดที่โปร่งใส:** ยังต้องทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`) + มือถือจริง + รันตัวติดตั้ง `v3.1.0` (UAC) 1 ครั้งทั้ง 2 เครื่องเพื่อเปิดกฎ Firewall ใหม่และล้าง `bin\64bit\pulselune-obs.dll` เก่า; ไบนารียัง unsigned (ตรวจผ่าน `SHA256SUMS.txt`)

---

## ประวัติเดิม · 2026-12-24 · **`v3.0.0`** (Precision Broadcast Console OLED Redesign + 5-Step Setup Wizard + Pro Hardware Deck + Moonlight-Grade Low Latency)

**PulseLune Studio `v3.0.0`** เสร็จสมบูรณ์ (**0 warnings, 86/86 tests passed, `libobs 33.0.3` PASS, Sustained 3s UDP+FEC E2E PASS, Headless Edge Visual Check PASS across Desktop + Mobile `390×844` / `844×390`, OBS DLL deployed on `192.168.1.41`**):
- **Precision Broadcast Console UI (`design-system/pulselune-studio/MASTER.md`, `ui/glass.css`, `ui/index.html`, `ui/l10n.js`):** ออกแบบใหม่ทั้งหมดด้วย **OLED Dark `#090C12`** (**0 `backdrop-filter: blur()`, 0 emoji**), Left Rail `216px` (5 หน้า: `หน้าแรก` | `หน้าจอ` | `เสียง` | `กล้อง & Deck` | `ตั้งค่า`), `48px` Top Telemetry Bar (codec/FPS/Mbps/status/`ปิด`), `52px` Bottom Console Bar (Mic meter/Mute + ปุ่ม `ฉุกเฉิน BRB` แยกฝั่งขวา) — พอดีจอ `1280×800` ไร้ scroll
- **Fullscreen 5-Step First-Run Setup Wizard (`setup_completed`):** จับมือทำครั้งแรก `1. เชื่อม OBS → 2. แชร์หน้าจอ & ทดสอบภาพจริง → 3. ไมค์ & ทดสอบเสียง → 4. กล้อง (ข้ามได้) → 5. PulseLune Deck QR` ข้ามได้ทีละขั้น และเปิดใหม่ได้ตลอดจากปุ่ม `ตัวช่วยตั้งค่า` (ไม่ reset dropdown ระหว่าง background poll)
- **Pro Hardware Mobile Deck (`ui/deck.html`):** Keycap Grid สไตล์ Elgato (`3×2` portrait และ `fit-6` landscape ไร้ซ้อนทับ) + **Vertical Tactile Mixer** (4 ฟีดเดอร์แนวตั้ง + VU meter สูงเต็มรางซิงก์ด้วย `ResizeObserver` + ปุ่ม `ปิดเสียง` แดง) + แท็บ **ฉาก OBS** สด + Wake Lock + ซ่อน bottombar ในหน้าจับคู่ + `BRB` แยกขวา
- **Moonlight-Grade Video Latency Tuning:**
  - `video_decoder.rs`: เปิด `MF_LOW_LATENCY = 1` (ตัด DPB reorder lag 4–16 เฟรม), แปลง `nv12_to_rgba` แบบ 2×2 quad (~2× เร็วขึ้น), drain เหลือเฟรมล่าสุด
  - `pulselink-obs/src/lib.rs`: zero-queue UDP drain loop (อ่านสูงสุด 256 datagrams/รอบ พร้อมกันไม่ข้าม P-frame H.264/HEVC และตัดออกทันทีเมื่อ Privacy Mute!), เพิ่ม `decode_us` telemetry
  - `config.rs` / `screen.rs`: ค่าเริ่มต้น **`60 FPS`**, wired LAN ส่งเต็มสปีดไม่ sleep (pacing `30 µs` เฉพาะ Wi-Fi)
- **ผลตรวจจริง:** `node --check` ผ่านทั้ง 4 ไฟล์ (`l10n.js`: `430` keys, `0` dups), `cargo test --workspace --offline` **86/86 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, **Sustained 3s E2E (`48380`): `tcp_eof=False`, `plkv_rx=1449`, `frames=98`, `kbps=3081`, `h264-hw`, `udp-fec`, `err=''`, `CLEAN_QUIT_RC=0`** (และรอบก่อนหน้า `frames=89`, `fps=49.6`, `kbps=2506`), ตรวจภาพหน้าจอจริงครบ `1280×800`, true `390×844` iframe และ `844×390`
- **SHA-256 (`v3.0.0`):** Setup `dc0f4138a98094e37e01b3d925371c47c68748f4657e45c3726b89d822499aab`, source.zip `558652ec62295183bce64d7f9008be1444a9e5d61b172a0d9c3abc358598973d`, Sender `e22119fb19b90919fa2b221fc8b6c2d37e0db9c8cffe97a75fa95a6f10fab5d0`, OBS DLL `27374e587fd192eae4843fc170b57d9d56121b65e92d04248e949bbc56214a3a`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ข้อจำกัดที่โปร่งใส:** ยังต้องทดสอบจริง 2 เครื่อง (Gaming PC `192.168.1.39` ↔ OBS PC `192.168.1.41`) + มือถือจริง + ตรวจกฎ Firewall (แนะนำรัน `Setup.exe` 1 ครั้งทั้ง 2 เครื่องเพื่อสร้างกฎ TCP `48280,48286` / UDP `48300–48309`); หมายเหตุ `gpu0c=False` ใน E2E รอบ headless Edge ใช้ DXGI fallback `h264-hw` ตามปกติบน Intel UHD

---

## ประวัติเดิม · 2026-12-24 · **`v2.4.0`** (Fix UDP Keyframe Drop Bug + 3-Step Hand-Holding Onboarding + All-Scene Dedup)

**PulseLune Studio `v2.4.0`** เสร็จสมบูรณ์ (**0 warnings, 86/86 tests passed, Sustained 3s UDP+FEC+0-Copy E2E PASS, OBS DLL deployed on `192.168.1.41`**):
- **แก้บั๊กจริงที่ทำให้ภาพไม่ขึ้น (พบจาก OBS Log จริง `2026-12-24 17-31-12.txt`!):**
  - สาเหตุ: `screen.rs` ตั้ง UDP `nonblocking` + default 64 KB send buffer และสั่ง `return false;` ทันทีที่ `sock.send_to()` ได้ `WSAEWOULDBLOCK` ตอนส่ง **1080p IDR keyframe** → TCP หลุดทุก ~750 ms วนลูปไม่มีวันได้ภาพ!
  - แก้ถาวร: เพิ่ม `tune_video_udp_socket()` (`ws2_32::setsockopt` — **2 MB `SO_SNDBUF` / 4 MB `SO_RCVBUF`**), burst pacing ทุก 16 packets, retry `WouldBlock`/`Interrupted` สูงสุด 20 ครั้ง (ไม่ตัด TCP session!), ignore ICMP `ConnectionReset` (`10054`) และ log สาเหตุการหลุดจริงใน `pulselune-obs`
  - **Sustained 3s E2E (`48380`):** **`tcp_eof=False`, `plkv_rx=810 / 827`, `frames=55`, `video_codec="h264-gpu-0copy"`, `gpu_zero_copy=True`, `kbps=2158`**
- **ลบ Source ซ้ำข้ามทุก Scene (`cleanup_duplicate_pulselune_sources`):** สแกนผ่าน `with_obs_scenes` ลบ `... 2` ใน `PulseLune BRB` และทุก Scene ในคลิกเดียว!
- **หน้าเริ่มต้นแบบจับมือทำ 3 ขั้นตอน (`#guidedSetup`):** บังคับโฟกัส **1. เปิด OBS → 2. เลือกเครื่องสตรีม → 3. กดเริ่มแชร์จอ + เสียงเลย!** พร้อมปุ่มข้ามไปหน้าตั้งค่าทั้งหมด และแจ้ง IP/Port ชัดเมื่อ `active && !connected`
- **SHA-256 (`v2.4.0`):** Setup `500359685c89b13c7247bf0193b5238e1eae9c388867be7441de4111e81a28e4`, source.zip `6c9d103cc72acbdcb2e954be3dd5ab0946ccd8efbe9d2e4b70d4934d963ffa13`, Sender `80367289f95a5d6dbee816968ba83014414af43b0a968212596494bf95722854`, OBS DLL `29524a935b1460159c734def372837055c95844415049ef395c42460a795875e`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`

---

## ประวัติเดิม · **`v2.3.2`** (Public & Free + Silent In-App Auto-Updater + Self-IP Guard)

**PulseLune Studio `v2.3.2`** เปิดเป็น **Public & Free (MIT)** แล้วที่ https://github.com/puripong1st/PulseLune-Studio (**0 warnings, 86/86 tests passed, OBS DLL deployed on `192.168.1.41`**):
- **Public Repository + MIT `LICENSE`:** เปลี่ยน visibility เป็น `PUBLIC` (ตรวจ secret scan สะอาด 0 leaked tokens, verified `/releases/latest` แบบไม่ต้องใช้ token)
- **Silent In-App Auto-Updater (`updater.rs`, `main.rs`, `ui/index.html`):**
  - เช็กอัปเดตเงียบ ๆ อัตโนมัติหลังเปิดโปรแกรม 3 วิ (`check_for_updates_on_startup`)
  - เจอรุ่นใหม่ → แสดงแถบ `#updateBanner` พร้อมปุ่ม **`อัปเดตทันที (ไม่ต้องติดตั้งใหม่)`**
  - ดาวน์โหลดจาก Public GitHub Releases + ตรวจ **`SHA256SUMS.txt`** ผ่าน BCrypt → รัน Inno Setup แบบ **`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /FORCECLOSEAPPLICATIONS`** และ detached relaunch เปิด `PulseLune-Sender.exe` รุ่นใหม่กลับมาเองอัตโนมัติ!
- **Self-IP Mistake Guard & Clear `10061` Message (`server.rs`):** ป้องกันการกรอก IP เครื่องเกมตัวเองใน OBS Bridge และแจ้งสาเหตุชัดเจนเมื่อเจอ `os error 10061`
- **ตรวจ IP จริง 2 เครื่อง:** เครื่องสตรีม (`LAPTOP-CHSJKHPJ`) = **`192.168.1.41`**, เครื่องเกม (`WIN-D5UO78ARI8E`) = **`192.168.1.39`** (IP **ไม่ได้ซ้ำกัน**! ที่ขึ้น `192.168.1.39:48286 refused` เพราะฝั่งเครื่องเกมเชื่อมต่อไปที่ IP ตัวเองแทนที่จะเป็น `192.168.1.41`!)
- **OBS Plugin Deploy:** อัปเดต `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` เป็น `v2.3.2` สำเร็จ (`sha256: 2a918ca811426bdfd2c92e200033e42c14fdb3bd19625757610b33a406bcd70d`)
- **SHA-256 (`v2.3.2`):** Setup `a47a1b4ebe060865bea1971556cd4d047e8500dd25e64dcfda3eea4fe1bd2da1`, source.zip `ca810353087a726fe3810c1f643b2a86edb0e76664a3150822e0f6eae2818857`, Sender `4f9f2d8244d61603ec82819b458b501c7993934cce05a3cf1ef7a3ddedf5fc1f`, OBS DLL `2a918ca811426bdfd2c92e200033e42c14fdb3bd19625757610b33a406bcd70d`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`

---

## ประวัติเดิม · **`v2.3.1`** (Phases 2.2B + 2.2C + Real-World Port/Discovery/Exit Fixes)

**PulseLune Studio `v2.3.1`** เสร็จสมบูรณ์ (**0 compiler warnings, 0 Inno Setup warnings, 86/86 tests passed, Full Live E2E PASS**):
- **Phase 2.2B — UDP Video + XOR-FEC + PLI Keyframe Recovery (`pulselink-proto`, `screen.rs`, `server.rs`, `pulselink-obs`):** โปรโตคอล `PLKV` (MTU-safe 1200 B, header 24 B รองรับเฟรมใหญ่ถึง 78 MB) + adaptive XOR-FEC (`k=4` Wi-Fi / `k=8` LAN) + `PLKR/HELLO/PLI/BYE` — **Live E2E: `video_transport_active: "udp-fec"`, `udp_video_packets: 289`, `pli_requests: 1`, `video_codec: "h264-gpu-0copy"`, `gpu_zero_copy: true`**, พร้อม TCP fallback อัตโนมัติหาก Firewall บล็อก UDP
- **Phase 2.2C — Audio Clock-Drift ASRC (`pulselink-dsp`, `pulselink-obs`):** `ClockDriftAsrc` PI-controlled zero-alloc ±2000 ppm (deadband ±0.45 frame → `1.000000×` unity เมื่อนาฬิกาตรง) รักษา buffer คงที่สำหรับไลฟ์ 8+ ชม. (`clock_drift_asrc_locks_across_extended_drift` PASS)
- **แก้บั๊กใช้งานจริงครบชุด (จากภาพหน้าจอผู้ใช้):**
  1. **แยกพอร์ตเฉพาะ `48300–48304` (audio) / `48309` (discovery)** ไม่ชน `PulseLink` (`48200–48209`) + auto-migrate `SETTINGS_SCHEMA = 4` (สำรอง `settings.pre-v2.3.1.json`) + อัปเดต Firewall ใน `installer/PulseLune.iss`
  2. **`SO_REUSEADDR` + 3-Way Broadcast Discovery (`255.255.255.255` + `<subnet>.255` + `127.0.0.1`)** ใช้ Win32 `ws2_32` ไม่เพิ่ม dependency (ทดสอบ live double-bind + discovery ผ่าน!)
  3. **กันสร้าง Source ซ้ำ (`... 2`) ใน `run_one_click_auto_setup()`** โดยเช็ค `source_id + bus_preset` ทั่วทั้ง OBS + เพิ่มปุ่ม **`ลบ Source ซ้ำ`** + แสดง `Bind Err` แดงตรงความจริงใน `tools_panel.rs`
  4. **UI หน้า `การเชื่อมต่อ` ง่าย 1 คลิกเหมือนต้นฉบับ:** โชว์การ์ด `เครื่อง OBS ที่พบในเครือข่าย` พร้อมปุ่ม **`เชื่อมต่อเครื่องนี้`**, ซ่อน dropdown/ปุ่มควบคุมจนกว่าจะจับคู่จริง, โชว์ปุ่ม `จับคู่เครื่องเดียวกันทันที` & `PIN 6 หลัก` ชัดเจน
  5. **ปุ่ม `ปิดโปรแกรม` (`/api/quit`) + `std::process::exit(0)`** ปิดตายสนิททั้งหน้าต่างและ process เบื้องหลัง (`PROCESS_EXITED_CLEANLY code= 0`)
- **SHA-256 (`v2.3.1`):** Setup `047a504debeb71351aaec43f01ff6bee55adf0d893d19eb604ee8f6e0bd2b57a`, source.zip `cc99c9139dc4f8580124da03f82352f3366dd85eaae6ced1afaf5c56f35caa90`, Sender `26000fc59921dfb204f7c4c5d9cff7e68410330f4fea6a020c5ecdb95d5a6477`, OBS DLL `e6023654dcc3871e9b0dbdc12ac814b30d7ebfb8f0ac5581b0d6306d27cf3a5f`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ขั้นตอนสำคัญบนเครื่องนี้:** ปิด OBS แล้วรัน `PulseLune-Studio-2.3.1-Setup.exe` (UAC) เพื่ออัปเดตทั้ง `PulseLune-Sender.exe` และ `pulselune-obs.dll` (เนื่องจาก `obs64.exe` PID `15548` ล็อก DLL เก่าอยู่) จากนั้นเปิด OBS → `Tools → PulseLune Settings` → กด **`ลบ Source ซ้ำ`**!

---

## ประวัติเดิม · **`v2.2.0`** (Phase 2.2A — True Zero-Copy GPU Video Pipeline)

**PulseLune Studio `v2.2.0`** เสร็จสมบูรณ์ (**0 compiler warnings, 0 Inno Setup warnings, 82/82 tests passed, Live E2E & GPU 0-Copy Stream PASS**):
- **True Zero-Copy GPU Video Pipeline (`h264_mf.rs`, `screen.rs`):** แปลงสี BGRA→NV12 และสเกลบน **GPU `ID3D11VideoProcessor`** (พร้อม GPU-to-GPU `CopyResource` fallback เมื่อ texture ขาด `D3D11_BIND_RENDER_TARGET`) → ส่งเข้า **`MFCreateDXGISurfaceBuffer`** บน `IMFDXGIDeviceManager` ที่แชร์ device เดียวกับ DXGI Desktop Duplication (**Zero CPU Readback**)
- **Benchmark จริง 1080p (i5-12500H / Intel UHD Graphics, debug build):** CPU `bgra_to_nv12` = **`43.36 ms/frame`** → GPU 0-Copy `VP + QSV` = **`9.49 ms/frame`** (**เร็วขึ้น ~4.6×**, `emitted=8/8`, `err=None`)
- **Live `/stream/screen` จริงบน 1920×1200:** `video_codec: "h264-gpu-0copy"`, `gpu_zero_copy: true`, `kbps: 1254`, `frames: 11`, `error: ""` (ส่วน `hevc` บนเครื่องนี้ไม่มี HEVC HW MFT จึง fallback เป็น `jpeg` อย่างปลอดภัยโดยไม่ค้าง/ไม่จอดำ)
- **Codec / FPS / Bitrate Selector (`config.rs`, `server.rs`, `pulselink-obs/src/lib.rs`, `ui/index.html`, `ui/l10n.js`):** เลือก `auto`/`hevc`/`h264`/`jpeg`, FPS `15/24/30/60/90/120`, Manual Bitrate `0..100 Mbps` (0 = auto), แจ้ง header `X-PulseLune-HEVC: 1` คู่กับ `X-PulseLune-H264: 1`, Sparkline ปรับสเกลอัตโนมัติตาม FPS/Mbps
- **SHA-256 (`v2.2.0`):** Setup `5d40486be5b85f5d71afda66f5f7f66bdd6c19de89ebf43cddf45ba16a6badb5`, source.zip `f9f53e6f785332bf1ac35f0d8f7d65a07cd5e04ce4afa93301f9234b9b6a401e`, Sender `d29f6330b8f964177fb93a5cfc199856e6c8e56e16a9fed2adb1bf2f3b7cec28`, OBS DLL `88952b4db83fa8071900ffb03338c7c9152d8d91758e924f6453e0d9417c7d5c`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ถัดไป (ถ้าต้องการต่อ):** Phase **2.2B** (UDP Video + FEC + PLI keyframe recovery เพื่อตัด TCP HoL blocking บน Wi-Fi) และ Phase **2.2C** (Audio Clock-Drift ASRC ±1 ms สำหรับไลฟ์ 8+ ชม.) · ผู้ใช้รัน `PulseLune-Studio-2.2.0-Setup.exe` (UAC) เพื่ออัปเกรด `PulseLune-Sender.exe` รุ่นเก่า (`1.0.0-rc.1`, PID 7148)

---

## ประวัติเดิม · **`v2.1.0`** (Deck Touch Mixer + Visual Crop/Mask + Pro Audio Readouts)

**PulseLune Studio `v2.1.0`** เสร็จสมบูรณ์ (**0 warnings, 82/82 tests passed, Live E2E PASS**):
- **Mobile Deck Pro (`ui/deck.html`):** Touch Faders (Game/Chat/Music/Mic 0–200%), VU meters, Wake Lock กันจอดับ, Haptic feedback, live health bar (`Codec`/`FPS`/`Mbps`/`Mic Gate`/`Shield`), active glow, Smart Adaptive Polling 500ms
- **Visual Screen Control (`ui/index.html`):** ลากวาดกรอบ **Privacy Mask** / **Crop Region** บนภาพตัวอย่างได้ตรง ๆ + ป้าย Codec (`HW H.264`/`JPEG`) + ตัวนับ Privacy Shield + กราฟ **Inline SVG Sparkline** (FPS/Mbps สด) + ปุ่ม **ตรวจพร้อมไลฟ์ในคลิกเดียว** (`/api/preflight/live`)
- **Pro Audio Desk (`ui/index.html`):** แสดง **ไอคอนโปรแกรมจริง** (`/api/icon`), **dBFS**, **Peak-Hold**, ป้าย **CLIP**, และสถานะสด **Gate OPEN/CLOSED / GR / Duck**
- **Deck Button Customizer:** แก้ชื่อ/สี/ลบ/เพิ่มปุ่มเองผ่าน `POST /api/deck/layout` (จำลง `settings.json` ข้าม restart)
- **SHA-256:** Setup `00de73626d1499bd221d8f51d1eafbe60496fff70c30bc0d9f40caa5746e3660`, source.zip `fe20ebec6870cf49aa4b205500a34ab71e35edddcee5e64e51f68b48bdf5d290`, Sender `331b5d70ad7ca58116971d0711ffcfc446690873a54988988fdf198f0ae67d0c`, OBS DLL `fba9a49375b2ca2df785d8aeae7e38867c2c63561847f50f6be610040518aba9`

---

## ประวัติเดิม · **`v2.0.0`** (Major Production Release)

**PulseLune Studio `v2.0.0`** พร้อมปล่อยใช้งานจริงแล้ว (**0 compiler warnings, 0 Inno Setup warnings, 81/81 tests passed**). ดูรายงานเต็มที่ [release-2.0.0.md](docs/release-2.0.0.md):
- `PulseLune-Studio-2.0.0-Setup.exe`: `c7e1f42cb36059f65f2b61701a5af2c278aed94650e8dc7d899108ddd718f9e3`
- `PulseLune-Studio-2.0.0-source.zip`: `b884d9442919f9c2fe2db4bd73d74be20827bac427cb805220d6eabcf8c221ff`
- `PulseLune-Sender.exe`: `968dcb823f0b2f997902a520333a62db9ca5ce1e1020e463121573680f06700b`
- `pulselune-obs.dll`: `accbbe23c9712d4634ac1818264cdd191a71bc4b3c918407696e9f362d041980` (อัปเดต `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` ตรง hash)
- `THIRD-PARTY-NOTICES.txt`: `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- ผลตรวจ: `cargo test` **81/81 (0 warnings)**, `build.ps1` **0 warnings**, Intel QSV H.264 Annex-B real emit (`203 B`, `1.2 ms`), `libobs 33.0.3` **PASS**, Full Live E2E (`48380`) **PASS**
- หมายเหตุโปร่งใส: Unsigned binary (แนบ SHA-256), ยังต้องทดสอบ 2 เครื่องจริง/ไมค์จริง/OBS GUI/มือถือ TLS ตาม [two-pc-checklist.md](docs/two-pc-checklist.md) และรัน `Setup.exe` (UAC) เพื่ออัปเกรด `C:\Program Files\PulseLune Studio\PulseLune-Sender.exe`

---

## ประวัติเดิม · **`2.0.0-alpha.1`** (v2 เฟส 2.1 + 2.2 + 2.3 + ตัวติดตั้งสองภาษาใหม่)

ทำครบทั้ง 3 เฟสย่อยของ v2 ตามผล `/grill-me` แล้ว พร้อมตัวติดตั้งสองภาษาใหม่ (`Thai.isl` + `Default.isl` + แบนเนอร์ Obsidian Dark + กฎ Firewall เฉพาะ Private/LAN + หน้าอธิบายบทบาทและขั้นต่อไป):
- [2.1 Zero-Copy D3D11 + HW H.264/HEVC + Installer](docs/phases/2.1-zero-copy-h264-hevc.md)
- [2.2 Stream Hub + Auto-Pilot + Self-Heal](docs/phases/2.2-stream-hub-autopilot-selfheal.md)
- [2.3 Offloaded VoiceFX + Zero-Lag Privacy Shield + 9:16 Replay](docs/phases/2.3-voicefx-privacy-replay.md)

### หลักฐานที่ผ่านจริงบน `2.0.0-alpha.1`
- **Intel QSV H.264 (D3D11 + `IMFDXGIDeviceManager`):** **`openable=true`, `0.6 ms` (unit) / `0.9 ms` (release HTTP probe), `218 bytes` Annex-B NAL, `err=None`**
- `cargo test --workspace --offline`: **80/80 ผ่าน** (5 DSP + 22 OBS + 5 proto + 48 Sender)
- `libobs 33.0.3`: โหลด `v2.0.0-alpha.1` ครบ 4 รายการ + Tools panel (อัปเดต `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` ตรง hash)
- Live E2E (พอร์ตแยก `48380`): **ผ่านทุกกรณี** + LAN security block `/api/obs/status=403` + `/deck` `/glass.css` `/icon.png=200`
- `/api/screen/preview`: คืน `200 image/jpeg` (9,747 B) เมื่ออยู่นอก Panic และปฏิเสธ `500` ถูกต้องระหว่าง Panic
- Pure idle 15s (i5-12500H / 16 logical / Win11 26200): CPU **0.0455%**, peak WS **22.65 MiB**, peak private **5.07 MiB** (หลังเปิด DXGI/D3D11 preview: peak WS **52.48 MiB**)
- SHA-256:
  - `PulseLune-Studio-2.0.0-alpha.1-Setup.exe`: `a46540dcc2b6a6655c7efddaf3ff67aa73dc2d724ca602c1aebe28332320c9f4`
  - `PulseLune-Studio-2.0.0-alpha.1-source.zip`: `4d75177ef702f0efb9cf85e2ba4dbab05a9ffc38234f917ec4a008e2cade7fe5`
  - `PulseLune-Sender.exe`: `daa6a976e973c01a96ea26b20734e93b66b3a9d4b884c0d4915c9ee59b9a40ea`
  - `pulselune-obs.dll`: `fb2b6b847d8728401c7dcf971f2d43c9027c260b78419f8ae908929a9e1ea895`

### บั๊กที่พบและรายงานตรงไปตรงมา
1. **แก้แล้ว:** `resolve_obs_bridge_target` deadlock (`1.0.0-rc.3`)
2. **แก้แล้ว:** `voice_fx.rs` wrong type `MicProcessor` → `MicDspProcessor` + `CueKind::PttDown | PttUp`
3. **แก้แล้ว:** Media Foundation H.264 MFT ไม่ปล่อย NAL จนกว่าจะผูก `D3D11CreateDevice` + `ID3D11Multithread` + `IMFDXGIDeviceManager`
4. **Warning ในตัวติดตั้ง:** `UsedUserAreasWarning` (`PrivilegesRequired=admin` + optional `HKCU\...\Run` autostart)
5. **ควรปรับต่อ (`2.0.0-alpha.2`):** throttle `PrivacyShield`'s `enumerate_windows()` (เช่น 250ms cache / WinEventHook) + ส่ง `ForceKeyFrame` เป็นระยะให้ decoder ที่ต่อเข้ากลางสตรีม + ต่อ `autopilot`/`self_heal`/`voice_fx`/`ClipWall` เข้าหน้า OBS Custom Dock GUI และ live PCM path
6. **สถานะเครื่องนี้:** ยังมี `C:\Program Files\PulseLune Studio\PulseLune-Sender.exe` รุ่นเก่า (`1.0.0-rc.1`, PID 7148) ทำงานบนพอร์ต `48280` — รัน `PulseLune-Studio-2.0.0-alpha.1-Setup.exe` (UAC) เพื่ออัปเกรดและลบปลั๊กอิน `bin\64bit\` แบบ Legacy

---

## ประวัติเดิม · **`1.0.0-rc.3`** (เฟส A · Release Candidate)

เสร็จสิ้น **เฟส A (`1.0.0-rc.3`)** แล้ว: เพิ่มสะพานควบคุม **OBS Control Bridge จริง** (TCP+JSON port `48286` + pairing PIN/localhost auto-pair), **Panic BRB แตะเดียว** (สร้างและสลับฉาก `"PulseLune BRB"` + ปิดเสียงทั้งสองเครื่อง), **Pure-local SVG QR Code** (`ui/qr.js`), และ **60-Second Setup Wizard** ใน `ui/index.html` + `/deck?pin=...` ดูรายละเอียดครบถ้วนใน [เฟส A](docs/phases/1.1-phase-a.md) และ [บันทึกความคืบหน้า](docs/PROGRESS.md)

### หลักฐานที่ผ่านจริงบน `1.0.0-rc.3`
- `cargo test --workspace --locked --offline`: **72/72 ผ่าน** (5 DSP + 15 OBS + 5 proto + 47 Sender)
- JS & QR verification: `node --check` ผ่านทั้ง 4 ไฟล์; `ui/qr.js` ผ่าน ISO/IEC 18004 format BCH 0..7, finders, timing, dark module (V3 29×29)
- Live E2E (`Sender` ↔ mock `OBS Bridge` ↔ `PulseLune Deck`): **ผ่านทุกกรณี** (mask token, `/qr.js`, `/deck?pin=...`, `auto_pair_local`, `scene_switch`, `record_stop` confirm 400/200, `auto_setup` BRB, permission deny 403, `panic_on` ทั้ง Sender + OBS BRB) — พบและแก้ **deadlock จริง** ใน `resolve_obs_bridge_target`
- `libobs 33.0.3` โหลด `pulselune-obs.dll` `v1.0.0-rc.3` ครบ 4 รายการ + Tools panel (`C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` ตรง SHA256)
- `measure-idle.py` (15.15s, i5-12500H / 16 logical / Win11 26200): CPU **0.0387%**, peak WS **15.87 MiB**, peak private **3.80 MiB**, process write **0 bytes**
- `dist/PulseLune-Studio-1.0.0-rc.3-Setup.exe`: SHA256 `8c92518da39d960af25b2f87f9cdeef2f7c98abe322b4ae7f15a3f3b7ce88223`
- `dist/PulseLune-Studio-1.0.0-rc.3-source.zip`: SHA256 `29ef9958d88511000236ab130d99f63fc74fde43870bd1ee8782be614d896a69`
- `dist/stage/sender/PulseLune-Sender.exe`: SHA256 `9b8eaef5aad0ee1d04f70c5992908562acc3a67eada4c126005463f352d2ac03`
- `dist/stage/obs/pulselune-obs.dll`: SHA256 `c0eb170270f07820a2a78c92c348408c9025a6e09af9088024dc2ec119f0c892`

### ถัดไป
1. ผู้ใช้รัน `PulseLune-Studio-1.0.0-rc.3-Setup.exe` (UAC) เพื่ออัปเดต `C:\Program Files\PulseLune Studio\PulseLune-Sender.exe` และลบปลั๊กอิน `bin\64bit\` แบบ Legacy
2. เฟส B: zero-copy D3D11 + `IMFDXGIDeviceManager` H.264/HEVC encoding ใน `h264_mf.rs` + real OBS decode
3. เฟส C: ผูก `ReplayBuffer` เข้ากับ muxer OBS + VOD/Privacy Blur
4. ทดสอบสองเครื่องจริง / OBS GUI จริง / ไมค์จริง / มือถือ TLS / Code Signing

---

## ประวัติเดิม · **`1.0.0-rc.1`** (Release Candidate)

ดำเนินงานตามคำสั่งผู้ใช้ต่อเนื่องจาก `0.4` จนถึง `1.0.0-rc.1` ครบแล้ว ดูรายละเอียดครบถ้วนใน:
- [รายงานส่งมอบ `1.0.0-rc.1`](docs/release-1.0.0-rc.1.md) (SHA256, ผลตรวจจริงทุกเฟส, ข้อจำกัด)
- [รายการตรวจรับด้วยอุปกรณ์จริง](docs/two-pc-checklist.md) (สองเครื่อง, ไมค์จริง, iOS/Android TLS, ลงนามโค้ด)
- [สารบัญเฟส](docs/phases/README.md) · [บันทึกความคืบหน้า](docs/PROGRESS.md)

### หลักฐานที่ผ่านจริงบน `1.0.0-rc.1`
- `cargo test --workspace --locked --offline`: **64/64 ผ่าน** (5 DSP + 12 OBS + 5 proto + 42 Sender)
- `dist/PulseLune-Studio-1.0.0-rc.1-Setup.exe`: SHA256 `b40b41c3757ad25e5a2d0b94d25d2ac3d062120c7a2bafa302a858ff2089b6e2`
- `dist/stage/sender/PulseLune-Sender.exe` == `target/release/PulseLuneSender.exe` (`4c8ddf3c32310fe6046646807532c5a54694cd2f3a446487105ab5ff0c318296`)
- `dist/stage/obs/pulselune-obs.dll` == `target/release/pulselink_obs.dll` (`ca7325aca38338c47d86d468088751790efb52aef68ff4252eeda4359287f986`)
- `dist/PulseLune-Studio-1.0.0-rc.1-source.zip` (`2f18c5126b02577528f9043074c17df627c1c299d73b71ed01d53b5264efe5a3`)
- Private GitHub Repository: `https://github.com/puripong1st/PulseLune-Studio` (private, built-in updater configured for `puripong1st/PulseLune-Studio`)
- `cargo test --workspace --locked --offline`: **66/66 ผ่าน** (5 DSP + 12 OBS + 5 proto + 44 Sender)
- `dist/stage/THIRD-PARTY-NOTICES.txt` (72 dependency notices, `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`)
- libobs `33.0.3` โหลด `v1.0.0-rc.1` ครบ 4 รายการ + `source_id`
- `test-100-e2e.py`: **exit 0** (0.5/0.6/0.7/1.0 live API)
- `measure-idle.py` (15.08s, i5-12500H / 16 logical / Win11 26200): CPU **0.0065%**, peak WS **18.09 MiB**, peak private **3.79 MiB**, write bytes **0**
- พบสาเหตุ error 500 ชั่วคราวใน `test-phase-04.py`: `os error 5` (OneDrive/Defender lock ระหว่าง rename ใน `dist/`)

### งานที่ยังต้องใช้อุปกรณ์/สิทธิ์ภายนอกก่อนเปลี่ยนเป็น `1.0.0`
1. ทดสอบสองเครื่องจริง Wi-Fi และ LAN (เฟส 0.9)
2. ทดสอบ isolated native per-app audio & ไมค์จริง (เฟส 0.4)
3. ทดสอบ HTTPS/TLS trust บน iOS/Android จริง & OBS control bridge (เฟส 0.7)
4. สลับ active transport จาก CPU JPEG เป็น HW H.264/HEVC/AV1 bitstream และผูก `ReplayBuffer` เข้ากับ muxer OBS
5. ลงนามโค้ด (Code Signing Certificate) และทดสอบติดตั้ง/อัปเกรดบน Windows สะอาด

---

## ประวัติเดิมก่อนรอบ 2026-12-24

**พักตามคำสั่งผู้ใช้ 2026-12-23 เพื่อให้ AI ตัวอื่นรับช่วง** อ่าน [สถานะก่อนหยุดและงานถัดไป](docs/RESUME-0.4.md) ก่อนทำต่อ เฟส 0.4 ยังไม่ปิด ไม่มี build/test ค้างอยู่ ซอร์สล่าสุดกับ Sender ที่ staged ยังไม่ตรงกัน และงาน `Mute fail-closed และ capture cost` เป็นแผน ยังไม่ได้แก้โค้ด ไม่มีชุดแพ็กเกจรอบสุดท้ายที่ตรงซอร์สล่าสุด

ปรับปรุง 2026-12-23 · 0.4.0-dev.2 · แบบจำลองเสียงและไมค์หลักตัวเดียว

[รายงานส่งมอบ 0.3.1](docs/release-0.3.1.md) อธิบายไฟล์ ผลทดสอบและข้อจำกัด ผู้ใช้อนุมัติเริ่ม [0.4](docs/phases/0.4.md) แล้ว และให้รายงานพร้อมถามก่อนเฟสถัดไปเมื่อจบแต่ละเฟส

ซอร์สปัจจุบัน 0.4.0-dev.2 ใช้ชุดแยก `dist/dev-0.4-audio/` และ [คู่มือปัจจุบัน](docs/testing-0.4.md) ผู้ใช้ยืนยันว่าเครื่องพัฒนานี้เป็นเครื่องสตรีม ไม่มีไมค์ และอนุญาตตัดไมค์สำรอง/ทดสอบเสียงด้วยแบบจำลอง ข้อมูลไมค์สองตัวในประวัติข้างล่างถูกแทนที่แล้ว

แบบจำลองและสไลเดอร์สองฝั่งมีในโค้ด แต่แหล่ง native Windows ยังไม่รองรับการแยกลูกและ pre-session input ครบ โปรแกรมจึงพัก app audio เมื่อ privacy มีผล (ค่าเริ่มต้น) ไม่อ้างว่า model ผ่านแล้ว native ผ่าน ยังไม่ปิดเฟส 0.4 และยังไม่เริ่ม 0.5 ดูผลจริงจุดส่งต่อท้ายไฟล์ก่อนทำต่อ

อ่าน [กฎ](AGENTS.md) → [สารบัญเฟส](docs/phases/README.md) → [ประวัติ](docs/PROGRESS.md) → [ข้อตกลง](docs/audio-and-capture.md) และ [คำศัพท์](GLOSSARY.md) ตรวจ [การแบ่งภาระ](docs/adr/0001-gaming-pc-resource-priority.md) [เสียงและภาพ](docs/adr/0002-independent-mixes-and-sources.md) [ความเป็นส่วนตัว](docs/adr/0003-private-audio-by-default.md) และ [Deck ของเราเอง](docs/adr/0004-native-deck.md)

## สถานะสำคัญ

- ตัวติดตั้งล่าสุดใน dist คือ 0.3.1 ตรวจในเครื่องผ่านแล้ว ยังไม่ได้ติดตั้งแทนรุ่นของผู้ใช้ ดู README สำหรับข้อจำกัด
- ผู้ใช้เลือก Windows และ OBS ก่อน เน้น Wi-Fi แล้ว LAN ให้เครื่องเกมรับภาระน้อยที่สุด จำค่า และใช้ Liquid Glass ออกแบบเอง
- [PulseLune Deck](docs/pulselune-deck.md) ต้องทำงานโดยไม่พึ่ง UR-DECK ถอดตัวเชื่อมเก่าแล้วและเก็บมิกเซอร์ไว้ [ตัวอย่าง](docs/deck-preview.html) ใช้ข้อมูลจำลอง
- ยังไม่ทดสอบสองเครื่องจริง ยังไม่พร้อมขาย ห้ามเปิดพอร์ตปัจจุบันสู่อินเทอร์เน็ต

## เริ่มครั้งถัดไป

อ่าน .agents/skills/low-resource-engineering/SKILL.md ก่อนแก้ runtime และบันทึกเป้าหมายในเฟสก่อนทำงาน รันจากรากโครงการ

```powershell
cargo test --manifest-path components/pulselink/Cargo.toml --locked -p pulselink-obs --lib test_udp_diagnostic_rtt_probe -- --nocapture
cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked
```

UDP loopback ผ่านนอก sandbox บันทึกล่าสุด dist/031-tests-final.log ตรวจว่าไฟล์ใน dist/stage ตรงรุ่นก่อนรันสคริปต์ Python บันทึกสิ่งที่พบและงานถัดไปทุกครั้ง

## สกิลประจำโครงการ

ติดตั้ง [karpathy-guidelines](.agents/skills/karpathy-guidelines/SKILL.md) จาก [multica-ai](https://github.com/multica-ai/andrej-karpathy-skills/tree/2c606141936f1eeef17fa3043a72095b4765b9c2/skills/karpathy-guidelines) แบบ project-local หากย้ายเครื่องให้ตรวจว่ามีไฟล์นี้หรือทำการติดตั้งจาก commit เดิม

จุดตรวจ UI ล่าสุด: ยกเลิกข้อสรุป mobile ผ่านจาก window-size เดิม เพราะภาพถูกตัดและยังไม่ assert innerWidth; กำลังแก้ viewport test พร้อม scrollbar ตามคำขอผู้ใช้ใน 0.4-4 ยังไม่จบเฟส

## ประวัติจุดส่งต่อ 2026-12-23 · 0.4.0-dev.1 ยังไม่ผ่านเฟส

ซอร์สและไบนารีพัฒนาปัจจุบันเป็น 0.4.0-dev.1 ใน `dist/dev-0.4/` ตัวติดตั้ง released ที่มีอยู่ยัง 0.3.1 ไม่ได้ติดตั้งทับผู้ใช้ ดู [คู่มือและงานค้าง](docs/testing-0.4.md) และ [ผลรายรหัส](docs/phases/0.4.md) ก่อนทำต่อ ข้อความเริ่ม/กำลังทวนในหัวข้อก่อนหน้าเป็นประวัติ ให้ยึดจุดนี้เป็นสถานะล่าสุด

Rust 30 ผ่าน, API profile/Panic/save/migration ผ่าน, libobs 33.0.3 โหลด v0.4.0-dev.1 ผ่าน, UI 36 กรณีผ่านด้วย iframe innerWidth จริง 390/1180 หลังยกเลิกวิธี window-size เดิมที่ภาพถูกตัด ผู้ใช้ขอ scrollbar ใหม่ ทำ Liquid Glass โดยคง native scrolling แล้ว ภาพล่าสุดใน dist/04-ui-1180.png และ dist/04-ui-390.png; log UI หลักคือ dist/04-api-ui-glass-verified.log

วัด idle บน **เครื่องสตรีมนี้** 20 วินาที: ฐาน CPU 0.0145% / WS 15.50 MiB, dev 0.0097% / WS 14.41 MiB, process write 0 ทั้งคู่ ไม่ใช่ผลบนเครื่องเกม ไม่มีผล GPU/p99/latency/OBS missed frames หรือสองเครื่องจริง ผู้ใช้มีเครื่องเกมและไมค์สองตัวพร้อมตรวจ

งานค้างสำคัญ: headphone/OBS mixer สองฝั่งยังไม่ครบ, process loopback รวมลูกจึงยังรับรองเสียงแรก/ลูกส่วนตัวไม่ได้, ไมค์จริงยังไม่ทดสอบ, English translation/Windows DPI/keyboard ครบทุกปุ่มและ tray sync จริงยังไม่ผ่าน Panic ครอบคลุม Sender ไม่ครอบคลุมแหล่ง OBS โดยตรง และหาก save ล้มเหลวไม่รับรองการคง Panic หลัง restart ห้ามปิดเฟสหรืออ้างพร้อมไลฟ์จริง

เริ่มต่อที่ audio.rs ด้วยชุดเสียงสังเคราะห์และโปรเซสลูก ตรวจ capture/สิทธิ์ให้ปลอดภัยก่อนต่อ headphone mix และตรวจเครื่องเกมจริง เก็บแหล่งเดิมภายนอกไว้เหมือนเดิม สำรองอยู่ dist/backups/phase-0.4-start/; settings schema เก่าสำรองเป็น settings.pre-0.4.json ก่อนบันทึก

คำสั่งปัจจุบัน: `python scripts/test-phase-04.py --ui`, `python scripts/test-obs.py --plugin dist/dev-0.4/obs/pulselune-obs.dll`, Cargo workspace tests ตามด้านบน ต้องรอ release build จบแล้วเทียบ hash ก่อนคัดลอก/ทดสอบเสมอ `scripts/build.ps1` ตั้งใจระงับขณะ source dev ไม่ตรง installer 0.3.1

ผู้ใช้ให้จบทีละเฟส รายงานแล้วถามก่อนเฟสถัดไป ขณะนี้ 0.4 ยังไม่จบ ห้ามข้ามไป 0.5

แพ็กชุด dev: build-manifest.json เก็บ hash ของไบนารีและซอร์ส 50 ไฟล์ ตรวจ target กับสำเนาตรง แก้ลิงก์ PROGRESS ที่ฐานพาธผิด 3 จุดก่อนแพ็ก source ZIP ใหม่ เก็บหลักฐานและ SHA256 ภายใน dist/dev-0.4 ไม่ใช่ installer

ตรวจส่งต่อผ่านในเครื่อง: source ZIP 348 ไฟล์ตรง workspace, manifest source hashes 50 ไฟล์, Markdown links 115 จุด, binary target/dev ตรงและ SHA256 ตัวติดตั้ง 0.3.1 เดิมไม่เปลี่ยน หลักฐาน dist/04-artifact-verification.log และ dist/dev-0.4/SHA256SUMS.txt ยังไม่ผ่านเฟส 0.4; scrollbar ตามคำขอล่าสุดเสร็จและทวนภาพ/การเลื่อนแล้ว

## 2026-12-23 · 0.4 เสียงรอบต่อ · planned ตามคำสั่งล่าสุด
- ผู้ใช้ให้ทำส่วนเสียงให้เสร็จ ใช้แบบจำลองได้ และอนุญาตตัดไมค์สำรอง เนื่องจากเครื่องสตรีมไม่มีไมค์ ไม่ถือข้อมูลเดิมที่ว่าไมค์สองตัวพร้อมตรวจเป็นข้อเท็จจริงล่าสุด
- ปรับ 0.4-3 เป็นไมค์หลักที่อนุญาตตัวเดียว เมื่อหาย/ไม่เลือกต้องเงียบ ไม่เลือก default หรืออุปกรณ์อื่น ไม่ปลด Mute จำลองการหาย/กลับมาและ legacy migration แทนถอดเสียบจริง โดยแยกผลจำลองจากฮาร์ดแวร์
- ทำมิกซ์รายแอป: OBS 0–200%, หูฟังผ่าน Windows session volume 0–100% ตามขอบเขต API, link ระดับในช่วงที่ทั้งคู่รองรับ, Mute แยกฝั่งและ reset โดยรักษา Mute ค่า Windows เปลี่ยนตามคำสั่งผู้ใช้และค่าที่ผู้ใช้อนุญาตให้จำ
- เก็บระดับหูฟัง/link/Mute เป็นค่ากลางเหนือโปรไฟล์ แยกการส่ง OBS เดิม ไม่เพิ่มงานวาดหรือจับเสียงเพื่อแสดงปุ่ม ทำ sample test ด้วยเสียงสังเคราะห์และตรวจการแพ็ก/ถอดแพ็กผ่านโปรโตคอลจริง
- ต้องพิสูจน์ความเป็นส่วนตัว process tree แยกจากแบบจำลอง DSP: API native รวมลูก ไม่อ้างว่า mock พิสูจน์เสียงลูกจริงได้ จะบันทึกข้อจำกัดและปิดเส้นทางที่ยืนยันสิทธิ์ไม่ได้
- สำรองก่อนเปลี่ยน schema/แพ็กเกจใน dist/backups/phase-0.4-audio-start; migration ต้องสำรอง schema 1 เป็น settings.pre-0.4-audio.json และคงต้นฉบับ legacy ไว้ ห้ามเขียนทับสำเนา
- ก่อนแก้ทวนไบนารี dev.1 ด้วย python scripts/test-phase-04.py ผ่าน API ไม่มีการจับเสียงจริง ขอบเขตรอบนี้ยังไม่ใช่ผลสองเครื่องและยังไม่ข้าม 0.5
- เกณฑ์ตรวจ: unit samples สองแอป/สองฝั่ง, link/unlink, mute/reset, ducking แยกช่อง, private/Panic, schema backup/legacy mic สำรอง; API/UI/migration/restart; ทวน Rust และ libobs; วัดภาระ local เทียบฐานพร้อมข้อจำกัด

## 2026-12-23 · 0.4 audio · compile checkpoint
- เพิ่ม mixer.rs, API /api/app_mix, gain OBS เคารพ mute กลาง, Windows session volume แบบ transaction และ schema 2; ตัด mic_backup_device_id จาก runtime
- cargo test --workspace --locked --offline รอบแรกหยุด E0500 เพราะ closure ที่ save cfg ยืม headphone control จาก cfg อยู่ แก้โดย clone control ของคำสั่งก่อนสร้าง closure ยังไม่มีผลผ่านใหม่ในจุดนี้
- ขั้นต่อไปทวน compile แล้วเพิ่ม sample/packet simulation และ UI สองฝั่ง สำรองคืนได้ที่ dist/backups/phase-0.4-audio-start

## 2026-12-23 · 0.4 audio · แบบจำลองผ่าน / ขอบเขต native แยกชัด
- Rust 36 รายการผ่าน (5 DSP + 6 OBS + 4 proto + 21 Sender) รวม Discord 30% หูฟัง 100% และอีกแอปผ่าน PCM/UDP loopback, link/unlink/reset รักษา mute, unknown/private/Panic จาก sample แรกของ input ที่แยกแล้ว, ไมค์ตัวเดียวหาย/กลับ, schema 1 backup เก็บ mic_backup เดิมแต่ไม่เลือกใช้อีก
- เพิ่มระดับหูฟังและ OBS แยกกับ Mute กลาง, ใช้ Windows session volume เฉพาะค่าที่ผู้ใช้สั่งหรือจำไว้สำหรับ session ใหม่ ไม่ปรับ master endpoint ไม่ enumerate COM ใน audio hot path และไม่ปลด Windows Mute เมื่อปรับแค่ระดับ
- พบขอบเขต native ไม่สามารถแก้ด้วยการจำลอง: process-tree capture รวมลูกก่อนเข้ามิกเซอร์ และไม่รับรองแหล่งก่อน session-volume เพื่อไม่ปล่อยข้อมูลส่วนตัว เปลี่ยน native app capture เป็น hold เมื่อ private_new_apps หรือรายการส่วนตัวมีผล (ค่าเริ่มต้น hold) ไมค์ยังแยกได้ UI/API บอก capability false และเหตุผล ไม่อ้างว่าโมเดลคือแหล่งจริง
- นี่เป็น safety gate ไม่ใช่การทำ native capture ให้รองรับครบ: ถ้าไม่ใช้ privacy filter native ยังส่งได้ตามเดิม แต่ไม่อนุญาตลด/ปิดหูฟังที่ทำให้ OBS เปลี่ยนโดยไม่ตั้งใจ ต้องมี isolated input/virtual audio route ที่ทดสอบแล้วก่อนใช้งานแยกจริง การชดเชย gain ไม่กู้เสียงที่ Windows mute ไปแล้ว
- ตัด mic backup ตามผู้ใช้ ไม่สร้างผลถอดเสียบจริง ไม่มีผลสองเครื่อง ตัวเลข performance เดิมไม่ใช้กับรอบเสียงใหม่นี้ ขั้นถัดไป build dev.2, ทวน API/UI และแพ็กพร้อมข้อจำกัด

## 2026-12-23 · 0.4 audio · API ผ่าน / UI พบและแก้ regression
- ไบนารี dev.2 ตรง hash ของ release target; API ผ่าน dual controls/link/mutes/reset, single mic, profile/undo/private/Panic และ schema 2 backup รวมการบันทึกล้มเหลว
- UI case แรก 1180/100%/1 แอป/ไทย ล้มเหลว cross-page search หลังตัด label ไมค์สำรอง เพราะ label ไมค์หลักเดิมชื่อเพียง อุปกรณ์ จึงค้นคำว่า ไมค์ ไม่เจอ แก้เป็น ไมค์เครื่องเกม ซึ่งอธิบายบทบาทถูกต้องด้วย
- ต้อง rebuild Sender ก่อนทวน UI รอบใหม่ ไม่ใช้ผล API ก่อนหน้านี้แทนการตรวจ UI หลังแก้ ขั้นถัดไปรอ Rust จบ แล้ว build และคัดลอกเมื่อ hash ตรง

## 2026-12-23 · 0.4 audio · แบบจำลองให้ผู้ใช้ลองในแอป · planned
- เพิ่มหน้าต่างทดลองมิกเซอร์แบบเงียบ เรียก /api/audio/simulate ใช้ AppControls และ app_obs_gain ตัวเดียวกับ core แสดงสัญญาณสมมติแยกหูฟัง/OBS ทดลองแอปใหม่/Panic/link/Mute/reset ได้โดยไม่ใช้ไมค์ ไม่ส่งออกเสียง ไม่เปิดอุปกรณ์ และไม่เขียน settings จริง
- โมเดลรับ 1–8 input ที่แยกแล้ว ชี้ชัดว่าไม่ใช่แหล่ง Windows native ไม่ลดระดับความเป็นส่วนตัวหรือเปิด capture จริงเพื่อให้ demo ดูทำงาน
- เกณฑ์: API ทดลองไม่เปลี่ยน config บนดิสก์/หน่วยความจำ, unknown app/Panic OBS peak=0 แต่หูฟังคงเดิม, link/invalid range ถูกต้อง, UI เปิด/ปิดได้ทั้ง 390/1180 และ focus ไม่หลุดหน้าต่าง

## 2026-12-23 · 0.4 audio · จุดตรวจ API/UI และ lock
- API simulator ไม่แก้ settings, dual controls/link/mutes/reset, single mic/migration/Panic และ UI 36 กรณีผ่าน รวมเปิด/ปิดแบบจำลองบน viewport จริง 390/1180; libobs 33.0.3 โหลด dev.2 ผ่าน; Rust รอบก่อน 37 ผ่าน
- เพิ่ม guard ไม่เปิด modal แบบจำลองขณะแหล่งจริงทำงาน และปิด modal เมื่อมีการเริ่มแชร์จากอีกทาง เพื่อไม่ขวางปุ่มฉุกเฉิน ปุ่มปิด dialog ตรึงไว้ขณะเลื่อน
- ตรวจโค้ดพบ native volume enumeration อยู่ใต้ config lock จึงย้าย native I/O ออก ใช้ version ตรวจ proposal ก่อน commit หาก profile/Panic แทรกให้ rollback Windows volume ไม่เขียนทับสถานะใหม่ กำลังทวน Rust ก่อน build ใหม่
- idle 20.14 วินาที dev.2 รอบก่อน CSS/modal guard: CPU 0.0242% ของเครื่อง, peak WS 14.48 MiB/private 3.73 MiB, process write bytes 0 บนเครื่องสตรีม i5-12500H/16 logical/RAM ~8GB/Intel UHD/Windows 26200 ไม่ใช่เกมหรือผลสองเครื่อง และไม่สรุปว่าดีขึ้นจากตัวอย่างสั้น

## 2026-12-23 · 0.4 audio · transaction simulation ผ่าน
- ย้าย Windows I/O ออก config lock แล้วตรวจ config_version อีกครั้งตอน commit; การเปลี่ยน profile/Panic ที่แทรกทำให้ proposal ถูกปฏิเสธและ native transaction ย้อนค่า
- ใช้ VolumeSession adapter เดียวกันสำหรับ Windows และ fake device เพื่อทดสอบอุปกรณ์หายกลางคำสั่ง/บันทึกล้มเหลว/rollback ไม่ครบ การย้อนคืนแตะเฉพาะ field ที่คำสั่งเปลี่ยน จึงไม่ปลด Mute ที่เกิดขึ้นระหว่างปรับระดับ
- Rust ล่าสุดผ่าน 41 รายการ (5 DSP + 6 OBS + 4 proto + 26 Sender) ไม่มี warning ใหม่ ผล dist/04-audio-rust-final.log กำลัง build สุดท้ายแล้วทวน API/UI หลัง modal live-source guard
- นี่ยังไม่ใช่ผลเสียงจริงจาก Windows ไม่อ้างว่าโมเดลแก้ข้อจำกัด process-tree input แล้ว ยังไม่ติดตั้งหรือเผยแพร่

## จุดส่งต่อล่าสุด · 0.4.0-dev.2 · เสียงแบบจำลองและ single mic

ยึดหัวข้อนี้เหนือประวัติ dev.1/คำสั่งเรื่องไมค์สองตัว ผู้ใช้อนุญาตแบบจำลองเสียงและตัดไมค์สำรอง เครื่องนี้เป็นเครื่องสตรีมไม่มีไมค์ ทำแล้วทั้ง UI/runtime/schema 2 พร้อม backup ไฟล์เดิม ไมค์หลักหายต้องเงียบและไม่เลือกตัวอื่น

เพิ่มหน้าเสียง → ทดลองมิกเซอร์โดยไม่ใช้ไมค์ เรียก /api/audio/simulate ใช้ Rust core เดียวกัน ไม่เปิด device/เล่นเสียง/เปลี่ยน settings จริง Model ของ 3 แอปลองสอง fader, link, Mute แยก, reset, unknown app และ Panic ได้ เมื่อแหล่งจริงเริ่มทำงานปิด modal เพื่อไม่ขวางปุ่มฉุกเฉิน

Rust สุดท้าย 41 ผ่าน; API/UI 36 กรณีผ่าน; libobs 33.0.3 โหลด dev.2 ผ่าน; source/ไบนารีอยู่ dist/dev-0.4-audio/ แยกจาก dev.1/0.3.1 รายละเอียดและคำสั่งปัจจุบัน docs/testing-0.4.md, docs/adr/0006-audio-model-and-native-capability.md และจุดตรวจท้าย docs/phases/0.4.md

สำคัญ: native process-tree capture ยังไม่รองรับ isolated inputs ที่แกนจำลองต้องการ จึงพักเสียงแอปเมื่อ private_new_apps หรือรายการส่วนตัวมีผลและกัน packet ที่จุดส่ง ค่าเริ่มต้นไม่มีเสียงแอปจริง ไมค์ที่อนุญาตเป็นอีกช่อง ส่วน native headphone attenuation ซึ่งอาจเปลี่ยน OBS feed ถูกปฏิเสธเมื่อ capture จริง ไม่ปิด guard เพื่อให้ดูเหมือนทดสอบผ่าน ยังไม่สร้าง/ติดตั้ง driver และไม่ปิดเฟส 0.4

Windows session volume เปลี่ยนเฉพาะแอปที่ผู้ใช้สั่ง/ยอมให้จำ ไม่แตะ master endpoint ไม่ปรับ shared session แบบแอปเดียว ใช้ VolumeSession adapter ตรวจ native transaction กับ fake device งาน COM อยู่นอก config lock ตรวจ revision ก่อน commit ถ้า profile/Panic แทรกให้ rollback เฉพาะ field ที่แตะและรายงานหากคืนไม่ครบ

เริ่มต่อที่พิสูจน์ isolated app input/virtual route ก่อนรับรอง native เสียงจริง และตรวจงาน UI/สองเครื่องที่ยังค้าง ห้ามอ้างผลสองเครื่อง/เสียงจริงจาก model ห้ามข้าม 0.5 ผู้ใช้ให้รายงานและถามหลังเฟสผ่านเท่านั้น สำรองรอบนี้ dist/backups/phase-0.4-audio-start/ และ settings.pre-0.4-audio.json ยังเก็บต้นฉบับ

## 2026-12-23 · 0.4-4/5 · ทำงานอิสระต่อจาก audio model · planned
- เสียงแบบจำลองผ่าน แต่ native input ยัง blocked จึงทำภาษาอังกฤษและ native tray command path ต่อก่อนแพ็ก ไม่หยุดเพียงเพราะส่วน capture ติดข้อจำกัด
- สำรอง UI/server/test/HANDOFF/phase ก่อนเปลี่ยนที่ dist/backups/phase-0.4-l10n-start การแปลต้องจำ lang ใน settings ไม่แปลชื่อแอป/โปรไฟล์ส่วนตัว/อุปกรณ์หรือข้อมูลผู้ใช้
- ใช้ dictionary แบบ event-driven เฉพาะ locale en ไม่เพิ่ม polling/animation ปิด observer ในภาษาไทย เปลี่ยนค่าการส่ง/สิทธิ์ไม่ได้จากการเปลี่ยนภาษา
- เกณฑ์: ทั้ง 5 หน้าและ dialog ทุกอันไม่มี Thai copy ที่เป็นของ UI ใน en; ทั้ง 390/1180 สเกล 100/125/150%, 1/20/100 แอป; lang restart/API invalid locale; ทวน WM_COMMAND ผ่านหน้าต่าง native ของ Sender ชั่วคราวเพื่อยืนยัน idempotent Mute/profile/Panic โดยไม่แก้ session ผู้ใช้
- สคริปต์สกัดข้อความบันทึก JSON สำเร็จ แต่ stdout cp874 แสดง middle dot ไม่ได้ จึงอ่าน JSON UTF-8 ด้วย PowerShell แทน ยังไม่ใช่ test failure ของโปรแกรม

## 2026-12-23 · 0.4-4/5 · native path ผ่าน / a11y locale พบและแก้
- คำสั่ง WM_COMMAND ผ่าน HWND ที่ตรวจ PID ของ Sender ชั่วคราวผ่าน Mute ซ้ำ/profile/Panic และปฏิเสธ unmute/start ขณะ Panic ปิด cues ในโปรไฟล์ทดสอบก่อนคำสั่งแรกและปิดโปรแกรมแบบ graceful ไม่เปลี่ยน session ผู้ใช้
- English UI แบบ single case ผ่านข้อความก่อนหน้า แต่เมื่อขยายตรวจ aria-label พบ Audio level: ชื่อช่องไทย แก้ให้แปลเฉพาะชื่อช่องของโปรแกรม ไม่แปลชื่อแอปผู้ใช้
- ปรับ stdout/stderr สคริปต์เป็น UTF-8 เพื่ออ่านผล Thai copy ถูกต้อง เพิ่ม --ui-source สำหรับทวนข้อความจากซอร์สระหว่างพัฒนา ต้องแยกจากผล UI ที่ฝังในไบนารีและยังต้อง rebuild/full matrix ก่อนส่งต่อ

## 2026-12-23 · 0.4-5 · พบและแก้ state sync ระหว่าง UI/tray · planned
- ตรวจซอร์สพบ syncAudioPanel อัปเดต Mute เฉพาะไมค์ แม้ API รายงานเกม/แชต/เพลงเปลี่ยนแล้ว จึงขยายให้ทุกช่องอ่าน state จริงและอัปเดต gain เมื่อผู้ใช้ไม่ได้ลากอยู่
- จำ signature ของรายการไมค์และ locale เพื่ออัปเดตอุปกรณ์หาย/กลับโดยไม่สร้าง options ซ้ำทุก poll ไม่เพิ่มอัตรา poll
- เพิ่มตรวจ focus ได้ทุก control ที่แสดง เปิด advanced sections เพื่อตรวจด้วย และทวน WM_COMMAND เกม/แชต/เพลง/Mic ข้าม profile โดยเปิดเฉพาะโปรไฟล์ทดสอบ/cues ปิด ไม่อ้างว่าเท่ากับการคลิก tray ด้วยมือหรือ Windows DPI จริง
- English source preview ล่าสุดผ่าน own copy/aria/dynamic states และชื่อผู้ใช้ไม่เปลี่ยน ยังต้อง build/full matrix บนไบนารี

## 2026-12-23 · 0.4-3/5 · ทวนกรณี Mic Receiver อย่างเดียว · planned
- ระหว่างตรวจ tray/ไมค์พบ scanner ใช้สถานะ OBS จากช่องเสียงแอปเท่านั้น หากเปิดเฉพาะ Mic Receiver และไม่เปิด UI รายการไมค์เริ่มต้นอาจไม่ถูกสแกน จึงเพิ่มสถานะ peer ไมค์แยก โดยคง scanner ทุก 4 วินาทีเดิม ไม่เพิ่ม COM ใน hot path หรือภาระตอน idle
- เกณฑ์จำลอง: UI ปิด ไม่มี app receiver แต่ Mic Receiver เชื่อมอยู่และผู้ใช้เริ่มส่ง → ต้องขอรายการไมค์; หยุดส่ง/ไม่มี receiver/standby ต้องไม่สแกนต่อ และยังเลือกเฉพาะ mic_device_id
- แก้เฉพาะ flag/gate ภายใน Sender ไม่เปลี่ยนโปรโตคอล ไม่อ้างผลจับไมค์จริงจาก model และไม่คืนระบบไมค์สำรองที่ผู้ใช้ตัดออก

## 2026-12-23 · 0.4 · ตรวจ viewport สั้นติดที่ setup API
- เริ่ม source preview 390x500 เพื่อทวนพื้นที่สั้น แต่ setup /api/app_route ได้ 500 ก่อนถึง UI ยังไม่ทราบสาเหตุ จึงไม่ถือว่า viewport ไม่ผ่าน
- เพิ่ม error detail เฉพาะ error ของ API ทดสอบและแทน workspace path ด้วย <workspace> แล้วทวน API เดี่ยวก่อนแก้โค้ด ไม่เพิ่ม timeout หรือทำเครื่องหมายผ่านจากรอบก่อน

## 2026-12-23 · 0.4-4 · viewport สั้นพบปัญหาจริง
- API เดี่ยวและรอบซ้ำผ่าน ไม่เกิด /api/app_route 500 ซ้ำ ยังไม่ระบุสาเหตุรอบแรกว่าเป็นโค้ดหรือ environment เก็บเป็น intermittent setup failure ไม่อ้างว่าแก้แล้ว
- source UI 390x500 ถึง layout แล้วล้ม FAIL panel mixer: พื้นที่คงที่ของคำเตือน/คำอธิบายทำให้แผงเตี้ยเกินเกณฑ์ จึงย่อเฉพาะบรรทัดช่วย/พื้นที่เตือนในจอสั้น คงคำเตือนทั้งหมดให้เลื่อนและ focus อ่านได้
- รักษาปุ่ม Panic ตลอดเวลา จอสั้นซ่อนเฉพาะ Unmute ที่ถูก disable อยู่เมื่อ Panic เพื่อไม่ดัน footer เป็นหลายแถว เพิ่ม focus outline ให้ scroll region ที่รับ keyboard

## 2026-12-23 · 0.4 · Mute fail-closed และ capture cost · planned
- ทวนพบ helper Mic Mute แบบ proposal/save ก่อน commit อาจคงเสียงเปิดเมื่อการบันทึกล้มเหลว จึงให้ Mute มีผล runtime/packet gate ก่อน I/O ส่วน Unmute ยังคงบันทึกสำเร็จก่อนปลด ไม่อ้าง persistence หลัง restart เมื่อดิสก์เขียนไม่ได้
- App Mute ของลูกมีข้อจำกัด process-tree เดียวกับรายการส่วนตัว จึงรวมไว้ในเงื่อนไขพัก native app capture แทนปล่อยเสียงออกผ่าน parent
- ไม่บังคับ per-app workers เพียงเพราะเคยมี controls map หากไม่ต้องแยก OBS gain/mute เพื่อลดภาระเกม และไม่ fallback ไป desktop capture ที่รวมเสียง Sender เมื่อ process-exclusion ไม่รองรับ
- เกณฑ์: Mic packet ถูกระงับเมื่อ mute แม้ cache เดิม, failed-save Mute ยังมีผลในเซสชันและไม่เขียนทับไฟล์เสีย, failed Unmute ไม่ปลดเอง, schema/โปรไฟล์/private/Panic ยังผ่าน ต้องทวน Rust/API ก่อนแพ็ก

## 2026-12-28 · เฟส 3.13 · planned / read-only audit
- คำขอใหม่: ภาพแชร์จอ/ไมค์ดีเลย์ เกมกระตุก Preview ใช้ไม่ได้และ PulseLune ทับ PulseLink; เริ่มเอเจนตรวจ 3 ด้านตามผู้ใช้ ระหว่างใช้ skill grilling ยังไม่แก้ runtime/build/release
- ข้อตกลงที่ตอบแล้ว: เกมลื่นก่อน 1080p60; ลด bitrate ก่อนความละเอียดได้ มีปุ่มปิด adaptive และรักษาค่าผู้ใช้
- อ่านเอกสาร/ซอร์สแล้ว พบจุดต้องทดสอบใน encoder pending output, audio ring batch cap และ OBS shared-texture fallback; ยังไม่ยืนยันผล runtime
- ตรวจ hardware ผ่าน CIM ไม่ได้ (access unavailable); .NET รายงาน Windows 26200 / 16 logical processors ไม่ยืนยัน CPU/GPU ปัจจุบัน ไม่รัน benchmark/capture
- เปลี่ยนเฉพาะเอกสาร [เฟส 3.13](docs/phases/3.13-stream-smoothness-audit.md), index, HANDOFF และ PROGRESS; รักษางาน 3.12 ที่ค้างอยู่ก่อนหน้า
- ขั้นต่อไป: รวมรายงานเอเจน/เทียบ artifacts แล้วถามข้อตกลงก่อนแก้ ตรวจรายละเอียด เกณฑ์ และ rollback ในเฟส 3.13; ยังไม่มีผลสองเครื่องใหม่

### 2026-12-28 · 3.13 · checkpoint ผลตรวจ 3 เอเจน
- พบ HTTP 48280 ชน PulseLink และ main.rs เปิด UI แม้ bind ล้มเหลวจาก source; settings/mutex/UDP/source IDs แยกแล้ว ไม่ได้ reproduce runtime
- Build/stage Sender hash ตรงกัน f1601ce862fb5ea810140c99e9096faa308cd66d02dbe3b769a4544541dc7391 แต่ SHA256SUMS.txt เก่าและ Setup ก่อน hotfix; ยังไม่แพ็กใหม่
- พบจุดทดสอบ audio ring cap/return drain/RT callback/resample และ encoder queue/OBS fallback; ยังไม่แก้และไม่มีผล performance ใหม่
- ตรวจ Get-Process ไม่พบ Pulse/OBS ขณะตรวจ ไม่ยืนยันสองเครื่อง; ดูหลักฐาน/ข้อจำกัดในเฟส 3.13 ขั้นต่อไปตกลง coexistence, bitrate semantics, เกณฑ์ตรวจรับ แล้วจึงแก้ runtime

## 2026-12-28 · 3.13 · checkpoint test รอบแรกไม่ผ่านจาก environment
- `cargo test --manifest-path components/pulselink/Cargo.toml --workspace --offline`: DSP 8 passed; OBS 20 passed/3 failed/1 ignored; Sender/proto ยังไม่รันเพราะหยุดที่ OBS
- OBS failures: bridge_tcp_roundtrip_on_ephemeral_port / on_demand_panel_enforces_token_and_closes_cleanly ถูก socket permission denied 10013; test_udp_diagnostic_rtt_probe ไม่รับ PONG ยังไม่สรุปว่าโค้ดผิด
- มี warning incremental cache hard-link ไม่ได้ จึง copy แทน ไม่อ้าง 0 warnings
- ขั้นต่อไป: รัน workspace ด้วย isolated LOCALAPPDATA และขอ sandbox escalation เฉพาะการทดสอบ loopback หากจำเป็น; คง failures เดิมเป็นประวัติ ไม่ mark passed ก่อนมีผลทวน
- Audio implementation แล้ว: audio.rs ring cap oversized batch/return packet-loss drain พร้อม 4 regressions ยังรอ cargo ทวน; ยังไม่วัด latency/game p99/two-PC

## Scope เพิ่ม 2026-12-28 · ระบบอัปเกรดในตัวใช้งานไม่ได้
- ผู้ใช้แจ้งเพิ่มระหว่าง implementation ให้แก้ self-update ทั้ง Sender และ OBS โดยคงเป้าหมาย smoothness เดิม
- ตรวจ release check/asset naming/version/state/download/manifest verification/installer launch และ error UI ที่เกี่ยวข้อง ไม่ publish release หรือเรียก installer ลงเครื่องจริงโดยอัตโนมัติ
- เพิ่ม dependency: updater.rs ทั้งสอง crate, installer role/closing behavior และ artifact manifest; ห้าม log token หรือใช้ไฟล์ executable ที่ตรวจไม่ผ่าน
- Acceptance: mocked release fixtures เลือก asset/checksumถูก, ปฏิเสธ mismatch/truncated response/invalid URL, retry/state transitionsถูก, launch commandรักษาroleและไม่ค้างเพราะ app mutex; live check read-only ถ้าเข้าถึงได้ และระบุ install/UAC ที่ยังไม่ทดสอบจริง
- Snapshot updater source ก่อนแก้; rollback คืนเฉพาะ updater-related diff จาก snapshotรักษางานอื่น

## 2026-12-28 · 3.13 · checkpoint tests และ independent review
- รัน workspace ด้วย require_escalated + isolated LOCALAPPDATA=dist/test-data/phase313-cargo และ CARGO_INCREMENTAL=0 ผ่าน 102 tests (DSP8/OBS23/proto12/Sender59), ignored4, 0 failures/0 warnings ในรอบนี้; รวม audio regressions4แล้ว แต่ยังไม่รวม OBS/video/updater/config editsล่าสุด
- Implementation เพิ่ม OBS shared-import→CPU signal, uploadเฉพาะframeใหม่, return target/QoS worker และ stateful resampler; video pending-output/event/errors/queue8 + session adaptive bitrate→resolution คงFPS; ยังรอ compileใหม่
- Independent review พบ bitrate apply threshold ขัดกับ manual ceiling/disable restore และ setter floor1.5Mbpsขัดcontroller1Mbps ส่งกลับให้แก้ก่อนแพ็ก ไม่ถือtestsเดิมรับรองdiffใหม่
- HTTP defaultเปลี่ยน48380, schema5 migrateเฉพาะ48280รักษาcustom/privacyและbackup, UI identity endpoint/probe+bindfailปฏิเสธเปิดผิดแอป กำลังเพิ่ม regression
- Updater sourceพบ API asset-idเทียบchecksumผิดชื่อ, installerเลือก.exeกว้าง, HTTP readerrorกลืนEOF และ helpertimeout/race กำลังแก้ทั้งSender/OBS; ไม่เรียกinstallerจริงหรือpublishrelease

## 2026-12-28 · 3.13 · checkpoint compile regression fixture ไม่ผ่าน / แก้แล้วรอทวน
- `cargo test --workspace --offline --locked` (isolated LOCALAPPDATA, CARGO_INCREMENTAL=0, jobs2) หยุด E0308 config.rs regression ใหม่ใช้ Vec แทน BTreeSet ของ private_audio_apps; แก้ fixture เป็น insert แล้ว ยังไม่ markผ่านจนรันใหม่
- Independent reviewส่งแก้ OBS updater backup overwrite/partial-copy และ busyก่อนWM_CLOSE; รอแพตช์ atomic transactionแล้วทวนรวม
- Hardware read-only elevated CIMสำเร็จ: i5-12500H16logical, IntelUHD driver30.0.101.1660, Windows11HomeSL26200, RAM8269017088B (~7.7GiB)
- Baseline Sender snapshot idle5.05s CPU0.0774%ofmachine, WS24.30MiB/private4.88MiB, process_write_bytes0; ไม่ใช่game/GPU/two-PC measurement ดูdist/validation/phase-3.13-idle-before.json
- เพิ่ม scripts/test-stream-smoothness.py และ test-studio-ui.mjs สำหรับ isolated integration/preview/port migration/persistence ยังไม่รันบนbinaryใหม่

## 2026-12-28 · 3.13 · checkpoint test conflict fixture Windows
- Workspaceรอบถัดมา DSP8/OBS34/proto12ผ่าน; Sender78ผ่าน/1ล้ม/ignored2: studio_identity_probe_accepts_only_our_local_server ส่วนassert port-conflict
- สาเหตุfixture: Windowsยอม bind loopback127.0.0.1 และ wildcard0.0.0.0พอร์ตเดียวกันได้ในกรณีนี้ จึงเปลี่ยนconflictfixtureเป็น0.0.0.0ให้ตรงทั้งPulseLune/PulseLinkจริง; identityprobeส่วนแรกผ่านแล้ว ไม่ลด/ข้ามassert
- Update testsรวมmetadata/API filename/hash/body/URLs/rolesผ่านในรอบนี้ แต่ OBS atomic helper/busy followupยังรอpatchสุดท้าย จึงยังไม่ markupdaterครบ
- StaticJSผ่าน1inline+l10n, HTML372IDsไม่ซ้ำ, locale198keysตามregexไม่ซ้ำ; gitdiffcheckผ่าน มีคำเตือนLF→CRLFของGitแยกจากcompilerwarnings

## 2026-12-28 · 3.13 · เครื่องเกมออนไลน์ / ตรวจข้ามเครื่องแบบไม่เปลี่ยนค่า
- ผู้ใช้แจ้งเครื่องเกมออนไลน์แล้ว; เครื่องปัจจุบันเป็นฝั่งสตรีมผ่าน Wi-Fi อ่านremoteGET/api/stateได้HTTP200: Sender4.0.0, streaming=true, frame_ms10, network_modeauto
- Reachability: TCPเดิม48280เปิด, ใหม่48380ยังไม่เปิด; WinRM5985/SMB445ไม่เปิด; ICMPไม่ตอบ ไม่สรุปว่าเครื่องoffline
- Diagnostic PLKH bus0xFE packet16bytesตามproto ส่ง3ครั้ง/พอร์ต48300..48304 ตอบ15/15: game5.650/9.094/9.827ms, chat9.482/10.078/10.068ms, mic11.635/9.670/10.081ms, return2.667/2.433/1.749ms, music8.004/10.026/9.836ms
- รอบprobeแรกใช้fixture14bytesผิดขนาดจึงไม่นับผลtimeoutเป็นpacketloss; แก้รูปแบบตามencode_hello_with_flagsและทวนสำเร็จ ไม่เปลี่ยนruntimeแก้ปัญหาfixture
- ไม่อ่านremoteprivate settings, ไม่หยุดstream, ไม่ส่งcapture/start/mute/configหรือdeployคำสั่ง; ยังไม่มีกลไกremoteexecuteที่ยืนยันได้ และยังไม่ติดตั้ง4.0.1บนเครื่องเกม
- ผลนี้เป็นnetworkroundtripบน4.0.0เท่านั้น ไม่ใช่video/micend-to-endหรือAV/gamep99ตามเกณฑ์15นาที; ขั้นต่อไปแพ็กใหม่/ทดสอบlocalแล้วให้ติดตั้งทั้งสองฝั่งก่อนตรวจรับจริง

## 2026-12-28 · 3.13 · checkpoint migration dependencies
- ทวนเฉพาะ studio_identity_probe_accepts_only_our_local_server หลังแก้wildcardfixtureผ่าน1/1 (0warnings)
- พบinstaller taskfirewallเดิมcheckedonceอาจไม่เพิ่มTCP48380ตอนupgrade จึงให้defaultcheckedทุกครั้งแต่ผู้ใช้ยังuncheckได้; Senderhelperต้องส่งTASKS=firewallอย่างชัดเจนสำหรับsilentupgrade ไม่เลือกdesktop/autostartใหม่
- เพิ่มADR0007เรื่องHTTPidentity/coexistence/schema5และROLE, Glossaryเพดานbitrate, READMEคำเตือนportmigration/สถานะlocalhotfix และCHANGELOG4.0.1(unreleased); ไม่แก้historicalphaseclaims
- rootยังรักษา3.12snapshot ไม่แตะupstream originals; source/staged/setupต้องเป็น4.0.1ตรงกันก่อนส่งต่อ ยังไม่markpackageผ่าน

## 2026-12-28 · 3.13 · checkpoint updater transaction ทดสอบจริงยังไม่ผ่าน
- Workspaceรอบรวมหลังfollowupcompileผ่าน แต่ OBS syntheticatomichelper successcaseล้มที่assert run(script); DSP8ผ่าน/OBS34ผ่าน1ล้ม1ignored จึงหยุดก่อนproto/Senderและก่อนbuild/package
- ส่งกลับให้updateragentเก็บstderrแบบredactfixturepathและแก้จากPowerShellที่executeจริง ไม่ลดassert ไม่ markผ่านจากparserอย่างเดียว ไม่มีinstalledDLLถูกแตะ
- H2641080p60syntheticreleasebenchก่อนหน้า: Enc90/90,58.5fps,p50=4.15/p95=6.53/p99=8.05/max=8.47ms; DecHW89/90 (startupbuffer1),errs0,drain0,86fps,p50=10.83/p95=17.23/p99=20.37/max=51.16ms; FECrowsให้ตรวจไฟล์jsonl ไม่เทียบhistoricalผลเป็นbefore/afterเพราะเงื่อนไขต่างกัน
- BenchstatusPASSตามเกณฑ์script ไม่ใช่guarantee60fps15นาที/gamep99/AVend-to-end; ยังต้องแก้ข้อทดสอบupdaterก่อนแพ็ก4.0.1
- หลักฐาน: dist/validation/phase-3.13-cargo-tests.txt, phase-3.13-1080p60.jsonl และphase-3.13-1080p60.txt

## 2026-12-28 · 3.13 · checkpoint updater actual transaction ผ่านหลังแก้ environment/interop
- Rootcauseของhelpertest: inherited PSModulePathจากPowerShellคนละeditionทำให้WindowsPowerShellchildหาGet-FileHashไม่พบ; เปลี่ยนhashhelperเป็น.NETSHA256และenv_remove(PSModulePath)เฉพาะchild ไม่เปลี่ยนenvironmentถาวร
- ต่อมาทดสอบfaultrollbackพบ.NETFile.Replace backup$nullถูกPowerShellแปลงemptystring; ใช้[NullString]::Valueให้ตรงinterop แล้วactualsynthetictransactionผ่าน1/1(6.37s),0warnings
- Testไม่ลดassert: badSHAไม่แก้old, successnew+originalbackup, faultหลังreplaceคืนold+รักษาpriorbackup; ใช้เฉพาะTEMPfixtureและตรวจcanonicalparentก่อนrecursivecleanup ไม่มีinstalledDLLถูกแตะ
- ทั้ง3PowerShelltemplatesparseผ่าน; delayedbusyrecheck Sender/OBSและTASKSfirewallลงครบ กำลังรันworkspaceใหม่+releasepackageจริง
- Linkcheckเอกสารที่เกี่ยวข้อง99localtargetsไม่พบmissing; testscript syntaxNode/Pythonผ่าน ยังรอbinaryE2E/OBSsmokeและhashartifactใหม่

## 2026-12-28 · 3.13 · checkpoint workspace135ผ่าน / buildติดcompilerpath
- `cargo test --workspace --offline --locked` isolatedLOCALAPPDATA, incremental0/jobs2: DSP8/OBS35/proto12/Sender80 =135passed,0failed,ignored4,0warnings รวมactualatomicupdatertransactionแล้ว
- Buildถูกหยุดก่อนcompileRelease: scripts/build.ps1 หาInnoSetupไม่พบ เพราะcommandยังใช้LOCALAPPDATAที่แยกไว้สำหรับtests ทำให้ค้นcompilerในtestdataแทนตำแหน่งติดตั้งจริง
- ขั้นต่อไปยืนยันISCCจริงแยกจากtestenvแล้วส่ง-Isccแบบabsoluteให้build ไม่ติดตั้งcompilerใหม่หรือเปลี่ยนsettingsผู้ใช้ ไม่เรียกinstallerจริง

## 2026-12-28 · 3.13 · checkpoint build/package และ OBS smoke ผ่าน / แก้สมมติฐาน fixture
- Release build 4.0.1 ผ่านใน87วินาที (0 compiler warnings); Inno Setup6.7.3 compile5.094วินาทีผ่าน มีSetup/source.zip/notices/manifestครบ ยังไม่ติดตั้งหรือpublish
- `python scripts/test-obs.py` บนlibobs33.0.3โหลดpluginv4.0.1 ผ่านชื่อ/properties4แหล่งและClean shutdown; แยกLOCALAPPDATAสำหรับsmoke
- Live integrationหยุดเพราะfixtureassert private_new_apps=true แต่ซอร์สเดิมv4.0.0/ปัจจุบันDefault=false ไม่ใช่migrationเปลี่ยนprivacy; แก้testไม่สมมติค่าdefaultและตั้งstrictprivacy=trueอย่างชัดเจนในmigrationfixtureเพื่อตรวจการรักษาค่า ห้ามเปลี่ยนprivacydefault/ค่าผู้ใช้เพื่อให้testผ่าน
- รอรันทวนlivebinarypreview/UI/migration/idle/updatecheckและตรวจhashก่อนส่งต่อ ไม่อ้างend-to-endผ่านจากOBSsmoke
2026-12-29 [3.18](docs/phases/3.18-frame-pacing.md) เริ่มจาก 4.0.5 พบ OBS encode skip 89% และ API เครื่องเกม timeout ตรวจ cadence และ benchmark ต่อ
2026-12-29 เฟส 3.18 เพิ่มตรวจ Twitch แบบ offline ตามคำขอ ใช้ OBS portable แยกและภาพจำลองเทียบ QSV TU4 1706x960 กับ TU7 1080p60, ปิด rescale ซ้ำ ตรวจ log skip และ output ไม่ไลฟ์ ไม่อ่านคีย์ โปรไฟล์จริงยังเดิม
2026-12-29 3.18 scripts/test-obs-qsv.py ครั้งแรก ffmpeg ไม่มี lavfi จึงเปลี่ยนเป็นส่งภาพลายเคลื่อนไหว rawvideo ผ่าน pipe และตรวจไฟล์จริง
2026-12-29 3.18 portable ขาด core aja ทำให้ไม่โหลด rtmp_common จึงทดสอบด้วย core ครบ แยก config. matrix Intel UHD 1080p 60 ได้ 58.1 และ 120 ได้ 96.4 HW-CAPPED. เปิด Twitch Apex 2:50 ได้ ภาพตัวอย่างไม่พอวัด fps
2026-12-29 3.18 OBS portable TU4 บันทึกจบ 592/1409 skip 42% render lag 2.4% แต่ปิดหน้าต่างซ่อน timeout จึงเลิกใช้ minimize. แก้ไฟล์ UI ด้วย UTF8 หลัง cp874 อ่านไม่ได้. แก้ screen.rs pacing/โหมด Wi-Fi/UDP และ OBS lib.rs + screen_zerocopy.rs เทียบ interval จริงตาม upstream ทดสอบ build 4.0.6 ต่อ
2026-12-29 3.18 ผู้ใช้อนุญาตปรับโปรไฟล์จริงเมื่อผ่านและสำรองเฉพาะค่าเดิม. TU7 มีงาน compile ซ้อนและ OBS สำเนาค้าง 1080p skip 94.9% 720p 24.9% ใช้สรุป A/B ไม่ได้ ปิดสำเนาเก่าหลังบันทึกแล้ว เตรียมเทียบซ้ำไม่มี build และเพิ่ม x264 หาก QSV ยังไม่ผ่าน. ยังไม่แก้โปรไฟล์จริง
2026-12-29 3.18 cargo test --manifest-path components/pulselink/Cargo.toml --workspace --offline --locked ผ่าน 144 (8/39/12/85) ข้าม 4 รวม cadence และ OBS interval. dist/validation/phase-3.18-tests.txt. ขั้นต่อไปตรวจ hash, smoke และเปรียบเทียบไฟล์ OBS ตามจำนวนภาพเคลื่อนไหวจริงและ log. เตรียมสำรองเฉพาะค่า OutputCX/CY, RescaleFilter/Res และ encoder หากผ่าน
2026-12-29 3.18 scripts/build.ps1 + Inno 6.7.3 ผ่าน 4.0.6 release build 88 s, SHA256 ทั้ง 5 รายการและ sidecar ตรง, zip testzip ผ่าน, JS syntax ผ่าน. setup ca11903dfbfb4cd69a97e4f62db6591753691beef53b3d60c1610643b82fbe7b. ยังไม่ติดตั้ง ไม่เผยแพร่. รอ OBS A/B, smoke. ย้อนโปรแกรมด้วย installer 4.0.5
2026-12-29 3.18 รอบแยกงาน scripts/test-obs-qsv.py baseline fast cpu 720 ใน dist/validation/phase-3.18-final-obs.txt. TU4 skip 1.4%, x264 57.4%, TU7 1080p/720p ไม่มี log skip หรือ render lag และวัดภาพเปลี่ยน 59.96 ทั้งคู่ (ffmpeg crop 96x16 เว้นหัวท้าย 60 เฟรม) phase-3.18-motion.txt. เลือก TU7 1080p60 ไม่ rescale ซ้ำ ใช้สิทธิ์ที่ผู้ใช้อนุญาต สำรอง dist/backups/phase-3.18-obs/original.json ก่อนปรับโปรไฟล์จริง
2026-12-29 3.18 ผู้ใช้ขอ push main และเผยแพร่ GitHub Release v4.0.6 พร้อมผลประมาณทุกขนาด. origin/main ตรง 9963920, ล่าสุด v4.0.5 ไม่มีแท็กชน. แผนตรวจ zip กับ source, SHA256 6 assets และ latest ผ่าน API ป้องกันไฟล์ผิดรุ่น ไม่แนบข้อมูลผู้ใช้. เริ่ม scripts/bench-video-matrix.py ทุกขนาด แยกจากผลสองเครื่อง. ถ้า release ผิดให้หยุดเผยแพร่และใช้ v4.0.5 ระหว่างแก้
2026-12-29 3.18 push main 6a5c930 ผ่าน เตรียม GitHub Release พร้อมตรวจ SHA256 ก่อน publish. runtime ใน zip ตรงกับ commit ต่างเฉพาะ Markdown ที่บันทึกผลภายหลัง
2026-12-29 เผยแพร่ [v4.0.6](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.0.6) แล้ว Git tag 6a5c930 ตรง main ณ เวลาที่ปล่อย. assets 6 ไฟล์ digest GitHub ตรง SHA256 ทุกไฟล์. latest สาธารณะครั้งแรกยังเห็น 4.0.5 ตรวจซ้ำแบบไม่ใช้ cache และแบบยืนยันบัญชีเป็น 4.0.6. ยังไม่ได้ทดสอบติดตั้งสองเครื่องหรือไลฟ์จริง. รอผล benchmark ทุกขนาด
2026-12-29 เริ่ม 3.19 บันทึกวิเคราะห์ฝั่งเกมตามคำขอและเตรียมปล่อย 4.0.7 หลังทดสอบ ดู docs/phases/3.19-sender-diagnostics.md
2026-12-29 เฟส 3.19 เพิ่มปุ่มส่งออก Logs ที่ตั้งค่า ต้องอ่านได้เฉพาะ loopback รวมไฟล์เก่าและใหม่เป็น JSONL ทดสอบดาวน์โหลดจริงและป้องกันไม่ให้อ่าน path อื่น. 3.18 แยก benchmark สำเร็จครบ 32 ชุด Intel UHD บันทึก dist/validation/phase-3.18-bounded.jsonl
2026-12-29 3.19 implemented บันทึกและส่งออกจาก components/pulselink/crates/pulselink-studio/src/{main,screen,server,video_log}.rs และ ui/index.html รุ่นใน manifests/lock/installer ตรง 4.0.7. cargo test --workspace --offline --locked ผ่าน 146 ข้าม 4 รวมหมุนไฟล์รวมสองรุ่นและ timing. scripts/test-stream-smoothness.py กับ test-studio-ui.mjs เพิ่ม --ui --logs. รอทดสอบจริงก่อนปล่อย
2026-12-29 3.19 build ผ่าน libobs 4/4 แต่ Edge Runtime.evaluate timeout 10s ที่ scripts/test-studio-ui.mjs. ยังไม่ปล่อย เพิ่มตำแหน่งตรวจและขยาย timeout ของ runner เป็น 25s เพื่อระบุสาเหตุ
2026-12-29 3.20 แก้ปัญหาจาก logs 4.0.7 region 1916x1080 H264 gpu_path false 51/51 samples, 60→26.6 และ 120→28.9 fps. OBS เดิม 4.0.5 Moonlight CPU BGRA overflow ซ้อน. เป้าหมาย 4.0.8 เพิ่มความสำเร็จ D3D11 และปรับ fallback ทดสอบ 1916/1920, log สาเหตุ, ลดการเปิดซ้อน, ตรวจ cargo/build/OBS/loopback และตรวจสองเครื่องเมื่อเข้าถึงได้. เสี่ยง DPB/ภาพเพี้ยนหรือการตั้งค่าหาย ห้ามข้าม privacy. ย้อนด้วย 4.0.7 และสำรองก่อนปรับ OBS. ตรวจ setup 4.0.7 hash ตรง handoff
2026-12-29 เฟส 3.20 เพิ่มแก้คลิกขวาออกจากถาดแล้วหน้าต่างยังค้างและเปิดใหม่หลังอัปเดต. ตรวจเฉพาะ UI ของแอป ห้ามปิด browser อื่น. ตรวจ process หลัง quit และทดสอบ helper. พบ installed plugin ProgramData hash รุ่น 4.0.5 เครื่องเกม API timeout. เป้าทดสอบใช้ loopback และสำรองไฟล์จริงก่อนปรับ
2026-12-29 เริ่ม 3.28 จาก 4.1.2 ที่ตรวจ binary แล้ว ดู docs/phases/3.28-stream-and-moonlight.md. เป้าหมายปุ่มหยุด Moonlight, OBS Tools หลัง restart, 120fps และเสียงช้า.
2026-12-29 3.28 implemented: Sender แจ้ง Moonlight หน้าแรกและปุ่มเฉพาะ local/paired OBS, authenticated bridge stop_moonlight กัน live/record/quit host, OBS shell lifecycle และปรับเสียงทีละ -10ms, ปรับ cadence กับเพดาน auto Wi-Fi แบบมีเงื่อนไข. เตรียมทดสอบและปรับ scene 4.1.2 หลังสำรอง เฉพาะ hidden_behavior ของ Moonlight และ jitter ของ PulseLune จาก 15 เป็น 10ms เท่าค่าเริ่มต้น. โควตาการอนุมัติครั้งก่อนทำให้คำสั่งยังไม่ได้แก้ฉากจริง.
2026-12-29 3.28 สำรอง Untitled.pre413.bak นอก repo. ตรวจครั้งแรกพบ jitter 8 จุด จึงยกเลิกก่อนเขียนแล้วแยก 4 PulseLink ออก ตรวจ JSON หลังแก้เฉพาะ 4 PulseLune jitter_ms=10 และ Moonlight hidden_behavior=1. cargo test --workspace --offline --locked ผ่าน 164 ข้าม 4 (8/43/12/101) รวม bridge guards, panel auth+close, FPS phase และ Wi-Fi Auto. หลักฐาน dist/validation/phase-3.28-tests.txt. ขั้นต่อไปตรวจ UI mock, build, libobs และการติดตั้ง

2026-12-29 3.28 build.ps1 ผ่าน Setup 9c09c4e9… libobs test-obs.py clean shutdown, test-stream-smoothness.py --preview --ui --logs ผ่าน mock ปุ่ม Moonlight, preview, persistence, export 2082 packets 3 samples บน i5-12500H UHD. ผู้ใช้ยืนยัน Latest และติดตั้ง OBS. Replace ใน ProgramData ครั้งแรก access denied ตรวจ SHA เดิม 56ad72b1… ยังครบ จะใช้สิทธิ์ admin สำรองและตรวจ DLL แล้วปล่อย GitHub. ยังไม่มีผล RTX 3060 สองเครื่อง

2026-12-29 3.28 UAC รอบแรก exit 1 ไฟล์เดิมยังตรง 4.1.2 จะส่งคำสั่งบรรทัดเดียวพร้อมรหัสแยกขั้นและตรวจ hash

2026-12-29 3.28 ติดตั้งแล้ว C:/ProgramData/obs-studio/plugins/pulselune-obs/pulselune-obs.dll SHA256 f5ad8333ec108334a34e5c66369445cdf307a164cb40835a9a386b18787496f8 ผ่าน UAC. ย้อนเมื่อ OBS ปิดด้วยไฟล์ข้างกัน pulselune-obs.dll.pre413.bak (56ad72b1…) และ Untitled.pre413.bak. test-obs.py --plugin ที่ติดตั้ง 4/4 v4.1.3 clean shutdown, node --check ทั้งสอง UI ผ่าน. เพิ่ม CHANGELOG.md. ต่อไปเผยแพร่ 6 assets ตรวจ digest และรอทดสอบสองเครื่องจริง รวมการปิด panel เมื่ออัปเดตครั้งถัดไป

2026-12-29 3.28 เผยแพร่แล้ว [v4.1.3](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.1.3) tag 4cffb01 ตรงกับ release commit. ตรวจ GitHub Latest public draft=false, 6 assets SHA256 ตรงครบ รวม source ZIP 192 ไฟล์ที่อยู่ใน git เท่านั้น. ลิงก์ภายใน 3.28 จาก HANDOFF, CHANGELOG, index ผ่าน. TCP Sender 48380 ไม่ตอบใน 2.5s จึงยังไม่ได้อัปเดตเครื่องเกมหรือวัด Twitch จริง. ต่อไปทดสอบ RTX 3060 เคลื่อนไหว 15 นาที 1080p60/120 วัด FPS และ A/V พร้อมทดสอบปิด Moonlight และอัปเดต panel จริง. ย้อนด้วย 4.1.2 และไฟล์สำรองข้างต้น
