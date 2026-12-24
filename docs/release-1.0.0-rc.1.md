# รายงานส่งมอบ PulseLune Studio `1.0.0-rc.1`

วันที่: 2026-12-24  
สถานะ: **Release Candidate (`1.0.0-rc.1`)** — โค้ดและชุดทดสอบในเครื่องครบตามแผน 0.4–1.0 แต่ **ยังไม่อ้างว่าเป็นรุ่นจำหน่าย `1.0.0`** เพราะรอผลทดสอบสองเครื่องจริง ไมค์ฮาร์ดแวร์ มือถือ iOS/Android (TLS) และใบรับรองลงนามโค้ด

## ไฟล์ส่งมอบและ SHA256

| ไฟล์ | SHA256 |
| --- | --- |
| `dist/PulseLune-Studio-1.0.0-rc.1-Setup.exe` | `b40b41c3757ad25e5a2d0b94d25d2ac3d062120c7a2bafa302a858ff2089b6e2` |
| `dist/PulseLune-Studio-1.0.0-rc.1-source.zip` | `2f18c5126b02577528f9043074c17df627c1c299d73b71ed01d53b5264efe5a3` |
| `dist/stage/sender/PulseLune-Sender.exe` (ตรงกับ `target/release`) | `4c8ddf3c32310fe6046646807532c5a54694cd2f3a446487105ab5ff0c318296` |
| `dist/stage/obs/pulselune-obs.dll` (ตรงกับ `target/release`) | `ca7325aca38338c47d86d468088751790efb52aef68ff4252eeda4359287f986` |
| `dist/stage/THIRD-PARTY-NOTICES.txt` (72 dependency notices) | `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9` |

### อัปเดตจาก GitHub ส่วนตัว (`puripong1st/PulseLune-Studio`)
- `config.rs`, `pulselink-studio/src/updater.rs`, และ `pulselink-obs/src/updater.rs` ชี้ไปที่ **`puripong1st/PulseLune-Studio`** แล้ว
- รองรับการตรวจอัปเดตทั้ง **public** และ **private** repo (อ่าน token จาก **Settings → อัปเดตโปรแกรม → Token สำหรับคลังส่วนตัว** หรือตัวแปรแวดล้อม `PULSELUNE_GITHUB_TOKEN`) โดยไม่ส่งคืน token ผ่าน `/api/state` และตรวจ `SHA256SUMS.txt` อย่างเข้มงวดก่อนเปิดติดตั้ง
- ปฏิเสธการติดตั้งอัปเดตระหว่างส่งภาพ ส่งเสียง หรืออยู่ใน Panic Mode
- หมายเหตุ: เนื่องจากคลังเป็นแบบ **Private** การตรวจอัปเดตอัตโนมัติในโปรแกรมต้องใส่ GitHub Fine-grained PAT แบบอ่านอย่างเดียว (`Contents: read` + `Metadata: read` เฉพาะคลัง `PulseLune-Studio`) หากไม่ใส่ GitHub API จะคืน HTTP 404 เพื่อป้องกันข้อมูลคลังส่วนตัว

ใบอนุญาตที่รวมอยู่ในตัวติดตั้ง: `LICENSE-PulseLink.txt`, `LICENSE-Moonlight.txt`, `LICENSE-Sarabun.txt`, `THIRD-PARTY-NOTICES.txt`

## ผลตรวจรับตามเฟส (แยกชัด Planned / Implemented / Tested / Pending Hardware)

| เฟส | สถานะ | หลักฐานที่ผ่านจริงบนเครื่องนี้ | งานที่ยังรออุปกรณ์/สิทธิ์ภายนอก |
| --- | --- | --- | --- |
| 0.4 | implemented / tested ในเครื่อง | แก้ Mute fail-closed, `mic_muted_atomic` packet gate, `obs_muted` isolated gate, `has_custom_obs_mix`, ถอด fallback `activate_default_render`; บน dev.2 ผ่าน Rust 46/46, UI 36/36, 390×500, libobs 33.0.3, idle 0.0194% | isolated native per-app capture เมื่อเปิด privacy, ไมค์จริง, Windows DPI จริง, สองเครื่องจริง |
| 0.5 | implemented / tested unit & live API | `display_list`/`enumerate_windows` พร้อม index/DPI, `private_video_apps` + `privacy_masks` วาดกรอบทึบก่อน JPEG encode, window-lock, multi-source slot registry (สูงสุด 4 ใน Advanced Mode), `source_id` ใน OBS plugin, atomic stage/commit/cancel, `SETTINGS_SCHEMA = 3` (backup `.pre-0.5.json`) | ถอดจอจริง, เปลี่ยน DPI จริง, รับสองภาพพร้อมกันข้ามสองเครื่อง |
| 0.6 | implemented / tested unit & live API | DXGI + Media Foundation HW encoder probe (เครื่องนี้พบ Intel Quick Sync + H.264/HEVC/AV1 MFTs อย่างละ 2 ตัว, `active_transport: "cpu_jpeg"`), `0xFE` preflight network test, `BoundedFrameQueue`, `QosController` (`Competitive` vs `Story`, `Eco`/`Balanced`/`Ultra`/`SmartAuto`) | สลับ wire transport จาก CPU JPEG เป็น HW bitstream, benchmark Wi-Fi/LAN และเฟรมไทม์เกมจริง |
| 0.7 | implemented / tested unit & live API | `deck.rs` + `ui/deck.html` (ของ PulseLune เอง ไม่มี UR-DECK), CSPRNG PIN/QR ใช้ครั้งเดียว, revoke, permissions (`broadcast`/`camera` ปิดเป็นค่าเริ่มต้น), request-ID replay & TTL guard, Panic override, secret-free layout export; ผ่าน `test-100-e2e.py` | ทดสอบ HTTPS/TLS trust บน iOS/Android จริง, OBS control bridge ข้ามสองเครื่อง |
| 0.8 | implemented / tested unit | `replay.rs` (ReplayBuffer ใน RAM 15–300 s+, disk-full/partial/no-overwrite guards, privacy filter), `OutputFlags`, Stream-First backpressure ladder, `run_preflight_check`, `run_macro_steps` abort on Panic | ผูกเข้ากับ muxer บันทึก `.mp4`/`.mkv` จริงใน OBS และทดสอบคลิปจริง |
| 0.9 | implemented / tested เครื่องเดียว | `recovery.rs` (แยก exit kind, ไม่ auto-restart live, `EventTimeline` 200 เหตุการณ์ + secret redaction), `docs/two-pc-checklist.md` | **ยังไม่ได้ทดสอบสองเครื่องจริง** |
| 1.0-rc.1 | built / verified ในเครื่อง | `reset_category` รักษา `private_audio_apps`/`private_video_apps`/`panic_active`, `updater::can_apply_update`, ตัวติดตั้ง Inno Setup 6.7.3 + `source.zip` + `THIRD-PARTY-NOTICES.txt` + `SHA256SUMS.txt` | Code Signing Certificate, ติดตั้งบน Windows สะอาดสองบทบาท, ปรับเป็น `1.0.0` หลังผ่าน 0.9 จริง |

## ผลทดสอบจริงบน `1.0.0-rc.1`

- `cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline`: **64/64 ผ่าน** (5 DSP + 12 OBS + 5 proto + 42 Sender)
- `python scripts/test-obs.py --plugin dist/stage/obs/pulselune-obs.dll`: **ผ่าน** libobs `33.0.3` โหลด `v1.0.0-rc.1` ครบ 4 รายการ + ปิดสะอาด
- `python scripts/test-100-e2e.py`: **exit 0** (OBS `source_id`, Phase 0.5/0.6/0.7/1.0 live API ครบทุกกรณี)
- `python scripts/test-phase-04.py --exe dist/stage/sender/PulseLune-Sender.exe --ui-single --ui-single-width 390 --ui-height 500`: **exit 0**
- เคสหนัก `1180 / 1.5x / 100 แอป` (`th` และ `en`): **PASS ทั้งคู่** (รอบรันรวดเดียว 36 เคสมี `WAIT` 1 เคสภายใต้ RAM ว่าง ~1 GB)
- `python scripts/measure-idle.py dist/stage/sender/PulseLune-Sender.exe --seconds 15` (i5-12500H / 16 logical / Windows 11 Build 26200):
  - CPU เฉลี่ยทั้งเครื่อง: **0.0065%**
  - Peak Working Set: **18.09 MiB**
  - Peak Private: **3.79 MiB**
  - Process write bytes: **0**
- สาเหตุของ error 500 เป็นครั้งคราวใน `test-phase-04.py`: พบชัดเจนว่าเกิดจาก `std::fs::rename` คืน `Access is denied (os error 5)` ระหว่าง OneDrive/Defender จับ lock ชั่วคราวบนโฟลเดอร์ `dist/`

## การคืนค่า (Rollback)

ปิด Sender และ OBS สำรอง `%LOCALAPPDATA%\PulseLune Studio\settings.json` ปัจจุบัน แล้วคืนไบนารี/ตัวติดตั้ง `0.3.1` หรือไฟล์สำรองจาก `dist/backups/phase-0.4-finish/` และ `dist/backups/phase-0.5-start/` โดยใช้ไฟล์ settings `.pre-0.4.json` / `.pre-0.4-audio.json` / `.pre-0.5.json` ที่ตรงรุ่น

ดูรายการตรวจรับที่ยังต้องใช้อุปกรณ์จริงได้ที่ [two-pc-checklist.md](two-pc-checklist.md)
