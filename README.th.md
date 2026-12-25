<div align="center">

<a href="https://github.com/puripong1st/PulseLune-Studio/releases/latest">
  <img src="assets/banner.svg" alt="PulseLune Studio — ชุดโปรแกรมสตรีม Dual-PC ฟรีและโอเพนซอร์สสำหรับ Windows และ OBS Studio" width="100%" />
</a>

<h1>PulseLune Studio</h1>
<p><strong>ชุดโปรแกรมสตรีม Dual-PC ครบจบในตัวเดียว สำหรับ Windows &amp; OBS Studio (ฟรี · MIT)</strong></p>
<p>ไม่ต้องมี Capture Card &bull; ไม่ต้องลง VoiceMeeter &bull; ไม่ต้องลง Virtual Cable &bull; มี Mobile Stream Deck ในตัว &bull; Rust แท้ + GPU Zero-Copy</p>

<p>
  <a href="README.md"><img src="https://img.shields.io/badge/English-Read_EN-38bdf8?style=flat-square&labelColor=131a26" alt="English README" /></a>
  <a href="README.th.md"><img src="https://img.shields.io/badge/%E0%B8%A0%E0%B8%B2%E0%B8%A9%E0%B8%B2%E0%B9%84%E0%B8%97%E0%B8%A2-Active-22c55e?style=flat-square&labelColor=131a26" alt="คู่มือภาษาไทย" /></a>
</p>

<p>
  <a href="https://github.com/puripong1st/PulseLune-Studio/releases/latest"><img src="https://img.shields.io/github/v/release/puripong1st/PulseLune-Studio?style=for-the-badge&color=22c55e&label=%E0%B8%94%E0%B8%B2%E0%B8%A7%E0%B8%99%E0%B9%8C%E0%B9%82%E0%B8%AB%E0%B8%A5%E0%B8%94" alt="ดาวน์โหลดรุ่นล่าสุด" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-38bdf8?style=for-the-badge" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/Windows-10%2F11%20x64-0284c7?style=for-the-badge&logo=windows" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/OBS%20Studio-30%20--%2033%2B-302E31?style=for-the-badge&logo=obsstudio" alt="OBS Studio 30-33+" />
  <img src="https://img.shields.io/badge/Built%20with-Rust-f97316?style=for-the-badge&logo=rust" alt="Built with Rust" />
</p>

<p>
  <a href="#-ดาวน์โหลด"><strong>ดาวน์โหลด v3.4.4</strong></a> &nbsp;&bull;&nbsp;
  <a href="#-ภาพหน้าจอจริง">ภาพหน้าจอ</a> &nbsp;&bull;&nbsp;
  <a href="#-เทียบกับวิธีอื่น">ตารางเทียบ</a> &nbsp;&bull;&nbsp;
  <a href="#-ผลวัดประสิทธิภาพจริง">ผลทดสอบ</a> &nbsp;&bull;&nbsp;
  <a href="#-เริ่มต้นใช้งานด่วน">วิธีติดตั้ง</a> &nbsp;&bull;&nbsp;
  <a href="#-คำถามที่พบบ่อย-faq">FAQ</a> &nbsp;&bull;&nbsp;
  <a href="CHANGELOG.md">ประวัติรุ่น</a>
</p>

</div>

---

> [!IMPORTANT]
> **ออกแบบมาสำหรับสตรีม 2 เครื่อง (Dual-PC) เท่านั้น** — ลง `PulseLune-Sender.exe` บน **เครื่องเกม** และลง `pulselune-obs.dll` ใน **OBS Studio** บน **เครื่องสตรีม** ผ่าน LAN หรือ Wi-Fi
> หากเล่นเกมและสตรีมบนคอมเครื่องเดียว สามารถใช้ `Application Audio Capture (BETA)` ใน OBS ได้เลยโดยไม่ต้องลง PulseLune Studio

## PulseLune Studio คืออะไร?

**PulseLune Studio** คือชุดโปรแกรมสตรีม **Dual-PC แบบครบวงจร (ฟรี 100%, MIT License)** ที่รวมการส่ง **ภาพ · เสียง 4 แทร็ก · กล้องเว็บแคม · คุมฉาก OBS · แผงควบคุมมือถือ (Mobile Deck) · เกราะบังข้อมูลส่วนตัว** ไว้ในตัวเดียว เขียนด้วย **Rust** เพื่อลดภาระเครื่องเกมให้ต่ำที่สุด:

- **ส่งภาพ GPU Zero-Copy D3D11 (`H.264 / HEVC`):** แปลงสี BGRA→NV12 และสเกลบน GPU (`ID3D11VideoProcessor`) ส่งตรงเข้า `MFCreateDXGISurfaceBuffer` (`ICodecAPI` CBR + LowLatency + BT.709 limited-range) และยิงตรงเข้า OBS แบบ **`VIDEO_FORMAT_NV12`**
- **UDP + Adaptive XOR-FEC + PLI Recovery:** แพ็กเก็ต `PLKV` (`k=4` Wi-Fi / `k=8` LAN) ตัดปัญหา TCP กระตุกเวลาแพ็กเก็ตหาย พร้อม fallback เป็น TCP อัตโนมัติถ้า Firewall บล็อก
- **เสียง 4 แทร็กแยกอิสระ + Clock-Drift ASRC:** แยก `เกม`, `แชต`, `เพลง/VOD`, `ไมค์` ด้วย WASAPI Process Loopback แท้ (**ไม่ใช้สายเสียงเสมือน**), มี **RNNoise** ตัดเสียงรบกวน, **Audio Return** ส่งเสียงโดเนท/TTS จาก OBS กลับหูฟังเครื่องเกมแบบไม่สะท้อน และ **PI Clock-Drift ASRC** กันเสียงเหลื่อมระหว่างไลฟ์ 8+ ชม.
- **Mobile Stream Deck ในตัว (`/deck`):** สแกน QR จากมือถือ/แท็บเล็ตบน LAN (PIN 6 หลักใช้ครั้งเดียว) ได้ปุ่ม Keycap สไตล์ Elgato, ฟีดเดอร์มิกเซอร์แนวตั้ง 4 ช่องพร้อม VU meter, สลับฉาก OBS สด, กันจอดับ Wake Lock และปุ่ม **BRB** แยกฝั่งขวา
- **GPU ClearView Privacy Shield & DPAPI:** ปิดบังหน้าต่างธนาคาร/รหัสผ่าน/2FA อัตโนมัติบน GPU (`ID3D11DeviceContext1::ClearView`) โดยไม่หลุด Zero-Copy พร้อมวาดกรอบ Privacy Mask/Crop สด และเข้ารหัส token/รหัสจับคู่ด้วย **Windows DPAPI (`PLDP1:`)**
- **หน้าตา 60:30:10 Obsidian + Electric Sky:** ไร้ `backdrop-filter: blur()`, ไร้ emoji ใช้ไฟล์ CSS ชุดเดียวทั้งคอมและมือถือ กินทรัพยากรตอนพักเพียง **`0.044%` CPU / `19.88 MiB` RAM**

---

## ✨ สิ่งใหม่ใน `v3.4.4`

- **แก้เลย์เอาต์ทับซ้อนและข้อความล้นขอบในตัวติดตั้ง (`installer/PulseLune.iss`):**
  - แก้ `SummaryLabel` โดน checkbox `แสดงตัวเลือกขั้นสูง` ทับ และแก้ข้อความ `All-in-One` ล้นขอบขวา โดยเพิ่มเส้นคั่น `TBevel`, ตัดบรรทัดสรุป/คำเตือนไฟล์เก่าด้วย `%n` และคำนวณความสูงอัตโนมัติผ่าน `EstimateWrappedLines` + `RelayoutRolePage`
  - แก้ข้อความภาษาไทยจาก `"ต่อไป"` เป็น `"ถัดไป"` ให้ตรงกับปุ่มจริงของ Inno Setup และตั้งขนาดเต็มให้ `NextStepsPage.MsgLabel` กันข้อความถูกตัด
  - **ตรวจภาพหน้าจอจริง DPI-aware 7/7 ภาพ** (`780×599`, รวมกรณีคำเตือน 4 บรรทัดเต็ม) ทั้ง TH/EN ไร้การทับซ้อนและล้นขอบ

## ✨ มีอยู่ก่อนหน้าใน `v3.4.3`

- **แก้บั๊กเปิดตัวติดตั้งไม่ได้ (`installer/PulseLune.iss`):** แทนที่ `ExpandConstant('{app}')` ใน `UpdateRoleSummary` (ที่ถูกเรียกตั้งแต่ `InitializeWizard` ก่อน `{app}` พร้อมใช้งาน) ด้วยฟังก์ชัน `CurrentAppDir` (อ่านจาก `WizardForm.DirEdit.Text` / `{autopf}\PulseLune Studio`) แก้ข้อผิดพลาด *"An attempt was made to expand the 'app' constant before it was initialized"* และกระชับระยะห่างแนวตั้งในหน้าเลือกบทบาท

## ✨ มีอยู่ก่อนหน้าใน `v3.4.2`

- **ปรับปรุงหน้าเลือกบทบาทในตัวติดตั้ง (`installer/PulseLune.iss`):**
  - เปลี่ยนจากปุ่มกระโดดหน้า (`bsCommandLink`) เป็น **Radio Button 3 ตัวเลือก** (`เครื่องเล่นเกม` / `เครื่องสตรีมที่มี OBS` / `ใช้ทั้งคู่ในเครื่องเดียว`) พร้อมข้อความสรุปสดบอกว่า *"จะติดตั้งเฉพาะอะไร / จะไม่ติดตั้งอะไร"* และแจ้งเตือนเมื่อพบไฟล์เก่าจากอีกบทบาทค้างอยู่บนเครื่อง
  - เพิ่ม `UsePreviousSetupType=no` และ `UsePreviousTasks=no` กัน Inno Setup แอบคืนค่าบทบาทเก่าจากการติดตั้งครั้งก่อนทับตัวเลือกใหม่
  - อ่านสถานะตรงจาก `.Checked` ของ Radio Button ตอนกด **ต่อไป**, กันการยกเลิกครบทุก component ในโหมดขั้นสูง และเพิ่มหัวข้อ *"สิ่งที่จะติดตั้งจริง"* กับโฟลเดอร์เอกสาร/ตัวถอนการติดตั้งในหน้าสรุปก่อนติดตั้ง

## ✨ มีอยู่ก่อนหน้าใน `v3.4.1`

- **แก้โลโก้และซ่อนแถบเลื่อนหน้าต่างปลั๊กอิน OBS (`tools_panel.rs`, `tools_ui.html`):**
  - ฝัง `pulselune.ico` + `pulselune-mark.png` พร้อมเส้นทาง `/favicon.ico`, `/icon.png`, `/manifest.webmanifest`, แยก `--user-data-dir`, ขนาดเริ่มต้น `1140×800` และตั้ง `WM_SETICON` ครั้งเดียวให้แถบหัวหน้าต่างและทาสก์บาร์แสดงโลโก้ PulseLune ทันที
  - เพิ่ม `color-scheme: dark`, เปลี่ยน `.shell` เป็น `100dvh / 100%`, ซ่อนแถบเลื่อนด้านขวาและด้านล่าง (`scrollbar-width: none` / `::-webkit-scrollbar { display: none }`) และปรับระยะห่างหน้า `ภาพรวม` ให้พอดีจอพร้อม `Save Replay / BRB` แม้แสดงแถบเตือน Moonlight
- **แก้ตัวติดตั้ง `PulseLune.iss` เลือกบทบาทตรงข้อมูลและเปิด OBS ได้จริง:**
  - แก้ `ApplyRole` ให้ยกเลิก component ฝั่งตรงข้าม (`gaming,!streaming` / `!gaming,streaming`) และซิงก์ `TypesCombo.ItemIndex` กันปัญหาเลือก `Gaming PC` หรือ `Streaming PC` แล้วหน้าสรุปแสดงเป็น `ใช้ทั้งคู่`
  - เพิ่ม `WorkingDir` + `runasoriginaluser` ตอนเปิดทั้ง `OBS Studio` และ `PulseLune-Sender.exe`, ตรวจหาที่อยู่ OBS จาก default path + Registry (`HKLM` / `WOW6432Node`) + Steam, กรอง virtual adapter ใน `QueryNetworkOnce` และแสดงพาธปลายทางจริงในหน้าสรุป

## ✨ มีอยู่ก่อนหน้าใน `v3.4.0`

- **แก้ภาพแชร์จอใน OBS แลคทุกระดับความละเอียด (`720p–4K`, `30–120 fps`):**
  - **OBS D3D11 / DXVA Hardware Decode (`video_decoder.rs`):** สร้าง D3D11 device + `IMFDXGIDeviceManager` + `MFT_MESSAGE_SET_D3D_MANAGER` รองรับ Async HW MFT + `DecHiResTimer` (`400 us`), `GetBufferByIndex(0)`, staging texture ใช้ซ้ำ และ fast-path `copy_nv12_plane` (`is_hardware=true`, `drain_dropped=0`)
  - **ตรวจ HEVC ก่อนเจรจาจริง (`obs/src/lib.rs`, `screen.rs`):** ทดสอบเปิด `HEVC` decoder MFT แบบ lazy ครั้งเดียวก่อนส่ง `X-PulseLune-HEVC: 1`; หากเครื่องสตรีมไม่มี HEVC Video Extensions จะส่ง `0` และเลือก **Zero-Copy HW H.264 (`1440p120 = 109.1 enc / 118.9 dec fps`)** แทนการค้างหรือตกไปใช้ CPU JPEG
  - **ปรับจูน Sender, Protocol & Pacing (`h264_mf.rs`, `screen.rs`, `server.rs`, `pulselink-proto`):** แก้บั๊ก `CODECAPI_AVEncCommonBufferSize` ใหญ่เกิน 8 เท่า, `OPTIMAL_SPEED`, `QualityVsSpeed=15`, `MaxNumRefFrame=1`, H.264 Level 5.2, NV12 ring 6 ช่อง, `direct_view_cache`, `MfHiResTimer` (`500 us`), ตัด double-wait `AcquireNextFrame`, Pacing burst LAN (`65 Mbps` cap), `MAX_POOL=2048` / 6 in-flight / XOR u64, Smart PLI (`drop_streak >= 2`, `280 ms` cooldown), monotonic OBS `ts_ns`, และ `/api/screen/config` bump `config_version` ทุกครั้ง
- **ออกแบบหน้าต่างปลั๊กอิน OBS Studio ใหม่ทั้งหมด (`tools_panel.rs`, `tools_ui.html`):**
  - เปลี่ยนจาก Win32 GDI เดิม (93 KB) เป็น **On-Demand Loopback `127.0.0.1:48287` + Edge/Chrome `--app`** — **ไม่เปิดเธรดหรือพอร์ตตอน `obs_module_load()`**, Token `BCryptGenRandom` 128-bit, กัน `Host`/`Origin`, ปิดเอง `1.2 วิ` หลังปิดหน้าต่าง / `30 วิ` idle
  - ธีม **60:30:10 Obsidian** (`0 blur`, `0 emoji`, ฟอนต์ `Sarabun` ออฟไลน์ TH/EN) แยก **5 แท็บ** (`ภาพรวม`, `วิดีโอ & ความลื่น` กราฟ 60 วิสด, `เสียง 4-Bus` ปรับ Sync Offset inline + VoiceFX, `จับคู่ & Deck`, `ตรวจระบบ` คัดลอกคำสั่ง Firewall + บันทึก `.txt`)
  - อัปเกรด **`obs_source_properties`** (pure C ABI OBS 30–34+): โชว์พอร์ตใน `bus_preset`, ซ่อน `custom_port` อัตโนมัติ, slider `jitter_ms` พร้อมหน่วย ` ms`, tooltip และ `OBS_TEXT_INFO`

ดูประวัติรุ่นเก่าทั้งหมด (`v3.3.0` → `0.3.0`) ได้ที่ **[`CHANGELOG.md`](CHANGELOG.md)**

---

## 📸 ภาพหน้าจอจริง

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-overview.png" alt="หน้าศูนย์ควบคุม PulseLune Studio — ค้นหาเครื่อง OBS, จับคู่ Bridge PIN และมิกเซอร์ด่วน 4 ช่อง" width="100%" /><br />
      <sub><strong>ศูนย์ควบคุม (Overview)</strong> — ค้นหาเครื่อง OBS จุดเดียว + จับคู่ Bridge + มิกเซอร์ด่วน</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-audio.png" alt="หน้าเสียงและมิกเซอร์ PulseLune Studio — เลย์เอาต์ 2 คอลัมน์ แยก 4 ช่อง + ไมค์ RNNoise + รายแอป" width="100%" /><br />
      <sub><strong>เสียง &amp; มิกเซอร์ (2 คอลัมน์สมดุล)</strong> — 4 ช่อง + ไมค์ DSP + แยกเสียงหูฟัง/OBS รายแอป</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-screen.png" alt="หน้าแชร์หน้าจอ PulseLune Studio — GPU Zero-Copy, UDP XOR-FEC และกรอบปิดบัง Privacy Mask" width="100%" /><br />
      <sub><strong>แชร์หน้าจอ</strong> — เลือกโปรไฟล์ความเร็ว, Codec/UDP+FEC และวาด Privacy Mask สด</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/desktop-media-deck.png" alt="หน้ากล้องและ PulseLune Deck — เว็บแคม, สิทธิ์ QR และจัดการอุปกรณ์ที่จับคู่" width="100%" /><br />
      <sub><strong>กล้อง &amp; PulseLune Deck</strong> — เว็บแคม, สิทธิ์ QR รายหมวด และตัวแก้ไขผังปุ่ม</sub>
    </td>
  </tr>
</table>

<div align="center">
<table>
  <tr>
    <td align="center" width="24%">
      <img src="assets/screenshots/deck-mobile-keys.png" alt="PulseLune Deck แนวตั้งบนมือถือ — ปุ่ม Keycap แยกสีสถานะเขียวและแดงชัด" width="100%" /><br />
      <sub><strong>Mobile Deck · ปุ่มคุม</strong> (390×844)</sub>
    </td>
    <td align="center" width="24%">
      <img src="assets/screenshots/deck-mobile-mixer.png" alt="PulseLune Deck มิกเซอร์ฟีดเดอร์แนวตั้ง 4 ช่องพร้อม VU meter" width="100%" /><br />
      <sub><strong>Mobile Deck · มิกเซอร์</strong> (390×844)</sub>
    </td>
    <td align="center" width="52%">
      <img src="assets/screenshots/deck-landscape-844x390.png" alt="PulseLune Deck แนวนอน 844x390 ไม่ตัดขอบล่าง" width="100%" /><br />
      <sub><strong>Mobile Deck · แนวนอน</strong> (844×390)</sub>
    </td>
  </tr>
</table>
</div>

### หน้าต่างปลั๊กอิน OBS Studio (`Tools → PulseLune Settings`)

<table>
  <tr>
    <td align="center" width="33%">
      <img src="assets/screenshots/obs-plugin-overview.png" alt="หน้าต่างปลั๊กอิน OBS Studio — ตั้งค่าด่วน 1 คลิก, ค้นหา Gaming PC อัตโนมัติ และเช็กความพร้อมก่อนไลฟ์" width="100%" /><br />
      <sub><strong>ตั้งค่าด่วน 1 คลิก &amp; ภาพรวม</strong> — ค้นหาเครื่องเกมอัตโนมัติและสร้าง Source ครบชุด</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/obs-plugin-video.png" alt="หน้าต่างปลั๊กอิน OBS Studio — กราฟ FPS, Decode ms และ Max Frame Gap สด 60 วินาที" width="100%" /><br />
      <sub><strong>วิดีโอ &amp; ความลื่นไหล</strong> — กราฟ 60 วิ, สถานะ HW GPU และตัวนับ FEC / PLI / Dropped</sub>
    </td>
    <td align="center" width="33%">
      <img src="assets/screenshots/obs-plugin-audio.png" alt="หน้าต่างปลั๊กอิน OBS Studio — เสียง 4-Bus, RTT, FEC, ASRC drift, Sync Offset และ VoiceFX" width="100%" /><br />
      <sub><strong>เสียง 4-Bus &amp; VoiceFX</strong> — แสดงครบทุกช่อง ปรับ Sync Offset และย้าย RNNoise มาทำบน OBS</sub>
    </td>
  </tr>
</table>

---

## 🆚 เทียบกับวิธีอื่น

| ความสามารถ | **PulseLune Studio `v3.4.4`** | **Capture Card ($150–$400)** | **DistroAV / NDI 6** | **VoiceMeeter + VBAN** | **Moonlight OBS + PulseLink** |
|---|---|---|---|---|---|
| **ราคา / ลิขสิทธิ์** | **ฟรี · MIT** | ~5,000–15,000 บาท | ฟรี (runtime หนัก) | บริจาค / ซื้อแพ็กเพิ่ม | ฟรี (GPLv3 + MIT, 2 โปรแกรม) |
| **ต้องซื้อ Capture Card ไหม?** | **ไม่ต้อง** | ต้องซื้อ (อาจกระทบ VRR/DSC) | ไม่ต้อง | ไม่ต้อง (มีแต่เสียง) | ไม่ต้อง |
| **GPU Zero-Copy H.264/HEVC** | **มี (D3D11 + `ICodecAPI`)** | ฮาร์ดแวร์ HDMI | กิน CPU สูง / NDI HX | ไม่มี | **มี** (Moonlight D3D11VA) |
| **UDP XOR-FEC กันภาพค้าง Wi-Fi** | **มี (`PLKV` + PLI)** | สาย HDMI | อ่อนไหวง่ายบน Wi-Fi | ไม่มีภาพ | Moonlight ในตัว |
| **แยกเสียง 4 แทร็ก (ไม่ใช้สายเสมือน)** | **มี (WASAPI แท้)** | ไม่มี (รวมมาเส้นเดียว) | ต้องต่อเพิ่ม | **ต้องลง Virtual Cable** | **มี** (ผ่าน PulseLink) |
| **Clock-Drift ASRC (ไลฟ์ยาว 8+ ชม.)** | **มี (zero-alloc PI-ASRC)** | ฮาร์ดแวร์ | จำกัด | ต้องจูน buffer เอง | ผ่าน jitter buffer ของ PulseLink |
| **RNNoise + เสียง Alerts กลับหูฟัง** | **มีในตัว** | ไม่มี | ไม่มี | gate พื้นฐานเท่านั้น | ผ่าน PulseLink |
| **ส่งกล้องเว็บแคมเครื่องเกมเข้า OBS** | **มีในตัว** | ไม่มี | แยกโปรแกรม NDI Webcam | ไม่มี | ผ่าน PulseLink |
| **Mobile Stream Deck ในตัว (QR/PIN)** | **มี (`/deck`, ฟีดเดอร์ + ฉาก)** | ไม่มี | ไม่มี | ไม่มี | ไม่มี (ต้องใช้แอพอื่น) |
| **GPU Privacy Shield + วาด Mask** | **มี (`ClearView` 0-Copy)** | ไม่มี | ไม่มี | ไม่มี | ไม่มี |
| **พอร์ตเฉพาะ (ไม่ชนโปรแกรมอื่น)** | `48280 / 48286 / 48300–48309` | N/A | mDNS / dynamic | `6980` UDP | `48200–48209` (ไม่ชนกัน) |

---

## 📊 ผลวัดประสิทธิภาพจริง

วัดบนเครื่องพัฒนา (**Intel Core i5-12500H 12C/16T · RAM ~8 GB · Intel UHD Graphics · Windows 11 Build 26200 · `libobs 33.0.3`**) โดยผลทดสอบจริง 2 เครื่องขณะเล่นเกมยังอยู่ในรายการ [`docs/two-pc-checklist.md`](docs/two-pc-checklist.md):

| ตัวชี้วัด | `v3.1.0` | **`v3.2.0` / `v3.2.1`** | ผลลัพธ์ |
|---|---:|---:|---|
| **Idle Working Set (RAM, 5 วิ)** | `24.24 MiB` | **`19.88 MiB`** | **−18.0%** |
| **Idle Private Bytes (5 วิ)** | `5.08 MiB` | **`3.74 MiB`** | **−26.4%** |
| **Idle CPU (16 เธรด)** | `0.0314%` | **`0.0443%`** | `< 0.05%` |
| **1080p `CPU_bgra_to_nv12`** | `66.34 ms/frame` | **`52.22 ms/frame`** | **−21.3%** |
| **1080p `GPU_0copy_VP + QSV`** | `11.63 ms/frame` | **`10.75 ms/frame`** | **−7.6%** (~4.86× เร็วกว่า CPU) |
| **3 วิ `udp-fec` (`h264-gpu-0copy`)** | `103 frames / 31.5 fps / 8.07 Mbps` | **`135 frames / 53.1 fps / 10.49 Mbps`** (`gpu0c=True`) | **+68.6% FPS** |
| **Rust Unit Tests** | `86/86` | **`87/87` (`0` warnings)** | ผ่านครบ |
| **UI (`l10n.js` / 6 Viewports)** | `430–487` keys | **`485` keys (`0` ซ้ำ) · 6 ขนาดจอ** | 0 blur / 0 emoji |

---

### ผลเมทริกซ์วิดีโอ `v3.4.0` (รันซ้ำได้ด้วย `python scripts/bench-video-matrix.py`)

วัดบน **Intel Core i5-12500H 12C/16T · RAM ~8 GB · Intel UHD Graphics · Windows 11 Build 26200**:

| โหมด | Enc FPS (ส่งครบ) | Enc p50/p95 ms | Mbps | Dec HW | Dec FPS | Dec p50/p95 ms | Drain | สถานะ |
|---|---:|---:|---:|:---:|---:|---:|---:|:---:|
| `h264_1280x720_60` | `58.2` (`90/90`) | `6.06 / 8.13` | `8.7` | `True` | `152.7` | `6.32 / 8.63` | `0` | **PASS** |
| `h264_1280x720_120` | `113.6` (`120/120`) | `5.43 / 6.55` | `11.4` | `True` | `230.0` | `3.99 / 5.98` | `0` | **PASS** |
| `h264_1920x1080_60` | `58.4` (`90/90`) | `7.47 / 10.44` | `18.7` | `True` | `129.1` | `7.63 / 12.57` | `0` | **PASS** |
| `h264_1920x1080_120` | `114.3` (`120/120`) | `6.28 / 8.20` | `25.2` | `True` | `162.6` | `5.93 / 9.47` | `0` | **PASS** |
| `h264_2560x1440_60` | `58.3` (`90/90`) | `12.84 / 15.43` | `33.1` | `True` | `117.0` | `7.66 / 16.53` | `0` | **PASS** |
| `h264_2560x1440_120` | `109.1` (`120/120`) | `9.01 / 10.04` | `41.8` | `True` | `118.9` | `8.07 / 9.97` | `0` | **PASS** |
| `h264_3840x2160_30` | `29.7` (`90/90`) | `21.22 / 23.03` | `45.1` | `True` | `58.2` | `16.09 / 28.81` | `0` | **PASS** |
| `h264_3840x2160_60` | `47.5` (`90/90`) | `20.80 / 24.02` | `42.0` | `True` | `53.5` | `17.60 / 28.74` | `0` | **HW-CAPPED** (iGPU) |
| `hevc_2560x1440_120` | `111.4` (`120/120`) | `7.95 / 9.72` | `32.0` | — | — | — | — | **Enc PASS** (เครื่องไม่มี HEVC Ext) |
| `hevc_3840x2160_30` | `30.0` (`90/90`) | `8.46 / 10.66` | `34.2` | — | — | — | — | **Enc PASS** (เครื่องไม่มี HEVC Ext) |
| `hevc_3840x2160_60` | `52.4` (`90/90`) | `18.43 / 24.05` | `34.7` | — | — | — | — | **HW-CAPPED** (iGPU) |

- **UDP XOR-FEC (`500 KB` @ loss `2.0%`, `fec_k=8`):** `470` shards → encode `191–304 us`, กู้คืน `9` shards ใน `300–377 us` (`ok=true`)
- **ข้อสังเกต HEVC:** เครื่องพัฒนานี้ยังไม่มี Microsoft HEVC Video Extensions (`No Hevc decoder MFT found`) — `v3.4.0` จึงตรวจอัตโนมัติแล้วส่ง `X-PulseLune-HEVC: 0` เพื่อสลับไปใช้ **Zero-Copy HW H.264** อย่างลื่นไหลอัตโนมัติ (การ์ดจอแยก/เครื่องที่มี HEVC Ext ใช้ HEVC ได้ปกติ)

## ⬇️ ดาวน์โหลด

ดาวน์โหลดรุ่น **`v3.4.4`** ได้ที่ **[GitHub Releases](https://github.com/puripong1st/PulseLune-Studio/releases/latest)**:

| ไฟล์ | การใช้งาน | ตรวจสอบความถูกต้อง |
|---|---|---|
| **`PulseLune-Studio-3.4.4-Setup.exe`** | **แนะนำ** ตัวติดตั้ง Windows (Obsidian Dark · Radio Button เลือกบทบาทชัดเจน · สรุปสดก่อนติดตั้ง · ตั้ง Firewall อัตโนมัติ) | ดู `SHA256SUMS.txt` ในหน้า Release |
| **`PulseLune-Sender.exe`** | ตัวโปรแกรมเครื่องเกมแบบไฟล์เดี่ยว | ดู `SHA256SUMS.txt` ในหน้า Release |
| **`pulselune-obs.dll`** | ปลั๊กอิน OBS Studio `30–33+` (ภาพ/เสียง/กล้อง/Return/Control Center ใหม่) | ดู `SHA256SUMS.txt` ในหน้า Release |
| **`PulseLune-Studio-3.4.4-source.zip`** | ซอร์สโค้ดฉบับสะอาด (ไม่มีไฟล์ AI/ไม่ได้ใช้) | ดู `SHA256SUMS.txt` ในหน้า Release |
| **`THIRD-PARTY-NOTICES.txt`** | ใบอนุญาตส่วนประกอบทั้งหมด 72 รายการ | ดู `SHA256SUMS.txt` ในหน้า Release |

---

## 🚀 เริ่มต้นใช้งานด่วน

1. **ติดตั้งทั้ง 2 เครื่อง:** ปิด OBS Studio แล้วรัน **`PulseLune-Studio-3.4.4-Setup.exe`** บน **เครื่องเกม** (เลือก *Gaming PC*) และบน **เครื่องสตรีม** (เลือก *Streaming PC*) ตัวติดตั้งจะเพิ่มกฎ Windows Firewall เฉพาะเครือข่าย **Private** และล้างปลั๊กอินเก่า `bin\64bit\pulselune-obs.dll` ให้อัตโนมัติ
2. **เพิ่ม Source ใน OBS (เครื่องสตรีม):**
   - **`PulseLune Screen Receiver`** — กรอก IPv4 ของเครื่องเกม (พอร์ต `48280`)
   - **`PulseLune Audio Receiver`** — เพิ่มแยกตามช่องที่ต้องการ (`Game`, `Chat`, `Music`, `Mic`)
   - *(ตัวเลือก)* **`PulseLune Camera Receiver`** และฟิลเตอร์ **`PulseLune Audio Return`** บนแหล่งแจ้งเตือน
3. **ทำตาม Wizard 5 ขั้นตอน (เครื่องเกม):** เปิด **PulseLune Studio** เลือกเครื่อง OBS ที่ตรวจพบ (พอร์ต `48309`) ทดสอบภาพ/ไมค์ และสแกน QR เปิด **PulseLune Deck** บนมือถือ

---

## 🔒 พอร์ตที่ใช้และความปลอดภัย

- **Windows DPAPI (`PLDP1:`):** เข้ารหัส token, PAT, `obs_bridge.json` และสิทธิ์อุปกรณ์ Deck ที่เก็บในเครื่อง
- **PIN / Replay Protection:** ย้าย PIN ไป `#pin=` URL fragment, ล็อกเดาผิด 5 ครั้ง (พัก 30 วิ), เช็ก TTL `15 s` + กันส่งซ้ำ + CSRF `Host`/`Origin` + Mute fail-closed
- **พอร์ตเฉพาะ (ไม่ชน PulseLink `48200–48209`):**
  - เครื่องเกม: `TCP 48280` (ภาพ/กล้อง/UI/Deck), `UDP 48303` (Audio Return), `UDP 48309` (Discovery), `PulseLune-Sender.exe` (UDP `PLKR`/`PLI`)
  - เครื่องสตรีม: `TCP 48286` (OBS Control Bridge), `UDP 48300–48302, 48304` (Game/Chat/Mic/Music), `UDP 48309` (Discovery), `obs64.exe` (UDP `PLKV`)

---

## ❓ คำถามที่พบบ่อย (FAQ)

### ต้องซื้อ Capture Card หรือลง VoiceMeeter ไหม?
ไม่ต้องครับ PulseLune Studio ใช้ GPU Zero-Copy D3D11 ส่งภาพและใช้ Windows WASAPI Process Loopback แยกเสียงรายโปรแกรมตรงเข้า OBS ได้เลยในตัวเดียว

### ใช้งานร่วมกับ Moonlight OBS หรือ PulseLink ได้ไหม?
ได้ครับ PulseLune Studio แยกพอร์ตเฉพาะ (`48300–48309` / `48286`) ไม่ชนกับ PulseLink (`48200–48209`) และตัวติดตั้งไม่ลบปลั๊กอิน Moonlight

### ข้อจำกัดที่ควรรู้ก่อนไลฟ์จริง
- ยังต้องทดสอบจริง **2 เครื่องพร้อมกัน**, ไมค์จริง, กล้องจริง และมือถือจริงตามรายการ [`docs/two-pc-checklist.md`](docs/two-pc-checklist.md)
- การเชื่อมต่อ Mobile Deck บน LAN ปัจจุบันเป็น **plain HTTP** (ใช้เฉพาะเครือข่ายบ้าน/LAN ที่เชื่อถือได้ ห้ามเปิดพอร์ตออกอินเทอร์เน็ต)
- ไบนารียังไม่ได้ลงนามโค้ด (Unsigned) — โปรดตรวจเทียบค่า `SHA-256` ใน `SHA256SUMS.txt` ทุกครั้ง

---

## 🛠️ Build จากซอร์สโค้ด

```powershell
git clone https://github.com/puripong1st/PulseLune-Studio.git
cd PulseLune-Studio
cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline
.\scripts\build.ps1
python scripts/test-obs.py --plugin dist/stage/obs/pulselune-obs.dll
```

## กิตติกรรมประกาศและใบอนุญาต

- พัฒนาต่อยอดและศึกษาสถาปัตยกรรมจาก **[PulseLink](https://github.com/puripong1st/PulseLink)** (`LICENSE-PulseLink.txt`), **[Moonlight OBS](https://github.com/Paragon-Tweaks/moonlight-obs)** (`LICENSE-Moonlight.txt`), **OBS Studio**, **nnnoiseless (RNNoise)** และฟอนต์ **Sarabun** (`assets/LICENSE-Sarabun.txt`)
- เผยแพร่ภายใต้ **[MIT License](LICENSE)**
