<div align="center">

<a href="https://github.com/puripong1st/PulseLune-Studio/releases/latest">
  <img src="assets/banner.svg" alt="PulseLune Studio v4.0.0 — ชุดโปรแกรมสตรีม 2 เครื่อง (Dual-PC) ฟรีและโอเพนซอร์สสำหรับ Windows และ OBS Studio ไม่ต้องใช้ Capture Card หรือ VoiceMeeter" width="100%" />
</a>

<h1>PulseLune Studio</h1>
<p><strong>ชุดโปรแกรมสตรีม 2 เครื่อง (Dual-PC) ครบจบในตัวเดียว สำหรับ Windows &amp; OBS Studio</strong></p>
<p>ไม่ใช้ Capture Card &bull; ไม่ต้องลง VoiceMeeter &bull; ไม่ต้องลงสายเสียงเสมือน &bull; มี Mobile Stream Deck ฟรีในตัว &bull; Rust แท้ + GPU Zero-Copy</p>

<p>
  <a href="README.md"><img src="https://img.shields.io/badge/English-Read_EN-38bdf8?style=flat-square&labelColor=131a26" alt="English README" /></a>
  <a href="README.th.md"><img src="https://img.shields.io/badge/%E0%B8%A0%E0%B8%B2%E0%B8%A9%E0%B8%B2%E0%B9%84%E0%B8%97%E0%B8%A2-Active-22c55e?style=flat-square&labelColor=131a26" alt="คู่มือภาษาไทย" /></a>
</p>

<p>
  <a href="https://github.com/puripong1st/PulseLune-Studio/releases/latest"><img src="https://img.shields.io/github/v/release/puripong1st/PulseLune-Studio?style=for-the-badge&color=22c55e&label=%E0%B8%94%E0%B8%B2%E0%B8%A7%E0%B8%99%E0%B9%8C%E0%B9%82%E0%B8%AB%E0%B8%A5%E0%B8%94" alt="ดาวน์โหลดรุ่นล่าสุด v4.0.0" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?style=for-the-badge" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/Windows-10%2F11%20x64-0284c7?style=for-the-badge&logo=windows" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/OBS%20Studio-30%20--%2033%2B-302E31?style=for-the-badge&logo=obsstudio" alt="OBS Studio 30-33+" />
  <img src="https://img.shields.io/badge/Built%20with-Rust-f97316?style=for-the-badge&logo=rust" alt="Built with Rust" />
</p>

<p>
  <a href="#-ดาวน์โหลด-v400"><strong>ดาวน์โหลด v4.0.0</strong></a> &nbsp;&bull;&nbsp;
  <a href="#-จุดเด่นพร้อมภาพหน้าจอจริง">ดูภาพโปรแกรม</a> &nbsp;&bull;&nbsp;
  <a href="#-สิ่งใหม่ใน-v400">สิ่งใหม่</a> &nbsp;&bull;&nbsp;
  <a href="#-ตารางเทียบกับวิธีอื่น">ตารางเทียบ</a> &nbsp;&bull;&nbsp;
  <a href="#-ผลวัดประสิทธิภาพจริง">ผลทดสอบ</a> &nbsp;&bull;&nbsp;
  <a href="#-เริ่มใช้งานใน-3-ขั้นตอน">วิธีติดตั้ง</a> &nbsp;&bull;&nbsp;
  <a href="#-คำถามที่พบบ่อย-faq">FAQ</a> &nbsp;&bull;&nbsp;
  <a href="CHANGELOG.md">ประวัติรุ่น</a>
</p>

</div>

> Hotfix 4.0.1 ผ่าน tests/build/preview ในเครื่องแล้ว ยังไม่เผยแพร่หรือผ่านการวัดเกมสองเครื่อง: PulseLune ย้าย HTTP เป็น **48380** ส่วน PulseLink คง **48280** ให้อัปเดต Sender และ OBS plugin คู่กัน แล้วเปิด Deck/bookmark ด้วยพอร์ตใหม่ ภาพและ benchmark เดิมด้านล่างเป็นผลรุ่นก่อน ดูหลักฐานปัจจุบันใน [เฟส 3.13](docs/phases/3.13-stream-smoothness-audit.md)


---

> [!IMPORTANT]
> **ออกแบบสำหรับสตรีม 2 เครื่อง (Dual-PC) เท่านั้น** — ลง `PulseLune-Sender.exe` บน **เครื่องเกม** และลง `pulselune-obs.dll` ใน **OBS Studio** บน **เครื่องสตรีม** ผ่าน LAN หรือ Wi-Fi
> หากเล่นเกมและสตรีมบนคอมเครื่องเดียว ใช้ `Application Audio Capture (BETA)` ใน OBS ได้เลยโดยไม่ต้องลง PulseLune Studio

**PulseLune Studio** รวมทุกเครื่องมือที่สตรีมเมอร์สาย 2 เครื่องต้องซื้อหรือลงแยก (Capture Card, NDI, VoiceMeeter + VB-Cable/VBAN, SonoBus, โปรแกรมส่งกล้อง, และ Stream Deck) ไว้ในโปรแกรม **Rust แท้ ฟรี 100% (MIT)** กินทรัพยากรเครื่องเกมตอนพักเพียง **`0.0000%` CPU** และ **`25.2 MB` RAM**

| ด้าน | ใช้แทนโปรแกรมอะไร | จุดเด่นหลัก |
|---|---|---|
| **ส่งภาพ GPU Zero-Copy** | Capture Card / DistroAV / NDI 6 | D3D11 `ID3D11VideoProcessor` → `H.264 / HEVC` ผ่าน **`UDP XOR-FEC + PLI`**, `1080p60 Enc+Dec = 9.77 ms` |
| **เสียง 4 แทร็ก + Noise Gate ลากสด** | VoiceMeeter + VBAN / SonoBus / Virtual Cable | แยก `เกม / แชต / เพลง / ไมค์` ด้วย WASAPI แท้, เฟรม **`5 ms`**, **`/api/meters 0.49 ms`**, ลากเส้นตัด **RNNoise** บนหลอดจริง |
| **Mobile Stream Deck &amp; OBS Control** | Elgato Stream Deck / Touch Portal | เปิด `/deck` บนมือถือผ่าน QR / PIN 6 หลัก + หน้าต่างคุม OBS ใน `Tools → PulseLune Settings` |
| **ความเป็นส่วนตัว &amp; เบาเครื่อง** | ปิดบังหน้าจอเอง / โปรแกรมกินสเปก | **GPU ClearView Privacy Shield**, เข้ารหัส token ด้วย DPAPI (`PLDP1:`), **`0.00%` idle CPU** |

---

## จุดเด่นพร้อมภาพหน้าจอจริง

> *ภาพหน้าจอด้านล่างจับจาก **`v4.0.0`** โดยใช้ **สัญญาณจำลอง (`simulated live telemetry`)** เพื่อแสดงหลอดเสียง VU, ป้ายสถานะ LIVE และป้ายชี้จุดเด่นให้เห็นรายละเอียดชัดเจน*

### 1. มิกเซอร์ 4-Bus เฟดเดอร์แนวตั้งเรียลไทม์ + แยกเสียงรายแอป (ไม่ใช้ VoiceMeeter)

แยกเสียง **เกม**, **แชต (Discord)**, **เพลง / VOD** และ **ไมโครโฟน** ตรงเข้า OBS Studio **โดยไม่ต้องลงสายเสียงเสมือน** รุ่น `v4.0.0` ใช้ endpoint แบบ zero-lock **`GET /api/meters`** (`110 B`, **`0.492 ms`** เฉลี่ย) ขับเคลื่อนหลอด VU ด้วย GPU (`transform: scaleY()/scaleX()`) ทุก **`45 ms`** ตอนเปิดหน้า (`0 Hz` เมื่อซ่อน) เลือกช่องให้แต่ละแอปได้ทันทีผ่านปุ่ม **4-segment pills** (`เกม | แชต | เพลง | ส่วนตัว`) พร้อม **Audio Return** ส่งเสียงแจ้งเตือน/TTS กลับหูฟังเครื่องเกมแบบไม่สะท้อน

<img src="assets/screenshots/th/desktop-audio.png" alt="มิกเซอร์ 4 ช่องแนวตั้งเรียลไทม์ PulseLune Studio v4.0.0 พร้อมหลอด VU แบบ GPU และปุ่มแยกเสียงรายแอป 4 ช่องไม่ต้องใช้ VoiceMeeter" width="100%" />

---

### 2. หลอด Noise Gate ลากเส้นตัดสด + ตัดเสียงรบกวน AI RNNoise

ไม่ต้องเดาตัวเลข dB อีกต่อไป ลากเส้นตัดเสียงบนหลอด **`-60..0 dB` (pre-gate)** ที่เห็นระดับเสียงพัดลม/คีย์บอร์ดแม้ตอน gate ปิดอยู่ พร้อมเส้น **`-3 dB` hysteresis** และปุ่ม **`วัดเสียงห้องอัตโนมัติ (2 วิ)`** เปิด **AI RNNoise** ได้ในคลิกเดียว เลือกโทนเสียง `ธรรมชาติ / ออกอากาศ / ชัดเจน` และปรับสดแบบ zero disk I/O ผ่าน `POST /api/mic/live`

<img src="assets/screenshots/th/desktop-mic-gate.png" alt="หลอด Noise Gate ไมค์แบบลากเส้นตัดสด -60 ถึง 0 dB ของ PulseLune Studio v4.0.0 พร้อมปุ่มวัดเสียงห้องอัตโนมัติ 2 วินาทีและ AI RNNoise" width="100%" />

---

### 3. แชร์หน้าจอ GPU Zero-Copy D3D11 + เกราะบังข้อมูลส่วนตัว (Privacy Shield)

ส่งภาพจอหรือหน้าต่างเกมตรงเข้า OBS **ไม่ต้องใช้ Capture Card** แปลงสี (`BGRA → NV12`) และสเกลบน GPU (`ID3D11VideoProcessor`) เข้า `MFCreateDXGISurfaceBuffer` (`H.264 / HEVC`) ส่งผ่าน **`PLKV` UDP + Adaptive XOR-FEC + PLI** (พร้อม fallback เป็น TCP อัตโนมัติ) วาด **GPU ClearView Privacy Mask** ปิดบังหน้าต่างสำคัญได้สดโดยไม่หลุด Zero-Copy

<img src="assets/screenshots/th/desktop-screen.png" alt="หน้าแชร์หน้าจอ GPU Zero-Copy D3D11 ของ PulseLune Studio v4.0.0 ผ่าน UDP XOR-FEC พร้อมกรอบ GPU ClearView Privacy Mask" width="100%" />

---

### 4. ศูนย์ควบคุม, ตั้งค่าด่วนในคลิกเดียว &amp; ตัวช่วยตั้งค่า 5 ขั้นตอน

ออกแบบด้วยธีม **60:30:10 Obsidian** (`0 blur`, `0 emoji`, ฟอนต์ `Sarabun` ออฟไลน์ TH/EN) เลือกพรีเซ็ต **`Wi-Fi เสถียร`**, **`สาย LAN หน่วงต่ำสุด`** หรือ **`ประหยัดเครื่องสูงสุด`** ได้ในคลิกเดียว แล้วเก็บตัวเลือกเทคนิคทั้งหมดไว้หลังสวิตช์ **โหมดขั้นสูง (Advanced Mode)**

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/th/desktop-overview.png" alt="ศูนย์ควบคุม PulseLune Studio พร้อมแถบสถานะพร้อมไลฟ์ 4 จุด ค้นหา OBS อัตโนมัติ และมิกเซอร์ด่วน" width="100%" /><br />
      <sub><strong>ศูนย์ควบคุม (Overview)</strong> — สถานะ 4 จุด, ค้นหา OBS อัตโนมัติ &amp; มิกเซอร์ด่วน</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/th/desktop-settings.png" alt="หน้าตั้งค่า PulseLune Studio พร้อมปุ่มตั้งค่าด่วน Wi-Fi/LAN/Eco สวิตช์โหมดขั้นสูง และ Privacy Shield" width="100%" /><br />
      <sub><strong>ตั้งค่าด่วน (Settings)</strong> — พรีเซ็ตคลิกเดียว, โหมดขั้นสูง &amp; Privacy Shield</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="assets/screenshots/th/desktop-wizard.png" alt="ตัวช่วยตั้งค่า 5 ขั้นตอนของ PulseLune Studio ขั้นที่ 3 ปรับไมค์และ Noise Gate สด" width="76%" /><br />
  <sub><strong>ตัวช่วยตั้งค่า 5 ขั้นตอน</strong> — ขั้นที่ 3 มีหลอด Noise Gate ลากสดพร้อมปุ่มฟังเสียงตัวเองในหูฟัง</sub>
</p>

---

### 5. Mobile Stream Deck ในตัว (`/deck`) &amp; ส่งกล้องเว็บแคมเข้า OBS

สแกน QR หรือกรอก PIN 6 หลัก (ใช้ครั้งเดียว) จากมือถือ/แท็บเล็ตบน LAN ใช้ได้ฟรีทันทีไม่ต้องซื้อแอพเพิ่ม มีปุ่ม Keycap 6 ปุ่มหลัก, ฟีดเดอร์มิกเซอร์แนวตั้ง 4 ช่องพร้อม VU meter, สลับฉาก OBS สด, กันจอดับ Wake Lock และปุ่ม **BRB** ฉุกเฉิน พร้อมส่งกล้องเว็บแคมเข้า OBS แบบปิดไฟ LED อัตโนมัติเมื่อซ่อนฉาก

<table>
  <tr>
    <td align="center" width="23%">
      <img src="assets/screenshots/th/deck-mobile-keys.png" alt="PulseLune Mobile Deck แนวตั้งบนมือถือ ปุ่มควบคุม 6 ปุ่มสไตล์ Keycap" width="100%" /><br />
      <sub><strong>Deck · ปุ่มคุม</strong> (390×844)</sub>
    </td>
    <td align="center" width="23%">
      <img src="assets/screenshots/th/deck-mobile-mixer.png" alt="PulseLune Mobile Deck มิกเซอร์ฟีดเดอร์แนวตั้ง 4 ช่องพร้อมหลอด VU" width="100%" /><br />
      <sub><strong>Deck · มิกเซอร์</strong> (390×844)</sub>
    </td>
    <td align="center" width="54%">
      <img src="assets/screenshots/th/deck-landscape-844x390.png" alt="PulseLune Mobile Deck แนวนอน 844x390" width="100%" /><br />
      <sub><strong>Deck · แนวนอน</strong> (844×390)</sub>
    </td>
  </tr>
</table>

<p align="center">
  <img src="assets/screenshots/th/desktop-media-deck.png" alt="หน้ากล้องและจัดการ PulseLune Deck พร้อม QR และสิทธิ์อุปกรณ์" width="84%" /><br />
  <sub><strong>กล้อง &amp; จัดการ Deck</strong> — กล้องเว็บแคม, สิทธิ์ QR รายหมวด &amp; แก้ไขผังปุ่ม</sub>
</p>

---

### 6. หน้าต่างควบคุมใน OBS Studio (`Tools → PulseLune Settings`)

ไม่เปิดเธรดหรือพอร์ตเบื้องหลังตอนเปิด OBS (`zero idle overhead`) เมื่อคลิกเปิดสามารถกด **Auto-Setup สร้าง Source ครบชุดใน 1 คลิก**, ดูกราฟ **FPS / Decode / Frame Gap สด 60 วินาที**, เช็ก **RTT / Loss / ASRC drift** ทุกช่อง, ปรับ **Sync Offset** และย้าย **RNNoise VoiceFX** มาประมวลผลบนเครื่องสตรีมได้ทันที

<img src="assets/screenshots/th/obs-plugin-overview.png" alt="หน้าต่างปลั๊กอิน OBS Studio ของ PulseLune Studio แสดงปุ่ม Auto-Setup 1 คลิกและเช็กความพร้อม 6 จุดก่อนไลฟ์" width="100%" />

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/th/obs-plugin-video.png" alt="แท็บวิดีโอและความลื่นไหลในปลั๊กอิน OBS แสดงกราฟ 60 วินาที สถานะ HW GPU และตัวนับ FEC/PLI" width="100%" /><br />
      <sub><strong>วิดีโอ &amp; ความลื่น</strong> — กราฟ 60 วิ, HW GPU &amp; ตัวนับ FEC/PLI</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/th/obs-plugin-audio.png" alt="แท็บเสียง 4-Bus ในปลั๊กอิน OBS แสดง RTT, ASRC drift, Sync Offset และ VoiceFX" width="100%" /><br />
      <sub><strong>เสียง 4-Bus &amp; VoiceFX</strong> — RTT, ASRC, Sync Offset &amp; RNNoise บน OBS</sub>
    </td>
  </tr>
</table>

---

## ✨ สิ่งใหม่ใน `v4.0.0`

- **แก้เสียงไม่เข้า:** แถบวิเคราะห์ปัญหาเสียงตรงจุด (`#ovAudioDiagBanner` / `#audioDiagBanner` + `last_error`), ปุ่ม 1 คลิก **`ปลดล็อกให้เสียงเข้าทันที`** (`POST /api/audio/unlock_privacy`), ให้หลอด/เสียงทำงานทันทีเมื่อเปิดหน้า UI (`&& !state.is_ui_active()`) + loopback standby wake และ non-RAW `IAudioClient` fallback สำหรับไมค์ USB/Virtual
- **หลอดเสียง/เฟดเดอร์เรียลไทม์แบบ PulseLink:** Endpoint zero-lock **`GET /api/meters`** (`110 B`, **`0.492 ms`** เฉลี่ย), **4-Bus Vertical Fader Console**, live OBS Return bar, GPU `scaleY()/scaleX()` (`45 ms` ตอนเปิดดู / `0 Hz` เมื่อซ่อน), `65 ms` peak envelopes และ Return `50 ms` decay
- **Mic Noise Gate ลากสด:** **`#vadBar` &amp; `#wizVadBar`** อิง pre-gate `-60..0 dB` พร้อมเส้น `-3 dB` hysteresis, 3 room presets, **`วัดเสียงห้องอัตโนมัติ (2 วิ)`**, **`POST /api/mic_meter`** (ไร้เสียงก้อง), **`POST /api/mic/live`** (zero disk I/O ไม่ทับ `voice_preset`), 3 การ์ดโทนเสียง, การ์ด RNNoise คลิกเดียว และกดตั้งปุ่ม PTT (รวม Mouse4/5)
- **ตั้งค่าง่ายทั้งระบบ:** Settings **Quick Presets 3 แบบ**, สวิตช์ **โหมดขั้นสูง (Advanced Mode)** (`.adv-only`), ปุ่มแยกเสียงรายแอป **4-segment pills**, และคำแนะนำแก้ปัญหาเมื่อ Audio Bus ใน OBS มี `0` packets

> [!TIP]
> **หากอัปเกรดจาก `settings.json` เดิม:** หากไฟล์เดิมเปิด `private_new_apps: true`, ยังไม่ได้เลือกไมค์ (`mic_device_id: ""`), หรือโปรไฟล์ `competitive` ตั้ง `push_to_talk (N)` ไว้ ให้กด **`ปลดล็อกให้เสียงเข้าทันที`**, เลือกไมค์, และเปลี่ยนโหมดเป็น **`จับเสียงพูด`**

ดูประวัติรุ่นเก่าทั้งหมด (`v3.5.0 → 0.3.0`) ได้ที่ **[`CHANGELOG.md`](CHANGELOG.md)**

---

## 🆚 ตารางเทียบกับวิธีอื่น

| ความสามารถ | **PulseLune Studio `v4.0.0`** | **Capture Card (~5,000–15,000฿)** | **DistroAV / NDI 6** | **VoiceMeeter + VBAN** | **SonoBus** | **Moonlight OBS + PulseLink** |
|---|---|---|---|---|---|---|
| **ราคา / ลิขสิทธิ์** | **ฟรี · MIT** | ซื้อฮาร์ดแวร์ | ฟรี (runtime หนัก) | บริจาค / ซื้อแพ็ก | ฟรี (เฉพาะเสียง) | ฟรี (GPLv3 + MIT, 2 ตัว) |
| **ไม่ต้องใช้ Capture Card** | **ใช่** | ต้องซื้อ | ใช่ | เฉพาะเสียง | เฉพาะเสียง | ใช่ |
| **GPU Zero-Copy H.264/HEVC** | **มี (D3D11 + `ICodecAPI`)** | ฮาร์ดแวร์ HDMI | กิน CPU สูง | ไม่มี | ไม่มี | **มี** (D3D11VA) |
| **UDP กันภาพค้าง Wi-Fi** | **มี (`PLKV` XOR-FEC + PLI)** | สาย HDMI | อ่อนไหวบน Wi-Fi | ไม่มีภาพ | Opus/PCM | Moonlight ในตัว |
| **แยกเสียง 4 แทร็ก (ไม่ใช้สายเสมือน)** | **มี (WASAPI แท้)** | รวมมาเส้นเดียว | ต้องต่อเพิ่ม | **ต้องลง Virtual Cable** | มักต้องใช้สายเสมือน | **มี** (ผ่าน PulseLink) |
| **Noise Gate ลากสด + RNNoise** | **มี (`-60..0 dB` + วัดห้อง 2 วิ)** | ไม่มี | ไม่มี | ปุ่มพื้นฐาน | ไม่มี | ผ่าน PulseLink |
| **Clock-Drift ASRC (ไลฟ์ 8+ ชม.)** | **มี (PI-ASRC)** | ฮาร์ดแวร์ | จำกัด | ต้องจูนเอง | Adaptive | Jitter buffer |
| **ส่งกล้อง + Mobile Deck ในตัว** | **มี (`/deck`, QR/PIN)** | ไม่มี | แยก NDI app | ไม่มี | ไม่มี | กล้องผ่าน PulseLink |
| **GPU Privacy Shield &amp; Mask** | **มี (`ClearView` 0-Copy)** | ไม่มี | ไม่มี | ไม่มี | ไม่มี | ไม่มี |
| **พอร์ตเฉพาะ (ไม่ชนโปรแกรมอื่น)** | `48380 / 48286 / 48300–48309` | N/A | Dynamic mDNS | `6980` UDP | Dynamic | `48200–48209` (ไม่ชน) |

---

## 📊 ผลวัดประสิทธิภาพจริง

วัดบนเครื่องพัฒนา (**Intel Core i5-12500H 12C/16T · RAM ~8 GB · Intel UHD Graphics · Windows 11 Build 26200 · `libobs 33.0.3`**) ผลทดสอบจริง 2 เครื่องขณะเล่นเกมยังติดตามใน [`docs/two-pc-checklist.md`](docs/two-pc-checklist.md)

| ตัวชี้วัด | ผลวัดจริง (`v4.0.0` / `v3.5.0`) | หมายเหตุ |
|---|---:|---|
| **Idle CPU เครื่องเกม (5 วิ, 16 เธรด)** | **`0.0000%`** | `streaming=false`, `mic_meter=false`, `CLEAN_QUIT_RC=0` |
| **Idle RAM (Working Set)** | **`25.21 MB`** | ธีม Obsidian ไร้ `blur()` |
| **`GET /api/meters` ขนาด / RTT** | **`110 B` · `0.492 ms` เฉลี่ย** | Warm 20× keep-alive (`max=0.686 ms`), zero-lock |
| **เฟรมเสียง / Standby Mic RTT** | **`5 ms` · `0.155 ms`** | MTU-safe (`976 B`), kernel `recv_from` (`780×` จาก `120.86 ms`) |
| **1080p60 H.264 Enc + Dec (`p50`)** | **`9.77 ms` รวม** | Enc `3.21 ms` + Dec `6.56 ms` (`v3.5.0` HW Dec `5.86 ms / 150.9 fps`) |
| **1440p60 H.264 Enc / Dec (`p50`)** | **`5.30 ms` / `9.16 ms`** | `is_hw=true`, `errs=0`, `drain_dropped=0` |
| **UDP XOR-FEC Recovery** | **`32/32 ok:true`** | `500 KB` 4K IDR @ loss `2%` กู้คืนใน `~300–377 µs` |
| **Unit Tests &amp; OBS ABI** | **`95/95` (`0` warnings)** | `libobs 33.0.3` โหลด `[PulseLune] v4.0.0` (`4/4 OK`) |
| **ตรวจ UI จริง (Headless Edge CDP)** | **`7/7` · `0` errors** | ไม่ล้นขอบทั้ง `1280×800`, `1024×768`, `390×844` |

<details>
<summary><strong>กดขยายเพื่อดูผลเมทริกซ์วิดีโอเต็ม (720p–4K × 30–120 fps, Intel UHD)</strong></summary>

รันซ้ำได้ด้วย `python scripts/bench-video-matrix.py` (`--release`):

| โหมด | Enc FPS | Enc p50/p95 ms | Mbps | Dec HW | Dec FPS | Dec p50/p95 ms | Drain | สถานะ |
|---|---:|---:|---:|:---:|---:|---:|---:|:---:|
| `h264_1280x720_60` | `58.2` (`90/90`) | `6.06 / 8.13` | `8.7` | `True` | `152.7` | `6.32 / 8.63` | `0` | **PASS** |
| `h264_1280x720_120` | `113.6` (`120/120`) | `5.43 / 6.55` | `11.4` | `True` | `230.0` | `3.99 / 5.98` | `0` | **PASS** |
| `h264_1920x1080_60` | `58.4` (`90/90`) | `7.47 / 10.44` | `18.7` | `True` | `150.9` | `5.86 / —` | `0` | **PASS** |
| `h264_1920x1080_120` | `114.3` (`120/120`) | `6.28 / 8.20` | `25.2` | `True` | `162.6` | `5.93 / 9.47` | `0` | **PASS** |
| `h264_2560x1440_60` | `58.0` (`90/90`) | `5.30 / —` | `33.1` | `True` | `93.4` | `9.16 / —` | `0` | **PASS** |
| `h264_2560x1440_120` | `109.1` (`120/120`) | `9.01 / 10.04` | `41.8` | `True` | `118.9` | `8.07 / 9.97` | `0` | **PASS** |
| `h264_3840x2160_30` | `29.7` (`90/90`) | `21.22 / 23.03` | `45.1` | `True` | `58.2` | `16.09 / 28.81` | `0` | **PASS** |
| `h264_3840x2160_60` | `47.5` (`90/90`) | `20.80 / 24.02` | `42.0` | `True` | `53.5` | `17.60 / 28.74` | `0` | **HW-CAPPED** (iGPU) |
| `hevc_1920x1080_120` | `113.1` (`120/120`) | `2.94 / —` | — | — | — | — | — | **Enc PASS** (ไม่มี HEVC Ext) |

*หมายเหตุ: เครื่องพัฒนานี้ไม่มี Microsoft HEVC Video Extensions จึงเจรจา `X-PulseLune-HEVC: 0` เพื่อสลับไปใช้ Zero-Copy HW H.264 อัตโนมัติ การ์ดจอแยกที่มี HEVC Extensions ใช้ HEVC ได้ปกติ*
</details>

---

## ⬇️ ดาวน์โหลด `v4.0.0`

ดาวน์โหลดได้ที่ **[GitHub Releases](https://github.com/puripong1st/PulseLune-Studio/releases/latest)** (`MIT License`, ฟรีตลอด):

| ไฟล์ | คำอธิบาย | SHA-256 |
|---|---|---|
| **`PulseLune-Studio-4.0.0-Setup.exe`** | **แนะนำ** ตัวติดตั้ง Windows (เลือกบทบาทชัดเจน, ตรวจ OBS อัตโนมัติ, เปิด Firewall `Private,Public LocalSubnet`) | `a75a8a8cb6e7d598...` (`SHA256SUMS.txt`) |
| **`PulseLune-Sender.exe`** | ตัวโปรแกรมเครื่องเกมแบบไฟล์เดี่ยว | `5f2a12ca3ecf1ff0...` (`SHA256SUMS.txt`) |
| **`pulselune-obs.dll`** | ปลั๊กอิน OBS Studio `30–33+` | `966752c11b517169...` (`SHA256SUMS.txt`) |
| **`PulseLune-Studio-4.0.0-source.zip`** | ซอร์สโค้ดฉบับสะอาด | `500e4e992d8419a2...` (`SHA256SUMS.txt`) |
| **`THIRD-PARTY-NOTICES.txt`** | ใบอนุญาตส่วนประกอบ 72 รายการ | `ec9b0a5b22d9de59...` (`SHA256SUMS.txt`) |

---

## 🚀 เริ่มใช้งานใน 3 ขั้นตอน

1. **ติดตั้งทั้ง 2 เครื่อง (Admin):** ปิด OBS Studio แล้วรัน **`PulseLune-Studio-4.0.0-Setup.exe`** บน **เครื่องเกม** (เลือก *เครื่องเล่นเกม*) และบน **เครื่องสตรีม** (เลือก *เครื่องสตรีมที่มี OBS*) ตัวติดตั้งจะเพิ่มกฎ Firewall `LocalSubnet` ทั้งเครือข่าย **Private** และ **Public** ให้อัตโนมัติ
2. **สร้าง Source ในคลิกเดียว (เครื่องสตรีม):** เปิด OBS → **`Tools → PulseLune Settings`** → กด **`Auto-Setup OBS Sources (1 คลิก)`**
3. **ตั้งค่าตาม Wizard 5 ขั้นตอน (เครื่องเกม):** เปิด **PulseLune Studio** เลือกเครื่อง OBS ที่ตรวจพบ ลากเส้น **Noise Gate** ไมค์ (หรือกด `วัดเสียงห้องอัตโนมัติ (2 วิ)`) และสแกน QR เปิด **PulseLune Deck** บนมือถือได้ตามต้องการ

---

<details>
<summary><strong>🏗️ ผังสถาปัตยกรรมระบบ (Architecture)</strong></summary>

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
<summary><strong>🔒 พอร์ตที่ใช้, Firewall และความปลอดภัย</strong></summary>

- **Windows DPAPI (`PLDP1:`):** เข้ารหัส token, PAT, `obs_bridge.json` และสิทธิ์อุปกรณ์ Deck ที่เก็บในเครื่อง
- **การจับคู่มือถือ:** PIN อยู่ใน URL fragment (`#pin=`), ล็อกเดาผิด 5 ครั้ง (30 วิ), เช็ก TTL `15 s` + กันส่งซ้ำ + CSRF `Host`/`Origin` + Panic/Mute fail-closed

| เครื่อง / ทิศทาง | พอร์ต (`LocalSubnet`, `Private,Public`) | หน้าที่ |
|---|---|---|
| เครื่องเกม (ขาเข้า) | `TCP 48380` | ภาพ/กล้อง/หน้าตั้งค่า UI และ Mobile Deck (`/deck`) |
| เครื่องเกม (ขาเข้า) | `UDP 48303` | OBS Audio Return (แจ้งเตือน/TTS กลับหูฟังเครื่องเกม) |
| เครื่องเกม (ขาเข้า) | `UDP 48309` | ค้นหาอัตโนมัติบน LAN (`SO_REUSEADDR`) |
| เครื่องเกม (ขาเข้า) | `UDP` (`PulseLune-Sender.exe`) | แพ็กเก็ต `PLKR` / `PLI` กู้คืนเฟรมภาพ |
| เครื่องสตรีม (ขาเข้า) | `TCP 48286` | OBS Control Bridge (PIN-paired JSON) |
| เครื่องสตรีม (ขาเข้า) | `UDP 48300–48302, 48304` | `เกม` (`48300`), `แชต` (`48301`), `ไมค์` (`48302`), `เพลง` (`48304`) |
| เครื่องสตรีม (ขาเข้า) | `UDP 48309` + `obs64.exe` | ค้นหา LAN + แพ็กเก็ตวิดีโอ `PLKV` |
</details>

<details>
<summary><strong>❓ คำถามที่พบบ่อย (FAQ)</strong></summary>

### สตรีม 2 เครื่องโดยไม่ใช้ Capture Card หรือ VoiceMeeter ได้จริงไหม?
ได้ครับ PulseLune Studio ใช้ GPU Zero-Copy D3D11 (`H.264`/`HEVC`) ส่งภาพผ่าน `UDP XOR-FEC` และแยกเสียงรายแอปด้วย Windows WASAPI Process Loopback เข้า OBS 4 ช่องโดยไม่ลงสายเสียงเสมือน

### เปิดโปรแกรมแล้วเสียงไม่เข้า OBS ต้องเช็กตรงไหน?
ดูแถบแจ้งเตือนสีแดงหน้าแรกหรือหน้าเสียง หากเปิดโหมดกันแอปใหม่ (`Strict Privacy`) ให้กดปุ่ม **`ปลดล็อกให้เสียงเข้าทันที`** เลือกไมค์แล้วเปลี่ยนโหมดเป็น **`จับเสียงพูด`** และเช็ก Firewall พอร์ต UDP `48300–48304`

### ใช้ร่วมกับ Moonlight OBS หรือ PulseLink ได้ไหม?
ได้ครับ PulseLune Studio แยกพอร์ตเฉพาะ (`48380 / 48286 / 48300–48309`) ไม่ชนกับ PulseLink (`48280 / 48200–48209`) และไม่ลบปลั๊กอิน Moonlight

### ข้อจำกัดที่ควรรู้ก่อนใช้งานจริง
- ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`), ไมค์จริง, กล้องจริง และมือถือจริงตาม [`docs/two-pc-checklist.md`](docs/two-pc-checklist.md)
- การเชื่อมต่อ `/deck` บน LAN เป็น **plain HTTP** (ใช้เฉพาะ Wi-Fi/LAN บ้านที่เชื่อถือได้ ห้ามเปิดพอร์ตออกอินเทอร์เน็ต)
- เมื่อยังไม่เลือกไมค์ (`mic_device_id == ""`) เธรดไมค์จะ `sleep(500 ms)` ระหว่างรอ retry
- ไบนารียังไม่ได้ลงนามโค้ด (Unsigned) — กรุณาตรวจเทียบ `SHA-256` ใน `SHA256SUMS.txt`
</details>

<details>
<summary><strong>🛠️ Build จากซอร์สโค้ด</strong></summary>

```powershell
git clone https://github.com/puripong1st/PulseLune-Studio.git
cd PulseLune-Studio
cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline
.\scripts\build.ps1
python scripts/test-obs.py --plugin dist/stage/obs/pulselune-obs.dll
```
</details>

---

## กิตติกรรมประกาศและใบอนุญาต

- ต่อยอดและศึกษาสถาปัตยกรรมจาก **[PulseLink](https://github.com/puripong1st/PulseLink)** (`LICENSE-PulseLink.txt`), **[Moonlight OBS](https://github.com/Paragon-Tweaks/moonlight-obs)** (`LICENSE-Moonlight.txt`), **OBS Studio**, **nnnoiseless (RNNoise)** และฟอนต์ **Sarabun** (`assets/LICENSE-Sarabun.txt`)
- เผยแพร่ภายใต้ **[MIT License](LICENSE)**
