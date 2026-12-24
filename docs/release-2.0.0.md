# รายงานส่งมอบ PulseLune Studio **`v2.0.0`** (Major Production Release)

วันที่: **2026-12-24** · คลังซอร์ส: `https://github.com/puripong1st/PulseLune-Studio` (private)

## สรุปความสามารถหลักใน `v2.0.0`
1. **Zero-Copy D3D11 + HW H.264/HEVC Encode & Decode (`pulselink-studio/src/h264_mf.rs`, `pulselink-obs/src/video_decoder.rs`):**
   - ผูก `D3D11CreateDevice` + `ID3D11Multithread` + `IMFDXGIDeviceManager` (`MFT_MESSAGE_SET_D3D_MANAGER`) + `MF_LOW_LATENCY = 1` + IDR keyframe request
   - ยืนยันจริงบน Intel Quick Sync (i5-12500H / Win11 Build 26200): `openable=true`, `benchmarked=true`, **`1.2 ms`**, ปล่อย **Annex-B H.264 start code จริง (`pulselune_qsv_test.h264`, 203 B)**
   - Negotiate `X-PulseLune-H264: 1` พร้อม Smart Auto-Fallback เป็น CPU JPEG อัตโนมัติโดยไม่ตัดการเชื่อมต่อ OBS
2. **Direct PulseLune Control Bridge (TCP+JSON พอร์ต `48286`) + 60-Second Setup Wizard + QR PulseLune Deck:**
   - เชื่อม Gaming PC Sender ↔ ปลั๊กอิน OBS โดยตรง (ไม่ต้องเปิด OBS WebSocket เอง)
   - **Panic BRB แตะเดียว** (สร้าง/สลับฉาก `"PulseLune BRB"` + ปิดเสียงทั้งสองเครื่อง) และยืนยัน 2 จังหวะสำหรับ `record_stop` / `live_start` / `live_stop`
   - Pure-local ISO/IEC 18004 SVG QR Code (`ui/qr.js`, zero CDN/deps) → `/deck?pin=XXXXXX` เติม PIN อัตโนมัติ
3. **Stream Auto-Pilot, Dual-PC Self-Heal (real live telemetry), Stream Hub Tools Panel:**
   - `autopilot.rs`, `self_heal.rs` (อ่าน loss/jitter/sync/Wi-Fi จริงจาก `telemetry::snapshot_sources()`)
   - `OBS → Tools → PulseLune Settings`: เพิ่มปุ่ม **Bridge Pair PIN**, **Panic BRB**, และ **บันทึก Replay** (Pure Rust/Win32 Dark UI, 0 WebView2, ~0% idle CPU)
4. **Offloaded VoiceFX + Zero-Lag Privacy Shield (250ms cache) + Vertical 9:16 ClipWall:**
   - `voice_fx.rs` (ย้าย `MicDspProcessor` + soundboard cues ไปเครื่องสตรีม)
   - `privacy_shield.rs` (ปิดบังหน้าต่างธนาคาร/รหัสผ่าน/2FA/Steam Key/Discord DM/`.env` อัตโนมัติก่อนออกจากเครื่องเกม พร้อม **250ms window-enum cache** ลดภาระ CPU 60 FPS)
   - `ClipWall` (9:16 TikTok/Shorts crop metadata, กันคลิปติด privacy)
5. **ตัวติดตั้ง `.exe` สองภาษาใหม่ (`installer/PulseLune.iss`):**
   - `Thai.isl` + `Default.isl`, แบนเนอร์ Obsidian Dark, หน้าอธิบายบทบาทชัดเจน, กฎ Windows Firewall เฉพาะ `profile=private`, Desktop shortcut, ลบปลั๊กอิน Legacy `bin\64bit\`, `{commonstartup}` optional autostart (**0 Inno warnings**), `obs64.exe` check, และหน้าสรุป "ขั้นต่อไปหลังติดตั้งเสร็จ"

## ผลทดสอบจริง (`v2.0.0`)
- `cargo test --workspace --offline`: **81/81 ผ่าน (0 warnings)** (5 DSP + 22 OBS + 5 proto + 49 Sender)
- `cargo build --release --workspace --locked`: **0 warnings, 0 errors** (49.40s)
- `ISCC.exe installer\PulseLune.iss`: **0 warnings, 0 errors** (2.67s)
- `libobs 33.0.3`: โหลด `pulselune-obs.dll` `v2.0.0` ครบ 4 รายการ + Tools panel (`LOCAL_OBS_SHA256` ตรง hash)
- Full Live E2E (พอร์ตแยก `48380`): **ผ่านทุกกรณี** (`/api/state` v2.0.0, token mask, CSP `img-src`, `/api/screen/preview` `200 image/jpeg` 9,747 B นอก Panic / `500` ใน Panic, HW H.264 `1.2 ms`, static assets, OBS bridge pair/scene/record confirm, Deck deny 403/panic BRB, LAN security block `/api/obs/status=403`)

## SHA-256 (`v2.0.0`)
```
c7e1f42cb36059f65f2b61701a5af2c278aed94650e8dc7d899108ddd718f9e3  PulseLune-Studio-2.0.0-Setup.exe
b884d9442919f9c2fe2db4bd73d74be20827bac427cb805220d6eabcf8c221ff  PulseLune-Studio-2.0.0-source.zip
968dcb823f0b2f997902a520333a62db9ca5ce1e1020e463121573680f06700b  PulseLune-Sender.exe
accbbe23c9712d4634ac1818264cdd191a71bc4b3c918407696e9f362d041980  pulselune-obs.dll
ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9  THIRD-PARTY-NOTICES.txt
```

## ข้อจำกัดและ Two-PC Quick Verification Checklist
- **Unsigned binary:** ยังไม่มี Code Signing Certificate — ตรวจยืนยันความถูกต้องด้วยค่า SHA-256 ด้านบนก่อนรัน (SmartScreen อาจเตือน Unknown Publisher ให้กด More info → Run anyway)
- **รายการทดสอบเพิ่มเติมสำหรับผู้ใช้สองเครื่องจริง:** ดู [two-pc-checklist.md](two-pc-checklist.md) (Wi-Fi/LAN 2 เครื่อง, ไมค์ฮาร์ดแวร์, หน้าต่าง OBS Studio GUI, และ HTTPS/TLS บน iOS/Android)
- **อัปเกรดเครื่องปัจจุบัน:** รัน `PulseLune-Studio-2.0.0-Setup.exe` (UAC) เพื่อแทนที่ `C:\Program Files\PulseLune Studio\PulseLune-Sender.exe` รุ่น `1.0.0-rc.1` (PID `7148`) และลบปลั๊กอิน `bin\64bit\` แบบ Legacy
