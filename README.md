# PulseLune Studio · Windows

รุ่นปัจจุบัน: **`v3.2.0`** (Public & Free — MIT License) · [Releases](https://github.com/puripong1st/PulseLune-Studio/releases/latest) · รายการตรวจสองเครื่องจริง: [two-pc-checklist.md](docs/two-pc-checklist.md) · รายงานส่งต่อ: [HANDOFF.md](HANDOFF.md)

## สิ่งใหม่ใน `v3.2.0` (Full 6-Agent Audit + GPU ClearView Privacy + DPAPI Security + Resource Reduction)
- **Privacy Shield & GPU Zero-Copy:** วาดกรอบปิดบัง Obsidian `#070B12` บน GPU (`ID3D11DeviceContext1::ClearView`) ไม่ตกจาก Zero-Copy, Per-Monitor V2 DPI, ข้าม `DWMWA_CLOAKED`, ตรวจ `exe` ก่อน `title`, ASCII word-boundary และหน้าตั้งค่า Privacy Shield ใน Settings
- **Security Hardening:** **Windows DPAPI (`PLDP1:`)** เก็บ token/PAT/`obs_bridge.json`/Deck devices, ย้าย PIN ไป `#pin=` fragment, ล็อกเดาผิด 5 ครั้ง (30 s cooldown), future-TTL (`abs_diff`) + recursive `macro` validation, CSRF `Host`/`Origin`, แก้ self-deadlock `/api/preflight/network`, แก้ XSS `renderRules`
- **ลดภาระเครื่อง (วัดจริงเทียบ `v3.1.0`):**
  - **Working Set (RAM):** `24.24 MiB` → **`19.88 MiB`** (**−18.0%**)
  - **Private Bytes:** `5.08 MiB` → **`3.74 MiB`** (**−26.4%**)
  - **1080p `CPU_bgra_to_nv12`:** `66.34 ms/frame` → **`52.22 ms/frame`** (**−21.3%**)
  - **1080p `GPU_0copy_VP+QSV`:** `11.63 ms/frame` → **`10.75 ms/frame`** (**−7.6%**)
  - **3s `udp-fec` (`h264-gpu-0copy`):** `103 frames / 31.5 fps / 8.07 Mbps` → **`135 frames / 53.1 fps / 10.49 Mbps` (`gpu0c=True`)**
- **Deck Pro & UI Polish:** TH/EN บนมือถือ (`/l10n.js`), `/fonts/*` บน LAN + `keep-alive`, Permission checkboxes, จำมือถือที่จับคู่, Multi-page Deck editor + live `s.layout` sync, Live Canvas Mask/Crop drag preview + ลบทีละกรอบ, `lite_mode` ทำงานจริง, คีย์ลัด (`Ctrl+Shift+M`, `1–5`, `Esc`), opt-in `StreamVoiceFxEngine` ใน OBS `BUS_MIC`, `PLKH(0xFE)->PLKP`
- **ผลตรวจจริง:** `node --check` ผ่าน 4/4 (`487` keys, `0` dups), `cargo test` **87/87 (0 warnings)**, Release & Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS** (deploy `192.168.1.41`), ตรวจภาพหน้าจอจริงครบ 10 ภาพ (`1280×800`, true `390×844`, `844×390`)

---

## ประวัติเดิม · **`v3.1.0`**

## สิ่งใหม่ใน `v3.1.0` (4-Agent Deep Audit: ภาพคมชัด BT.709/NV12 + แก้ลูป/กระตุก + ออก/อัปเดตปลอดภัย + ตัวติดตั้ง Obsidian Dark ใหม่)
- **ภาพคมชัดระดับ Moonlight & จบกระตุก 4 Hz:** เปิด `ICodecAPI` (CBR + LowLatency + B-Frame=0 + `QualityVsSpeed=65` + `ForceKeyFrame`), ล็อก BT.709 limited-range ทั้งต้นทาง-ปลายทาง, ส่ง **`VIDEO_FORMAT_NV12`** ตรงเข้า OBS (แก้ `1088 vs 1080` chroma shift และตัด CPU `nv12_to_rgba`), **3-surface NV12 ring buffer**, Smart Auto Bitrate (`~24.8 Mbps` LAN / `~13.8 Mbps` Wi-Fi + `VCTRL_FLAG_WIFI`), แยกสแกนหน้าต่างส่วนตัวออกจาก `c.frame()` (เลิกกระตุก 4 Hz และเลิก encode JPEG ทิ้งเปล่า)
- **แก้ลูปทำงานหนัก & ค้าง:** `shard_pool` ใน `UdpVideoFecAssembler`, ลบ mutex/DNS จาก RT audio thread, cache `obs_bridge` 2s ใน `/api/deck/state` (เพิ่ม `GET /api/deck/layout` ที่เดิม 404!), จำกัด worker ใน `control_bridge` + bounded `stop_bridge()`, gate `MFEnumDeviceSources` & `CreateToolhelp32Snapshot`, แก้ `URL.createObjectURL` leak ใน Wizard, signature-diff `deck.html` ลด DOM rebuild/reflow
- **ออกจากโปรแกรมสะอาด & Auto-Updater Fail-Closed:** Single-instance mutex (เปิดซ้ำเด้งหน้าต่างเดิม), graceful shutdown (`WM_CLOSE`/`WM_QUERYENDSESSION`), Stable Releases only, exact-filename SHA-256 fail-closed, `-Verb RunAs` + `/COMPONENTS=` + `--tray` + `CREATE_NO_WINDOW` + ห้ามปิด OBS ขณะไลฟ์/อัด + `.bak` rollback บน OBS
- **ตัวติดตั้ง `.exe` ใหม่ (Inno Setup 6.7.3):** **`WizardStyle=modern dark`** + การ์ดปุ่มใหญ่ 3 บทบาท (`bsCommandLink`) + ตรวจ OBS แนะนำอัตโนมัติ + ซ่อน `Components`/โฟลเดอร์หลังติ๊กขั้นสูง + สรุป IP/`Private|Public`/Firewall จริง + `--tray` บน autostart + role-scoped Firewall + ล้าง `bin\64bit` เก่าอัตโนมัติ
- **ผลตรวจจริง:** `cargo test` **86/86 (0 warnings)**, `1080p BENCHMARK`: CPU `66.34 ms` → **`GPU_0copy 11.63 ms` (~5.7×)**, `libobs 33.0.3` **PASS**, **Idle 5s: `0.0314% CPU`, `24.24 MiB WS`, `5.08 MiB Private`**, **Sustained 3s `udp-fec`: `h264-gpu-0copy`, `gpu0c=True`, `plkv_rx=3208`, `kf_shards=184`, `frames=103`, `kbps=8069`, `tcp_eof=False`, `CLEAN_QUIT_RC=0`**

---

## ประวัติเดิม · **`v3.0.0`**

## สิ่งใหม่ใน `v3.0.0` (Precision Broadcast Console + Setup 5 ขั้นตอน + Hardware Deck + Low-Latency Video)
- **Precision Broadcast Console (Zero-Blur OLED `#090C12`):** ออกแบบใหม่ทั้งหมด (`design-system/pulselune-studio/MASTER.md`) — ไร้ `backdrop-filter: blur()`, ไร้ emoji, Left Rail 5 หน้า (`หน้าแรก` | `หน้าจอ` | `เสียง` | `กล้อง & Deck` | `ตั้งค่า`), `48px` Top Telemetry Bar และ `52px` Bottom Console Bar พอดีจอ `1280×800`
- **Fullscreen 5-Step First-Run Setup Wizard:** เปิดครั้งแรกพาตั้งค่าทีละขั้น (`1. เชื่อม OBS → 2. แชร์หน้าจอ & ทดสอบภาพ → 3. ไมค์ & ทดสอบเสียง → 4. กล้อง → 5. Deck QR`) ข้ามได้ทุกขั้นและเปิดใหม่ได้ตลอด
- **Pro Hardware Mobile Deck (`/deck`):** ปุ่ม Keycap สไตล์ Elgato (`3×2` ทั้งแนวตั้งและแนวนอนเมื่อมี ≤6 ปุ่ม) + **Vertical Tactile Mixer** (ฟีดเดอร์แนวตั้ง + VU meter เต็มราง 4 ช่อง + ปุ่ม `ปิดเสียง` แดง) + แท็บ **ฉาก OBS** สด + Wake Lock + ปุ่ม `BRB` แยกขวา
- **Moonlight-Grade Low-Latency Video Pipeline:** เปิด `MF_LOW_LATENCY = 1` ในตัวถอดรหัส (ตัด DPB reorder lag 4–16 เฟรม), `nv12_to_rgba` 2×2 quad (~2× เร็วขึ้น), zero-queue UDP drain loop (พร้อมกันไม่ข้าม H.264/HEVC P-frame และไม่ข้าม Privacy Mute), ค่าเริ่มต้น `60 FPS`, และตัด sleep ระหว่าง burst บน LAN
- **ผลตรวจจริง:** `cargo test` **86/86 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, `l10n.js` `430` keys (`0` dups), Sustained 3s UDP+FEC E2E (`48380`): `tcp_eof=False`, `plkv_rx=1449`, `frames=98`, `kbps=3081`, `h264-hw`, `udp-fec`, `CLEAN_QUIT_RC=0`, และตรวจภาพหน้าจอจริงครบ `1280×800` / true `390×844` / `844×390`
- **อัปเดตจากรุ่นเก่า (`v2.3.2` / `v2.4.0`):** เปิดโปรแกรมแล้วกดปุ่ม **`อัปเดตทันที`** ในแถบแจ้งเตือนได้เลย (Silent in-app update + ตรวจ SHA-256 อัตโนมัติ)

---

## ประวัติเดิม · **`v2.4.0`**

## สิ่งใหม่ใน `v2.4.0` (แก้บั๊ก UDP Keyframe Drop + จับมือทำ 3 ขั้นตอน + ลบ Source ซ้ำทุก Scene)
- **แก้บั๊กจริงที่ทำให้ภาพไม่ขึ้น (พบจาก OBS Log จริง!):** ขยาย kernel UDP buffer เป็น **2 MB Send / 4 MB Receive**, เพิ่ม burst pacing ทุก 16 datagrams, retry `WSAEWOULDBLOCK` แทนการตัด TCP session, และข้าม ICMP `10054` — **Sustained 3s E2E: `tcp_eof=False`, `plkv_rx=810 / 827`, `frames=55`, `h264-gpu-0copy`, `2.16 Mbps`**
- **หน้าเริ่มต้นแบบจับมือทำ 3 ขั้นตอน (`#guidedSetup`):** เชื่อม OBS ให้เสร็จก่อน **1. เปิด OBS → 2. เลือกเครื่องสตรีม → 3. กดเริ่มแชร์หน้าจอ + เสียงเลย!** (มีปุ่มข้ามสำหรับผู้ใช้ขั้นสูง) และแจ้ง IP/Port ชัดเมื่อ `active && !connected`
- **ลบ Source ซ้ำข้ามทุก Scene:** `cleanup_duplicate_pulselune_sources()` สแกนทุก Scene (รวม `PulseLune BRB`) ล้าง `... 2` หมดในคลิกเดียว
- **ผลตรวจจริง:** `cargo test` **86/86 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, อัปเดต DLL `v2.4.0` ลงเครื่องสตรีม `192.168.1.41` แล้ว

---

## ประวัติเดิม · **`v2.3.2`**

## สิ่งใหม่ใน `v2.3.2` (Public & Free + Silent In-App Auto-Update)
- **เปิดซอร์สสาธารณะ ใช้ฟรี 100% (`MIT License`):** โค้ดทั้งหมดอยู่บน GitHub Public Repository ไม่ต้องใช้ Token เพื่อตรวจหรือดาวน์โหลดอัปเดตอีกต่อไป (คง `LICENSE-PulseLink.txt`, `LICENSE-Moonlight.txt`, `LICENSE-Sarabun.txt`, และ `THIRD-PARTY-NOTICES.txt` ครบ)
- **Silent In-App Auto-Updater (ไม่ต้องกดติดตั้งใหม่):** เช็กอัปเดตอัตโนมัติหลังเปิดแอพ 3 วิ → แสดงแถบแจ้งเตือน `#updateBanner` → กดปุ่มเดียว **`อัปเดตทันที (ไม่ต้องติดตั้งใหม่)`** → ตรวจ SHA-256 → อัปเดตแบบ `/VERYSILENT` และเปิดแอพรุ่นใหม่กลับมาเองอัตโนมัติ
- **Self-IP Guard & Clear `10061` Error:** เตือนทันทีถ้ากรอก IP เครื่องเกมตัวเองใน OBS Bridge และชี้ชัดให้ใช้ IP เครื่องสตรีมที่เปิด OBS อยู่
- **ผลตรวจจริง:** `cargo test` **86/86 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, อัปเดต DLL `v2.3.2` ลงเครื่องสตรีม `192.168.1.41` แล้ว

---

## ประวัติเดิม · **`v2.3.1`**

## สิ่งใหม่ใน `v2.3.1` (2.2B UDP+FEC+PLI · 2.2C Audio ASRC · Zero-Collision Plug & Play)
- **Phase 2.2B — UDP Video + XOR-FEC + PLI Keyframe Recovery:** ส่งภาพแบบ MTU-safe `PLKV` shard + adaptive XOR-FEC (`k=4` Wi-Fi / `k=8` LAN) + `PLKR/PLI` ขอ keyframe ทันทีเมื่อแพ็กเก็ตหาย 2+ ชิ้น (**Zero TCP Head-of-Line blocking**), fallback TCP อัตโนมัติหาก Firewall บล็อก
- **Phase 2.2C — Audio Clock-Drift ASRC:** ชดเชยความเหลื่อมนาฬิการะหว่างเครื่องเกมกับเครื่องสตรีมแบบ zero-allocation PI-ASRC (deadband ±0.45 frame → `1.000000×` unity เมื่อนาฬิกาตรง) กันเสียงสะสมดีเลย์/ป๊อประหว่างไลฟ์ 8+ ชม.
- **แก้ปัญหาใช้งานจริงจากหน้าจอผู้ใช้ครบทุกจุด:**
  - **แยกพอร์ตเฉพาะ `48300–48304` / `48309`** (auto-migrate จาก `48200–48204` พร้อมสำรอง `settings.pre-v2.3.1.json`) → **ไม่ชน `PulseLink` (`48200–48209`) ถาวร**
  - **Auto-Discovery `SO_REUSEADDR` + ส่ง 3 ทาง (`255.255.255.255`, `<subnet>.255`, `127.0.0.1`)** เจอกันทันทีแม้เปิดหลายโปรแกรมในเครื่องเดียวหรือมี virtual adapters
  - **กันสร้าง Source ซ้ำ (`... 2`) + ปุ่ม `ลบ Source ซ้ำ` + แจ้ง `Bind Err` ตามความจริง** ใน `OBS → Tools → PulseLune Settings`
  - **หน้า `การเชื่อมต่อ` 1 คลิกเหมือนต้นฉบับ:** โชว์การ์ด `เครื่อง OBS ที่พบในเครือข่าย` พร้อมปุ่ม `เชื่อมต่อเครื่องนี้`, ซ่อนปุ่ม/dropdown เปล่าจนกว่าจะจับคู่จริง
  - **ปุ่ม `ปิดโปรแกรม` (`/api/quit`)** ปิดทั้งหน้าต่างและ process เบื้องหลังตายสนิท
- **ผลตรวจจริง:** `cargo test` **86/86 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, Live E2E (`48380`): `udp-fec` (`289` packets, `pli_requests: 1`, `h264-gpu-0copy`), auto-migrate, `SO_REUSEADDR` discovery, และ clean `/api/quit` **PASS**

---

## ประวัติเดิม · **`v2.2.0`**

## สิ่งใหม่ใน `v2.2.0` (Phase 2.2A — True Zero-Copy GPU Video Pipeline)
- **True Zero-Copy GPU Video Pipeline:** แปลงสี BGRA→NV12 และสเกลบน **`ID3D11VideoProcessor`** (พร้อม GPU-to-GPU `CopyResource` fallback) ส่งตรงเข้า **`MFCreateDXGISurfaceBuffer`** บน `IMFDXGIDeviceManager` ที่แชร์ device กับ DXGI Desktop Duplication — **Zero CPU Readback** (เฉพาะเฟรมที่ไม่มี Privacy Mask; ถ้ามีกรอบปิดบังจะ fallback มาปิดบังบน CPU เพื่อความปลอดภัย)
- **Benchmark จริง 1080p (i5-12500H / Intel UHD Graphics, debug build):** CPU `bgra_to_nv12` = **`43.36 ms/frame`** → GPU 0-Copy `VP + QSV` = **`9.49 ms/frame`** (**เร็วขึ้น ~4.6×**, `emitted=8/8`, `err=None`)
- **Live `/stream/screen` จริง (1920×1200):** `video_codec: "h264-gpu-0copy"`, `gpu_zero_copy: true`, `kbps: 1254`, `error: ""`
- **Codec / FPS / Bitrate Controls:** เลือก `auto` / `hevc` / `h264` / `jpeg`, รองรับ **60 / 90 / 120 FPS**, Manual Bitrate **0–100 Mbps** (`0` = auto), และ Sparkline ปรับสเกลตาม FPS/Mbps อัตโนมัติ
- **OBS Plugin HEVC Negotiation:** ส่ง header `X-PulseLune-HEVC: 1` คู่กับ `X-PulseLune-H264: 1` และ auto-fallback เป็น `jpeg` อย่างปลอดภัยหากเครื่องเกมไม่มี HEVC HW MFT
- **ผลตรวจจริง:** `cargo test` **82/82 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, Live E2E (`48380`) + live `h264-gpu-0copy` **PASS**

---

## ประวัติเดิม · **`v2.1.0`**

## สิ่งใหม่ใน `v2.1.0`
- **PulseLune Deck Pro (มือถือ):** Touch Faders (Game/Chat/Music/Mic 0–200%), VU Meters สด, **Wake Lock กันจอดับ**, Haptic feedback, แถบสถานะ `Codec`/`FPS`/`Mbps`/`Mic Gate`/`Shield`, ไฟเรืองแสงปุ่มที่ทำงานอยู่, Smart Adaptive Polling 500ms (หยุดทันทีเมื่อพับจอ)
- **Visual Screen Control:** ลากเมาส์วาด **Privacy Mask** / **Crop Region** ลงบนภาพตัวอย่างโดยตรง + กราฟ **Inline SVG Sparkline** (FPS/Mbps สด) + ปุ่ม **ตรวจพร้อมไลฟ์ในคลิกเดียว** (`/api/preflight/live`)
- **Pro Audio Desk:** ไอคอนโปรแกรมจริง (`/api/icon`), ตัวเลข **dBFS**, **Peak-Hold**, เตือน **CLIP**, สถานะสด **Gate OPEN/CLOSED · Comp GR · Duck**
- **Deck Button Customizer:** แก้ชื่อ/สี/ลบ/เพิ่มปุ่มเองผ่าน `POST /api/deck/layout` (จำค่าลง `settings.json`)
- **ผลตรวจจริง:** `cargo test` **82/82 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, Live E2E **PASS**

---

## ประวัติเดิม · **`v2.0.0`**

## สิ่งใหม่ใน `v2.0.0`
- **Zero-Copy D3D11 + HW H.264/HEVC Encode/Decode:** ผูก `IMFDXGIDeviceManager` + `MF_LOW_LATENCY` + IDR keyframe request (Intel QSV ปล่อย Annex-B H.264 NAL จริงใน **`1.2 ms`**) พร้อม Smart Auto-Fallback เป็น CPU JPEG
- **OBS Control Bridge (`48286`) + 60-Second Setup Wizard + Local SVG QR Deck:** คุมฉาก, อัดคลิป (confirm 2 จังหวะ), Save Replay และ **Panic BRB แตะเดียว** จากเครื่องเกมหรือมือถือ
- **Stream Hub Tools Panel + Auto-Pilot + Real-Telemetry Self-Heal:** ปุ่ม **Bridge Pair PIN**, **Panic BRB**, **บันทึก Replay** ใน `OBS → Tools → PulseLune Settings` (Pure Rust/Win32, 0 WebView2)
- **Offloaded VoiceFX + Zero-Lag Privacy Shield (250ms cache) + 9:16 ClipWall**
- **ตัวติดตั้ง `.exe` สองภาษาใหม่ (`Thai.isl` + `Default.isl`, 0 warnings):** แบนเนอร์ Obsidian Dark, หน้าอธิบายบทบาทชัดเจน, กฎ Firewall เฉพาะ `profile=private`, และหน้าสรุป "ขั้นต่อไปหลังติดตั้งเสร็จ"
- **ผลตรวจจริง:** `cargo test` **81/81 (0 warnings)**, Release build & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, Live E2E **PASS**

---

## ประวัติเดิม · **`2.0.0-alpha.1`**

## สิ่งใหม่ใน `2.0.0-alpha.1`

- **2.1 Zero-Copy D3D11 + HW H.264/HEVC:** ผูก `IMFDXGIDeviceManager` ทำให้ **Intel Quick Sync ปล่อย Annex-B H.264 NAL จริงใน `0.6–0.9 ms` (`err=None`)** + เพิ่ม Media Foundation H.264/HEVC decoder ใน `pulselune-obs.dll` พร้อม Smart Auto-Fallback เป็น CPU JPEG อัตโนมัติ
- **2.2 Stream Auto-Pilot & Network Self-Heal:** `autopilot.rs` + `self_heal.rs` + op ใหม่ใน `control_bridge.rs` (0 ภาระฝั่งเครื่องเกม)
- **2.3 Offloaded VoiceFX + Zero-Lag Privacy Shield + 9:16 ClipWall:** `voice_fx.rs` (ย้าย RNNoise/EQ/Comp/Cue มาฝั่งเครื่องสตรีม), `privacy_shield.rs` (ปิดบังหน้าต่างธนาคาร/รหัสผ่าน/2FA/Steam Key/Discord DM/`.env` อัตโนมัติก่อนออกจากเครื่องเกม), `ClipWall` (crop แนวตั้ง 9:16)
- **ตัวติดตั้ง `.exe` สองภาษาใหม่ (`Thai.isl` + `Default.isl`):** แบนเนอร์ Obsidian Dark, หน้าอธิบายบทบาทชัดเจน, กฎ Windows Firewall เฉพาะ **Private/LAN**, ตรวจ `obs64.exe` และหน้าสรุป "ขั้นต่อไปต้องทำอะไร"
- **ผลตรวจจริง:** `cargo test` **80/80**, Live E2E **PASS**, `libobs 33.0.3` **PASS**, pure idle 15s CPU **0.0455%** / peak WS **22.65 MiB**

---

## ประวัติเดิม · **`1.0.0-rc.3`** (เฟส A · Release Candidate)

## สิ่งใหม่ใน `1.0.0-rc.3` (เฟส A)

- **OBS Control Bridge จริง (`pulselune-obs`, port `48286`):** เชื่อมต่อตรงระหว่าง Sender ↔ ปลั๊กอิน OBS ด้วย TCP+JSON + pairing PIN (ไม่ต้องเปิด/ตั้งรหัส OBS WebSocket เอง), รองรับสลับฉาก, อัดคลิป (ยืนยัน 2 จังหวะตอนหยุด), Save Replay, Auto-Setup, และ **Panic BRB แตะเดียว** (สร้าง/สลับฉาก `"PulseLune BRB"` + ปิดเสียงทั้งสองฝั่ง)
- **60-Second Setup Wizard:** หน้าต่างแนะนำ 4 ขั้นตอนจากหน้าแรก (จับคู่ OBS Bridge → สร้างฉาก + BRB อัตโนมัติ → ตรวจ GPU/ความหน่วง → สแกน QR เปิด Deck)
- **Pure-local SVG QR Code (`ui/qr.js`):** เข้ารหัส `http://<lan_ip>:<port>/deck?pin=<6digit>` โดยไม่พึ่งอินเทอร์เน็ต/CDN สแกนเปิดมือถือและกรอก PIN อัตโนมัติ
- **หลักฐานตรวจในเครื่องเดียว:** `cargo test --workspace --locked --offline` **72/72**, live E2E Bridge+Deck **PASS**, `libobs 33.0.3` **PASS**, idle 15.15s CPU **0.0387%** / peak WS **15.87 MiB** / write **0**

> **ข้อควรทราบ:** `1.0.0-rc.3` ยังไม่ได้ลงนามโค้ด และยังไม่ได้ทดสอบกับ OBS Studio GUI จริง สองเครื่องจริง ไมค์ฮาร์ดแวร์ หรือมือถือ iOS/Android (TLS) จึงใช้ป้ายรุ่น `rc.3` เพื่อความโปร่งใส

## สรุปความสามารถใหม่ใน `1.0.0-rc.1` (เฟส 0.4–1.0)

- **0.4 มิกเซอร์และความเป็นส่วนตัว:** Mute fail-closed (`mic_muted_atomic` ตัด PCM ไมค์ทันทีแม้บันทึกดิสก์ล้มเหลว), มิกเซอร์สองฝั่งพร้อมแบบจำลองเงียบ, ไมค์หลักตัวเดียว (ไม่สลับไปไมค์อื่น), โปรไฟล์ preview/undo, `SETTINGS_SCHEMA = 3` พร้อมสำรองอัตโนมัติ
- **0.5 เลือกภาพและป้องกันภาพหลุด:** เลือก Display/Window/Region พร้อมหมายเลขจอ/DPI, `private_video_apps` + `privacy_masks` วาดกรอบทึบก่อน JPEG encode, window-lock กัน Alt+Tab, multi-source slots (`source_id` ใน OBS plugin สูงสุด 4 ในโหมดขั้นสูง), atomic stage/commit/cancel
- **0.6 เข้ารหัส GPU และ Wi-Fi:** ตรวจ DXGI + Media Foundation hardware MFT (H.264/HEVC/AV1), preflight network test (`0xFE`), `BoundedFrameQueue`, `QosController` (`Eco`/`Balanced`/`Ultra`/`SmartAuto`, `Competitive`/`Story`)
- **0.7 PulseLune Deck (พัฒนาเอง ไม่พึ่ง UR-DECK):** `/deck` + PIN/QR ใช้ครั้งเดียว (`BCryptGenRandom`), สิทธิ์แยกอุปกรณ์ (`broadcast`/`camera` ปิดเป็นค่าเริ่มต้น), กัน replay/TTL, Panic override, ส่งออกผังไม่มีความลับ
- **0.8–0.9 Replay, Preflight & Recovery:** `ReplayBuffer` RAM, `OutputFlags` กันข้อมูลรั่ว, Stream-First backpressure ladder, pre-broadcast check (เตือน duplicate Moonlight audio / silent mic / disk full), crash classification, bounded `EventTimeline` กรองความลับก่อนส่งออก
- **1.0-rc.1 แพ็กเกจและกู้คืน:** ตัวติดตั้งแยกบทบาท Inno Setup 6.7.3 + `THIRD-PARTY-NOTICES.txt` (72 notices) + `source.zip` + `SHA256SUMS.txt`, selective reset (`display`/`audio`/`network`/`deck`) ที่รักษา privacy และ Panic, safe updater guard

---

## ข้อมูลรุ่นก่อนหน้า (ประวัติ 0.3.1 / 0.4.0-dev.2)

ตัวติดตั้งก่อนหน้า **0.3.1** · ชุดพัฒนาเก่า **0.4.0-dev.2** ซึ่งเก็บไว้เพื่อย้อนกลับได้ตลอดเวลา

ชุดพัฒนาล่าสุดอยู่ใน `dist/dev-0.4-audio/` เพิ่มหน้าต่าง **ทดลองมิกเซอร์โดยไม่ใช้ไมค์** ใช้แบบจำลองเงียบที่ไม่เปลี่ยนค่าจริง สไลเดอร์หูฟัง/OBS แยก Mute/link/reset และตัดไมค์สำรองตามคำสั่งล่าสุด มี preview/undo มิกซ์ Panic และ Adaptive Layout พร้อมแถบเลื่อน Liquid Glass ยังไม่มีตัวติดตั้งรุ่นใหม่และยังไม่ติดตั้งทับเครื่องผู้ใช้ ดู [สิ่งที่ทำแล้ว วิธีทดสอบ และงานที่ยังขาด](docs/testing-0.4.md) ก่อนใช้งาน

แบบจำลองสองฝั่งผ่านได้โดยไม่ใช้ไมค์ แต่แหล่งเสียงจริง Windows ยังรวม process tree จึงพักเสียงแอปทั้งหมดเมื่อ private_new_apps หรือรายการส่วนตัวมีผล (ค่าเริ่มต้น) ไมค์หลักที่อนุญาตยังเป็นคนละช่อง ไม่อ้างว่าแยก native ครบ ต้องมี isolated input ที่พิสูจน์แล้วก่อนใช้จริง ไม่มีผลตรวจสองเครื่อง ชุดนี้ใช้ประเมินด้วยข้อมูลสังเคราะห์และไม่ใช่รุ่นพร้อมไลฟ์

หัวข้อ 0.3.1 ด้านล่างเป็นประวัติของตัวติดตั้งเดิม คำสั่ง `scripts/build.ps1` จะระงับการแพ็กจนรุ่น source/OBS/installer ตรงกัน เพื่อรักษาไฟล์ส่งมอบเดิม

## การเปลี่ยนแปลง 0.3.1

ถอดส่วนส่งออกชุดปุ่ม UR-DECK ออก เก็บตัวปรับเสียงรายแอปเข้า OBS และการกันเสียงแอปใหม่เป็นส่วนตัวไว้ โปรแกรมที่ยังไม่อนุญาตจะไม่มีเสียงเข้า OBS ให้ไปหน้าเสียงแล้วเลือกช่องเสียง ตรวจชื่อแอปและระดับเสียงก่อนออกอากาศ การป้องกันนี้ไม่มีผลกับภาพที่แชร์เต็มจอ

ป้องกันการบันทึกทับไฟล์ตั้งค่าที่อ่านไม่ได้ หากขึ้นข้อผิดพลาดให้เก็บไฟล์เดิมและคืนจากข้อมูลสำรองก่อนบันทึกอีกครั้ง ระบบมือถือ PulseLune Deck และ Adaptive Layout เป็นแผนรุ่นถัดไป

ตรวจ Rust 24 รายการผ่านนอก sandbox และ UI 16 จุดทั้งขนาด 1180 และ 390 พิกเซล UDP loopback ไม่ผ่านภายใน sandbox แต่ผ่านเมื่อรันนอก sandbox โดยไม่เปลี่ยน timeout ตัวติดตั้งยังไม่ได้ลงนาม และยังไม่มีผลทดสอบสองเครื่องจริง

สำหรับผู้พัฒนาและ AI ให้เริ่มที่ [สถานะส่งต่องาน](HANDOFF.md) แล้วอ่าน [แผนรายเฟส](docs/phases/README.md) และ [ประวัติความคืบหน้า](docs/PROGRESS.md) ก่อนแก้ไข รุ่นที่ระบุด้านบนเป็นรุ่นทดสอบที่มีตัวติดตั้ง

ต้นแบบ Windows x64 สำหรับส่งหน้าจอ เสียง และกล้องจากเครื่องเกมไปยัง OBS บนเครื่องสตรีม

หน้าแชร์หน้าจอใช้ Liquid Glass และภาพพื้นหลังแบบนิ่ง เลือก **ตั้งค่า → ลดเอฟเฟกต์กระจก** เพื่อปิดการเบลอและภาพพื้นหลัง เครื่องจะจำตัวเลือกนี้ในโปรไฟล์หน้าต่าง ส่วนการตั้งค่าการส่งเก็บในไฟล์ของผู้ใช้

## การอัปเกรด

ปิด Sender เดิมจากถาดระบบและปิด OBS ก่อนติดตั้งทั้งสองเครื่อง รุ่นนี้ใช้รหัสใหม่สำหรับ Source เสียง กล้อง และฟิลเตอร์เสียงย้อนกลับ หากฉากเดิมขึ้น Source หาย ให้เพิ่มรายการ PulseLune ใหม่แล้วเลือกช่องเสียงอีกครั้ง ชื่อ Screen Receiver ยังเหมือนเดิม หลีกเลี่ยงการเปิด Sender สองตัวพร้อมกันเพราะใช้พอร์ตเดียวกัน ตัวติดตั้งไม่ลบปลั๊กอิน Moonlight

## ติดตั้งและแชร์หน้าจอ

1. ปิด OBS ก่อนติดตั้ง ใช้ตัวติดตั้งบนเครื่องเกมโดยเลือก **Gaming PC** และบนเครื่องสตรีมโดยเลือก **Streaming PC**
2. เปิด PulseLune Sender บนเครื่องเกม แล้วไปที่ **แชร์หน้าจอ**
3. เลือกจอและรูปแบบคุณภาพ (ประหยัด สมดุล หรือลื่นไหล) กรอก IPv4 ของเครื่อง OBS หรือเลือกจากรายการที่ตรวจพบ
4. บนเครื่องสตรีม เปิด OBS แล้วเพิ่ม Source ชื่อ **PulseLune Screen Receiver**
5. ใน Properties ของ Source ใส่ IPv4 ของเครื่องเกม ใช้พอร์ต 48280 ตามค่าเริ่มต้น
6. กด **เริ่มแชร์หน้าจอ** บนเครื่องเกม ตรวจภาพใน OBS ก่อนเริ่มไลฟ์

หากเชื่อมต่อไม่ได้ ให้ตรวจว่าเครื่องทั้งสองอยู่ในเครือข่ายเดียวกันและ Windows Firewall อนุญาต TCP 48280 บนเครื่องเกม ใช้เครือข่ายที่เชื่อถือได้เท่านั้น

## เสียงและกล้อง

- เพิ่ม **PulseLune Audio Receiver** ใน OBS หนึ่งตัวต่อช่องเสียงที่ต้องการ เลือก Game, Chat, Music หรือ Mic และใส่ IP เครื่องเกม
- เพิ่ม **PulseLune Camera Receiver** เพื่อรับเว็บแคม ใส่ IP เครื่องเกมและพอร์ต 48280
- ควบคุมระดับเสียง เส้นทางเสียงแอป โปรไฟล์ ไมโครโฟน และกล้องจาก Sender การเปลี่ยนค่าหลักจะบันทึกไว้ใน `%LOCALAPPDATA%\PulseLune Studio\settings.json`
- พอร์ต UDP เสียงเริ่มต้นคือ 48200, 48201, 48202 และ 48204 บนเครื่องสตรีม พอร์ตค้นหาเครื่องคือ 48209

โปรไฟล์ใหม่เริ่มโดยปิดการส่งเสียงและกล้อง เปิดเสียงในหน้ามิกเซอร์และเปิดใช้งานกล้องเมื่อต้องการ หากมีการตั้งค่าเดิมให้ตรวจสอบก่อนใช้ การส่งหน้าจอเริ่มเมื่อผู้ใช้กดแชร์และ OBS เชื่อมต่อ รองรับผู้รับหน้าจอครั้งละหนึ่งราย

การปิดหน้าต่างยังคงส่งภาพในถาดระบบ คลิกขวาไอคอนแล้วเลือก **หยุดแชร์หน้าจอทันที** เพื่อหยุด การเปลี่ยนจอหรือ IP ที่บันทึกจะหยุดแชร์ ต้องกดเริ่มใหม่ การเปิดโปรแกรมครั้งใหม่จะไม่เริ่มแชร์หน้าจอเอง

สถานะแสดงเฟรมที่ Sender เขียนลงการเชื่อมต่อ TCP สำเร็จ ยังยืนยันไม่ได้ว่า OBS แสดงทุกเฟรม เมื่อภาพบนจออยู่นิ่ง อัตราเฟรมที่ส่งอาจลดลงได้ตามปกติ

## การปรับคุณภาพอัตโนมัติ

เมื่อเปิดตัวเลือกปรับคุณภาพ โปรแกรมจะวัดเวลาจับภาพ เข้ารหัส และเขียนเฟรม หากใช้เวลาเกิน 110% ของเวลาต่อเฟรมติดต่อกัน 4 ครั้ง จะลดค่า JPEG ทีละ 5 สูงสุด 25 ระดับ โดยไม่ต่ำกว่า 50 แล้วค่อยเพิ่มกลับเมื่อส่งเฟรมทันอย่างต่อเนื่อง ค่าเริ่มต้นของผู้ใช้ไม่เปลี่ยน ระบบนี้ไม่ได้วัดความเร็วอินเทอร์เน็ตหรือปรับ bitrate ของ OBS

## คุณภาพและข้อจำกัด

รุ่นนี้ใช้ Windows Desktop Duplication รับภาพหน้าจอผ่าน GPU แล้วอ่านภาพและเข้ารหัส JPEG บน CPU ของเครื่องเกม ส่งผ่าน TCP ไปยัง OBS ความละเอียดและ FPS สูงอาจเพิ่มภาระ CPU และเครือข่าย โดยเฉพาะบน Wi-Fi เริ่มที่รูปแบบสมดุล 1920 px 30 FPS หรือเลือกรูปแบบประหยัดทรัพยากรเมื่อเล่นเกมหนัก

การเลือกตัวเข้ารหัส H.264/HEVC/AV1 ด้วย GPU อัตโนมัติ การควบคุม bitrate ตามสภาพ Wi-Fi และการเชื่อมต่อ Sunshine/Moonlight แบบเข้ารหัสยังไม่เสร็จ การรับภาพหน้าจออาจขึ้นกับไดรเวอร์ GPU โหมดจอ และเนื้อหาที่ Windows อนุญาตให้จับภาพ

การจำกัด IP ของผู้รับภาพช่วยควบคุมการเข้าถึงบน LAN โปรโตคอลเสียงและภาพรุ่นนี้ยังไม่มีการเข้ารหัสหรือยืนยันตัวตนแบบเข้ารหัส ห้ามเปิดพอร์ตสู่อินเทอร์เน็ต

## Build

ต้องมี Windows x64, Rust/Cargo, Python และ Inno Setup 6 พร้อม `ISCC.exe`

```powershell
cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked
./scripts/build.ps1 -Iscc "C:\Path\To\ISCC.exe"
```

ตัวติดตั้ง ไฟล์ตรวจสอบ SHA-256 และซอร์ส ZIP แยกไฟล์อยู่ใน `dist` หากใช้ Inno Setup ที่จัดเตรียมไว้ใน workspace ให้ระบุ `-Iscc (Join-Path (Get-Location) 'dist/tools/inno6/ISCC.exe')`

ตรวจทรัพยากรบนเครื่องเกมด้วย `./scripts/measure-resources.ps1 -ProcessName PulseLune-Sender,ชื่อเกม -Seconds 60 -IncludeGpu` แล้ววัด `obs64` บนเครื่องสตรีมแยกกัน ควรเปรียบเทียบช่วงเล่นเกมเดียวกันทั้งก่อนและหลังแชร์

## โครงสร้างและสิทธิ์

- `components/pulselink` เป็นส่วนเสียง กล้อง โปรโตคอล และ Sender ที่ปรับใช้กับ PulseLune พร้อมหน้าตาใหม่และระบบแชร์หน้าจอ
- `components/moonlight` เก็บซอร์สอ้างอิงสำหรับศึกษาการส่งภาพความหน่วงต่ำ รุ่นนี้ไม่มีไบนารี Moonlight ในตัวติดตั้ง
- `installer` และ `scripts` เก็บขั้นตอนจัดชุดและวัดทรัพยากร
- `AGENTS.md` และ `.agents/skills/low-resource-engineering` เก็บกฎลดภาระเครื่องเกม

ดูใบอนุญาตใน `LICENSE-PulseLink.txt`, `LICENSE-Moonlight.txt` และไฟล์ใบอนุญาตของ dependency ตัวติดตั้งยังไม่ได้ลงลายเซ็นดิจิทัล

## ผลทดสอบ 0.3.0

- ผ่าน Rust 23 รายการ และโหลดโมดูลใน libobs 33.0.3 แยกโปรเซส ตรวจพบ Source ทั้งสามและฟิลเตอร์เสียงย้อนกลับ ตรวจซ้ำด้วย `python scripts/test-obs.py`
- ทดสอบ Sender บน localhost รับ JPEG ขนาด 1280 × 800 ตรวจสถานะล้างภาพและการจำค่าหลังเปิดใหม่ด้วย `python scripts/test-local-sender.py --frame` คำสั่งนี้ใช้โปรไฟล์ชั่วคราวและจับภาพจอใน RAM จึงควรปิดหน้าต่างข้อมูลส่วนตัวก่อนทดสอบ ตัด `--frame` ออกเพื่อข้ามการจับภาพ
- Core i5-12500H, RAM 8 GB, Windows 11 25H2 ในถาดระบบ ปิด UI เสียง กล้อง และแชร์จอ วัด 12 ตัวอย่าง พบ CPU เฉลี่ยของตัวอย่าง 0.07% ของเครื่อง และ working set สูงสุด 15.49 MiB อ่านตัวนับ GPU ไม่ได้ ผลนี้ไม่ใช่ค่าขณะเล่นเกมหรือส่งภาพ
- ยังต้องทดสอบการติดตั้งและอัปเกรดบนเครื่องสะอาด การรับภาพจริงใน OBS ระหว่างไลฟ์ การหลุดและเชื่อมต่อใหม่ ตลอดจนความหน่วงและผลต่อเวลาเรนเดอร์เกมบน Wi-Fi และ LAN สองเครื่อง

## ก่อนวางขาย

รุ่นนี้มีฟังก์ชันเดียวกันสำหรับผู้ทดสอบทุกคน ไม่มีการเรียกเก็บเงินหรือบังคับใช้คีย์ ก่อนเปิดขายให้กำหนดรูปแบบสิทธิ์และเงื่อนไขบริการ ตรวจใบอนุญาตส่วนประกอบรวมถึงการเผยแพร่ปลั๊กอิน OBS จัดทำระบบจับคู่และเข้ารหัส ลงนามไฟล์ที่เผยแพร่ และทดสอบบนฮาร์ดแวร์เป้าหมาย ไฟล์ THIRD-PARTY-NOTICES.txt ในโฟลเดอร์ licenses รวบรวมข้อมูลจาก Cargo รวมถึงส่วนที่ใช้ตอน build
