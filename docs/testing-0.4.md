# ตรวจชุดพัฒนาเสียง 0.4.0-dev.2

[เฟส 0.4](phases/0.4.md) · [ส่งต่องาน](../HANDOFF.md) · [ขอบเขตแบบจำลองกับ native](adr/0006-audio-model-and-native-capability.md)

ผู้ใช้อนุญาตทดสอบเสียงด้วยแบบจำลองและตัดไมค์สำรอง เครื่องพัฒนานี้เป็นเครื่องสตรีมและไม่มีไมค์ ไม่ถือเงื่อนไขไมค์สองตัวจากประวัติเก่าเป็นข้อมูลปัจจุบัน

## สิ่งที่ลองได้

ชุดใหม่อยู่ใน `dist/dev-0.4-audio/` แยกจาก dev.1 และตัวติดตั้ง 0.3.1 เปิด Sender แล้วหน้าเสียง → **ทดลองมิกเซอร์โดยไม่ใช้ไมค์** ใช้แชต เกม และแอปใหม่สมมติ ปรับ OBS/หูฟัง แยก Mute เชื่อมระดับ คืนค่า และทดลอง Panic ได้ ไม่มีเสียงออก ไม่มีการเปิดอุปกรณ์ และไม่เปลี่ยน settings จริง ต้องหยุดแหล่งจริงก่อนเปิดหน้าต่างทดลอง; หากเริ่มแชร์จากทางอื่นจะปิดแบบจำลองเพื่อคืนการเข้าถึงปุ่มฉุกเฉิน

ผลจำลองใช้แกน AppControls/app_obs_gain ของ Rust เดียวกับ core ไม่ใช่ตัวเลขสุ่ม อินพุตสมมติ peak 0.2 ทุกแอป ความแรงสัญญาณบนแถบจึงไม่เท่ากับเปอร์เซ็นต์ fader เพราะใช้ perceptual curve เดิม ตรวจ PCM/UDP loopback ด้วยเสียง sine สังเคราะห์ใน RAM ไม่เปิดลำโพงหรือบันทึกเสียงส่วนตัว

ไมค์ใช้เฉพาะ mic_device_id ที่ระบุ เมื่อหาย/ไม่เลือกให้เงียบ ไม่เลือกไมค์อื่นและไม่ปลด Mute ระบบไมค์สำรองถูกตัดจาก UI/runtime/ค่าที่ส่งออก Schema 2 สำรอง schema 1 เป็น settings.pre-0.4-audio.json และเก็บ bytes เดิมก่อนบันทึกครั้งแรก ค่า schema 0 สำรองเป็น settings.pre-0.4.json ตามเดิม

## ข้อจำกัด native ที่ต้องอ่าน

ชุดนี้ **ยังไม่ใช่มิกเซอร์สองฝั่งที่รับรองเสียงจริงครบ** Windows process-tree source รวมลูกก่อนเข้ามิกเซอร์ เมื่อ private_new_apps หรือรายการส่วนตัวมีผล native app capture จะพักทั้งหมดและระงับแพ็กเก็ตแอปที่จุดส่ง (ค่าเริ่มต้นจึงไม่มีเสียงแอปจริง) ไมค์ที่อนุญาตเป็นอีกช่องหนึ่ง ไม่ได้ปิดตามข้อจำกัดแอป

หากไม่มี privacy filter native capture เดิมยังใช้ได้ แต่การลด/ปิดหูฟังซึ่งอาจเปลี่ยนสัญญาณส่ง OBS จะถูกปฏิเสธ ไม่ลดความเป็นส่วนตัวเองหรือชดเชย gain แล้วอ้างว่าแยกได้ ต้องมี isolated input/virtual audio route ที่พิสูจน์แล้วก่อนรับรอง native ทั้งสองฝั่ง ยังไม่ได้เพิ่ม ติดตั้ง หรือ bundle driver ใด

การปรับหูฟัง Windows เป็นคำสั่งต่อ session ของแอปเท่านั้น (0–100%) ไม่เปลี่ยน master endpoint ปฏิเสธ session ที่แชร์หลายโปรเซส การเชื่อมระดับจำกัด 0–100%; OBS แบบไม่เชื่อมขยายได้ 200% งาน COM อยู่ข้างนอก config lock ตรวจ revision ก่อน commit และ rollback เฉพาะ field ที่คำสั่งแตะเมื่อบันทึกหรือ revision ไม่ผ่าน รายงานหากคืนไม่ครบ

## คำสั่งทดสอบปัจจุบัน

```powershell
cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline
cargo build --manifest-path components/pulselink/Cargo.toml --release --locked --offline -p pulselink-studio -p pulselink-obs
```

รอ build จบก่อนคัดลอก แล้วเทียบ hash:

```powershell
Copy-Item components/pulselink/target/release/PulseLuneSender.exe dist/dev-0.4-audio/sender/PulseLune-Sender.exe
Copy-Item components/pulselink/target/release/pulselink_obs.dll dist/dev-0.4-audio/obs/pulselune-obs.dll
Get-FileHash components/pulselink/target/release/PulseLuneSender.exe,dist/dev-0.4-audio/sender/PulseLune-Sender.exe
python scripts/test-phase-04.py --ui
python scripts/test-obs.py --plugin dist/dev-0.4-audio/obs/pulselune-obs.dll
python scripts/measure-idle.py dist/dev-0.4-audio/sender/PulseLune-Sender.exe --seconds 20
```

API test ใช้ LOCALAPPDATA ชั่วคราวและชื่อ exe สังเคราะห์เฉพาะรอบที่ไม่ใช่โปรแกรมจริง การทดลองในแอปไม่สร้างไฟล์ตั้งค่า ไม่เปิดอุปกรณ์หรือคุยกับ Windows volume API UI ทดสอบ viewport iframe จริง 390/1180 สเกล Chromium 100/125/150% และ 1/20/100 แอป ภาษาอังกฤษเป็น fixture ยังไม่ใช่ผลตรวจคำแปลครบหรือ Windows DPI จริง

## เกณฑ์เฟสที่ยังไม่ปิด

ส่วนแบบจำลองเสียง การย้ายค่า และ UI มิกเซอร์ตรวจได้บนเครื่องนี้ตามที่ผู้ใช้อนุญาต แต่ native isolated capture ยังไม่มี, ภาษาอังกฤษ/keyboard ทุกปุ่ม/Windows DPI จริง/tray sync จริงและภาระเกมสองเครื่องยังขาด ไม่ทำเครื่องหมาย native ผ่านเพียงเพราะ model ผ่าน ไม่ข้าม 0.5 หรือประกาศพร้อมไลฟ์

สำรองรอบนี้อยู่ dist/backups/phase-0.4-audio-start/ ชุดเก่าและตัวติดตั้งไม่ถูกทับ หากคืนรุ่นให้ปิด Sender/OBS สำรองค่าปัจจุบันแล้วคืนโปรแกรมและ settings ที่ตรงกัน แพ็กเกจ dev ไม่มี installer และไม่ได้ลงนาม

---

## ประวัติ dev.1 — ข้อมูลก่อนคำสั่งตัดไมค์สำรอง ไม่ใช่คู่มือปัจจุบัน

### ตรวจชุดพัฒนา 0.4.0-dev.1

[สถานะเฟส](phases/0.4.md) · [ส่งต่องาน](../HANDOFF.md) · [ประวัติ](PROGRESS.md)

นี่เป็นชุดพัฒนาบางส่วนของ 0.4 ไม่ใช่รุ่นตรวจรับผ่านหรือรุ่นเผยแพร่ ตัวติดตั้งล่าสุดยังเป็น 0.3.1 ไม่มีการติดตั้งทับ Sender หรือปลั๊กอิน OBS ของผู้ใช้ เครื่องพัฒนานี้เป็นเครื่องสตรีมตามที่ผู้ใช้ยืนยัน

## โค้ดที่เพิ่ม

- ดูผลต่างก่อนสลับโปรไฟล์ ตรวจ revision บันทึกก่อนใช้ค่า และย้อน/ทำซ้ำมิกซ์หนึ่งระดับในเซสชัน รายการส่วนตัว Mute กล้อง จอต้นทางและสิทธิ์เริ่มแชร์อยู่เหนือโปรไฟล์
- สำรองไฟล์ schema เก่าเป็น `settings.pre-0.4.json` ก่อนบันทึกครั้งแรก ไม่เขียนทับสำเนาเดิม ไม่บันทึกทับ settings ที่เสียหรือ schema ที่ใหม่กว่า
- เลือกช่องลดเสียงขณะพูดแยกเกม แชต เพลง หรือรวมกัน
- เลือกไมค์หลักและสำรองอย่างชัดเจน ไม่มีการใช้ default Windows แทนไมค์ที่หาย หากไม่ได้เลือกหรือหายทั้งคู่จะเงียบ การตรวจกลับไมค์หลักใช้ scanner เดิมประมาณทุก 4 วินาทีระหว่างใช้งาน ยังไม่มีผลวัดช่องว่างเสียงจริง
- PulseLune Deck ในเครื่องแสดงสถานะไมค์และมีคำสั่งปิดไมค์แบบกำหนดเป้าหมาย ถาดระบบมีปิด/เปิดแยกกัน ล็อกการเปลี่ยนโปรไฟล์ตามเกมอัตโนมัติขณะแชร์
- Panic หยุดแหล่ง PulseLune ฝั่ง Sender ปิดกล้องและการส่งเสียง คงสถานะหลังเปิดใหม่เมื่อบันทึกสำเร็จ ออกต้องยืนยันและไม่เริ่มแชร์เอง หากบันทึกล้มเหลวหยุด runtime แต่ยังไม่รับรองคง Panic หลัง restart จนแก้ปัญหาดิสก์
- Adaptive Layout เลื่อนในแผง เปลี่ยนเสียงเป็นแท็บเมื่อแคบ ค้นหาการตั้งค่าข้ามหน้า และแถบเลื่อนแบบ Liquid Glass ที่ใช้ native scrolling

## ตรวจอัตโนมัติในเครื่องสตรีม

```powershell
cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline
cargo build --manifest-path components/pulselink/Cargo.toml --release --locked --offline -p pulselink-studio -p pulselink-obs
```

รอ build จบก่อนคัดลอกเสมอ แล้วเทียบ SHA256 ของต้นทางกับสำเนาก่อนทดสอบ:

```powershell
New-Item -ItemType Directory -Force dist/dev-0.4/sender,dist/dev-0.4/obs
Copy-Item components/pulselink/target/release/PulseLuneSender.exe dist/dev-0.4/sender/PulseLune-Sender.exe
Copy-Item components/pulselink/target/release/pulselink_obs.dll dist/dev-0.4/obs/pulselune-obs.dll
Get-FileHash components/pulselink/target/release/PulseLuneSender.exe,dist/dev-0.4/sender/PulseLune-Sender.exe
python scripts/test-phase-04.py --ui
python scripts/test-obs.py --plugin dist/dev-0.4/obs/pulselune-obs.dll
python scripts/measure-idle.py dist/dev-0.4/sender/PulseLune-Sender.exe --seconds 20
```

API ใช้ LOCALAPPDATA ชั่วคราว ไม่ส่งเสียงหรือจับภาพจริง ไม่แก้ฉาก OBS; localhost และการเปลี่ยนไฟล์บางอย่างอาจถูก sandbox บล็อก ต้องบันทึกผลภายในและภายนอกแยกกัน UI ใช้ข้อมูลสังเคราะห์และตรวจ `innerWidth` ของ iframe 390/1180 จริง ทดสอบสเกล Chromium 100/125/150% กับ 1/20/100 แอป ไม่ใช่ผลบน Windows DPI จริงทุกแบบ ภาษาอังกฤษยังมีข้อความไทยและยังไม่ผ่านการตรวจคำแปล

`scripts/build.ps1` ระงับการแพ็กเมื่อรุ่น Sender/OBS ไม่ตรง installer เพื่อไม่สร้างไบนารีพัฒนาในตัวติดตั้งชื่อ 0.3.1 ใช้ `scripts/package-source.py --output dist/dev-0.4/PulseLune-Studio-0.4.0-dev.1-source.zip` และ `scripts/package-notices.py --output dist/dev-0.4/licenses/THIRD-PARTY-NOTICES.txt` สำหรับชุดพัฒนา

## เกณฑ์ที่ยังขาดก่อนจบ 0.4

1. สไลเดอร์หูฟังแยกจาก OBS การเชื่อมระดับและ Mute รายแอปสองฝั่งยังไม่ครบ ห้ามสรุปว่ามิกเซอร์สองฝั่งเสร็จจากการบันทึกค่า 30% ผ่าน API
2. การจับเสียงแบบ process loopback ปัจจุบันรวมโปรเซสลูกตาม [Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/audioclientactivationparams/ne-audioclientactivationparams-process_loopback_mode) ยังพิสูจน์ไม่ได้ว่าโปรเซสลูกใหม่หรือส่วนตัวจะไม่หลุดตั้งแต่เสียงแรก ต้องแก้การแยกสิทธิ์ก่อนตรวจรับ ไม่ใช้การสแกนรายชื่อเป็นหลักฐานว่าเสียงแรกปลอดภัย
3. ทดสอบไมค์สองตัวจริง ถอดหลัก → สำรอง → หายทั้งคู่ → คืนหลัก ทั้งขณะพูดและ Mute ตรวจเสียงปลายทางและไม่เลือกไมค์อื่น
4. ทวน keyboard ทุกปุ่ม ไทย/อังกฤษจริง จอและ DPI จริง รวมย่อหน้าต่างแล้วตรวจ UI หยุดวาด
5. วัดบนเครื่องเกมจริงแยกจาก OBS ใช้ฉากเดียวกัน เก็บ CPU/GPU/RAM/disk/frame time p99/latency/เสียงขาด/OBS missed frames ตาม [เกณฑ์ส่วนกลาง](phases/README.md#verification) ผู้ใช้แจ้งว่ามีเครื่องเกมและไมค์พร้อม แต่ยังไม่ได้ทดสอบ

## การตรวจด้วยอุปกรณ์จริงเมื่อส่วนที่เกี่ยวข้องพร้อม

ใช้ข้อมูลและเสียงสังเคราะห์ก่อน หยุดไลฟ์จริง สำรอง settings และ DLL ก่อนเปลี่ยน ใช้เครื่องเกมเปิด Sender ส่วนเครื่องนี้เป็น OBS ห้ามใช้ผลเครื่องเดียวแทนผลสองเครื่อง จดรุ่น source/binary จาก hash ก่อนเริ่ม เก็บเสียงปลายทางเพื่อเทียบช่องที่อนุญาตและเสียงแรก ไม่ส่งชื่อหน้าต่าง รายชื่อแอปส่วนตัว เสียงสนทนา หรือรหัสจับคู่กลับมาใน log

รอบตรวจไมค์และมิกซ์ต้องตั้ง Discord หรือเสียงทดสอบเข้า OBS 30% หูฟัง 100% แอปอื่นไม่เปลี่ยน กดปิดไมค์ซ้ำ สลับและย้อนโปรไฟล์ เปิดใหม่ และเข้า Panic ขณะเชื่อมต่อหลุด ตรวจผลจริงทุกช่อง ก่อนอนุญาตไลฟ์ต้องปิดรายการค้างด้านบนครบ

## คืนค่า

ปิด Sender และ OBS สำรอง settings ปัจจุบันก่อนคืน `settings.pre-0.4.json` หรือสำเนาที่ตรงรุ่น คืน DLL เดิมและใช้ตัวติดตั้ง 0.3.1 ที่เก็บไว้ โค้ดก่อนรอบนี้อยู่ใน `dist/backups/phase-0.4-start/` ไม่ลบสำเนาเก่าหรือไฟล์ผู้ใช้เอง แพ็กเกจพัฒนาไม่ได้ลงนามและไม่ใช่ installer
