# คู่มือติดตั้ง จับคู่ และตั้งค่า — ฝั่งเครื่องสตรีมที่มี OBS (Streaming PC / Receiver) · `v4.1.4`

> ใช้คู่มือนี้บน **เครื่องที่เปิด OBS Studio ไลฟ์/บันทึก** เท่านั้น · กลับไปดู [สารบัญคู่มือทั้งสองฝั่ง](README.md) · ดูคู่มืออีกเครื่องที่ [ฝั่งเครื่องเล่นเกม](gaming-pc-setup-th.md)

---

## ส่วนที่ 1: ติดตั้งตั้งแต่หน้า Install

1. **ติดตั้ง OBS Studio 30–33+ ก่อน** (ถ้ายังไม่มี) และ **ปิด OBS Studio** ให้สนิทก่อนอัปเดตหรือติดตั้งปลั๊กอิน
2. ดาวน์โหลด **`PulseLune-Studio-4.1.4-Setup.exe`** จาก [GitHub Releases](https://github.com/puripong1st/PulseLune-Studio/releases/latest)
3. ดับเบิลคลิกไฟล์ → กด **Yes** เมื่อ Windows ถามสิทธิ์ Administrator (UAC)
4. หน้าเลือกภาษา: เลือก **ไทย (Thai)** หรือ **English** → กด **ตกลง**
5. หน้า **"เครื่องนี้ใช้งานแบบไหน?"**:
   - ตัวติดตั้งจะตรวจพบ `obs64.exe` อัตโนมัติและแนะนำ **`เครื่องสตรีมที่มี OBS (Streaming PC)`**
   - เลือกบทบาทนี้แล้วตัวติดตั้งจะลง **เฉพาะ** `pulselune-obs.dll` (ที่ `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll`) และล้างไฟล์เก่าใน `bin\64bit\` อัตโนมัติ โดย **ไม่แตะต้อง PulseLink**
   - กด **ถัดไป**

![เลือกบทบาทเครื่องสตรีมที่มี OBS ในหน้าตัวติดตั้ง](images/installer-stream-role.png)
<sub>*ภาพจำลองตามข้อความจริงใน `installer/PulseLune.iss` (ตัวติดตั้งต้องใช้สิทธิ์ UAC)*</sub>

6. หน้าตัวเลือกเพิ่มเติม (Tasks):
   - **แนะนำให้ติ๊กไว้:** `เปิดกฎ Windows Firewall เฉพาะวง LAN เดียวกัน (LocalSubnet — รองรับ Private และ Public Wi-Fi)`
7. หน้า **สรุปพร้อมติดตั้ง** — ตรวจสอบ 4 จุดสำคัญ:
   - บทบาทที่เลือก: **`เครื่องสตรีมที่มี OBS (Streaming PC)`**
   - สถานะ OBS Studio: แสดง path ของ `obs64.exe` ที่ตรวจพบ
   - พอร์ต Firewall ที่จะเปิด: **`TCP 48286 | UDP 48300-48302, 48304, 48309 + obs64.exe UDP (LocalSubnet)`**
   - ไฟล์ปลั๊กอิน: `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll`
   - กด **ติดตั้ง** (หากมีกล่องเตือน *"ตรวจพบ OBS Studio กำลังทำงานอยู่"* ให้ปิด OBS ก่อนแล้วกด **ใช่**)

![หน้าสรุปพร้อมติดตั้งสำหรับเครื่องสตรีม](images/installer-stream-ready.png)
<sub>*ภาพจำลองตามข้อความจริงใน `installer/PulseLune.iss`*</sub>

8. หน้า **ติดตั้งเรียบร้อยแล้ว!** → กด **ถัดไป** → หน้าสุดท้ายติ๊ก **`เปิด OBS Studio ทันที`** → กด **เสร็จสิ้น**

![หน้าติดตั้งเสร็จสิ้นสำหรับเครื่องสตรีม](images/installer-stream-done.png)
<sub>*ภาพจำลองตามข้อความจริงใน `installer/PulseLune.iss`*</sub>

---

## ส่วนที่ 2: เปิด Control Center และสร้าง Source ใน OBS (1 คลิก)

1. ใน **OBS Studio** ไปที่เมนูด้านบน **`Tools` → `PulseLune Settings`**
   - *หมายเหตุ:* หน้าต่าง Control Center ทำงานแบบ on-demand (`0%` CPU และไม่เปิด HTTP server ค้างเมื่อปิดหน้าต่าง)
2. ในแท็บ **`ภาพรวม`** (Overview) ทำตาม 3 ขั้นตอน:
   - **ขั้นตอน 1 (เชื่อมเครื่องเกม):** ปล่อยเป็น **`Auto`** เพื่อให้ค้นหาผ่าน `UDP 48309` หรือกรอก IP เครื่องเกม (เช่น `192.168.1.39`) → กด **`ใช้ IP นี้`**
   - **ขั้นตอน 2 (เลือกแหล่งข้อมูล):** ติ๊ก **`Music / VOD (48304)`**, **`แยก VOD Track 2`**, และ **`Webcam เครื่องเกม`** (ถ้าใช้)
   - **ขั้นตอน 3 (สร้าง Source):** กด **`Auto-Setup OBS Sources (1 คลิก)`**
     - ระบบจะสร้าง `PulseLune - Gaming PC Screen`, `Game Audio`, `Chat Audio`, `Music / VOD`, `Gaming PC Mic`, และฉาก `BRB` ให้อัตโนมัติ
     - หากเคยสร้างซ้ำมาก่อน ให้กด **`ลบ Source ซ้ำ`**
3. **สำคัญมาก:** หากในฉากเดิมมี **`Moonlight Source`** อยู่ ให้ปิดตา (ซ่อน) หรือปิดเสียงใน Moonlight เพื่อป้องกันเสียงซ้ำและไม่แย่งแบนด์วิดท์ Wi-Fi

![หน้าภาพรวม OBS Control Center](images/stream-obs-overview.png)
<sub>*จับจากไฟล์ `tools_ui.html` จริงของ `v4.1.4` พร้อมข้อมูลจำลองเพื่อแสดงสถานะครบชุด*</sub>

---

## ส่วนที่ 3: จับคู่กับเครื่องเล่นเกม (OBS Control Bridge PIN)

1. คลิกแท็บ **`จับคู่ & Deck`** ทางซ้าย
2. กดปุ่ม **`สร้าง PIN ใหม่`** → จะขึ้นรหัส **PIN 6 หลัก** (ใช้ครั้งเดียว หมดอายุใน 120 วินาที)
3. กด **`คัดลอก PIN`** หรือจดไปกรอกใน **เครื่องเล่นเกม** (`Wizard ขั้นที่ 1` หรือหน้า `ตั้งค่า/Overview → OBS Control Bridge`)
4. เมื่อจับคู่สำเร็จ สถานะด้านซ้ายจะเปลี่ยนเป็น **`จับคู่แล้ว`** (สีเขียว) — หลังจากนี้เครื่องเกมและมือถือ Deck จะสั่งเปลี่ยนฉาก / BRB / เปิด-ปิดเสียงได้ทันที
5. หากต้องการเปลี่ยนเครื่องหรือยกเลิกสิทธิ์ กด **`ยกเลิกการจับคู่`** ได้ตลอด

![แท็บจับคู่ & Deck สร้าง PIN 6 หลัก](images/stream-obs-bridge.png)
<sub>*จับจากไฟล์ `tools_ui.html` จริงของ `v4.1.4`*</sub>

---

## ส่วนที่ 4: ตั้งค่าความลื่นไหล 60 / 120 FPS & เปิด HEVC HW Decode

### ตั้งค่า OBS Video Canvas
1. ใน OBS ไปที่ **`Settings` → `Video`**:
   - **Base (Canvas) Resolution:** `1920x1080`
   - **Output (Scaled) Resolution:** `1920x1080`
   - **Common FPS Values:** เลือก **`60`** หรือ **`120`** (ให้ตรงกับที่ตั้งไว้ฝั่งเครื่องเล่นเกม)
2. แท็บ **`วิดีโอ & ความลื่น`** ใน Control Center:
   - ตรวจให้ขึ้น **`HW GPU`** และ **`UDP+FEC+PLI`**
   - ดูค่าแยก **`rx_fps`** (เฟรมที่รับครบจากเครือข่าย) เทียบกับ **`fps`** (เฟรมที่ถอดรหัสสำเร็จ) และ `Max Gap ms`

![แท็บวิดีโอและความลื่นใน OBS Control Center](images/stream-obs-video.png)
<sub>*จับจากไฟล์ `tools_ui.html` จริงของ `v4.1.4`*</sub>

### เปิดใช้งาน `peer_hevc=true` (ทางเลือก — แนะนำสำหรับ Wi-Fi 1080p120)
- แม้เครื่องสตรีมมี GPU รุ่นใหม่ (เช่น Intel 12th Gen `i5-12500H` / NVIDIA / AMD) **Windows 11 มักไม่ติดตั้งตัวถอดรหัส HEVC มาให้ตั้งแต่แรก**
- หาก `sender-video.jsonl` ขึ้น `peer_hevc: false` หรือใน `obs-studio/logs` ขึ้น:
  `[PulseLune] HEVC HW decode disabled (hevc_mft_open_failed: No Hevc decoder MFT found)`
- **วิธีเปิด:** ติดตั้ง **HEVC Video Extensions** จาก Microsoft Store บนเครื่องสตรีม → ซ่อน/แสดง Source หน้าจอ หรือรีสตาร์ท OBS → `v4.1.4` จะตรวจเจอบน adapter จริงของ OBS และเปลี่ยนเป็น `peer_hevc: true` อัตโนมัติ

---

## ส่วนที่ 5: ตั้งค่าเสียง 4-Bus, VoiceFX และปรับ A/V Sync

1. คลิกแท็บ **`เสียง 4-Bus`**:
   - ตรวจสถานะทั้ง 4 ช่อง: `Game Audio (48300)`, `Chat Audio (48301)`, `Gaming PC Mic (48302)`, `Music / VOD (48304)`
   - กด **`ส่งเสียงทดสอบทุกช่อง`** เพื่อยืนยันว่าแถบเสียงขึ้นใน OBS Mixer
2. **ค่า Jitter Buffer แนะนำ:** `10 ms` (ค่าเริ่มต้นของ `v4.1.3+`)
3. **แก้เสียงมาก่อน/มาช้ากว่าภาพ (A/V Sync):**
   - ถ้า **ภาพมาหลังเสียง** (เสียงนำภาพ): กดปุ่มเพิ่ม Sync Offset ที่ช่องเสียง (หรือตั้งใน OBS `Advanced Audio Properties → Sync Offset` เช่น `+10` ถึง `+30 ms`)
   - ถ้า **เสียงมาหลังภาพ** (ภาพนำเสียง): กดปุ่ม **`-10 ms`** ใน Control Center
   - เป้าหมายหลังจูน: `|A/V offset| ≤ 40 ms`
4. **Offloaded VoiceFX (ทางเลือก):** สามารถย้าย `RNNoise / HPF / Compressor` มาประมวลผลบนเครื่องสตรีมแทนเครื่องเกมได้ (ปิด = `0%` CPU)

![แท็บเสียง 4-Bus และ VoiceFX](images/stream-obs-audio.png)
<sub>*จับจากไฟล์ `tools_ui.html` จริงของ `v4.1.4`*</sub>

---

## ส่วนที่ 6: ตรวจระบบ & แก้ปัญหา (Diagnostics)

1. คลิกแท็บ **`ตรวจระบบ`** → กด **`Run Full Diagnostics`**
2. ตรวจสอบตารางพอร์ตทั้งหมด (`TCP 48380`, `TCP 48286`, `UDP 48300–48304`) ให้ขึ้นสถานะ **`OK`**
3. หากพอร์ตถูกบล็อก กด **`คัดลอกคำสั่งเปิด Firewall (PowerShell)`** แล้ววางรันใน PowerShell (Run as Administrator)
4. หากต้องการอัปเดตปลั๊กอิน OBS ในอนาคต กดปุ่ม **`ตรวจอัปเดต`** ด้านขวาบน (ตั้งแต่ `v4.1.3+` ระบบจะปิดหน้าต่าง Control Center ให้เองอัตโนมัติก่อนอัปเดต)

![แท็บตรวจระบบและอัปเดต](images/stream-obs-diag.png)
<sub>*จับจากไฟล์ `tools_ui.html` จริงของ `v4.1.4`*</sub>

---

## แก้ปัญหาที่พบบ่อย (ฝั่งเครื่องสตรีม)

| อาการ | วิธีแก้ |
| --- | --- |
| ไม่พบเมนู `Tools → PulseLune Settings` | ตรวจว่าติดตั้งบทบาท `เครื่องสตรีมที่มี OBS` และมีไฟล์ `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` แล้วเปิด OBS ใหม่ |
| `Run Full Diagnostics` ขึ้นพอร์ต `48286` หรือ `48300–48304` ไม่ผ่าน | รันคำสั่ง Firewall จากปุ่มคัดลอกใน Admin PowerShell หรือตรวจว่าเครือข่ายไม่ได้แยก VLAN / Client Isolation บนเราเตอร์ |
| ภาพขึ้น **`ช้า (SW)`** | ไม่ได้ใช้ Hardware Decoder — เช็กว่าตั้ง OBS ใช้ GPU ตัวเดียวกับจอ/ไดรเวอร์ Intel/NVIDIA ล่าสุด |
| `peer_hevc: false` ทั้งที่มี Intel QSV / RTX | ติดตั้ง **HEVC Video Extensions** จาก Microsoft Store บนเครื่องสตรีม (เช็กได้จาก log `[PulseLune] HEVC HW decode disabled (...)`) |
| เสียงซ้อน 2 ชั้น | ปิดเสียงหรือซ่อน `Moonlight Source` เดิม และปิด Desktop Audio ใน OBS ถ้าใช้เสียงแยก 4 ช่องของ PulseLune |
