# แผนพัฒนา PulseLune Studio

[เริ่มรับช่วงงาน](../../HANDOFF.md) · [บันทึก](../PROGRESS.md) · [ข้อกำหนด Q1–Q20](../audio-and-capture.md) · [Deck](../pulselune-deck.md)

รุ่นเป็นเป้าหมาย ไม่ใช่กำหนดส่ง งานข้ามเฟสเริ่มล่วงหน้าได้ แต่ต้องผ่านเกณฑ์ของงานที่พึ่งพาก่อนปล่อย เวอร์ชัน 0.1 และ 0.2 มีไฟล์เก่าใน dist ไม่มีหลักฐานเพียงพอให้สรุปผลย้อนหลัง

| เฟส | งาน | สถานะ |
| --- | --- | --- |
| [0.3.0](0.3.0.md) | ฐาน Windows | มีตัวติดตั้ง |
| [0.3.1](0.3.1.md) | แยกงานค้างและแก้การทดสอบ | ชุดส่งมอบผ่านในเครื่อง |
| [0.4](0.4.md) | มิกเซอร์และความเป็นส่วนตัว | โค้ดและชุดตรวจในเครื่องผ่าน (รอ isolated native / ไมค์จริง / สองเครื่อง) |
| [0.5](0.5.md) | เลือกภาพและป้องกันภาพหลุด | โค้ด/unit/live API ผ่านใน `1.0.0-rc.1` (รอถอดจอ/DPI/สองเครื่อง) |
| [0.6](0.6.md) | เข้ารหัส GPU และ Wi-Fi | โค้ด/probe/QoS ผ่านใน `1.0.0-rc.1` (รอ HW bitstream & Wi-Fi/LAN สองเครื่อง) |
| [0.7](0.7.md) | PulseLune Deck และ OBS Control | โค้ด/API/security ผ่านใน `1.0.0-rc.1` (รอ iOS/Android TLS & สองเครื่อง) |
| [0.8](0.8.md) | Replay และตรวจความพร้อม | โค้ด/unit ผ่านใน `1.0.0-rc.1` (รอ muxer จริงใน OBS) |
| [0.9](0.9.md) | ตรวจรับสองเครื่อง | โค้ด recovery/timeline ผ่าน (รอเครื่องเกมที่สองจริง) |
| [1.0](1.0.md) | เตรียมจำหน่าย | `1.0.0-rc.2` build/package/SHA256 ครบ (รอลงนามและผล 0.9 จริง) |
| [เฟส A](1.1-phase-a.md) | OBS Control Bridge จริง + 60-Second Setup Wizard + QR PulseLune Deck | `1.0.0-rc.3` ผ่านในเครื่องเดียว (รอทดสอบสองเครื่องจริง / OBS GUI) |
| [2.1](2.1-zero-copy-h264-hevc.md) | Zero-Copy D3D11 + HW H.264/HEVC Encode/Decode + ตัวติดตั้งสองภาษาใหม่ | **`v2.0.0`** ผ่านครบ 0 warnings (QSV H.264 Annex-B `1.2 ms`) |
| [2.2](2.2-stream-hub-autopilot-selfheal.md) | Stream Hub + Smart Stream Auto-Pilot + Dual-PC Sync & Network Self-Heal | **`v2.0.0`** real telemetry + Tools buttons ผ่านครบ |
| [2.3](2.3-voicefx-privacy-replay.md) | Offloaded VoiceFX/Soundboard + Zero-Lag Privacy Shield + 9:16 Replay Clip Wall | **`v2.0.0`** 250ms cache + 9:16 ClipWall ผ่านครบ |
| [3.2](3.2-full-audit-fixes-and-upgrades.md) | Full 6-Agent Audit Fixes + CPU/RAM/GPU Cuts + Security & Pro Upgrades | ผ่านครบ (`v3.2.0`) |
| [3.3](3.3-ui-603010-audit-and-readme-seo.md) | 60:30:10 UI Redesign + 21 UI Audit Fixes + README/SEO/Assets | ผ่านครบ (`v3.2.1`) |
| [3.4](3.4-repo-cleanup-and-local-update.md) | Repo Cleanup + Disk Cleanup (`8.96 GB`) + Local Upgrade | เสร็จสมบูรณ์ (รวมใน `v3.3.0`) |
| [3.5](3.5-ux-100-and-60fps-pacing.md) | UX/UI 63→100.0/100 + Smart 6-Key Deck + 60fps High-Res Timer | ผ่านครบ (`v3.3.0`) |
| [3.6](3.6-video-lag-fix-and-obs-ui-redesign.md) | แก้อาการแลคภาพแชร์จอทุกความละเอียด/FPS + ออกแบบ OBS Plugin UI ใหม่ทั้งหมด | ผ่านครบ (`v3.4.0`) |
| [3.7](3.7-connection-reliability-and-firewall-fix.md) | แก้ปัญหาการเชื่อมต่อ Gaming PC ↔ OBS PC ทั้งระบบ (Firewall/Reachability/Auth/Skew/Diagnostics) | ผ่านในเครื่อง + Released (`v3.4.5`) |
| [3.8](3.8-zero-lag-video-pipeline.md) | ลดความหน่วงวิดีโอจาก 1–2 วินาทีลงระดับ Moonlight (Unbuffered/Drain/ICodecAPI/Wi-Fi) | ผ่านในเครื่อง + Released (`v3.4.6`) |
| [3.9](3.9-all-pipeline-ultra-zero-latency.md) | แก้ดีเลย์ครบทุกสายสัญญาณ (D3D11 Zero-Copy Custom Draw, Audio/Mic 5 ms MTU-Safe, Camera Drain, WLAN/qWave QoS) | ผ่านในเครื่อง + Released (`v3.5.0`) |
| [3.10](3.10-audio-fix-realtime-meters-and-ux.md) | แก้เสียงไม่เข้า + หลอดเสียง/เฟดเดอร์เรียลไทม์แบบ PulseLink + Noise Gate ลากสด + ปรับ UX/UI ตั้งค่าง่าย | ผ่านในเครื่อง + Released (`v4.0.0`) |
| [3.11](3.11-readme-visual-showcase-and-seo.md) | อัปเกรด `README.md`/`README.th.md`, ภาพหน้าจอชี้จุดเด่น EN/TH (`v4.0.0`), Banner, Social Preview และ SEO | เสร็จสมบูรณ์ (`v4.0.0` Docs/SEO) |
| [3.12](3.12-screen-camera-preview-fix.md) | แก้ปุ่มดูตัวอย่างหน้าจอ (จอดำ) / พิกัดกรอบปิดบัง / ตัวอย่างกล้องค้าง | ผ่านการตรวจในเครื่อง |
| [3.13](3.13-stream-smoothness-audit.md) | ตรวจ stream smoothness, audio/mic delay, preview และ PulseLink coexistence | 4.0.1 ผ่าน tests/build/package/preview ในเครื่อง · รอทดสอบสองเครื่องและ release |
| [3.14](3.14-fps-cap-and-hw-encoder-fix.md) | แก้อาการ FPS ตัน ~30 FPS, Async HW Encoder Stalls, Bitrate Reopen Storm และ CPU JPEG Fallback | 4.0.2 ผ่าน tests/bench/build/OBS/E2E ในเครื่อง · รอติดตั้งสองเครื่องและ release |
| [3.15](3.15-nvenc-rtx3060-jpeg-fallback-fix.md) | แก้ NVENC/RTX 3060 Fallback ลง CPU JPEG (multi-MFT/negotiation/GPU probe) และแสดงสาเหตุจริงบน UI | 4.0.3 ผ่านในเครื่อง + ผู้ใช้ยืนยันดีขึ้น/หลุดจาก JPEG แล้ว |
| [3.16](3.16-async-pipeline-and-wifi-bitrate-tuning.md) | Async HW Pipeline, Wi-Fi Bitrate (Moonlight-grade) และลด RX Micro-Freeze (`v4.0.4`) | 4.0.4 ผ่าน tests/build/OBS/E2E/idle ในเครื่อง · รวมต่อใน `v4.0.5` |
| [3.17](3.17-moonlight-jitter-fifo-and-gpu-fence.md) | Port Moonlight `GpuJitterFifo` + `D3D11_QUERY_EVENT` Fence + Blt Throttle (`v4.0.5`) | 4.0.5 ผ่าน tests/build/OBS/E2E/idle ในเครื่อง · รอทดสอบสองเครื่องและ release |

เส้นทางย่อ pulselink-* อยู่ใน components/pulselink/crates/ ไฟล์ Rust ที่ระบุเฉพาะชื่ออยู่ใน src ของ crate ก่อนหน้า และ ui อยู่ใน components/pulselink/ui

เมื่อเพิ่มเฟส ให้คัดลอกโครงหัวข้อจากเฟสใกล้เคียง ตั้งสถานะตามหลักฐานจริง เพิ่มลิงก์ในหน้านี้และระบุงานที่ต้องผ่านก่อนเริ่ม

<a id="verification"></a>
## เกณฑ์ส่วนกลางสำหรับแผน 0.3.1 ถึง 1.0

[แผนหลัก Q21–Q35](https://chatgpt.com/space/page_96a19b7c01948191a6604554bec3e25e) · [ข้อกำหนด Q1–Q20](../audio-and-capture.md) · [Deck](../pulselune-deck.md)

เริ่มจาก 0.3.1-1 ตาม [คำสั่งทดสอบ](../../HANDOFF.md) ใช้รหัสงานระบุหลักฐานใน [ประวัติ](../PROGRESS.md) รายการย่อยรวม 33 งานเป็นแผนตรวจรับ ยังไม่มีผลผ่านใหม่

| การตรวจ | วิธีเก็บหลักฐาน |
| --- | --- |
| ทุกรุ่น | บันทึกรหัสงาน รุ่นซอร์สและไฟล์ที่ทดสอบ วันที่ วิธีทำซ้ำ ผลที่คาด ผลจริง ข้อจำกัดและการย้อนกลับ |
| ภาพและเสียง | ทดสอบบนข้อมูลสังเคราะห์ที่ระบุแหล่งชัด ตรวจไฟล์ปลายทางทั้งภาพ เสียง และทุกแทร็ก ห้ามมีข้อมูลส่วนตัวหลุดแม้ช่วงเปลี่ยนสถานะ |
| ประสิทธิภาพ | วัดเครื่องเกมและเครื่อง OBS แยกกัน ระบุ CPU GPU RAM ไดรเวอร์ Windows OBS เครือข่ายและเวลาที่วัด ใช้ฉากเดิม เทียบปิดแชร์ เปิดแชร์ เปิด Deck และเปิด Replay เก็บ CPU GPU RAM เฟรมไทม์ p99 หน่วงภาพและเสียง เฟรม OBS ที่พลาด และการเขียนดิสก์ |
| คุณภาพ | เริ่ม 1080p60 ผ่าน Wi-Fi แล้ว LAN ทวน 720p, 1080p, 1440p, 4K ร่วมกับ 30, 60, 90, 120 FPS ตามฮาร์ดแวร์ที่รองรับ ระบุแยก ผ่าน ไม่ผ่าน ยังไม่ทดสอบ หรือไม่รองรับ |
| ปล่อยรุ่น | กำหนดเพดานประสิทธิภาพตามเครื่องเป้าหมายก่อนทดสอบ ทวนติดตั้งใหม่ อัปเกรด ย้อนรุ่น และตรวจลายเซ็น ข้อมูลส่วนตัวหลุดหรือผลสำคัญขาดให้หยุดปล่อย |

[3.18 ตรวจ FPS และโหลด OBS](3.18-frame-pacing.md)

[3.19 บันทึกวิเคราะห์เครื่องเกม](3.19-sender-diagnostics.md)

[3.20 GPU recovery](3.20-gpu-recovery.md) — `v4.0.8` ผ่านในเครื่อง (154 tests, build, libobs 4/4, E2E/SSE) · Released & local OBS DLL updated

[3.21 Direct NVENC & Stable FPS](3.21-nvenc-direct-and-stable-fps.md) — `v4.0.9` Released & RTX 3060 ยืนยัน `nvenc_d3d11` สำเร็จ (`enc 1.86–1.93 ms`, `60 FPS 59.7–60.6`)

[3.22 Anti-Stall Wi-Fi & PLI Backoff](3.22-anti-stall-wifi-pli-backoff.md) — `v4.0.10` Released & local OBS DLL updated

[3.23 GPU Cursor Compositor](3.23-gpu-cursor-compositor.md) — `v4.0.11` Released (GPU HLSL cursor overlay verified)

[3.24 OBS FPS Sync & Badge Fix](3.24-obs-fps-sync-and-badge-fix.md) — `v4.0.12` Released & local OBS DLL updated (`95a03167...`)

[3.25 Deck 4-Tab, 3-Col Visual Editor, Apps & Chat](3.25-deck-editor-apps-and-chat.md) — `v4.1.0` Released & local OBS DLL updated (`49aa4339...`)

[3.26 OBS Control Center Speed & Smoothness](3.26-obs-panel-snappiness.md) — `v4.1.1` Released & local OBS DLL updated (`e7826932...`)

[3.27 Alt-Tab Flicker, FPS Drop, Audio Latency & Twitch Chat Fix](3.27-alt-tab-flicker-and-audio-latency-fix.md) — `v4.1.2` ผ่านในเครื่อง (161 tests, build, libobs 4/4, Twitch URL check) · กำลังเผยแพร่ Release

[3.28 Stream และ Moonlight](3.28-stream-and-moonlight.md)

[3.29 แก้ Wizard เด้งกลับขั้น 1](3.29-wizard-step-reset-fix.md) — `implemented / tested` ในเครื่อง (รอรวมบั๊กอื่นก่อน bump release)

[3.30 แก้ DXGI Cadence 120 FPS & Telemetry](3.30-dxgi-cadence-and-120fps-telemetry.md) — `implemented / tested` ในเครื่อง (167 tests, libobs 4/4, JSONL ใหม่ผ่าน · รวมปล่อยใน `v4.1.4`)

[3.31 ปล่อย `v4.1.4` & คู่มือแยกเครื่องพร้อมรูปภาพ](3.31-release-4.1.4-and-setup-guides.md) — **Released `v4.1.4`** (167 tests, libobs 4/4, 6 assets verified, 20 screenshots, 26 links OK · รอติดตั้งจริงและทดสอบเกม 15 นาทีสองเครื่อง)

[3.32 P0 Network Optimization (`v4.1.5`)](3.32-wifi-pacing-and-pli-freeze-fix.md) — **Released `v4.1.5`** (`2780bf6`, 6 assets verified, local OBS DLL updated `d9a9c241...`, 173 tests, `libobs 33.0.3` 4/4 · รออัปเดตเครื่องเกมและทดสอบ 15 นาทีสองเครื่องจริง)

[3.33 แก้ไข `Tools → PulseLune Settings` เปิดไม่ขึ้นใน OBS (`v4.1.6`)](3.33-obs-tools-panel-launch-fix.md) — `implemented / tested / installed locally` (174 tests, 0 warnings, `libobs 33.0.3` 4/4 `v4.1.6`, ล้างและติดตั้ง DLL ใหม่สะอาด `a59fdcf4...` · พบ bug wrong-window focus ใน OBS log จริง → แก้ต่อใน `3.34`)

[3.34 ยกระดับ PulseLune Studio สู่ Production Dual-PC (`v4.1.7`)](3.34-production-dual-pc-hardening.md) — `implemented / tested in local / installer built` (`177 tests`, `0 warnings`, `libobs 33.0.3` 4/4 `v4.1.7`, `test-stream-smoothness.py` PASS, live `/api/net/metrics` + `.zip` bundle PASS, Setup `02bd2d917d...`, OBS Profile `Untitled` → `60 FPS` · รอติดตั้ง Admin 2 เครื่อง + ทดสอบ 15 นาทีจริง)
