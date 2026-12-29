# คู่มือติดตั้ง จับคู่ และตั้งค่า PulseLune Studio `v4.1.4` (แยกฝั่งเครื่อง)

> เลือกคู่มือตามบทบาทของเครื่องคอมพิวเตอร์ที่กำลังติดตั้ง — แนะนำให้ **ติดตั้งเครื่องสตรีม (OBS) ก่อน** แล้วค่อย **ติดตั้งเครื่องเล่นเกม** เพื่อให้ค้นหากันผ่าน LAN อัตโนมัติได้ทันที

| ฝั่งเครื่อง | คู่มือแบบละเอียด (ตั้งแต่หน้า Install) | สิ่งที่ติดตั้ง |
| --- | --- | --- |
| **1. เครื่องสตรีม (Streaming PC / OBS)** | [คู่มือฝั่งเครื่องสตรีม (streaming-pc-setup-th.md)](streaming-pc-setup-th.md) | ปลั๊กอิน OBS (`pulselune-obs.dll`), Control Bridge (`TCP 48286`), Tools Panel |
| **2. เครื่องเล่นเกม (Gaming PC / Sender)** | [คู่มือฝั่งเครื่องเล่นเกม (gaming-pc-setup-th.md)](gaming-pc-setup-th.md) | โปรแกรม `PulseLune-Sender.exe`, Setup Wizard 5 ขั้นตอน, Deck QR |

---

## ผังการเชื่อมต่อและพอร์ตระหว่าง 2 เครื่อง

```mermaid
flowchart LR
    G["เครื่องเล่นเกม (Gaming PC)<br/>PulseLune-Sender.exe"]
    S["เครื่องสตรีม (Streaming PC)<br/>OBS Studio + pulselune-obs.dll"]
    M["มือถือ (PulseLune Deck)<br/>Web Browser / QR"]

    G -- "UDP 48309<br/>ค้นหาอัตโนมัติ (Discovery)" --> S
    S -- "TCP 48380 (ดึงภาพ + API)<br/>UDP Video + FEC + PLI" --> G
    G -- "UDP 48300 Game / 48301 Chat<br/>48302 Mic / 48304 Music" --> S
    S -- "UDP 48303 Return Audio" --> G
    G -- "TCP 48286 (Bridge PIN)<br/>ควบคุมฉาก OBS / BRB" --> S
    M -- "HTTP :48380/deck + PIN" --> G
```

> PulseLune Studio ใช้พอร์ตชุด `48380` และ `48300–48309` แยกจาก PulseLink (`48280` / `48200–48209`) จึงติดตั้งและใช้งานแยกกันได้โดยไม่ชนกัน

## สิ่งที่ต้องเตรียมก่อนเริ่ม

1. ไฟล์ตัวติดตั้งเดียวใช้ได้ทั้ง 2 เครื่อง: **`PulseLune-Studio-4.1.4-Setup.exe`** จาก [GitHub Releases](https://github.com/puripong1st/PulseLune-Studio/releases/latest) (ตรวจ SHA-256 กับ `SHA256SUMS.txt` ได้เสมอ)
2. ทั้งสองเครื่องต่ออยู่ใน **วง LAN หรือ Wi-Fi 5/6 เดียวกัน** (แนะนำสาย LAN 1 Gbps หรือ Wi-Fi 5 GHz/6 GHz สัญญาณแรง)
3. บนเครื่องสตรีมต้องมี **OBS Studio 30–33+** ติดตั้งไว้ก่อนรันตัวติดตั้ง
4. บนเครื่องสตรีมหากต้องการเปิดใช้งาน **HEVC HW Decode** (`peer_hevc=true` คมขึ้น ~20% ที่บิตเรตเท่าเดิม) ให้ติดตั้ง **HEVC Video Extensions** จาก Microsoft Store เพิ่มเติม

## เช็กลิสต์ยืนยันหลังตั้งค่าครบ

- [ ] ทั้งสองเครื่องเห็นสถานะ **เชื่อมต่อแล้ว / พร้อมเชื่อมต่อ**
- [ ] เครื่องสตรีมกด **Auto-Setup OBS Sources (1 คลิก)** และปิดเสียงซ้ำจาก `Moonlight Source` (ถ้ามี)
- [ ] จับคู่ **OBS Control Bridge** ด้วย PIN 6 หลักสำเร็จ (ขึ้นป้ายเขียว `จับคู่แล้ว`)
- [ ] ภาพ `1080p60` หรือ `1080p120` ขึ้น `NVENC D3D11` (หรือ `QSV/AMF`) + `HW GPU` ทั้งสองฝั่ง
- [ ] เสียง 4 ช่องแยกครบ (`Game / Chat / Mic / Music`) และไม่มีเสียงสะท้อนซ้ำ
- [ ] ทดสอบเกมเคลื่อนไหวต่อเนื่อง 15 นาที (ตรวจ `A/V sync ≤ 40 ms`, `FPS` นิ่ง)

## หมายเหตุเกี่ยวกับภาพประกอบ

- ภาพหน้าจอโปรแกรมฝั่งเครื่องเล่นเกม (`gaming-*.png`) และฝั่ง OBS Control Center (`stream-obs-*.png`) จับจากไฟล์ UI จริงของรุ่น `v4.1.4` ผ่าน headless Edge ในโปรไฟล์แยก
- ภาพหน้าตัวติดตั้ง (`installer-*.png`) เป็นภาพจำลองตามข้อความและเลย์เอาต์จริงใน `installer/PulseLune.iss` เพราะตัวติดตั้งต้องการสิทธิ์ Administrator (UAC) จึงจับหน้าจอขณะติดตั้งแบบไร้หน้าต่างไม่ได้
