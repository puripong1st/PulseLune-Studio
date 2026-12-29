# บันทึกความคืบหน้า

## 2026-12-23 · ตรวจไฟล์ส่งมอบรอบสุดท้ายผ่าน

ตรวจ hash ของ Setup ตรงกับ .sha256 อ่านไฟล์จาก ZIP เทียบ HANDOFF, GLOSSARY, รายงาน, UI และ config.rs ตรงกับ workspace ไม่พบ deck.rs หรือเส้นทางส่งออกเก่าในซอร์สปลั๊กอิน Log จาก libobs ระบุ v0.3.1 ถูกต้อง ทวน Sender และ UI ผ่านอีกครั้งหลัง build สุดท้าย ผู้ใช้กำหนดพักก่อน 0.4

## 2026-12-23 · จบ 0.3.1 และพักตามคำสั่ง

ถอดตัวเชื่อมภายนอก ป้องกันเขียนทับค่าที่เสีย แก้ข้อความรุ่น และรวมเอกสารใน ZIP ทวน Rust 24 รายการ UI 16 จุดต่อขนาด Sender และ libobs ผ่าน รายละเอียดใน [รายงาน](release-0.3.1.md) และ [เฟส](phases/0.3.1.md) ไม่เริ่ม 0.4 จนกว่าผู้ใช้ให้ทำต่อ ยังไม่ทดสอบสองเครื่องและการติดตั้งบนเครื่องสะอาด

## 2026-12-23 · เริ่มพัฒนาหลังผู้ใช้อนุมัติ

เริ่มงาน 0.3.1-1 รัน UDP เดี่ยว ก่อนถอดต้นแบบ UR-DECK และทดสอบ workspace ผลรอการตรวจ ไม่มีการอนุมัติเพิ่มที่ต้องขอสำหรับงานตามแผนนี้

2026-12-23 เริ่มขยายแผนทั้งแปดเฟส ตรวจซอร์ส Sender ระบุ 0.3.1 และตัวติดตั้งล่าสุดที่พบ 0.3.0 จุดเสี่ยงคือการสับสนระหว่างงานที่ตกลงกับงานที่ผ่านทดสอบแล้ว

[สถานะปัจจุบัน](../HANDOFF.md) · [แผนรายเฟส](phases/README.md)

## 2026-12-23 · ตั้งต้นประวัติจากหลักฐานเดิม

- [0.3.0](phases/0.3.0.md) มีตัวติดตั้งจริง ผลทดสอบเดิมอยู่ใน README
- [0.3.1](phases/0.3.1.md) บันทึกเดิม dist/031-tests.log แสดง OBS ผ่าน 5 ล้มเหลว 1 ที่ UDP RTT ไม่ได้รับ PONG ยังสรุปสาเหตุไม่ได้
- เปลี่ยนทิศทางจากตัวเชื่อมภายนอกเป็น [Deck ภายใน](pulselune-deck.md) ทดสอบตรรกะจำลองใน Node เดิมผ่าน ยังไม่ใช่ผลบนมือถือจริง
- รอบนี้เขียน AGENTS.md, README.md, HANDOFF.md, docs/phases และ docs/PROGRESS.md ติดตั้ง karpathy-guidelines ใน .agents/skills ตรวจเนื้อหาตรงกับ commit ที่ระบุใน HANDOFF.md ไม่มีการแก้ runtime หรือรันชุด Rust ซ้ำเพราะเป็นงานเอกสารและสกิล
- งานถัดไปให้ทวน UDP และแยกต้นแบบที่เลิกใช้ตามเฟส 0.3.1 การย้อนการเปลี่ยนแปลงเอกสารให้เก็บประวัติเดิมและเพิ่มบันทึกแก้ไข

## รูปแบบรายการใหม่ ให้ต่อท้ายทุกจุดตรวจ

```md
## YYYY-MM-DD · เฟส · ชื่องาน · สถานะ
- คำขอและเกณฑ์รับ
- ไฟล์ที่เปลี่ยนและพฤติกรรมจริง
- คำสั่งทดสอบ รุ่น สภาพแวดล้อม ผลวัดและตำแหน่งหลักฐาน
- สิ่งที่ยังไม่ทดสอบ เหตุผล ปัญหา และความเสี่ยง
- วิธีคืนค่า
- ขั้นต่อไปพร้อมไฟล์เริ่มต้น
```

## 2026-12-23 · ตรวจเอกสารส่งต่อ · ผ่าน

ตรวจเอกสาร 14 ไฟล์ด้วย PowerShell โดยใช้ Test-Path ตรวจลิงก์ภายใน 74 จุด พบปลายทางครบ มีเอกสาร 9 เฟสและสารบัญ ตรวจ SKILL.md เทียบกับ GitHub แล้วตรงกันหลังปรับรูปแบบขึ้นบรรทัดใหม่ งานค้างในซอร์สยังอยู่ที่ 0.3.1

## 2026-12-23 · แผน Q1–Q35 พร้อมทบทวน

ปรับ HANDOFF.md และ docs/phases/README.md พร้อมไฟล์เฟส 0.3.1 ถึง 1.0 ครบ 8 เฟส ใช้ Select-String ตรวจพบเกณฑ์ตรวจรับ 33 งาน ตรงกับจำนวนงานที่อ่านกลับจากหน้าแผน ตรวจปลายทางไฟล์ภายใน 81 จุดด้วย Test-Path ผ่าน ยังไม่ได้รัน Rust หรือวัดฮาร์ดแวร์เพราะรอบนี้วางแผนเท่านั้น เก็บฐานเดิมไว้ก่อนหัวข้อแผนงานย่อย หากเปลี่ยนข้อกำหนดให้แก้เฉพาะหัวข้อที่เกี่ยวข้องและเก็บประวัติ หลังอนุมัติเริ่มที่ 0.3.1-1 ใน HANDOFF.md

## 2026-12-23 · 0.4 · เริ่มหลังอนุมัติ · planned
- อ่านเอกสารตามลำดับครบ ตรวจซอร์สแยกไบนารีเดิม: Rust 24 ผ่านและ Sender smoke ผ่านนอก sandbox; ภายใน sandbox UDP/localhost ล้มเหลว จึงทวนภายนอกโดยไม่เปลี่ยน timeout
- Setup SHA256 ตรงไฟล์กำกับ รากไม่มี Git สำรองก่อนแก้ใน dist/backups/phase-0.4-start/
- เปลี่ยน HANDOFF และเฟส 0.4 ระบุคำสั่งล่าสุดให้รายงานแล้วถามก่อนเฟสถัดไป งานถัดไป 0.4-1 config.rs/server.rs ยังไม่เผยแพร่รุ่นใหม่


## 2026-12-23 · 0.4-1/2/3/5 · จุดตรวจโค้ดแรก · implemented / tested เฉพาะ unit
- เปลี่ยน `config.rs`, `server.rs`, `audio.rs`, `camera.rs`, `main.rs`, `pulselink-dsp/src/lib.rs`, `ui/index.html`: preview โปรไฟล์พร้อม revision, บันทึกก่อน apply, undo/redo เฉพาะมิกซ์, backup schema เดิม, เลือก duck เกม/แชต/เพลง, ไมค์เฉพาะคู่ที่อนุญาต และ Panic ฝั่ง Sender
- `cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline` ผ่าน 30 รายการนอก sandbox (5 DSP + 6 OBS + 4 proto + 15 Sender) ใน sandbox การทดสอบ save เกิด Access denied ที่ rename หลัง sync_all; ทวนภายนอกผ่านโดยไม่แก้โค้ด
- ผู้ใช้ยืนยันเครื่องพัฒนานี้เป็นเครื่องสตรีม และมีเครื่องเกม/ไมค์สองตัวพร้อมทดสอบ ต้องวัดสองบทบาทจริงแยกกัน
- ยังไม่ผ่านเฟส: ยังไม่มีผลเสียงจริง/เปลี่ยนไมค์จริง/ภาระระหว่างเล่นเกม; headphone mixer, privacy โปรเซสลูก, Adaptive Layout และการตรวจ UI ยังมีงาน ต้องไม่ใช้ unit test แทนการตรวจรับ
- ยังไม่แพ็กหรือเผยแพร่ ไบนารีใน dist/stage ยังคงเป็นฐาน 0.3.1 เดิม คืนค่าซอร์สจาก `dist/backups/phase-0.4-start/`; settings เดิมจะเก็บเป็น `settings.pre-0.4.json` ก่อนการบันทึกแรกเมื่อ schema เก่า
- ถัดไปทวนความปลอดภัย runtime และ UI, สร้างไบนารีทดสอบแยกโฟลเดอร์ ไม่ทับตัวติดตั้งเดิม

## 2026-12-23 · 0.4-4 · แก้ข้อสรุป UI และออกแบบ scrollbar · planned
- ผู้ใช้ขอเปลี่ยนแถบเลื่อน native สีเทาที่ไม่เข้ากับแอป: ใช้รางโปร่ง หัวเลื่อนขอบมนฟ้าอมม่วง ไม่มีลูกศร คง native scrolling และ keyboard ไม่เพิ่ม animation/polling
- เปลี่ยนเฉพาะ `ui/glass.css` และสคริปต์ตรวจ layout ที่เกี่ยวข้อง เกณฑ์รับ: ภาพยาว 20/100 แอปไม่มีแถบเทาหรือปุ่มลูกศร แถบไม่ทับปุ่ม ยังคงเลื่อนในแผงและมี focus/forced-colors รองรับ
- ตรวจภาพพบว่า UI test เดิมสั่ง window 390 แต่ไม่ได้ยืนยัน innerWidth จริง ภาพมีส่วนถูกตัด จึงยกเลิกข้อสรุป mobile ผ่านก่อนหน้า ต้องบังคับ iframe viewport และ assert ความกว้างจริงก่อนทดสอบซ้ำ
- ยังไม่เผยแพร่ คืนค่า scrollbar ได้จาก CSS ใน `dist/backups/phase-0.4-start/`; ถัดไปแก้ CSS และทวนภาพ/geometry บน viewport จริง

## 2026-12-23 · 0.4 · จุดส่งต่อชุดพัฒนาและ scrollbar · implemented / tested ในเครื่องสตรีม ยังไม่ released

### สถานะตามรหัสงาน

| งาน | โค้ดและผลที่ยืนยันแล้ว | งานที่ยังไม่ผ่าน |
| --- | --- | --- |
| 0.4-1 | preview/revision, บันทึกก่อน apply, undo/redo หนึ่งระดับ, สำรอง schema, รักษา Mute/private/Panic ผ่าน unit และ API | ตรวจค่าผู้ใช้จริงและครบทุกอุปกรณ์ |
| 0.4-2 | ducking แยกเกม/แชต/เพลงผ่าน unit, ค่า OBS 30% บันทึกผ่าน API | เสียงจริง, สไลเดอร์หูฟัง/OBS เชื่อมและ Mute สองฝั่ง, กันเสียงแรกของโปรเซสลูก |
| 0.4-3 | เลือกเฉพาะไมค์หลัก/สำรองที่อนุญาตและปฏิเสธ default ที่ไม่ได้เลือก ผ่าน unit | ถอดเสียบไมค์จริงและวัดเวลาฟื้น/เสียงขาด Scanner ประมาณ 4 วินาที ไม่ใช่ instant failover |
| 0.4-4 | Adaptive panels/tabs/search และ scrollbar Liquid Glass; UI 36 กรณีด้วย iframe innerWidth จริง 390/1180 และ native panel scroll ผ่าน | ภาษาอังกฤษเต็ม, keyboard ทุกปุ่ม, Windows DPI จริง/หน้าต่างย่อ |
| 0.4-5 | Deck ในเครื่อง, Mute เป้าหมายแยกจาก Unmute ใน tray, Panic ฝั่ง Sender, ระงับ auto profile ขณะแชร์; API ซ้ำ/restart ผ่าน | tray/UI สองทางจริง, ล็อกเกมขณะสองเกมจริง, ภาระสองเครื่อง |

### ผลทดสอบและสิ่งที่แก้ข้อสรุป

- `cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline` ผ่าน 30 รายการนอก sandbox บันทึก `dist/04-tests-final.log`; ภายใน sandbox เคยล้มเหลว UDP และ rename settings จึงไม่ใช้ผลนั้นตัดสินโค้ด
- `cargo build --manifest-path components/pulselink/Cargo.toml --release --locked --offline -p pulselink-studio -p pulselink-obs` สำเร็จ สร้าง `dist/dev-0.4/` แยกจาก 0.3.1
- พบสำเนา Sender ถูกคัดลอกก่อน build รอบ scrollbar จบ ทำให้ hash ไม่ตรง เปลี่ยนมารอ build จบแล้วคัดลอกใหม่ ตรวจ target กับ dev hash ตรง และทวน API/UI ใหม่กับไบนารีสำเนาจริง ไม่ใช้รอบสำเนาเก่าเป็นหลักฐาน scrollbar
- `python scripts/test-phase-04.py --ui` ผ่าน API และ 36 UI cases รอบสุดท้าย `dist/04-api-ui-glass-verified.log`: 390/1180 CSS px ที่ assert innerWidth, Chromium scale 100/125/150%, แอปจำลอง 1/20/100 และ fixture th/en ยังไม่ใช่คำแปลอังกฤษผ่านทั้งโปรแกรม
- แก้ข้อสรุปเดิมที่ใช้ `--window-size` โดยไม่ยืนยัน viewport ยกเลิกผล mobile เก่า ตรวจภาพรอบใหม่ `dist/04-ui-1180.png` และ `dist/04-ui-390.png` แล้ว ไม่มีแถบเทาหรือลูกศรในแผง ใช้ native scrolling ไม่เพิ่ม timer/animation
- `python scripts/test-obs.py --plugin dist/dev-0.4/obs/pulselune-obs.dll` ผ่าน libobs 33.0.3 พบ Source สามรายการและ Audio Return log ระบุ v0.4.0-dev.1 ปิดสะอาด ไม่มีการแก้ฉากหรือปลั๊กอินที่ติดตั้ง
- `scripts/build.ps1` ปฏิเสธรุ่น Sender/OBS dev ที่ไม่ตรง installer 0.3.1 ตามที่ตั้งใจ ก่อนเปลี่ยน stage เพื่อป้องกันทับชุดเดิม
- `package-notices.py --output dist/dev-0.4/licenses/THIRD-PARTY-NOTICES.txt` รวบรวม 72 dependency notices เก็บใบอนุญาตต้นฉบับ ไม่มีการแก้โครงการภายนอก

### ผลวัดและข้อจำกัด

เครื่องสตรีม: Core i5-12500H 16 logical CPUs, RAM 8,269,017,088 bytes, Intel UHD Graphics driver 30.0.101.1660, Windows 11 Home Single Language build 26200, libobs 33.0.3

`python scripts/measure-idle.py <exe> --seconds 20` ใช้ LOCALAPPDATA ชั่วคราว UI/ภาพ/เสียงปิด: ฐาน 0.3.1 CPU 0.0145% ของเครื่อง, peak WS 15.50 MiB/private 3.80 MiB; dev CPU 0.0097%, peak WS 14.41 MiB/private 3.68 MiB; process write bytes 0 ทั้งคู่ (`dist/04-idle-baseline.json`, `dist/04-idle-development.json`) วัด dev ก่อนเปลี่ยน CSS scrollbar ไม่มีการเปลี่ยน runtime idle หลังจากนั้น

เป็นตัวอย่างสั้นเครื่องเดียว ไม่สรุปว่าประสิทธิภาพเกมดีขึ้น ไม่ได้วัด GPU/disk-only/p99/latency/OBS missed frames/เสียงจริงหรือ Wi-Fi/LAN ผู้ใช้ยืนยันว่ามีเครื่องเกมและไมค์สองตัวพร้อมตรวจ แต่ยังไม่มีการทดสอบสองเครื่องจริง

### ไฟล์และการคืนค่า

เปลี่ยน `pulselink-studio/src/{config,server,audio,camera,main}.rs`, `pulselink-dsp/src/lib.rs`, `ui/{index.html,glass.css}`, Cargo.toml ของ Sender/OBS และ Cargo.lock; เพิ่ม `scripts/test-phase-04.py`, `scripts/measure-idle.py`; ปรับ `scripts/{test-obs.py,package-source.py,package-notices.py,build.ps1}` และเอกสาร README/HANDOFF/phase index/PROGRESS พร้อม [คู่มือชุดพัฒนา](testing-0.4.md) และ [ADR](adr/0005-profile-mix-and-microphone-permissions.md)

สำรองก่อนแก้ใน `dist/backups/phase-0.4-start/` การคืนค่าต้องปิดโปรแกรม เก็บ settings ปัจจุบันไว้ก่อนคืน settings.pre-0.4.json และไบนารี/DLL เดิม ชุด dev ไม่ติดตั้งทับผู้ใช้ ไม่สร้าง installer หรือประกาศเฟสผ่าน

**ถัดไป:** สร้างการทดสอบเสียงสังเคราะห์รวมโปรเซสลูกเพื่อแก้ขอบเขต capture/สิทธิ์ก่อนทำ headphone mix สองฝั่งเต็ม จากนั้นตรวจไมค์จริงและวัดเครื่องเกมแยก OBS ตาม [คู่มือ](testing-0.4.md) ยังไม่เริ่ม 0.5 และยังไม่ถามข้ามเฟสจน 0.4 ผ่าน

## 2026-12-23 · 0.4 · ตรวจลิงก์และความตรงของ artifact
- พบลิงก์สัมพัทธ์ 3 จุดใน PROGRESS ที่คัดหัวข้อจากเฟสมาแล้วฐานพาธต่างกัน แก้เป็น testing-0.4.md และ adr/0005-profile-mix-and-microphone-permissions.md ก่อนแพ็กซอร์สใหม่
- ตรวจ hash ของ release target กับ Sender/OBS ใน dist/dev-0.4 ตรงกัน บันทึก source file hashes 50 ไฟล์ใน build-manifest.json ต้องแพ็ก source ZIP ซ้ำหลังบันทึกจุดนี้แล้วตรวจทุกไฟล์ใน ZIP เทียบ workspace
- ยังไม่ released; source/ไบนารีชุด dev แยกจากตัวติดตั้ง 0.3.1 เดิม ไม่มีการติดตั้งทับผู้ใช้ ขั้นถัดไปตาม testing-0.4.md และงานค้าง 0.4

## 2026-12-23 · 0.4 · ตรวจส่งต่อชุดพัฒนา · tested ในเครื่อง
- ตรวจ source ZIP เทียบ workspace ครบ 348 ไฟล์ และ hash ซอร์สใน manifest 50 ไฟล์ตรง ตรวจ Markdown links 115 จุดผ่าน ตรวจ Sender/OBS เทียบ release target ตรง และ Setup 0.3.1 ยังตรง SHA256 เดิม
- หลักฐาน `dist/04-artifact-verification.log`; `dist/dev-0.4/SHA256SUMS.txt` กำกับไบนารี ใบอนุญาต manifest และ source ZIP แพ็กซอร์สซ้ำหลังบันทึกเอกสารจุดนี้และตรวจอีกครั้งก่อนส่งต่อ
- scrollbar ใหม่ผ่านภาพและการเลื่อนจริงในแผง 20/100 แอป UI 36 กรณีผ่านบน viewport จริง 390/1180 ไม่มีการใช้ผล window-size ที่คลาดเคลื่อนเป็นหลักฐาน
- ยังไม่ released และไม่ผ่านเฟส 0.4: หูฟังสองฝั่ง/โปรเซสลูก/เสียงจริง/ไมค์จริง/English เต็ม/วัดเครื่องเกมจริงยังค้าง งานถัดไปตาม testing-0.4.md ไม่เริ่ม 0.5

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

## 2026-12-23 · 0.4 audio · ตรวจรับรอบซอร์สสุดท้าย · tested เฉพาะขอบเขตที่ระบุ

- เปลี่ยน/เพิ่ม `pulselink-studio/src/{mixer.rs,audio_simulation.rs,audio.rs,config.rs,server.rs,main.rs}`, UI index.html/glass.css, Cargo.toml ของ Sender/OBS และ Cargo.lock; ปรับ `scripts/test-phase-04.py`; อัปเดต README/HANDOFF/GLOSSARY/audio-and-capture/testing-0.4/phases/PROGRESS และ ADR 0005/0006
- Rust 41 ผ่าน (5 DSP + 6 OBS + 4 proto + 26 Sender): PCM/UDP สองมิกซ์, private/Panic บน input แยก, single-mic model, migration schema 2, native app packet gate, transaction partial-device/failed-save/rollback-failure และรักษา Mute
- API/UI รอบสุดท้ายผ่าน `python scripts/test-phase-04.py --ui`: simulator ไม่เปลี่ยน settings, link/mute/reset/invalid index/range, config/migration/Panic และ UI 36 กรณีจริง 390/1180, Chromium scale 100/125/150%, 1/20/100 แอป รวม modal ที่ปิดเมื่อแหล่งจริงเริ่มทำงาน; เป็น fixture th/en ไม่ใช่คำแปลอังกฤษเต็มหรือ Windows DPI จริง
- หลักฐาน dist/04-audio-rust-final.log, dist/04-audio-api-ui-final.log, dist/04-audio-build-final.log, dist/04-audio-obs-final.log; libobs 33.0.3 โหลด v0.4.0-dev.2 สำเร็จทั้งสาม Source และ Audio Return ไม่เปลี่ยน scene/DLL ที่ติดตั้ง
- ทวน hash สำเนา Sender/OBS ใน dist/dev-0.4-audio ตรง release target และ Setup 0.3.1 ยังตรง .sha256 เดิม ใบอนุญาต 72 dependency notices เก็บต้นฉบับไว้ ไม่มีการแก้โครงการภายนอก
- ยังไม่มีผลสองเครื่อง เกม frame time/GPU/latency/เสียงจริง โปรแกรมไม่อ้างว่า native แยกครบ: เมื่อ privacy มีผลพัก app capture และ app packets ค่าเริ่มต้นจึงเงียบเฉพาะเสียงแอป ไมค์ที่อนุญาตเป็นอีกช่อง ไม่ bundle/install driver ไม่สร้าง installer และยังไม่ปิดเฟส 0.4
- คำขอใช้แบบจำลองและตัดไมค์สำรองทำแล้ว แต่สิ่งที่ค้างก่อนปิดเฟสคือ isolated native input ที่พิสูจน์ได้, English/keyboard/Windows DPI/tray sync จริง และวัดสองเครื่อง ต้องไม่ทำเครื่องหมายผ่านจากผลจำลอง
- คืนค่าโดยปิด Sender/OBS เก็บค่าปัจจุบันก่อนคืนจาก settings.pre-0.4-audio.json พร้อมไบนารี dev.1 ใน dist/backups/phase-0.4-audio-start/ หรือชุด 0.3.1 ที่เก็บไว้ ไม่ลบสำเนาหรือแก้ settings ผู้ใช้อัตโนมัติ
- ขั้นต่อไป: ออกแบบ/พิสูจน์แหล่ง isolated app input โดยไม่เพิ่มภาระเกมเกินเกณฑ์ แล้วเชื่อม core ที่ผ่าน model กับแหล่งนั้น ส่วน UI ที่ยังไม่ผ่านให้ตรวจตาม 0.4-4/5 ยังไม่เริ่ม 0.5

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


## 2026-12-23 · พักตามคำสั่งผู้ใช้และส่งต่อ AI

- ผู้ใช้สั่งหยุด จึงไม่มีการพัฒนาหรือ build/test เพิ่มหลังคำสั่งนี้ เฟส 0.4 ยังไม่ผ่านและยังไม่เริ่ม 0.5
- จัดทำ [บันทึกรับช่วง](RESUME-0.4.md) พร้อม paths, ผลทดสอบจริง, environment, hash, ข้อจำกัด, วิธีคืนค่า และคำสั่งถัดไป; อัปเดต HANDOFF.md และสารบัญเฟส โดยรักษาประวัติ
- Rust ล่าสุดผ่าน 42 tests; source UI 390×500 ผ่านหลังแก้ แต่ full embedded matrix ของซอร์สล่าสุดยังไม่รัน Sender target/staged มี hash ต่างกันและ UI compact แก้หลัง build ยังไม่มี source ZIP/manifest/SHA256 ชุดสุดท้ายที่ตรงซอร์ส
- งาน Mute fail-closed/capture cost ด้านบนเป็น planned เท่านั้น ยังไม่ได้แก้ ไม่มีผลทดสอบไมค์ฮาร์ดแวร์หรือสองเครื่อง และ native isolated app capture ยังไม่ครบ
- ขั้นถัดไปเมื่อกลับมาพัฒนา: ตรวจดิสก์และบันทึกรับช่วง แก้ Mute fail-closed แล้วทดสอบ/build/stage ให้ตรงกันก่อนแพ็ก ห้ามปิด privacy guard เพื่ออ้างว่าเสียงจริงผ่าน


## 2026-12-24 · 0.4 ปิดรอบโค้ดในเครื่อง · เริ่ม 0.5 ต่อตามคำสั่งผู้ใช้
- ความขัดแย้งที่บันทึก: เอกสารเดิมให้ถามก่อนเข้า 0.5 แต่คำสั่งล่าสุด (2026-12-24) อนุมัติให้ดำเนินการ 0.4 → 1.0 ต่อเนื่องโดยไม่ต้องถามซ้ำสำหรับงานในแผน โดยห้ามอ้างผลสองเครื่องหรือข้ามการตรวจจริง
- แก้ 5 ข้อใน `config.rs`, `audio.rs`, `server.rs` (Mute fail-closed, `mic_muted_atomic` packet gate, `obs_muted` isolated capture gate, `has_custom_obs_mix`, ถอด fallback `activate_default_render`) สำรองไว้ `dist/backups/phase-0.4-finish/`
- ผลจริง: Rust **46/46 ผ่าน**, `test-phase-04.py --ui` **36/36 ผ่าน** บนไบนารีจริง, `390×500` **ผ่าน** บนไบนารีจริง, libobs 33.0.3 **ผ่าน**, idle 15.1s CPU **0.0194%** / WS **14.42 MiB** / write **0**
- Binary hashes `dist/dev-0.4-audio/`: Sender `455ee030e3d603ff50ffb1bb247f9ad9d7a0d35a948aa7a6d383865e4f1328ab`, OBS `7848fe9e72f576571551f3403d245ad765971c1e2b20c10c6a0ddfaac9a364f6`
- ข้อจำกัดที่ค้าง (ยังไม่ผ่านฮาร์ดแวร์): isolated native app capture เมื่อ privacy/`obs_muted` มีผล, ไมค์จริง, สองเครื่องจริง, Windows DPI จริง
- ถัดไป: เริ่มเฟส 0.5 (`เลือกภาพและป้องกันภาพหลุด`)

## 2026-12-24 · 0.5 เลือกภาพและป้องกันภาพหลุด · implemented / tested unit (50/50)
- ปรับ `pulselink-proto/src/lib.rs`, `pulselink-studio/src/{config,screen,server}.rs`, `pulselink-obs/src/lib.rs`, `ui/{index.html,l10n.js}`; รุ่น dev `0.5.0-dev.1`, `SETTINGS_SCHEMA = 3` (backup `.pre-0.5.json`)
- สำรองไว้ `dist/backups/phase-0.5-start/`
- ผลตรวจ: `node --check` OK, `cargo test --workspace --locked --offline` **50/50 ผ่าน**
- ข้อจำกัด: ยังไม่ทดสอบถอดจอ/DPI จริง และสองเครื่องจริง; จะ build & verify ไบนารีรวมในรอบ 0.6/1.0-rc.1

## 2026-12-24 · 0.6 เข้ารหัส GPU และ Wi-Fi · implemented / tested unit (54/54)
- เพิ่ม `pulselink-studio/src/encoder.rs` (DXGI + Media Foundation hardware MFT probe, `0xFE` preflight network test, `BoundedFrameQueue`, `QosController`, `PerfMode`, `GameIntent`), เชื่อม `main.rs`, `config.rs`, `server.rs`
- ผลตรวจ: `cargo test --workspace --locked --offline` **54/54 ผ่าน**, 0 warnings
- ข้อจำกัด: active wire transport ยังเป็น CPU JPEG, ยังไม่มี benchmark Wi-Fi/LAN และ GPU สองเครื่องจริง

## 2026-12-24 · 0.7 PulseLune Deck · implemented / tested unit (57/57)
- เพิ่ม `pulselink-studio/src/deck.rs` และ `components/pulselink/ui/deck.html` เชื่อม `main.rs`, `config.rs`, `server.rs` (zero UR-DECK)
- ผลตรวจ: `node --check` deck.html OK, `cargo test --workspace --locked --offline` **57/57 ผ่าน**
- ข้อจำกัด: ยังไม่ทดสอบ TLS trust บน iOS/Android จริง และ OBS control bridge ข้ามสองเครื่องจริง

## 2026-12-24 · 0.8 & 0.9 & 1.0-rc.1 · implemented / tested unit (64/64)
- เพิ่ม `pulselink-obs/src/replay.rs` (ReplayBuffer, OutputFlags, BackpressureState, PreflightCheck, macro abort on Panic) และ `pulselink-obs/src/recovery.rs` (classify_recovery, EventTimeline + secret redaction)
- เพิ่ม selective reset ใน `config.rs` / `POST /api/reset_category` (รักษา `private_audio_apps`, `private_video_apps`, `panic_active`), และ `updater::can_apply_update` ใน `pulselink-obs/src/updater.rs` (กันอัปเดตขณะเล่น/ไลฟ์/บันทึก/ไฟล์เสีย/เวอร์ชันไม่เข้าคู่/ลูปซ้ำ)
- ปรับรุ่นเป็น **`1.0.0-rc.1`** (อย่างตรงไปตรงมา ยังไม่อ้าง 1.0.0 เพราะรอทดสอบสองเครื่องจริง ไมค์จริง มือถือ TLS และใบรับรองลงนาม)
- ผลตรวจ: `cargo test --workspace --locked --offline` ผ่าน **64/64** (5 DSP + 12 OBS + 5 proto + 42 Sender)

## 2026-12-24 · สรุปส่งมอบ `1.0.0-rc.1` · verified ในเครื่องเดียว
- สร้างแพ็กเกจครบ: `dist/PulseLune-Studio-1.0.0-rc.1-Setup.exe` (`b582d85e973d2f1a110cc9852b938dd999b25d85812a2eedd29aadb7cedeb6d0`), `source.zip`, `THIRD-PARTY-NOTICES.txt` (72 notices), `dist/stage/SHA256SUMS.txt`
- ตรวจจริง: Rust **64/64**, `test-obs.py` libobs 33.0.3 (`v1.0.0-rc.1`), `test-100-e2e.py` exit 0, `390×500` exit 0, `1180/1.5/100 th & en` PASS, idle 15.08s CPU **0.0065%** / WS **18.09 MiB** / write **0**
- พบสาเหตุ error 500 ชั่วคราวใน `test-phase-04.py`: `os error 5` (OneDrive/Defender lock ระหว่าง rename ใน `dist/`)
- อัปเดต [release-1.0.0-rc.1.md](release-1.0.0-rc.1.md), [two-pc-checklist.md](two-pc-checklist.md), [HANDOFF.md](../HANDOFF.md), [README.md](../README.md), และไฟล์เฟส `0.4`–`1.0`
- ยังไม่อ้าง `1.0.0` Final หรือสองเครื่องผ่าน จนกว่าจะผ่านรายการใน [two-pc-checklist.md](two-pc-checklist.md)

## 2026-12-24 · สร้าง private GitHub repo + อัปเดตในตัว `puripong1st/PulseLune-Studio`
- สร้างคลังส่วนตัว: `https://github.com/puripong1st/PulseLune-Studio` (`private: true`)
- ต่อระบบอัปเดตจริงใน `pulselink-studio/src/updater.rs`, `pulselink-obs/src/updater.rs`, `server.rs` (`/api/check_update`, `/api/install_update`, `/api/update_token`), `ui/index.html`, `ui/l10n.js` รองรับทั้ง public/private repo พร้อมตรวจ `SHA256SUMS.txt` อย่างเข้มงวด
- ทวน `cargo test --workspace --locked --offline`: **66/66 ผ่าน**; build & Inno Setup `1.0.0-rc.1` ใหม่ (`b40b41c3757ad25e5a2d0b94d25d2ac3d062120c7a2bafa302a858ff2089b6e2`)

## 2026-12-24 · `v1.0.0-rc.2` · แก้บั๊กจากภาพผู้ใช้ + คืน OBS Tools Panel + เปิดเสียงแอปเริ่มต้น + H.264 HW MFT probe
- แก้รูป Preview แตก: เพิ่ม `img-src 'self' blob: data:;` ใน CSP (`server.rs`) + revoke blob URL เดิม (`ui/index.html`)
- แก้ไอคอนลูกโลกสีเทา: เสิร์ฟ `/favicon.ico` (36,140 B), `/icon.png` (17,778 B), `/manifest.webmanifest` และเพิ่ม `<link>` ใน `index.html` / `deck.html`
- แก้ OBS 33 `Legacy` warning: เปลี่ยน `installer/PulseLune.iss` ให้ติดตั้งที่ `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` (flat layout ไม่มี `bin\64bit\`) และเพิ่ม `[InstallDelete]` ลบไฟล์ legacy เก่า
- คืน **OBS Tools Panel** (`Tools → PulseLune Settings`, pure-Rust Win32 Dark dialog, 0 WebView2, 0 idle CPU) ใน `pulselink-obs/src/lib.rs` และ rebrand `tools_panel.rs`
- เปลี่ยนค่าเริ่มต้น `private_new_apps` เป็น `false` (ส่งเสียงเกม/แอปได้ทันทีเมื่อกดเริ่ม; ยังคงสวิตช์ Strict Privacy และรายการ Private ไว้ครบ)
- เพิ่ม `h264_mf.rs`: เปิด Media Foundation Hardware H.264 MFT (Intel Quick Sync `open=True`, รายงานตรงไปตรงมาว่า D3D11 DXGI Device Manager ยังต้องเพิ่มเพื่อให้ได้ NAL stream จริง; fallback CPU JPEG ปลอดภัย)
- เพิ่มการ์ด **ตรวจความพร้อม GPU/เครือข่าย** และ **PulseLune Deck (URL + สร้าง PIN + รายชื่ออุปกรณ์ + Revoke)** ใน `ui/index.html` + `ui/l10n.js`
- ผลตรวจ: `node --check` OK, `cargo test --workspace --offline`: **69/69 ผ่าน**, live HTTP/CSP/favicon/icon/manifest/HW probe **PASS**, libobs 33.0.3 โหลด `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` (`v1.0.0-rc.2`) **PASS**
- แพ็กเกจ `PulseLune-Studio-1.0.0-rc.2-Setup.exe`: `8785c00603feb0755f8ec54792f8e7fe9942677663bd8aa3d32eb1072417a096`
- หมายเหตุการติดตั้งบนเครื่องนี้: คัดลอก `pulselune-obs.dll` ไปยัง flat layout แล้ว แต่ `bin\64bit\pulselune-obs.dll` เดิมและ `C:\Program Files\PulseLune Studio\PulseLune-Sender.exe` ต้องสิทธิ์ Administrator จึงต้องรันตัวติดตั้ง `PulseLune-Studio-1.0.0-rc.2-Setup.exe` เพื่อจบการอัปเดตทั้งสองจุด

## 2026-12-24 · `v1.0.0-rc.3` · เฟส A: สะพานควบคุม OBS จริง + 60-Second Setup Wizard + QR PulseLune Deck
- สร้าง `pulselink-obs/src/control_bridge.rs` (TCP+JSON port `48286`, blocking accept thread เดียว `~0%` idle CPU, CSPRNG 6-digit PIN 120s TTL, localhost-only `auto_pair_local`, constant-time token, dedup ring 128, TTL 15s, confirmation gate)
- ขยาย `pulselink-obs/src/lib.rs` (pure-C `obs-frontend-api.dll` + `obs.dll`: list/switch scenes, `panic_brb` สร้าง+สลับฉาก `"PulseLune BRB"` และปิดเสียง audio sources, recording/streaming/replay, `auto_setup` สร้างฉาก + BRB) และเพิ่มปุ่ม **Bridge Pair PIN** ใน `tools_panel.rs`
- สร้าง `pulselink-studio/src/obs_bridge.rs`, เพิ่ม `/api/obs/{status,pair,unpair,command}` (loopback-only, ซ่อน `obs_bridge_token` จาก `/api/state`), ต่อ `/api/panic` → `panic_brb`, ต่อ `handle_deck_command` แทน stub เดิม และเพิ่มสิทธิ์ใหม่ใน `deck.rs` (`obs_scene:*`, `obs_replay_save`, `obs_replay_start`, `obs_record_stop` confirm)
- แก้ **deadlock จริง** ที่พบระหว่าง live E2E: `resolve_obs_bridge_target` ถือ `state.config.lock()` ซ้ำตอนเรียก `effective_target_ip()`
- เพิ่ม `ui/qr.js` (ISO/IEC 18004 Byte Mode EC-M V1–V6, zero CDN/deps), `ตัวช่วยตั้งค่า 60 วินาที` dialog + การ์ด **OBS Control Bridge** + QR Code ในการ์ด **PulseLune Deck**, `/deck?pin=...` auto-fill + dynamic OBS scene buttons, เปิด static assets (`/glass.css`, `/icon.png`, `/favicon.ico`, `/manifest.webmanifest`) ให้ `/deck` ใช้งานบน LAN ได้
- ผลตรวจจริง:
  - `cargo test --workspace --locked --offline`: **72/72 ผ่าน** (5 DSP + 15 OBS + 5 proto + 47 Sender)
  - `node --check` ผ่านครบ + QR BCH format 0..7 / finders / timing / dark module ผ่าน (V3 29×29)
  - Live E2E Sender ↔ mock OBS Bridge ↔ Deck **ผ่านทุกกรณี**
  - `libobs 33.0.3` โหลด `v1.0.0-rc.3` ครบ 4 รายการ + Tools panel (อัปเดต `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` ตรง hash)
  - `measure-idle.py` (15.15s, i5-12500H / 16 logical / Win11 26200): CPU **0.0387%**, peak WS **15.87 MiB**, peak private **3.80 MiB**, process write **0 bytes**
- SHA-256: Setup `8c92518da39d960af25b2f87f9cdeef2f7c98abe322b4ae7f15a3f3b7ce88223`, source.zip `29ef9958d88511000236ab130d99f63fc74fde43870bd1ee8782be614d896a69`, Sender `9b8eaef5aad0ee1d04f70c5992908562acc3a67eada4c126005463f352d2ac03`, OBS DLL `c0eb170270f07820a2a78c92c348408c9025a6e09af9088024dc2ec119f0c892`
- สำรองไว้ `dist/backups/phase-a-start/` ย้อนกลับได้ที่ git tag `v1.0.0-rc.2`
- ข้อจำกัด: ยังไม่ทดสอบ OBS Bridge กับ OBS Studio GUI จริง, สองเครื่องจริง, ไมค์จริง, iOS/Android TLS, และยังไม่มี Code Signing Certificate

## 2026-12-24 · `v2.0.0-alpha.1` · เฟส 2.1 + 2.2 + 2.3 + ตัวติดตั้งสองภาษาใหม่
- **2.1:** เพิ่ม `D3D11CreateDevice` + `ID3D11Multithread` + `IMFDXGIDeviceManager` ใน `h264_mf.rs` (Intel Quick Sync **ปล่อย Annex-B H.264 NAL จริง `0.6 ms` unit / `0.9 ms` release probe, `218 bytes`, `err=None`**), เพิ่ม `CAM_FLAG_HEVC` ใน `pulselink-proto`, เพิ่ม `video_decoder.rs` (MF H.264/HEVC decoder), และ negotiate `X-PulseLune-H264: 1` ใน `screen.rs` / `server.rs` / `pulselink-obs/src/lib.rs` พร้อม auto-fallback เป็น CPU JPEG
- **2.2:** เพิ่ม `autopilot.rs` + `self_heal.rs` + v2 ops ใน `control_bridge.rs` (`autopilot_eval`, `self_heal_status`, `voicefx_defaults`)
- **2.3:** เพิ่ม `voice_fx.rs` (offloaded `MicDspProcessor` + zero-file soundboard cues บนเครื่องสตรีม), `privacy_shield.rs` (ตรวจจับหน้าต่างข้อมูลอ่อนไหวและปิดบังก่อนออกจากเครื่องเกม), และ `VerticalClipMeta` / `ClipWall` (9:16 crop + privacy guard) ใน `replay.rs`
- **Installer:** ออกแบบ `installer/PulseLune.iss` ใหม่ (สองภาษา `Thai.isl` + `Default.isl`, แบนเนอร์ Obsidian Dark `wizard-large.bmp` / `wizard-small.bmp`, หน้าอธิบายบทบาทชัด, Firewall เฉพาะ `profile=private`, Desktop shortcut, ล้าง Legacy `bin\64bit\`, `obs64.exe` check, หน้าสรุปขั้นต่อไป, ลบ Firewall ตอน uninstall)
- **ผลตรวจจริง:** `cargo test --workspace --offline` **80/80**, `libobs 33.0.3` **PASS**, Live E2E (พอร์ตแยก `48380`) **PASS**, `/api/screen/preview` `200 image/jpeg` (9,747 B) นอก Panic / `500` ใน Panic, Pure idle 15s CPU **0.0455%** / peak WS **22.65 MiB** / peak priv **5.07 MiB**
- **SHA-256:** Setup `a46540dcc2b6a6655c7efddaf3ff67aa73dc2d724ca602c1aebe28332320c9f4`, source.zip `4d75177ef702f0efb9cf85e2ba4dbab05a9ffc38234f917ec4a008e2cade7fe5`, Sender `daa6a976e973c01a96ea26b20734e93b66b3a9d4b884c0d4915c9ee59b9a40ea`, OBS DLL `fb2b6b847d8728401c7dcf971f2d43c9027c260b78419f8ae908929a9e1ea895`
- **บั๊กที่รายงาน:** Deadlock `resolve_obs_bridge_target` (แก้แล้ว), `voice_fx.rs` `MicProcessor`/`PttDown` (แก้แล้ว), H.264 MFT ไม่มี D3D manager (แก้แล้ว), Inno `UsedUserAreasWarning` (ควรปรับใน alpha.2), `PrivacyShield` per-frame `enumerate_windows` ควร cache/hook (alpha.2), PID 7148 รุ่น `1.0.0-rc.1` ยังรันอยู่ที่ `Program Files` ต้องรัน Setup UAC เพื่ออัปเกรด

## 2026-12-24 · **`v2.0.0`** (Major Production Release — 0 warnings)
- เก็บงานครบตามเกณฑ์ `/grill-me`: `request_keyframe()` + real Annex-B start-code test (`pulselune_qsv_test.h264`, 203 B), `PrivacyShield` **250ms cache**, `control_bridge.rs` `self_heal_status` อ่าน telemetry จริง, `tools_panel.rs` เพิ่มปุ่ม **Panic BRB** และ **บันทึก Replay**, ล้าง `dead_code` warnings หมดจด, แก้ Inno `UsedUserAreasWarning` ด้วย `{commonstartup}` shortcut
- ผลตรวจ: `cargo test --workspace --offline` **81/81 (0 warnings)**, release build **0 warnings**, Inno Setup **0 warnings** (2.67s), `libobs 33.0.3` **PASS**, Full Live E2E (`48380`) **PASS**
- SHA-256: Setup `c7e1f42cb36059f65f2b61701a5af2c278aed94650e8dc7d899108ddd718f9e3`, source.zip `b884d9442919f9c2fe2db4bd73d74be20827bac427cb805220d6eabcf8c221ff`, Sender `968dcb823f0b2f997902a520333a62db9ca5ce1e1020e463121573680f06700b`, OBS DLL `accbbe23c9712d4634ac1818264cdd191a71bc4b3c918407696e9f362d041980`
- รายงานฉบับเต็ม: [release-2.0.0.md](release-2.0.0.md) · หมายเหตุ: Unsigned binary (แนบ SHA-256), แนบ Two-PC checklist สำหรับตรวจ 2 เครื่องจริง/ไมค์จริง/OBS GUI/มือถือ TLS

## 2026-12-24 · **`v2.1.0`** · Deck Touch Mixer Pro + Visual Crop/Mask + Pro Audio + Customizer + Pre-Live Check
- Backend: เพิ่ม `deck_layout_json` persistence ใน `config.rs`, `set_bus_vol:*` / `set_bus_muted:*` ใน `deck.rs` + `server.rs`, live `mixer` + `screen` + `mic_gate_open` ใน `/api/deck/state`, `POST /api/deck/layout`, `GET /api/preflight/live` (loopback-only)
- Mobile Deck (`ui/deck.html`): Touch faders + VU meters, Wake Lock, Haptic, live health bar, active glow, Smart Adaptive Polling 500ms
- Desktop UI (`ui/index.html` + `ui/l10n.js`): Visual canvas drawer (Privacy Mask / Crop), live Codec/Shield + Inline SVG Sparkline, real app icons (`/api/icon`), dBFS / Peak-Hold / CLIP / Gate / GR / Duck, Deck Button Customizer, Quick Pre-Live Check, Smart Adaptive Polling 450ms
- ผลตรวจจริง: `node --check` ผ่านครบ 4 ไฟล์, `cargo test --workspace --offline` **82/82 (0 warnings)**, release build & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, Live E2E (`48380`) **PASS**
- SHA-256: Setup `00de73626d1499bd221d8f51d1eafbe60496fff70c30bc0d9f40caa5746e3660`, source.zip `fe20ebec6870cf49aa4b205500a34ab71e35edddcee5e64e51f68b48bdf5d290`, Sender `331b5d70ad7ca58116971d0711ffcfc446690873a54988988fdf198f0ae67d0c`, OBS DLL `fba9a49375b2ca2df785d8aeae7e38867c2c63561847f50f6be610040518aba9`
- สำรองก่อนแก้ไว้ที่ `dist/backups/v2.1.0-start/`

## 2026-12-24 · **`v2.2.0`** · Phase 2.2A — True Zero-Copy GPU Video Pipeline
- **Backend (`h264_mf.rs`, `screen.rs`, `config.rs`, `server.rs`, `pulselink-obs/src/lib.rs`):**
  - เพิ่ม `GpuColorConverter` (`ID3D11VideoDevice` + `ID3D11VideoProcessor`) แปลง BGRA→NV12 และสเกลบน GPU พร้อม GPU-to-GPU `CopyResource` fallback เมื่อ texture ขาด `D3D11_BIND_RENDER_TARGET` (ไม่ดึงกลับ CPU)
  - เพิ่ม `HwH264Encoder::open_with_device` และ `encode_d3d11_texture` (`MFCreateDXGISurfaceBuffer`) แชร์ `ID3D11Device`/`Context` กับ DXGI Desktop Duplication
  - เพิ่ม `ScreenConfig::codec` (`auto`/`h264`/`hevc`/`jpeg`), `ScreenConfig::bitrate_kbps` (`0` = auto หรือ `2_000..=100_000`), รองรับ FPS `15/24/30/60/90/120`
  - `server.rs` และ `pulselink-obs/src/lib.rs` รองรับ `X-PulseLune-HEVC: 1` คู่กับ `X-PulseLune-H264: 1` และเปิดเผย `screen.gpu_zero_copy` / `screen.video_codec`
- **UI (`ui/index.html`, `ui/l10n.js`):** เพิ่ม `90`/`120 FPS`, `#videoCodec`, `#bitrateMbps`, ป้าย `H.264 0-Copy`/`HEVC 0-Copy`/`HW H.264`/`HW HEVC`/`JPEG`, Sparkline auto-scale และคำแปล EN ครบ
- **ผลตรวจจริง:**
  - `node --check` + inline `<script>` syntax check: ผ่านครบ (`index.html`, `deck.html`, `l10n.js`, `qr.js`)
  - `cargo test --workspace --offline`: **82/82 (0 warnings)** (5 DSP + 22 OBS + 5 proto + 50 Sender) — `1080p BENCHMARK -> CPU_bgra_to_nv12=43.36 ms/frame | GPU_0copy_VP+QSV=9.49 ms/frame | emitted=8 | err=None`
  - `scripts/build.ps1`: Release **0 warnings** (56.34s), Inno Setup **0 warnings** (3.41s)
  - `libobs 33.0.3`: โหลด `pulselune-obs.dll` `v2.2.0` ครบ 4 รายการ + Tools panel (อัปเดต `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` ตรง SHA-256)
  - Live E2E (พอร์ตแยก `48380`): `version == "2.2.0"`, `gpu_zero_copy` present, `120/hevc/15000` บันทึกผ่าน, reject `av9`/`77`/`999999`, `/api/screen/preview` `200 image/jpeg` (`9,747 B`), `/api/hardware/encoders` `200`, `/api/preflight/live` `200`, LAN `/api/obs/status` `403`, live `/stream/screen` → **`video_codec: "h264-gpu-0copy", gpu_zero_copy: true, kbps: 1254, frames: 11, error: ""`** (ส่วน `hevc` ไม่มี HW MFT บนเครื่องนี้จึง fallback `jpeg` อย่างปลอดภัย)
- **SHA-256:** Setup `5d40486be5b85f5d71afda66f5f7f66bdd6c19de89ebf43cddf45ba16a6badb5`, source.zip `f9f53e6f785332bf1ac35f0d8f7d65a07cd5e04ce4afa93301f9234b9b6a401e`, Sender `d29f6330b8f964177fb93a5cfc199856e6c8e56e16a9fed2adb1bf2f3b7cec28`, OBS DLL `88952b4db83fa8071900ffb03338c7c9152d8d91758e924f6453e0d9417c7d5c`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **สำรองก่อนแก้:** `dist/backups/v2.2.0-start/` · **ข้อจำกัด:** ยังต้องทดสอบ 2 เครื่องจริง, การ์ดจอ NVENC/AMD AMF และ HEVC HW MFT จริง, ไมค์จริง, OBS GUI, และรัน `Setup.exe` (UAC) เพื่อแทนที่ Sender รุ่นเก่า (`1.0.0-rc.1`, PID 7148)
- **ขั้นถัดไป:** Phase 2.2B (UDP Video + FEC + PLI keyframe recovery) / Phase 2.2C (Audio ASRC clock-drift compensation)

## 2026-12-24 · **`v2.3.1`** · Phases 2.2B + 2.2C + แก้ปัญหาใช้งานจริงจากภาพหน้าจอ
- **Phase 2.2B (UDP Video + XOR-FEC + PLI):** `PLKV` 24-byte MTU-safe shards (`u16` idx/total รองรับเฟรมถึง 78 MB) + adaptive XOR-FEC (`k=4` Wi-Fi / `k=8` LAN) + `PLKR` (`HELLO`/`PLI`/`BYE`) + bounded 4-frame `UdpVideoFecAssembler` (zero HoL blocking) + TCP fallback อัตโนมัติ + `ScreenConfig::video_transport` (`auto`/`udp_fec`/`tcp`)
- **Phase 2.2C (Audio Clock-Drift ASRC):** `ClockDriftAsrc` zero-alloc PI-controlled linear ASRC ใน `pulselink-dsp` (deadband ±0.45 frame → exact `1.000000×`, clamp ±2000 ppm) ต่อเข้า `run_receiver_thread` พร้อม `asrc_ppm` ใน `AudioSourceMetrics`
- **แก้บั๊กจริงที่พบจากภาพหน้าจอผู้ใช้และตรวจ `Untitled.json`:**
  - สาเหตุ `Bind Err` ทุกช่อง: ใน scene มีทั้ง `PulseLink` (`48200–48204`), `PulseLune` ชุด 1, และ `PulseLune ... 2` ซ้อนกัน + `obs64.exe` จับ `48209` โดยไม่มี `SO_REUSEADDR` ทำให้ Sender หูหนวก!
  - แก้ถาวร: ย้ายพอร์ตเริ่มต้นของ PulseLune เป็น **`48300–48304` (audio) / `48309` (discovery)** + schema 4 auto-migrate + `SO_REUSEADDR` via `ws2_32` + 3-way subnet broadcast + อัปเดต Firewall ใน `PulseLune.iss`
  - กันสร้าง Source ซ้ำโดยเช็ค `source_id + bus_preset` ทั่วทั้ง OBS + เพิ่ม `cleanup_duplicate_pulselune_sources()` และปุ่ม **`ลบ Source ซ้ำ`** + แสดง `Bind Err` ตามความจริง (ไม่โชว์สีเขียวหลอก!)
  - Redesign หน้า `การเชื่อมต่อ` ให้เชื่อม 1 คลิกเหมือนต้นฉบับ + ซ่อน controls เปล่าจนกว่าจะจับคู่ OBS Bridge จริง
  - เพิ่มปุ่ม **`ปิดโปรแกรม`** (`POST /api/quit` loopback-only) + `std::process::exit(0)` ปิด process ตายสนิท
- **ผลตรวจจริง:** `node --check` ผ่านครบ, `cargo test --workspace --offline` **86/86 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, Live E2E (`48380`): schema 3→4 auto-migrate + backup, `SO_REUSEADDR` discovery (`MOCK-OBS-PC`), **`video_transport_active: "udp-fec"`, `udp_video_packets: 289`, `pli_requests: 1`, `video_codec: "h264-gpu-0copy"`, `gpu_zero_copy: true`**, UI HTML check, และ `/api/quit` `PROCESS_EXITED_CLEANLY code= 0`
- **SHA-256:** Setup `047a504debeb71351aaec43f01ff6bee55adf0d893d19eb604ee8f6e0bd2b57a`, source.zip `cc99c9139dc4f8580124da03f82352f3366dd85eaae6ced1afaf5c56f35caa90`, Sender `26000fc59921dfb204f7c4c5d9cff7e68410330f4fea6a020c5ecdb95d5a6477`, OBS DLL `e6023654dcc3871e9b0dbdc12ac814b30d7ebfb8f0ac5581b0d6306d27cf3a5f`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ข้อจำกัด:** `obs64.exe` (PID `15548`) ล็อก DLL เก่าอยู่ จึงไม่ได้ทับ `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` — ต้องปิด OBS แล้วรัน `PulseLune-Studio-2.3.1-Setup.exe` (UAC) เพื่ออัปเกรดทั้ง 2 ฝั่ง และกด `ลบ Source ซ้ำ` หนึ่งครั้ง

## 2026-12-24 · **`v2.3.2`** · Public & Free (MIT) + Silent In-App Auto-Update + Self-IP Guard
- **ตรวจ IP จริง 2 เครื่อง:** เครื่องสตรีม (`LAPTOP-CHSJKHPJ`) = `192.168.1.41` (Wi-Fi), เครื่องเกม (`WIN-D5UO78ARI8E`) = `192.168.1.39` — **IP ไม่ซ้ำกัน!** ที่เกิด `192.168.1.39:48286 os error 10061` เพราะฝั่งเครื่องเกมยิงเข้าหา IP ตัวเองแทนที่จะเป็น `192.168.1.41`
- **เปิด Repo เป็น Public + ใช้ฟรี:** Secret scan ผ่าน 0 leaked tokens, เพิ่ม `LICENSE` (MIT + หมายเหตุใบอนุญาตต้นฉบับ), `PATCH /repos/puripong1st/PulseLune-Studio` → `private: false`, verified unauthenticated `/releases/latest`
- **Silent In-App Auto-Updater:** เพิ่ม `check_for_updates_on_startup` (3 s delay, non-blocking), `#updateBanner` + `อัปเดตทันที (ไม่ต้องติดตั้งใหม่)`, และรัน Inno Setup แบบ `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /FORCECLOSEAPPLICATIONS` พร้อม detached PowerShell relaunch หลัง ExitCode `0`
- **Self-IP Guard:** ใน `handle_obs_pair` ดัก IP ตัวเองพร้อมอธิบาย `os error 10061` ชัดเจน
- **ผลตรวจจริง:** `node --check` + inline `<script>` PASS, `cargo test` **86/86 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, อัปเดต `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` บนเครื่องสตรีมเป็น `v2.3.2` สำเร็จ (`match=True`)
- **SHA-256:** Setup `a47a1b4ebe060865bea1971556cd4d047e8500dd25e64dcfda3eea4fe1bd2da1`, source.zip `ca810353087a726fe3810c1f643b2a86edb0e76664a3150822e0f6eae2818857`, Sender `4f9f2d8244d61603ec82819b458b501c7993934cce05a3cf1ef7a3ddedf5fc1f`, OBS DLL `2a918ca811426bdfd2c92e200033e42c14fdb3bd19625757610b33a406bcd70d`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`

## 2026-12-24 · **`v2.4.0`** · แก้บั๊ก UDP `WouldBlock` หลุดทุก 750 ms + จับมือทำ 3 ขั้นตอน + ลบ Source ซ้ำทุก Scene
- **ต้นตอจริงจาก OBS Log `2026-12-24 17-31-12.txt`:** `screen.rs` ส่ง 1080p IDR keyframe บน non-blocking UDP socket (64 KB default buffer) แล้วสั่ง `return false` ทันทีเมื่อเจอ `WSAEWOULDBLOCK` ทำให้ตัด TCP session ทุก ~750 ms วนลูปไม่มีวันขึ้นภาพ! และ `PulseLune BRB` มี `Screen 2` ซ้ำกับ `Untitled`
- **วิธีแก้:**
  - เพิ่ม `tune_video_udp_socket()` ใน `pulselink-proto` (2 MB `SO_SNDBUF` / 4 MB `SO_RCVBUF`)
  - `screen.rs`: burst pacing ทุก 16 packets, retry `WouldBlock`/`Interrupted` สูงสุด 20 ครั้ง (ไม่ตัด TCP!), ignore ICMP `ConnectionReset` (`10054`)
  - `pulselink-obs`: ignore `ConnectionReset`, log disconnect reason, และแก้ `cleanup_duplicate_pulselune_sources()` ให้สแกน **ทุก Scene** ผ่าน `with_obs_scenes`
  - `ui/index.html` + `ui/l10n.js`: เพิ่ม **`#guidedSetup`** จับมือทำ **1. เปิด OBS → 2. เลือกเครื่องสตรีม → 3. กดเริ่มแชร์หน้าจอ + เสียงเลย!** + แสดง IP/Port ชัดเมื่อ `active && !connected`
- **ผลตรวจจริง:** `node --check` PASS, `cargo test` **86/86 (0 warnings)**, Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS**, อัปเดต DLL `v2.4.0` ลง `192.168.1.41` สำเร็จ (`match=True`), **Sustained 3s E2E (`48380`): `tcp_eof=False`, `plkv_rx=810 / 827`, `frames=55`, `h264-gpu-0copy`, `kbps=2158`**
- **SHA-256:** Setup `500359685c89b13c7247bf0193b5238e1eae9c388867be7441de4111e81a28e4`, source.zip `6c9d103cc72acbdcb2e954be3dd5ab0946ccd8efbe9d2e4b70d4934d963ffa13`, Sender `80367289f95a5d6dbee816968ba83014414af43b0a968212596494bf95722854`, OBS DLL `29524a935b1460159c734def372837055c95844415049ef395c42460a795875e`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`

## 2026-12-24 · **`v3.0.0`** · Precision Broadcast Console OLED + 5-Step Setup Wizard + Pro Hardware Deck + Low-Latency Video
- **Design System (`design-system/pulselune-studio/MASTER.md`, `ui/glass.css`, `ui/index.html`, `ui/l10n.js`):** รื้อ UI ใหม่ทั้งหมดเป็น **Precision Broadcast Console** (`#090C12`, 0 `backdrop-filter: blur()`, 0 emoji), Left Rail `216px` 5 หน้า + `48px` Top Telemetry Bar + `52px` Bottom Console Bar, แก้ specificity ช่องตัวเลขเสียงรายแอปด้วย `:where(...)`, เติม EN translation ใน `l10n.js` (`430` keys, `0` dups) และปรับ spacing ให้ `หน้าแรก`/`หน้าจอ`/`เสียง` พอดี `1280×800`
- **First-Run 5-Step Setup Wizard (`config.rs`, `server.rs`, `ui/index.html`):** เพิ่ม `setup_completed: bool` (default `false`), จับมือทำ 5 ขั้นตอน (`OBS → Screen → Mic → Camera → Deck QR`), ข้ามได้ทุกขั้น, และเพิ่ม guard ไม่ให้ background poll รีเซ็ต dropdown/checkbox ระหว่างตั้งค่า
- **Pro Hardware Mobile Deck (`ui/deck.html`):** Keycap Grid (`3×2` portrait + `fit-6` landscape ไร้ซ้อนทับ), Vertical Tactile Mixer (`ResizeObserver` ซิงก์ความสูงสไลเดอร์เท่า VU meter 4 ช่อง), แท็บ OBS Scenes สด, ซ่อน bottombar ในหน้าจับคู่, Wake Lock + isolated `BRB`
- **Moonlight-Grade Low-Latency Tuning (`video_decoder.rs`, `telemetry.rs`, `pulselink-obs/src/lib.rs`, `screen.rs`):** เปิด `MF_LOW_LATENCY = 1`, `nv12_to_rgba` 2×2 quad, zero-queue UDP drain loop (ไม่ข้าม H.264/HEVC P-frame และ break ทันทีเมื่อ Privacy Mute), เฉพาะ JPEG ถึงใช้ stale-frame skip guard, เพิ่ม `decode_us` telemetry, `ScreenConfig::default().fps = 60`, LAN burst pacing ไม่ sleep (`30 µs` เฉพาะ Wi-Fi)
- **ผลตรวจจริง:** `node --check` ผ่านทั้ง 4 ไฟล์, `cargo test --workspace --offline` **86/86 (0 warnings)** (หลังแก้ unit test `adaptive_quality_respects_limits_and_recovers` จาก hardcoded `60` เป็น `cfg.fps * 2`), Release & Inno Setup **0 warnings**, `libobs 33.0.3` **PASS** (deploy `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` `match=True`), **Sustained 3s E2E (`48380`): `tcp_eof=False`, `plkv_rx=1449`, `frames=98`, `kbps=3081`, `h264-hw`, `udp-fec`, `err=''`, `CLEAN_QUIT_RC=0`**, และตรวจภาพหน้าจอจริงครบ `1280×800`, true `390×844` iframe และ `844×390`
- **สำรองก่อนแก้:** `dist/backups/v3.0.0-start/` · **SHA-256:** Setup `dc0f4138a98094e37e01b3d925371c47c68748f4657e45c3726b89d822499aab`, source.zip `558652ec62295183bce64d7f9008be1444a9e5d61b172a0d9c3abc358598973d`, Sender `e22119fb19b90919fa2b221fc8b6c2d37e0db9c8cffe97a75fa95a6f10fab5d0`, OBS DLL `27374e587fd192eae4843fc170b57d9d56121b65e92d04248e949bbc56214a3a`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ข้อจำกัด / ถัดไป:** ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39` ↔ `192.168.1.41`), มือถือจริง และติดตั้ง `Setup.exe` (UAC) 1 ครั้งทั้ง 2 เครื่องเพื่อสร้างกฎ Firewall

## 2026-12-24 · **`v3.1.0`** · 4-Agent Deep Audit Fixes + Video Quality/Zero-Copy + Exit/Updater Safety + Obsidian Dark 3-Card Installer
- **4 เอเจนตรวจสอบจริงก่อนลงมือ (`Loop & Freeze`, `Video Quality & Stutter`, `Exit & Updater`, `Installer UX`):** แก้ครบทุกจุด CRITICAL/HIGH ตามคำตอบ `/grill-me` 5/5
- **Video Pipeline (`pulselink-proto`, `h264_mf.rs`, `screen.rs`, `video_decoder.rs`, `obs/lib.rs`):** `ICodecAPI` (CBR/LowLatency/RealTime/B=0/GOP/QualityVsSpeed/CABAC), `ForceKeyFrame`, `CAM_FLAG_KEYFRAME`, BT.709 limited-range end-to-end, 3-surface NV12 ring + cached input view, monitor-clipped `enumerate_privacy_rects` (เลิกตก zero-copy 4 Hz & เลิก encode JPEG ทิ้งเปล่า), `MF_MT_MINIMUM_DISPLAY_APERTURE` + `MF_MT_DEFAULT_STRIDE` + `Lock2D` + **`VIDEO_FORMAT_NV12`** ตรงเข้า OBS, `_teardown: MfComGuard` แก้ COM drop order `0xc0000005`, `shard_pool`, Smart Auto Bitrate (`~24.8` LAN / `~13.8` Wi-Fi + `VCTRL_FLAG_WIFI`), Live `FPS_X10`/`KBPS` บน zero-copy path
- **Loop/Freeze/Leak (`audio.rs`, `camera.rs`, `server.rs`, `control_bridge.rs`, `tools_panel.rs`, `ui/index.html`, `ui/deck.html`):** ลบ mutex/DNS จาก `ret_filter_audio` RT thread, จำกัด bridge worker 8 + bounded `stop_bridge()`, cache `obs_bridge` 2s + เพิ่ม `GET /api/deck/layout` + `503` guard, `icon_cache` ไม่ล็อกข้าม GDI, gate `MFEnumDeviceSources`/`CreateToolhelp32Snapshot`, แก้ `URL.createObjectURL` leak, signature-diff `deck.html` + `ResizeObserver` ครั้งเดียว, `BUSY`/`IsWindow`/`is_obs_on_wifi` ใน `tools_panel.rs`
- **Exit & Updater (`main.rs`, `studio/updater.rs`, `obs/updater.rs`):** Single-instance mutex + graceful shutdown (`WM_CLOSE`/`WM_QUERYENDSESSION`/`WM_ENDSESSION`), Stable-only `/releases/latest`, full SemVer, `WinHttpSetTimeouts`, truncation error, fail-closed exact-filename SHA-256, `-Verb RunAs` + `/COMPONENTS=` + `--tray` + `CREATE_NO_WINDOW`, refuse update while OBS live/recording, `.bak` rollback บน OBS, show `#updateBanner` on error
- **Installer (`installer/PulseLune.iss`, `scripts/build.ps1`):** `WizardStyle=modern dark` (Inno 6.7.3), 3-card `bsCommandLink` + OBS auto-detect, hide `Components`/`wpSelectDir` unless Advanced ticked, `UpdateReadyMemo` LAN IP/Private-Public warning/ports, `--tray` autostart, role-scoped Firewall + program allow rules, cleanup legacy `bin\64bit\pulselune-obs.dll` & `0.1.0-source.zip`, actionable post-install checkboxes, `build.ps1` auto-detects `ISCC.exe`, checks all 5 versions, emits `SHA256SUMS.txt`
- **ผลตรวจจริง:** `node --check` PASS, `cargo test` **86/86 (0 warnings)**, `1080p BENCHMARK`: `CPU=66.34 ms -> GPU_0copy=11.63 ms (emitted=8/8, err=None)`, Release & Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS** (deploy `192.168.1.41` `match=True`), **Idle 5s: `cpu=0.0314% ws=24.24MiB private=5.08MiB`**, **Sustained 3s `udp-fec`: `tcp_eof=False plkv_rx=3208 kf_shards=184 frames=103 fps=31.5 kbps=8069 codec=h264-gpu-0copy gpu0c=True err=''`**, `CLEAN_QUIT_RC=0`, `DECK_LAYOUT_GET_200=OK`
- **สำรอง:** `dist/backups/v3.1.0-start/` · **SHA-256:** Setup `97c5f246b483d2e1f4a689ba40c4c8223a24d3e28a24d7ba2de74295565f9fe5`, source.zip `b100c67cff2f7d4631b9e3ec744fbc4c10ef66cd64086709eee6cd040bf8a4fc`, Sender `57aae8db0c9f50cb0c30d759c42846fec8a5ca9c569bc151f5c65f63f4393817`, OBS DLL `530a77790a3583116c622b5a721e5a81426c51f577dd174d4a81eff8048053af`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`

## 2026-12-24 · **`v3.2.0`** · Full 6-Agent System Audit Fixes + GPU ClearView Privacy + DPAPI Security + Resource Reduction + Deck Pro
- **Backend / Security / DSP / OBS (20+ files):** DPAPI (`PLDP1:`) for tokens/PAT/`obs_bridge.json`/Deck devices, `#pin=` fragment, 5-try PIN lockout (30 s), `CMD_TTL_MS = 15 s`, `abs_diff` future-TTL + recursive `macro` validation, CSRF `Host`/`Origin`, `/api/preflight/network` self-deadlock fix, `obs_stream_authorized` `"auto"` handling, `StreamVoiceFxEngine` opt-in on `BUS_MIC`, `PLKH(0xFE)->PLKP`, `ID3D11DeviceContext1::ClearView` GPU Obsidian masks keeping zero-copy alive, HEVC `SetOutputType` error fix, lazy `DenoiseState` + `reset_privacy_state()`, `ClockDriftAsrc` deadband relax, `last_peer_ip` zero-alloc, `CaptureWorker::Drop`, `LocalMicMonitor` 2 s cooldown, `Condvar` park on camera/OBS receiver hidden, `obs_module_ver() = 30<<24`, `elevate-copy.ps1` updater hardening, `#[cfg(test)]` on `encode_d3d11_texture`
- **UI / Deck / i18n (`index.html`, `deck.html`, `glass.css`, `l10n.js`, `qr.js`):** `/api/screen/sources`, Live Canvas Mask/Crop drag preview + per-mask delete + preserve masks, Privacy Shield Settings UI, Deck permission checkboxes, Multi-page Deck editor + live `s.layout` sync, TH/EN on `deck.html` (`l10n.js`), LAN `keep-alive` + `/fonts/*` + `/l10n.js`, real persisted `lite_mode` (1500 ms poll), `rtt_avg_ms`, XSS fix in `renderRules`, close cam preview on tab hide, keyboard shortcuts (`Ctrl+Shift+M`, `1–5`, `Esc`), QR Rule 3, WCAG AA contrast (`#dc2626`, `#8594a8`), `.pair > .field + .field` alignment fix
- **ผลตรวจจริง:** `node --check` 4/4, `l10n.js` 487 keys / 0 dups, 0 blur / 0 emoji, `cargo test --workspace --offline` **87/87 (0 warnings)**, Release & Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS** (deploy `192.168.1.41` `match=True`), `1080p BENCHMARK`: `CPU=52.22 ms | GPU_0copy=10.75 ms`, **Idle 5s (`48380`): `cpu=0.0443% ws=19.88MiB private=3.74MiB`**, **Sustained 3s `udp-fec`: `frames=135 fps=53.1 kbps=10490 h264-gpu-0copy gpu0c=True udp_pkts=2981 3.52MB`**, all security/API E2E checks PASS, 10/10 Headless Edge CDP screenshots checked
- **สำรอง:** `dist/backups/v3.2.0-start/` · **SHA-256:** Setup `7666eed8c1c3e146eaebb3f3e971d759aa5881ae1b3dcd5f93d7d91e1b735e72`, source.zip `a2c589668900070d635c703ec13bce8e6194de3554fba27e49d79be7a2729ad0`, Sender `bfd192d50c36e1f52a0c3175e9e3c4243116cb4a8a9f180d4ae66d6d1651590a`, OBS DLL `8da80ec1ef9fe8613618553ccc3626b7cefc44f21fe1c2b6ca9b03cf15ec3cb3`, notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- **ข้อจำกัดที่โปร่งใส:** ยังต้องทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`), ไมค์จริง, กล้องจริง, มือถือจริง (LAN plain HTTP); ไม่ได้ force-kill `PulseLune-Sender.exe` (`v1.0.0-rc.1`, PID `11448`, idle) — รัน `PulseLune-Studio-3.2.0-Setup.exe` เพื่ออัปเกรด Program Files; unsigned binary (SHA-256 attached)


## 2026-12-24 · **`v3.2.1`** · 60:30:10 UI Redesign + 21 UI/UX Audit Fixes + Bilingual README/SEO/Assets
- **UI & Backend (`glass.css`, `index.html`, `deck.html`, `l10n.js`, `deck.rs`, `server.rs`, `MASTER.md`):** ยุบสีทั้งระบบเป็น 60:30:10 Obsidian + Electric Sky ใช้ `/glass.css` ชุดเดียว (ลบสีม่วง `#a855f7`/`#8b5cf6`), แก้ครบทั้ง 21 ข้อจาก UI/UX Audit (Panic simulation `peaks[i].obs`, แยกคำแปล EN `"Mute"`/`"Live"`/`"Quit"`, `deck.html` flex shell + landscape `844×390`, Desktop 6 viewports, `sync()` in-flight + 3 s timeout, `camera.privacy_muted`, dirty-form guard, single OBS host control, 2-pane Audio Desk, `≥44px` touch targets, `<dialog>` confirm, Deck editor upgrades, `WEB_MANIFEST` `#090c12`, `590` unique `l10n.js` keys)
- **Assets & Docs:** `assets/banner.svg`, `assets/social-preview.png` (`1280×640`), `assets/screenshots/*.png` (fresh `v3.2.1`), `CHANGELOG.md`, `README.md` (EN), `README.th.md` (TH), `docs/phases/3.3-ui-603010-audit-and-readme-seo.md`
- **ผลตรวจจริง:** `check_ui.js` PASS (`590` keys, `0` dups, `0` blur, `0` emoji), `cargo test --workspace --offline` **87/87 (0 warnings)**, Release & Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS**, `verify_ui_6vp.py` **`ALL_6VP_AND_SCREENSHOTS_PASSED`**, ตรวจภาพหน้าจอจริงครบทุกขนาด
- **ข้อจำกัดที่โปร่งใส:** ยังต้องทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`), ไมค์จริง, กล้องจริง, มือถือจริง (LAN plain HTTP); ไม่ได้ force-kill `PulseLune-Sender.exe` (PID `9652`); ไบนารียัง unsigned (ตรวจผ่าน `SHA256SUMS.txt`)


## 2026-12-25 · **`v3.3.0`** · UX/UI `63.0 → 100.0/100` + Smart 6-Key Deck + High-Res 60fps Timer + Repo/Disk Cleanup (`8.96 GB`)
- **รวมเฟส 3.4 (`v3.2.2`) & เฟส 3.5 (`v3.3.0`):**
  - Repo cleanup (`381 → 130` tracked files): untrack `.agents/`, `skills-lock.json`, delete `components/moonlight/`, `components/pulselink/assets/`, `ui/{lune.svg, mark.svg, i18n/}`, `scripts/fetch-moonlight-dependency.ps1`, dead routes ใน `server.rs`; คืนพื้นที่ดิสก์ **`8.96 GB`** (`target/debug` `8.66 GB` + `dist/` เก่า `309.48 MB`)
  - High-Res 60fps Pacing: `ScreenHiResTimer` (`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`) + monotonic deadline ใน `screen.rs`, `QualityVsSpeed` `65 → 40` ใน `h264_mf.rs`
  - UX/UI Overhaul (`index.html`, `deck.html`, `glass.css`, `l10n.js`, `deck.rs`, `server.rs`): Instant auto-save + sticky `#dirtyBar` + `beforeunload` + `dirty.deck` (`dirtyDiscardBtn` resets `editLayout`), Smart 6-Key `Controls` + 4-Key `Presets` (`schema: 2`, `fit-6` portrait & landscape), `deck.rs` RBAC fix (`set_bus_muted` checks `mixer` for game/chat/music & `audio` for mic + `mixer_only` unit test), `mic_selected` ใน `/api/deck/state`, `Cam Off` ไม่ติดแดงเมื่อปิดกล้อง, `.ico-sm`/`.ico-xs` desktop-only (`>=44px` mobile), `12px` `0%/100%/200%` scale + ALL 4 buses เหนือ fold `1280×800`, `48px` unity detent tick บน `deck-mobile-mixer.png`, `Undo last` mask, `rm-app` Undo toast, `saveMic` คง preset, `applyRecBtn` สรุปยืนยันก่อนปรับ, `wizReachBadge` + optional Bridge PIN ใน Wizard Step 1, **`l10n.js` `485` unique keys (`0` dups)**
- **ผลตรวจจริง:** `check_ui.js` PASS, `cargo test --workspace --offline` **87/87 (0 warnings)**, `scripts/build.ps1` + Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` **PASS**, `verify_ui_6vp.py` **`ALL_6VP_AND_SCREENSHOTS_PASSED`**, `UX/UI Usability Evaluator` **`63.0 → 90.0 → 98.0 → 100.0 / 100`** (`10.0/10.0` ทุกหมวด)
- **ข้อจำกัดที่โปร่งใส:** ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`), ไมค์จริง, กล้องจริง, มือถือจริง (LAN plain HTTP) และวัดเทียบ 60fps หลังใช้ Hi-Res timer; ไบนารียัง unsigned (ตรวจผ่าน `SHA256SUMS.txt`)

## 2026-12-25 · 3.6 (`v3.4.0`) · แก้ภาพแชร์จอแลคทุกความละเอียด/FPS + ออกแบบ OBS Control Center ใหม่ + เพิ่มรูป OBS ใน README · implemented / tested ในเครื่อง
- คำขอ: แก้อาการแลคภาพแชร์จอเข้าเครื่องสตรีมใน OBS ทุกความละเอียด (`720p–4K`) / FPS (`30–120`), ออกแบบหน้าต่างปลั๊กอิน OBS ใหม่ทั้งหมด, และเพิ่มรูป OBS plugin ลงใน README
- ไฟล์ที่เปลี่ยน: `pulselink-obs/src/{video_decoder.rs, lib.rs, tools_panel.rs, tools_ui.html, telemetry.rs, control_bridge.rs}` + `pulselink-obs/Cargo.toml`, `pulselink-studio/src/{h264_mf.rs, screen.rs, server.rs}`, `pulselink-proto/src/lib.rs`, `scripts/bench-video-matrix.py`, `assets/screenshots/obs-plugin-{overview,video,audio}.png`, `assets/banner.svg`, `installer/PulseLune.iss`, `design-system/pulselune-studio/MASTER.md`, `README.md`, `README.th.md`, `CHANGELOG.md`, `HANDOFF.md`, `docs/phases/{README, 3.6-video-lag-fix-and-obs-ui-redesign}.md`
- ผลตรวจจริง (`i5-12500H / 8 GB / Intel UHD / Win11 Build 26200 / libobs 33.0.3`):
  - `cargo test --workspace --offline`: **88/88 passed** (`6 DSP + 23 OBS + 8 proto + 51 Sender`, 4 ignored benches, `0` warnings)
  - `OPENED_DECODER: codec=H264 is_hardware=true`; H.264 release matrix ผ่านครบถึง **`1440p120` (`109.1 enc / 118.9 dec fps`, `drain=0`)** และ **`4K30` (`29.7 enc / 58.2 dec fps`)**; `4K60/90/120` `HW-CAPPED` บน Intel UHD; พบเครื่องไม่มี HEVC Video Extensions จึงเพิ่ม `hevc_decode_supported()` auto-negotiation + fallback `hevc → h264` HW
  - `verify_obs_ui.py`: `node --check OK`, `0 blur`, `0 emoji`, `0 JS errors`, `0 overflow` (`1040×720` 5 แท็บ + `720×700`)
  - `scripts/build.ps1` + Inno Setup 6.7.3: **0 warnings**, 72 notices, `libobs 33.0.3` `[PulseLune] v3.4.0` **PASS**
- ข้อจำกัด: ยังต้องติดตั้ง `PulseLune-Studio-3.4.0-Setup.exe` ด้วยสิทธิ์ **UAC Admin** ทั้งสองเครื่อง (OBS เดิมยังโหลด `v3.2.0`), ทดสอบจริง 2 เครื่องตาม `docs/two-pc-checklist.md`, และทดสอบ HEVC บนเครื่องที่มี HEVC Extensions / การ์ดจอแยก
- วิธีคืนค่า: ย้อน git tag กลับไปที่ `v3.3.0` (`78e76b7`)
- ขั้นต่อไป: commit + annotated tag `v3.4.0` + push `main`/`v3.4.0` + publish GitHub Release `v3.4.0`

## 2026-12-25 · 3.6 (`v3.4.1`) · แก้โลโก้หน้าต่าง OBS, ลบแถบเลื่อนขวา/ล่าง และแก้ตัวติดตั้ง `PulseLune.iss` · released (`5cb1283`)
- คำขอ: โลโก้หน้าต่างปลั๊กอิน OBS ยังไม่เป็นโลโก้แอพ, นำแถบเลื่อนด้านขวาและด้านล่างออก, ตัว setup กดเลือกแล้วแสดงข้อมูลไม่ตรงและไม่สามารถเปิด OBS ได้
- สาเหตุจริง: (1) `tools_ui.html`/`tools_panel.rs` ไม่มี `/favicon.ico`, `<link rel="icon">`, `--user-data-dir` และ `WM_SETICON`; (2) `tools_ui.html` ขาด `color-scheme: dark`, ใช้ `100vh/100vw` และไม่ได้ซ่อน scrollbar chrome; (3) `installer/PulseLune.iss` เรียก `WizardSelectComponents('streaming')` โดยไม่ยกเลิก `gaming` (`!gaming`) และเปิด `obs64.exe` โดยไม่มี `WorkingDir` / `runasoriginaluser`
- ไฟล์ที่เปลี่ยน: `pulselink-obs/src/{tools_panel.rs, tools_ui.html}`, `installer/PulseLune.iss`, `assets/banner.svg`, `assets/screenshots/obs-plugin-{video,audio}.png`, `design-system/pulselune-studio/MASTER.md`, 4 `Cargo.toml`, `README.md`, `README.th.md`, `CHANGELOG.md`, `HANDOFF.md`
- ผลตรวจจริง: `cargo test` **88/88 (0 warnings)**, `scripts/build.ps1` + Inno Setup 6.7.3 **0 warnings**, `libobs 33.0.3` `[PulseLune] v3.4.1` **PASS**, Release ID `497091304` (6 assets)
- วิธีคืนค่า: ย้อน git tag กลับไปที่ `v3.4.0` (`a6d2fba`)

## 2026-12-25 · 3.6 (`v3.4.2`) · ปรับตัวติดตั้ง `PulseLune.iss` เป็น RadioButton + Live Summary + `UsePreviousSetupType=no` · released (`0922e87`, มีบั๊ก `{app}` ใน `UpdateRoleSummary`)
- คำขอ: ผู้ใช้แจ้งหลังรัน `v3.4.1` ตอน 15:09 ว่า *"ทำไมกดติ้กว่าเครื่องเล่นเกมมันติดตั้งตัวสตรีมให้ งงมาก"*
- หลักฐานที่ตรวจพบจริงบนเครื่อง: Registry บันทึก `Setup Type=streaming`, `Selected Components=streaming`, `Deselected Components=gaming`, `pulselune-obs.dll` อัปเดตเป็น `v3.4.1` (`5e61ed72...`), `PulseLune-Sender.exe` ยังเป็น `v3.4.0` (`976f1ff4...`) ค้างจาก 09:34 และ Firewall มีเฉพาะกฎฝั่ง `streaming`
- สาเหตุ UX/โค้ด: `InitializeWizard` ตั้ง `SelectedRole := 'streaming'` เบื้องหลังเมื่อพบ OBS โดยไม่มี Radio/Checkmark บน `bsCommandLink` (กด `ต่อไป` จึงลง `streaming` ทันที), ไม่ได้ปิด `UsePreviousSetupType`, และไฟล์เก่า/ไฟล์ร่วมใน `Program Files\PulseLune Studio` ทำให้ดูเหมือนลงปนกัน
- ไฟล์ที่เปลี่ยน: `installer/PulseLune.iss`, 4 `Cargo.toml`, `Cargo.lock`, `assets/banner.svg`, `design-system/pulselune-studio/MASTER.md`, `README.md`, `README.th.md`, `CHANGELOG.md`, `HANDOFF.md`, `docs/phases/3.6-video-lag-fix-and-obs-ui-redesign.md`
- ผลตรวจจริง: `cargo test` **88/88 (0 warnings)**, `scripts/build.ps1` **0 warnings**, `libobs 33.0.3` `[PulseLune] v3.4.2` **PASS**, Release ID `497101906` — **พบ runtime bug หลังปล่อย:** ผู้ใช้รัน `Setup.exe` แล้วเจอ `ExpandConstant('{app}')` ก่อน initialized ใน `UpdateRoleSummary`
- วิธีคืนค่า: ย้อน git tag กลับไปที่ `v3.4.1` (`5cb1283`)

## 2026-12-25 · 3.6 (`v3.4.3`) · Hotfix แก้ `Runtime error: expand "app" constant before it was initialized` ใน `PulseLune.iss` · released (`8659641`, พบ UI overlap)
- สาเหตุ: `UpdateRoleSummary` ถูกเรียกใน `InitializeWizard` และเรียก `ExpandConstant('{app}\PulseLune-Sender.exe')` ซึ่งยังไม่ถูก init ในช่วงนั้น
- แก้ไข: เพิ่ม `CurrentAppDir` (ใช้ `WizardForm.DirEdit.Text` หรือ `{autopf}\PulseLune Studio`) แทน `{app}` ทุกจุดใน `[Code]` และกระชับระยะห่างแนวตั้งใน `RolePage`
- ผลตรวจจริง: `EXIT_CODE=0`, `cargo test` **88/88**, Release ID `497106449` — **พบ UI bug จากภาพจริงของผู้ใช้:** `SummaryLabel` สูงคงที่ `ScaleY(50)` โดน `AdvCheck` ทับบรรทัดที่ 2–3 และคำว่า `"ต่อไป"` ไม่ตรงปุ่ม `"ถัดไป"`
- วิธีคืนค่า: ย้อน git tag กลับไปที่ `v3.4.2` (`0922e87`)

## 2026-12-25 · 3.6 (`v3.4.4`) · แก้เลย์เอาต์ทับซ้อน, ข้อความล้นขอบ และ `"ต่อไป" → "ถัดไป"` + ตรวจภาพจริง 7/7 ภาพ · tested visually / releasing
- แก้ไข: เพิ่ม `TBevel` divider, `EstimateWrappedLines` + `SetWrappedText` (`AutoSize=False`, `LineH=ScaleY(16)`, `MaxChars=90–94`), `RelayoutRolePage`, ตัดบรรทัด `SummaryWillBoth` & `Leftover*Note` ด้วย `%n`, แก้ `"ต่อไป" → "ถัดไป"`, ตั้ง `NextStepsPage.MsgLabel.SetBounds(...)`
- ผลตรวจภาพจริง (`capture_inno_v344.py`, DPI-aware `780×599`, รวมกรณีเตือนไฟล์เก่า 4 บรรทัดเต็ม): `th_stream_leftover` / `th_gaming_leftover` / `en_stream_leftover` (`advB=352 / surfH=388`), `th_both` (`advB=331 / surfH=388`), `inno_th_ready_gaming`, `inno_th_next_gaming`, `inno_en_ready_stream` — **ครบ 7/7 ภาพ ไร้การทับซ้อนและล้นขอบ**
- วิธีคืนค่า: ย้อน git tag กลับไปที่ `v3.4.3` (`8659641`)

## 2026-12-25 · 3.7 (`v3.4.5`) · แก้ปัญหาการเชื่อมต่อ Gaming PC ↔ OBS PC ทั้งระบบ (Firewall Public/Reachability/Auth/Skew/Diagnostics) · tested locally (รอติดตั้ง Admin + ทดสอบ 2 เครื่องจริง)
- คำขอ: ผู้ใช้แจ้งเชื่อมต่อไม่เห็นได้ (`LAPTOP-CHSJKHPJ · 192.168.1.41` ขึ้น `เลือกแล้ว` สีเขียวแต่ `ยังติดต่อไม่ได้` สีเหลืองตลอดเวลา) และให้เพิ่มขั้นตอนการทำงานจาก 6 เป็น 12 ขั้นตอนพร้อมเร่งแก้ไข
- สาเหตุที่ตรวจพบจริง: (1) เครื่องสตรีม `192.168.1.41` ตั้งเครือข่าย `true_home5G_0df 5` เป็น **`Public`** แต่กฎ Firewall `v3.4.4` เปิดเฉพาะ **`profile=private`** (ยืนยันสดด้วย `GET /api/net/health`: `any_public=True, has_public_rule=False, firewall_risk=True`) และตอน 15:51 `192.168.1.39:48280` ไม่ตอบ TCP/Ping; (2) `ui/index.html` อ่าน `state.companion?.obs_connected` ซึ่งไม่มีใน `/api/state`; (3) `screen.rs::peer_authorized` ไม่ตรงกับ `server.rs::obs_stream_authorized` ในโหมด `auto` (`HTTP 403` เงียบ), `serve_slot_ex` ขาด keepalive/same-peer takeover (`409`), ภาพนิ่ง >1.8 s หลุด TCP fallback ผิดพลาด; (4) `control_bridge` clock skew >15 s ไม่มี `server_time_ms`, `obs_bridge` เลือกเฉพาะ DNS แรก, `handle_obs_status` ทิ้ง error เมื่อ `!paired`; (5) `ensure_sender_discovery` ดักพอร์ตสุ่ม, ขาด `SIO_UDP_CONNRESET`, `manual_ip` ไม่อัปเดต `DISCOVERED_SENDER_IP`, `probe_tcp_studio` นับ `403` เป็น `OK`, Moonlight duplicate check กลับขั้ว (`Stereo=0`, `Disabled=3`), `tools_panel.rs` single-threaded
- ไฟล์ที่เปลี่ยน: `pulselink-proto/src/lib.rs`, `pulselink-studio/src/{companion,obs_bridge,encoder,config,audio,screen,server}.rs`, `pulselink-obs/src/{control_bridge,telemetry,lib,tools_panel,tools_ui.html}`, `ui/{index.html,l10n.js}`, 4 `Cargo.toml`, `installer/PulseLune.iss`, `docs/phases/3.7-connection-reliability-and-firewall-fix.md`, `docs/phases/README.md`, `HANDOFF.md`
- ผลตรวจจริง: JS/l10n **PASS** (`138` keys, `0` dups), `cargo test --workspace --offline` **88/88 (`0` warnings)**, `scripts/build.ps1` + Inno Setup 6.7.3 **`0` warnings** (`dist/PulseLune-Studio-3.4.5-Setup.exe` sha256 `0cf243901f25ef8264c737f4c74b8592eaf05f929237043edcc719e230c590ee`), `libobs 33.0.3` **`[PulseLune] v3.4.5` PASS**, Live Loopback E2E **`PASS` (`CLEAN_QUIT_RC=0`, `NET_HEALTH any_public=True firewall_risk=True`, `PREFLIGHT_NET score=100 bridge_tcp_ok=True`)**
- ข้อจำกัดและขั้นถัดไป: ยังไม่ทดสอบเชื่อม 2 เครื่องจริงหลังติดตั้ง `v3.4.5` (ต้องปิด OBS แล้วรัน Setup `v3.4.5` แบบ UAC Admin ทั้งสองเครื่อง), ยังมี `pulselink-obs.dll (v2.1.3)` โหลดคู่บนเครื่องสตรีม, `DEFAULT_WEB_PORT` คง `48280` เพื่อ backward compat
- วิธีคืนค่า: ย้อน git กลับไปยัง `3bf69de` (`v3.4.4`)

## 2026-12-25 · 3.8 (`v3.4.6`) · ลดความหน่วงวิดีโอจาก 1–2 วินาทีลงระดับ Moonlight · tested locally / releasing
- คำขอ: ผู้ใช้แจ้งหลังเชื่อมได้จริงแล้วว่าภาพแชร์จอใน OBS ดีเลย์ 1–2 วินาที ขณะที่ `moonlight-obs` ไม่มีดีเลย์เลย
- การแก้ไขหลัก: (1) `pulselink-obs/src/lib.rs`: เรียก `obs_source_set_async_unbuffered(source, true)`, หยุด `last_ts_ns += 1 ms` ratchet, ลด UDP `SO_RCVBUF 4 MB → 1 MB`, drain UDP ครบทุก datagram พร้อม `skip_copy` P-frame กลางคิว & jump ไป keyframe ล่าสุด, single-drop PLI (`220 ms` cooldown) + `dec.flush()`; (2) `video_decoder.rs`: `CODECAPI_AVLowLatencyMode`, drain Async MFT ครบทุก `METransformHaveOutput`, `12 ms` deadline, `flush()` re-send `START_OF_STREAM`, sync `drain_outputs` cap `32`; (3) `h264_mf.rs`: ตั้ง `ICodecAPI` ก่อน+หลัง `SetOutputType`/`SetInputType`, `Main` profile, `GOP <= 60`, `QualityVsSpeed=0`, `need_input_tokens <= 1`, queue extra output ไม่ทิ้ง event, `poll_output` บน `zc_timeout`; (4) `screen.rs`: UDP `SO_SNDBUF 256 KB`, TCP `write_timeout 150 ms`, Wi-Fi bitrate cap (`~10–12 Mbps @ 1080p60`), `obs_on_wifi` sync เริ่มต้น, fallback ถูกต้อง, `80 ms` retry; (5) `pulselink-proto`: in-flight `6 → 4`
- ผลวัดจริง (`--release`, Intel UHD): `1080p60` Enc `3.21 ms` (−57%) + Dec `6.56 ms` (`145.1 fps`) = **`9.77 ms`**, `1440p60` Enc `3.74 ms` (−71%) + Dec `9.74 ms`, `4K30` Enc `5.59 ms` (−74%) + Dec `19.68 ms`, 16/16 H.264 decode **`errs=0, drain_dropped=0, is_hw=true`**, `cargo test` **88/88 (`0` warnings)**, `scripts/build.ps1` **`0` warnings**, `libobs 33.0.3` **`[PulseLune] v3.4.6` PASS**
- ข้อจำกัด: `4K60+` บน Intel UHD ชน `12 ms` deadline (`emitted` ลดลง), ยังรอทดสอบจริง 2 เครื่องหลังติดตั้ง `v3.4.6` (แนะนำปิด `moonlight-obs` ระหว่างเทียบเพื่อไม่ให้แย่งแบนด์วิดท์ Wi-Fi)
- วิธีคืนค่า: ย้อน git กลับไปยัง `b273c24` (`v3.4.5`)

## 2026-12-25 · 3.9 (`v3.5.0`) · ตรวจสอบและแก้ไขจุดดีเลย์ทั้งระบบทุกสายสัญญาณ (Screen, Game Audio, Mic, Camera, WLAN/qWave) · tested locally / releasing
- คำขอ: `/goal เพิ่มเอเจน ตรวจสอบ หา จุดดีเลย์ และทำการแก้ไขทั้งหมด ทั้งแบบแชร์จอ และ เสียง ไมค์ กล้อง เอาแบบละเอียด ต้องไร้ดีเลย์ ต้องสมบูรณ์แบบ และดีกว่าเวอร์ชั่นก่อน แบบ 100เท่า`
- ไฟล์ใหม่/ที่เปลี่ยน: `pulselink-proto/src/{win_rt.rs,lib.rs}`, `pulselink-dsp/src/lib.rs`, `pulselink-studio/src/{config,h264_mf,screen,audio,camera,server,obs_bridge}.rs`, `pulselink-obs/src/{d3d11_zerocopy.rs,screen_zerocopy.rs,video_decoder,lib,telemetry,control_bridge,tools_panel}.rs`, `ui/index.html`, 4 `Cargo.toml`, `Cargo.lock`, `installer/PulseLune.iss`, `docs/phases/3.9-all-pipeline-ultra-zero-latency.md`, `docs/phases/README.md`, `HANDOFF.md`
- ผลตรวจจริง: แก้ครบ 14 จุดจาก Regression & Safety Audit + แก้ 3 บั๊กจริงจาก benchmark/E2E (`Drop` `END_OF_STREAM` QSV hang, `if produced` + single `CopyResource` 2×–8× Intel UHD regression, `run_mic_engine` `sleep(120 ms)` standby RTT `120.861 → 0.155 ms`); `cargo test --workspace --offline` **94/94 (`0` warnings)**; JS/`l10n.js` **PASS**; `scripts/build.ps1` + Inno Setup 6.7.3 **`0` warnings**; `libobs 33.0.3` **`[PulseLune] v3.5.0` PASS (4/4)**; `32/32` Encode Matrix `0` hangs (`h264_1080p60 58.3 fps`, `1440p60 58.0 fps / 5.30 ms`, `hevc_1080p120 113.1 fps / 2.94 ms`); `16/16` H.264 Decode Matrix **`is_hw=true, errs=0, drain_dropped=0`** (`1080p60 5.86 ms / 150.9 fps`, `1440p60 9.16 ms / 93.4 fps`); `UDP FEC 32/32 ok:true`; Live E2E `VERSION=3.5.0`, `CONFIG_FRAME_MS=5`, `game=0.520 ms`, `mic=0.155 ms`, `preflight 3/3 loss=0.0%`, `IDLE_5S=0.0781% CPU / 27.14 MB RAM`, `CLEAN_QUIT_RC=0`
- SHA-256: Setup `0a8a402a0ac427642351c30b76ffc72299be22bf9e41b6610e3c0cfaf01c29ca`, Source `2a8d321e51950171d90208df724c3f1d170dcd2509d539669b9a54918328747d`, Sender `749de5f60b5c07a30213417f652a1d5c6a992bb443658a4a0d21c851630690a5`, OBS DLL `99a0da9a8c0e1185a82055bb544bae02ccd4b950e194ae675653c9f3161983ec`, Notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- ข้อจำกัด: ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`) พร้อมไมค์/กล้องจริงหลังติดตั้ง Admin ทั้งสองเครื่อง, `config.rs::save_to` ยังถือ lock ระหว่าง `fsync`, ไม่มี Microsoft HEVC Video Extensions บนเครื่องพัฒนา, ไบนารียัง unsigned
- วิธีคืนค่า: ย้อน git กลับไปยัง `b580049` (`v3.4.6`)

## 2026-12-25 · 3.10 (`v4.0.0`) · แก้เสียงไม่เข้า + หลอดเสียง/เฟดเดอร์เรียลไทม์แบบ PulseLink + Noise Gate ลากสด + ปรับ UX/UI ตั้งค่าง่าย · tested locally / releasing
- คำขอ: `"เปิดโปรแกรมเปืดเสียงแล้ว เสียงไม่เข้า และอยากให้การปรับหลอดการโชว์หลอด เหมือนของตัว ลิ้งปกติ อันนี้มันไม่ได็โชว์เรียลไทม์มีกระตุกช้าๆไปนิด ปรับไมค์แบบ ให้ถึงขั้น เสียงถึงจะออก ก็ปรับยากมากๆ เพิ่มเอเจน ในการตั้งค่าเข้าไป ปรับแต่ง ยูไอ กับ ยูเอ็ก เพิ่มอีกหลายๆจุด ยังตั้งค่ายาก V4.0"`
- ไฟล์ที่เปลี่ยน: `components/pulselink/crates/{pulselink-proto,pulselink-dsp,pulselink-studio,pulselink-obs}/Cargo.toml`, `pulselink-dsp/src/lib.rs`, `pulselink-studio/src/{config,main,audio,server}.rs`, `pulselink-obs/src/tools_ui.html`, `components/pulselink/ui/{index.html,glass.css,l10n.js}`, `installer/PulseLune.iss`, `docs/phases/{README,3.10-audio-fix-realtime-meters-and-ux}.md`, `HANDOFF.md`
- ผลตรวจจริง (`i5-12500H / 16 threads / Win11 Build 26200 / libobs 33.0.3`):
  - Static UI: `node --check` PASS (`index.html`, `deck.html`, `tools_ui.html`), `L10N_KEYS=191 UNIQUE=191 DUPS=[]`, `INDEX_IDS=371 UNIQUE=371 DUPS=[]`, `ZERO_BLUR_OK`, `ZERO_EMOJI_OK`
  - `cargo test --workspace --offline`: **95/95 passed** (`8 DSP + 23 OBS + 12 proto + 52 Sender`, 4 ignored benches, **`0` warnings**); แก้ `Host: 127.0.0.1:{addr.port()}` ใน `api_meters_and_live_mic_and_unlock_privacy`
  - `scripts/build.ps1` + Inno Setup `6.7.3`: **`0` warnings**
  - `python scripts/test-obs.py`: `libobs 33.0.3` **`[PulseLune] v4.0.0`** 4/4 OK, `Clean shutdown`
  - Live Loopback E2E (isolated `LOCALAPPDATA`, `127.0.0.1:48280`): `STATE_VERSION=4.0.0`, `FRAME_MS=5`, `GET /api/meters` `110 B` (`avg=0.492 ms / max=0.686 ms` warm 20× keep-alive), `POST /api/mic_meter` `fl=256/0`, `POST /api/mic/live` (`thr=-31.5, gain=4.0`, preserves `voice_preset=broadcast`), `POST /api/audio/unlock_privacy` (`fl=128`, `private_new_apps=false`, `testgame.exe → game`), **5 s idle `0.0000% CPU / 25.21 MB RAM`**, **`CLEAN_QUIT_RC=0`**; UDP `PLKH(0xFE) -> PLKP` ตอบครบ `48300..48304` (`48300` `9.1–9.8 ms` หลัง init; `48302` `290–500 ms` เมื่อยังไม่เลือกไมค์เพราะ `sleep(500 ms)` retry backoff)
  - Headless Edge CDP: **`0` JS errors / `0` overflow** ครบ 7/7 ภาพ (`1280×800`, `1024×768`, `390×844`)
- SHA-256: Setup `a75a8a8cb6e7d5983e808c31c970430f156c93f05f2ac5a816bde17bdef48a1f`, Source `500e4e992d8419a249bc4748e7623aa50011cffa74d3d49f86917dcfd4a572a5`, Sender `5f2a12ca3ecf1ff083cde7685ac88e5e4e3c907bea51618f6431165c66687670`, OBS DLL `966752c11b517169b94a98270a451c59886c3574524d2afb46a7836eca81bca0`, Notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- ข้อจำกัด: ยังรอทดสอบจริง 2 เครื่อง (`192.168.1.39 ↔ 192.168.1.41`) พร้อมไมค์/กล้องจริงหลังติดตั้ง Admin ทั้งสองเครื่อง, `run_mic_loop` เมื่อยังไม่เลือกไมค์ (`mic_device_id == ""`) จะ sleep `500 ms` ต่อรอบ retry ทำให้ `PLKH` บน `48302` ช้าระหว่างยังไม่มีไมค์, ไบนารียัง unsigned
- วิธีคืนค่า: ย้อน git กลับไปยัง `b221e22` (`v3.5.0`)
- ขั้นต่อไป: commit + annotated tag `v4.0.0` + push `main`/`v4.0.0` + publish GitHub Release `v4.0.0` (6 assets) แล้วทดสอบจริง 2 เครื่อง (พร้อมปลดล็อก `private_new_apps` / เลือกไมค์ / เปลี่ยน PTT บน `settings.json` ของเครื่องจริง)

## 2026-12-25 · 3.11 (`v4.0.0` Docs/Visual/SEO) · อัปเกรด `README.md`, `README.th.md`, ภาพหน้าจอชี้จุดเด่น EN/TH และ SEO · completed / releasing
- คำขอ (`/grill-me`): อัปเกรด `README.md` ใหม่ เพิ่ม SEO แก้ไขรูปภาพให้เห็นรายละเอียดโปรแกรมมากขึ้น และทำให้น่าอ่าน/อ่านง่าย (เลือกครบชุด EN+TH, ภาพใหญ่มีป้ายชี้จุดเด่น, แยกชุดภาพ EN/TH, Landing Page + `<details>`, SEO ครบทุกกลุ่มค้นหา, commit/push `main` + อัปเดต GitHub About/20 Topics/Release notes)
- ไฟล์ที่เปลี่ยน: `assets/{banner.svg,social-preview.png}`, `assets/screenshots/*.png` (13 EN), `assets/screenshots/th/*.png` (13 TH), `README.md`, `README.th.md`, `CHANGELOG.md`, `docs/phases/{README,3.11-readme-visual-showcase-and-seo}.md`, `HANDOFF.md`
- ผลตรวจจริง: ตรวจภาพจริง `banner.svg`, `social-preview.png` (`1280×640`), และชุดภาพ EN/TH (`read_file`); `CHECKED_LOCAL_IMGS=28 CHECKED_LOCAL_LINKS=15 ERRORS=0 ALL_DOCS_VALIDATED_OK`; ไม่แก้ไขซอร์ส Rust หรือ repo ข้างเคียง
- ข้อจำกัด: ภาพหน้าจอใช้ `simulated live telemetry` เพื่อแสดงสถานะ `LIVE` และหลอด VU ชัดเจน (ระบุแจ้งไว้ใต้หัวข้อ Feature Walkthrough)
- วิธีคืนค่า: `git revert HEAD` (ไม่กระทบไบนารี `v4.0.0`)

## 2026-12-25 · 3.12 (`v4.0.0` hotfix) · แก้ปุ่มดูตัวอย่างหน้าจอ (จอดำ) / พิกัด Privacy Mask & Crop / ตัวอย่างกล้องค้าง · tested locally
- คำขอ: `พวกส่วนที่กดตัวอย่าง แสดงหน้าจอ มันกดใช้ไม่ได้จริงนะ ทำการหาสาเหตุและแก้ไขด้วย`
- สาเหตุจริง: `Capture::frame()` ไม่ข้าม DXGI wake รอบแรก (`LastPresentTime == 0 && AccumulatedFrames == 0`) และไม่มี GDI fallback ทำให้ได้ภาพดำ `(0,0,0)` `9,747 B`; UI canvas บันทึกพิกัด `960 px` ลงพิกัดจอจริง `1920 px+` ตรง ๆ, ส่ง `region` ซ้อนตอน preview, ใช้ค่าเก่าแทนฟอร์ม และ `loadDisplays()` ไม่เรียก `renderStatus(state)`; `serve_mjpeg_preview()` ตอบ `200` ค้างเมื่อปิดกล้องหรือไม่มีเว็บแคม
- ไฟล์ที่เปลี่ยน: `components/pulselink/crates/pulselink-studio/src/screen.rs`, `components/pulselink/crates/pulselink-studio/src/server.rs`, `components/pulselink/ui/index.html`, `components/pulselink/ui/l10n.js`, `dist/stage/sender/PulseLune-Sender.exe`, `docs/phases/{README,3.12-screen-camera-preview-fix}.md`, `HANDOFF.md`, `docs/PROGRESS.md`
- ผลตรวจจริง: `node` syntax/IDs/l10n PASS (`371/371` IDs, `557/557` l10n keys, `0` dups/blur/emoji); `cargo test --workspace --offline` **98/98 (`0` warnings)**; `cargo build --release --locked -p pulselink-studio` **`0` warnings**; Live API E2E (`1_DISPLAY` `53,382 B` `dxgi` `uniq64x40=511` `160 ms`, `2_MASK` `(8,11,18)`, `3_WINDOW` `50,863 B`, `4_PANIC_BLOCK` `500`, `5_CAM_DISABLED` `409` `12 ms`, `6_CAM_NO_HW` ปิดใน `1911 ms`, `CLEAN_QUIT_RC=0`); Headless Edge CDP PASS (`WIZARD_STEP2`, `SCREEN_TAB` `startDisabled=false` `maxVal=255`, `REGION_MODE`, `WINDOW_MODE`, `JS_ERRORS: []`)
- ข้อจำกัด: ไม่มีเว็บแคมจริงในเครื่องนี้, ยังไม่ rebuild Setup installer / bump version / release ใหม่, รอทดสอบ 2 เครื่องจริง
- วิธีคืนค่า: `git checkout -- components/pulselink/crates/pulselink-studio/src/screen.rs components/pulselink/crates/pulselink-studio/src/server.rs components/pulselink/ui/index.html components/pulselink/ui/l10n.js`
- ขั้นต่อไป: หากผู้ใช้ต้องการแพ็กเป็นตัวติดตั้ง `Setup.exe` ใหม่ หรือทดสอบ 2 เครื่องจริง ให้ดำเนินการตามขั้นตอน release ในรอบถัดไป

## 2026-12-28 · 3.13 · เริ่ม stream smoothness audit และสัมภาษณ์ · planned
- ผู้ใช้ขอเพิ่มเอเจนตรวจ screen/mic delay, preview, PulseLink overlap และภาระเกม; ใช้ grilling + karpathy/low-resource; ส่งเอเจน read-only 3 ด้าน
- ผู้ใช้ตกลงเกมลื่นก่อน 1080p60 และ adaptive ลด bitrate ก่อนความละเอียดพร้อมปุ่มปิด/รักษาค่าตั้งเดิม
- เปลี่ยน paths: docs/phases/3.13-stream-smoothness-audit.md, docs/phases/README.md, HANDOFF.md, docs/PROGRESS.md; ไม่แตะ upstream originals หรือ runtime ในรอบสำรวจ
- ตรวจ source/docs/scripts และ git status: งาน 3.12 มีการแก้ค้างอยู่ก่อนเริ่ม เก็บไว้; source findings ต้อง regression ก่อนยืนยันจริง
- คำสั่ง hardware Get-CimInstance Win32_Processor/Win32_VideoController/Win32_OperatingSystem ล้มเหลว access unavailable; Environment.OSVersion=26200.0, ProcessorCount=16 ไม่ยืนยันรุ่น CPU/GPU/driver
- ไม่รัน cargo/benchmark/live capture เพราะยังอยู่ขั้นสัมภาษณ์ ไม่อ้างว่าบั๊กแก้หรือสองเครื่องผ่าน; rollback เฉพาะเอกสาร 3.13 ขั้นต่อไปรวม findings และตกลง acceptance/แผนก่อนแก้ runtime

### 2026-12-28 · 3.13 · checkpoint ผลตรวจ 3 เอเจน
- พบ HTTP 48280 ชน PulseLink และ main.rs เปิด UI แม้ bind ล้มเหลวจาก source; settings/mutex/UDP/source IDs แยกแล้ว ไม่ได้ reproduce runtime
- Build/stage Sender hash ตรงกัน f1601ce862fb5ea810140c99e9096faa308cd66d02dbe3b769a4544541dc7391 แต่ SHA256SUMS.txt เก่าและ Setup ก่อน hotfix; ยังไม่แพ็กใหม่
- พบจุดทดสอบ audio ring cap/return drain/RT callback/resample และ encoder queue/OBS fallback; ยังไม่แก้และไม่มีผล performance ใหม่
- ตรวจ Get-Process ไม่พบ Pulse/OBS ขณะตรวจ ไม่ยืนยันสองเครื่อง; ดูหลักฐาน/ข้อจำกัดในเฟส 3.13 ขั้นต่อไปตกลง coexistence, bitrate semantics, เกณฑ์ตรวจรับ แล้วจึงแก้ runtime

## 2026-12-28 · 3.13 · shared understanding ยืนยันแล้ว / implementation เริ่ม
- ผู้ใช้ตอบใช่ทั้งหมด Q3–Q5; เริ่มแก้ coexistence/queues/fallback/adaptive พร้อม regression และ package ใหม่หลัง checks; รายละเอียดในเฟส 3.13 ยังไม่อ้างผ่าน two-PC
- docs paths: HANDOFF.md, docs/phases/README.md, docs/phases/3.13-stream-smoothness-audit.md, docs/PROGRESS.md; rollback รักษางาน 3.12 ด้วย snapshot ก่อนแก้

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

## 2026-12-28 · 3.13 · ส่งมอบ local hotfix 4.0.1 · implemented / tested locally / unreleased
- เปลี่ยน source ตามรายการในเฟส 3.13: coexistence/identity/schema migration, audio/video queues, OBS fallback/Return, adaptive ceiling และ updater Sender/OBS; รวม hotfix preview 3.12 ที่ค้างอยู่ ไม่แตะ upstream originals หรือ user settings/OBS scenes
- Rust 135 passed (DSP8/OBS35/proto12/Sender80), 0 failed, ignored4, 0 warnings; actual synthetic atomic rollback ผ่าน; release + Inno6.7.3 build/package ผ่าน
- libobs33.0.3 โหลด v4.0.1 ผ่าน4/4และClean shutdown; live binary preview display/region/window และ Headless Edge Wizard/Screen + persistence/migration/port conflict ผ่าน, JS errors[]
- Bench H2641080p60 encode90/90 58.5fps p95=6.53ms; HWdecode89/90 startupbuffer1, errs0/drain0,86fps p95=17.23ms; FEC32/32 ไม่ใช่ end-to-end หรือ sustained15นาที
- Idleก่อน/หลัง5s CPU0.0774→0.1550%ofmachine, WS24.30→21.38MiB, private4.88→5.01MiB, processwritebytes0ทั้งคู่; ไม่อ้างCPUลดลงหรือผลเกมจากsampleสั้น
- เครื่องเกมออนไลน์ยัง4.0.0/frame10ms, UDPdiag15/15; WinRM/SMBปิด ยังไม่deploy4.0.1หรือวัดgamep99/video p95/A-Vจริง
- Live update check current4.0.1/latest4.0.0→up_to_dateถูกต้อง ยังไม่publish4.0.1/ไม่ทดสอบactualUAC/installedupdate; ต้องติดตั้งlocalpatchทั้งสองฝั่งก่อนตรวจสองเครื่อง
- Artifact paths: dist/PulseLune-Studio-4.0.1-Setup.exe, source.zip, dist/stage/SHA256SUMS.txt พร้อมSender/plugin/notices; ขั้นตอนส่งมอบคือแพ็กเอกสารฉบับสุดท้ายและตรวจ hash/zip consistency ให้ตรงกัน
- Rollback: snapshot dist/backups/phase-3.13-start มีงาน3.12รวมอยู่ คืนเฉพาะไฟล์และsettingsbackupที่ตรงรุ่น ไม่gitcheckoutทับงานค้าง; ไม่มีcommit/tag/push/release

## 2026-12-28 · 3.14 · แก้อาการ FPS ตัน ~30 FPS ใน v4.0.1 · planned
- คำขอ: `/goal` แก้อาการส่ง FPS มากสุดแค่ ~30 FPS ใน `v4.0.1` ให้ถึง 60/90/120 FPS อย่างเสถียร
- หลักฐานสด (`192.168.1.41` OBS 33.0.3 ↔ `192.168.1.39:48380` v4.0.1 wifi): Wi-Fi RX `70–100.31 Mbps` (`7,194–10,164 UDP pkt/s`), `obs64` CPU `181.3%–193.7%`, GPU VideoDecode `15.3%` — ชี้ชัดว่า Sender หลุดจาก HW H.264/HEVC ลงไปส่ง CPU JPEG
- สาเหตุ: `h264_mf.rs` (`submission_result` ฆ่า encoder ทันทีเมื่อ timeout 12–16 ms, `need_input_tokens` clamp `.min(1)`, รอ output เต็มคาบเฟรม), `screen.rs` (bitrate setter failure reopen storm, กลืน `Err` แล้วบังคับ `need_jpeg = true`, HEVC fail ไม่ตกไป H.264, pacing ไม่จำกัด budget), `video_decoder.rs` (`need_input_tokens` clamp `.min(2)` และไม่ break ตอน priming)
- Backup snapshot 9 ไฟล์อยู่ที่ `dist/backups/phase-3.14-start/` · ไม่แตะ original projects / running `obs64.exe` / installed plugins / user settings
- ขั้นต่อไป: แก้ `h264_mf.rs`, `screen.rs`, `video_decoder.rs`, bump `4.0.2`, รัน tests + `1080p30/60/90/120` bench + build/package + OBS smoke + live E2E + idle check

## 2026-12-28 · 3.14 · แก้อาการ FPS ตัน ~30 FPS (`v4.0.2`) · implemented + tested locally / unreleased
- แก้ `h264_mf.rs` (`MAX_INPUT_TOKENS=8`, `MAX_CONSECUTIVE_UNFED=4`, `classify_submission`, `should_exit_submit_wait` แก้ early-exit บน token ช่วง steady-state ที่จับได้จาก bench รอบแรก, cold-start `120 ms`, `wait_us(250)`), `screen.rs` (`HW_FALLBACK_REASON`, `is_capture_device_error`, `select_hw_codec`, `update_encoder_bitrate` cooldown 4s, `d3d_bound==false` → sysmem HW H.264, `need_jpeg = hw_disabled || want_codec.is_none()`, deadline-based UDP pacing `<= frame_dur / 3`), `video_decoder.rs` (`MAX_DECODER_INPUT_TOKENS=8`, `decoder_should_break_on_no_events`), และ `scripts/test-stream-smoothness.py` (อ่าน version จาก `Cargo.toml`)
- Bump `4.0.1 → 4.0.2` ครบทุก crate + `Cargo.lock` + `installer/PulseLune.iss`
- `cargo test --workspace --offline --locked`: **140 passed** (`DSP 8 / OBS 36 / proto 12 / Sender 84`), `0 failed`, `4 ignored`, `0 warnings` (`dist/validation/phase-3.14-cargo-tests.txt`)
- `bench-video-matrix.py --filter h264_1920x1080` (ขณะ `obs64.exe` รันแชร์ Intel UHD): FEC `32/32 ok:true` · `1080p30` `30.2 fps (90/90)` `PASS` · `1080p60` `54.8 fps (86/90, p50 4.45 ms)` / Dec HW `149.3 fps` `PASS` · `1080p90` `80.5 fps (115/120, p50 6.07 ms)` / Dec HW `126.6 fps` `HW-CAPPED`/PASS · `1080p120` `89.0 fps (113/120, p50 7.07 ms)` / Dec HW `142.9 fps` `HW-CAPPED`/PASS (`errs=0, drain=0` ทุกโหมด)
- Build `scripts/build.ps1` + Inno Setup `6.7.3`: `BUILD_RC=0` (`5.828 s`, `0 warnings`) · `libobs 33.0.3` `test-obs.py`: `OBS_SMOKE_RC=0` (`v4.0.2`, 4/4 sources, `Clean shutdown`) · `test-stream-smoothness.py --preview --ui --check-update`: `LIVE_E2E_RC=0` (`js_errors=[]`, display/region/window DXGI, update check `up_to_date` v4.0.2/v4.0.0) · `measure-idle.py` 5.03 s: `0.0583% CPU`, `21.27 MiB WS`, `4.87 MiB private`, `0 writes`
- Artifacts: `dist/PulseLune-Studio-4.0.2-Setup.exe` (`8cd3b97b6ed792fb392c2990ab45e5c010baabeb3827e3b6dbf6f82e626f916f`), `dist/stage/SHA256SUMS.txt` · Rollback: `dist/backups/phase-3.14-start/`
- ขั้นต่อไป: ปิด OBS และติดตั้ง `4.0.2` ทั้งเครื่องเกม/เครื่องสตรีม ปิด `Moonlight Source` ซ้ำซ้อนบน Wi-Fi แล้วตรวจสองเครื่องจริง 15 นาที · ยังไม่ commit/tag/push/release

## 2026-12-28 · 3.15 · แก้ NVENC/RTX 3060 fallback ลง CPU JPEG (`v4.0.3`) · planned
- หลักฐานจากภาพผู้ใช้: เครื่องเกม `192.168.1.39` ใช้ `NVIDIA GeForce RTX 3060`, `H.264:OK · HEVC:OK` (แต่ `benchmarked=false`), เครือข่าย `95/100 · RTT 5.5 ms · Loss 0.0%`, ตั้ง `ลื่นสุด (1080p·120fps)` แต่ส่ง `JPEG · 25.4–25.7 fps · 38.3–43.3 Mbps` · OBS `192.168.1.41` รับ `JPEG SW CPU 20.7 fps / 17.74 ms / PLI=0 / Drop=0`
- สาเหตุ: `h264_mf.rs::open_with_device` `break` หลัง MFT ตัวแรกที่รับ D3D manager และไม่มี fallback negotiation (`minimal` media type / `GetInputAvailableType` / `SYNCMFT` / `d3d11=false`) + `probe_and_benchmark_h264` ส่ง CPU memory เข้า D3D11-bound MFT; UI ซ่อน `hw_fallback_reason` และ `probe_error`, FPS ทศนิยมยาว, `tools_ui.html` แสดงป้ายเขียว `ลื่น` ผิดพลาด
- Backup snapshot 11 ไฟล์อยู่ที่ `dist/backups/phase-3.15-start/` · ถัดไปแก้ `h264_mf.rs`, `ui/index.html`, `tools_ui.html`, bump `4.0.3` และตรวจรับครบชุด

## 2026-12-28 · 3.15 · แก้ NVENC/RTX 3060 fallback ลง CPU JPEG (`v4.0.3`) · implemented + tested locally / unreleased
- แก้ `h264_mf.rs` (เพิ่ม `SYNCMFT`, multi-candidate Pass 1 `d3d11=true` / Pass 2 `d3d11=false`, fresh MFT activation ต่อ config, minimal media type + `GetInputAvailableType` NV12 fallback, เก็บ 3 error แรก, `probe_and_benchmark_h264` ทดสอบ D3D11 zero-copy texture ก่อน), `ui/index.html` (`#hwFallbackNote`, `FAIL(<probe_error>)` / `DETECTED`, `.toFixed(1)` FPS, `v4.0.1 → v4.0.3`), `tools_ui.html` (แก้ `paceBadge` สีแดง `ช้า (SW)` เมื่อเป็น JPEG / `!is_hw_decoder` / `< 28 fps`)
- Bump `4.0.2 → 4.0.3` ครบทุก crate + `Cargo.lock` + `installer/PulseLune.iss`
- ตรวจจริง: JS `node --check` PASS · `cargo test --workspace --offline` / `--locked --no-run`: **140 passed** (`DSP 8 / OBS 36 / proto 12 / Sender 84`), `0 failed`, `4 ignored`, `0 warnings` (`dist/validation/phase-3.15-cargo-tests.txt`) · `hw_h264_probe_runs_without_panic`: `openable=true, ms=Some(0.1), bytes=Some(202), err=None`
- `bench-video-matrix.py --filter h264_1920x1080` (ขณะ `obs64.exe` PID `5000` รันแชร์ Intel UHD, `3D 53–60%, VideoProcessing 9–22%, VideoDecode 6–13%, CPU 41%`): FEC `32/32 ok:true`, Decode HW `4/4 is_hw:true, errs=0, drain=0`, `1080p30` `31.0 fps PASS`, `1080p60` `39.1 fps` (Dec `103.9 fps`), `1080p90` `38.2 fps` (Dec `53.7 fps`), `1080p120` `35.2 fps` (Dec `39.7 fps`) — ต่ำกว่ารอบ `v4.0.2` เพราะ GPU contention สด
- Build `scripts/build.ps1` + Inno Setup `6.7.3`: `BUILD_RC=0` (`0 warnings`, `17.766 s`, `72` notices) · `libobs 33.0.3` `test-obs.py`: `OBS_SMOKE_RC=0` (`v4.0.3`, 4/4, `Clean shutdown`) · `test-stream-smoothness.py --preview --ui --check-update`: `LIVE_E2E_RC=0` (`js_errors=[]`, `up_to_date` v4.0.3/v4.0.0) · `measure-idle.py` 5.03 s: `0.3105% CPU`, `21.48 MiB WS`, `5.07 MiB private`, `0 writes`
- Artifacts: `dist/PulseLune-Studio-4.0.3-Setup.exe` (`98e57ced38e45bd58d8f5fd15ae9c5851d935b6a102c186d77dba43ed406a2ce`), `dist/stage/SHA256SUMS.txt` · Rollback: `dist/backups/phase-3.15-start/`
- ขั้นต่อไป: ปิด OBS แล้วติดตั้ง `4.0.3` ทั้งเครื่องเกม (`192.168.1.39`, RTX 3060) และเครื่องสตรีม (`192.168.1.41`); หากยังตก JPEG ให้คัดลอก `HW Fallback:` และ `H.264:FAIL(...)` ส่งกลับมา · ยังไม่ทดสอบ RTX 3060 จริงและยังไม่ commit/tag/push/release

## 2026-12-28 · 3.16 · Async HW Pipeline, Wi-Fi Bitrate & RX Queue Tuning (`v4.0.4`) · planned
- ผลทดสอบจากผู้ใช้บน `v4.0.3`: ดีขึ้น (หลุดจาก CPU JPEG `38–43 Mbps` เข้า `custom_draw zero-copy` ได้แล้ว) แต่ยังค้าง `40–50 fps` และ `< 5 Mbps` เมื่อเทียบกับ Moonlight (`1080p60 HEVC 15 Mbps`)
- สาเหตุ: double-wait (`AcquireNextFrame` + `post_feed_out_wait 8..28 ms`), `any_wifi` bitrate ต่ำ (`8.8 Mbps` 1080p60 HEVC / `4.4 Mbps` หลัง ABR) + `vbv` เล็ก + recovery ช้า, และ RX queue overflow threshold `3`
- Backup snapshot 10 ไฟล์อยู่ที่ `dist/backups/phase-3.16-start/` · ถัดไปแก้ `h264_mf.rs`, `screen.rs`, `screen_zerocopy.rs`, bump `4.0.4` และตรวจรับครบชุด

## 2026-12-28 · 3.16 · Async HW Pipeline, Wi-Fi Bitrate & RX Queue (`v4.0.4`) · implemented + tested locally / superseded by 3.17
- JS `node --check` PASS · `cargo test --offline` / `--locked --no-run`: **140 passed** (`DSP 8 / OBS 36 / proto 12 / Sender 84`), `0 failed`, `4 ignored`, `0 warnings`
- `scripts/build.ps1` + Inno Setup `6.7.3`: `BUILD_RC=0` (`0 warnings`, `15.859 s`), `dist/PulseLune-Studio-4.0.4-Setup.exe` (`0a32fd1279c517149636028306e25062bfd17bedba421803cb11cf33ee8ca8c6`)
- `test-obs.py`: `OBS_SMOKE_RC=0` (`v4.0.4`, 4/4, `Clean shutdown`) · `test-stream-smoothness.py --preview --ui --check-update`: `LIVE_E2E_RC=0` (`js_errors=[]`, `up_to_date` v4.0.4/v4.0.0) · `measure-idle.py` 5.03 s: `0.2719% CPU / 21.5 MiB WS / 5.14 MiB private / 0 writes`

## 2026-12-28 · 3.17 · Port Moonlight `GpuJitterFifo` + Query Fence + Blt Throttle (`v4.0.5`) · planned
- คำขอผู้ใช้: ตรวจโค้ดจริงของ Moonlight (`moonlight-obs-main` + GitHub Sunshine/moonlight-common-c) และนำเทคนิคแก้กระตุกมาปรับใช้
- พบช่องว่างจริง 4 จุดเทียบกับ `moonlight-obs-main/src/obs/moonlight-source.cpp`, `d3d11-zerocopy.cpp`, `video-decoder.cpp`
- Backup snapshot 9 ไฟล์อยู่ที่ `dist/backups/phase-3.17-start/`

## 2026-12-28 · 3.17 · Port Moonlight `GpuJitterFifo` + Query Fence + Blt Throttle (`v4.0.5`) · implemented + tested locally / unreleased
- แก้ `d3d11_zerocopy.rs` (`ZeroCopyFrame`, `last_crop` cache, `pending_frames` harvest, `D3D11_QUERY_EVENT` prime `flags=0` + 64 spins + bounded `DONOTFLUSH` poll `250..2000 us`, คืน `Deferred` กันเฟรมครึ่งใบ) และ `screen_zerocopy.rs` (`GpuJitterFifo` 60-sample p95 / slew `+0.5/-0.2 ms` / `2–20 ms` / 6-slot ring / monotonic `origin` / reserve ทุก slot, redundant `VideoProcessorBlt` throttle สำหรับ `>= 90 fps`, RX queue threshold `6`, 2 unit tests)
- Bump `4.0.4 → 4.0.5` (`Cargo.toml`×4, `Cargo.lock`, `PulseLune.iss`, `ui/index.html`)
- ตรวจจริง: JS `node --check` PASS · `cargo test --offline` / `--locked --no-run`: **142 passed** (`DSP 8 / OBS 38 / proto 12 / Sender 84`), `0 failed`, `4 ignored`, `0 warnings`
- `scripts/build.ps1` + Inno Setup `6.7.3`: `BUILD_RC=0` (`0 warnings`, `13.297 s`, `72` notices) · `libobs 33.0.3` `test-obs.py`: `OBS_SMOKE_RC=0` (`v4.0.5`, 4/4, `Clean shutdown`) · `test-stream-smoothness.py --preview --ui --check-update`: `LIVE_E2E_RC=0` (`js_errors=[]`, `up_to_date` v4.0.5/v4.0.0) · `measure-idle.py` 5.03 s: `0.1942% CPU / 21.52 MiB WS / 5.08 MiB private / 0 writes`
- Artifacts: `dist/PulseLune-Studio-4.0.5-Setup.exe` (`6e0850c05c03344c5ff56277df7c708435208ce0da1962b45e16597e832897ee`), `dist/stage/SHA256SUMS.txt` · Rollback: `dist/backups/phase-3.17-start/`
- ขั้นต่อไป: ปิด OBS และติดตั้ง `4.0.5` ทั้งสองเครื่อง ซ่อน `Moonlight Source` ซ้ำซ้อนบน Wi-Fi แล้วทดสอบ FPS/Bitrate/ความลื่นจริง · ยังไม่ commit/tag/push/release
2026-12-29 [3.18](phases/3.18-frame-pacing.md) เริ่มจาก 4.0.5 พบ OBS encode skip 89% และ API เครื่องเกม timeout ตรวจ cadence และ benchmark ต่อ
2026-12-29 เฟส 3.18 เพิ่มตรวจ Twitch แบบ offline ตามคำขอ ใช้ OBS portable แยกและภาพจำลองเทียบ QSV TU4 1706x960 กับ TU7 1080p60, ปิด rescale ซ้ำ ตรวจ log skip และ output ไม่ไลฟ์ ไม่อ่านคีย์ โปรไฟล์จริงยังเดิม
2026-12-29 3.18 scripts/test-obs-qsv.py ครั้งแรก ffmpeg ไม่มี lavfi จึงเปลี่ยนเป็นส่งภาพลายเคลื่อนไหว rawvideo ผ่าน pipe และตรวจไฟล์จริง
2026-12-29 3.18 portable ขาด core aja ทำให้ไม่โหลด rtmp_common จึงทดสอบด้วย core ครบ แยก config. matrix Intel UHD 1080p 60 ได้ 58.1 และ 120 ได้ 96.4 HW-CAPPED. เปิด Twitch Apex 2:50 ได้ ภาพตัวอย่างไม่พอวัด fps
2026-12-29 3.18 OBS portable TU4 บันทึกจบ 592/1409 skip 42% render lag 2.4% แต่ปิดหน้าต่างซ่อน timeout จึงเลิกใช้ minimize. แก้ไฟล์ UI ด้วย UTF8 หลัง cp874 อ่านไม่ได้. แก้ screen.rs pacing/โหมด Wi-Fi/UDP และ OBS lib.rs + screen_zerocopy.rs เทียบ interval จริงตาม upstream ทดสอบ build 4.0.6 ต่อ
2026-12-29 3.18 ผู้ใช้อนุญาตปรับโปรไฟล์จริงเมื่อผ่านและสำรองเฉพาะค่าเดิม. TU7 มีงาน compile ซ้อนและ OBS สำเนาค้าง 1080p skip 94.9% 720p 24.9% ใช้สรุป A/B ไม่ได้ ปิดสำเนาเก่าหลังบันทึกแล้ว เตรียมเทียบซ้ำไม่มี build และเพิ่ม x264 หาก QSV ยังไม่ผ่าน. ยังไม่แก้โปรไฟล์จริง
2026-12-29 3.18 cargo test --manifest-path components/pulselink/Cargo.toml --workspace --offline --locked ผ่าน 144 (8/39/12/85) ข้าม 4 รวม cadence และ OBS interval. dist/validation/phase-3.18-tests.txt. ขั้นต่อไปตรวจ hash, smoke และเปรียบเทียบไฟล์ OBS ตามจำนวนภาพเคลื่อนไหวจริงและ log. เตรียมสำรองเฉพาะค่า OutputCX/CY, RescaleFilter/Res และ encoder หากผ่าน
2026-12-29 3.18 scripts/build.ps1 + Inno 6.7.3 ผ่าน 4.0.6 release build 88 s, SHA256 ทั้ง 5 รายการและ sidecar ตรง, zip testzip ผ่าน, JS syntax ผ่าน. setup ca11903dfbfb4cd69a97e4f62db6591753691beef53b3d60c1610643b82fbe7b. ยังไม่ติดตั้ง ไม่เผยแพร่. รอ OBS A/B, smoke. ย้อนโปรแกรมด้วย installer 4.0.5
2026-12-29 3.18 รอบแยกงาน scripts/test-obs-qsv.py baseline fast cpu 720 ใน dist/validation/phase-3.18-final-obs.txt. TU4 skip 1.4%, x264 57.4%, TU7 1080p/720p ไม่มี log skip หรือ render lag และวัดภาพเปลี่ยน 59.96 ทั้งคู่ (ffmpeg crop 96x16 เว้นหัวท้าย 60 เฟรม) phase-3.18-motion.txt. เลือก TU7 1080p60 ไม่ rescale ซ้ำ ใช้สิทธิ์ที่ผู้ใช้อนุญาต สำรอง dist/backups/phase-3.18-obs/original.json ก่อนปรับโปรไฟล์จริง
2026-12-29 เฟส 3.18 · 4.0.6 ทดสอบในเครื่องแล้ว ยังไม่ release หรือติดตั้ง. ปรับ OBS จริง basic.ini OutputCX/CY 1920/1080 RescaleFilter 0 RescaleRes 1920x1080 และ streamEncoder.json TU7 คง CBR 6000 keyint 2 B0 อ่านกลับผ่าน. ย้อนโดยปิด OBS คืนเฉพาะ video และ streamEncoder ตาม dist/backups/phase-3.18-obs/original.json. python scripts/test-obs.py 4/4 clean shutdown และ python scripts/test-stream-smoothness.py --preview --ui ผ่าน 3 แหล่ง js_errors ว่าง idle 3s 0.1301% CPU WS 33.51 MiB. เก็บ log และ mkv ใน dist/validation/obs-qa-yj978uht ลบเฉพาะสำเนา bin/core/data. ผลจำลอง 24s ไม่ยืนยัน Twitch หรือสองเครื่อง ต้องติดตั้ง 4.0.6 ทั้งคู่ ทดสอบ 1080p60 15 นาทีแยก Moonlight และ PulseLune แล้วตรวจ OBS Stats, เน็ต, เกม p99 และ A/V. source.zip เป็น snapshot ตอน build ก่อนบันทึกผลสุดท้าย
2026-12-29 3.18 ผู้ใช้ขอ push main และเผยแพร่ GitHub Release v4.0.6 พร้อมผลประมาณทุกขนาด. origin/main ตรง 9963920, ล่าสุด v4.0.5 ไม่มีแท็กชน. แผนตรวจ zip กับ source, SHA256 6 assets และ latest ผ่าน API ป้องกันไฟล์ผิดรุ่น ไม่แนบข้อมูลผู้ใช้. เริ่ม scripts/bench-video-matrix.py ทุกขนาด แยกจากผลสองเครื่อง. ถ้า release ผิดให้หยุดเผยแพร่และใช้ v4.0.5 ระหว่างแก้
2026-12-29 3.18 push main 6a5c930 ผ่าน เตรียม GitHub Release พร้อมตรวจ SHA256 ก่อน publish. runtime ใน zip ตรงกับ commit ต่างเฉพาะ Markdown ที่บันทึกผลภายหลัง
2026-12-29 เผยแพร่ [v4.0.6](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.0.6) แล้ว Git tag 6a5c930 ตรง main ณ เวลาที่ปล่อย. assets 6 ไฟล์ digest GitHub ตรง SHA256 ทุกไฟล์. latest สาธารณะครั้งแรกยังเห็น 4.0.5 ตรวจซ้ำแบบไม่ใช้ cache และแบบยืนยันบัญชีเป็น 4.0.6. ยังไม่ได้ทดสอบติดตั้งสองเครื่องหรือไลฟ์จริง. รอผล benchmark ทุกขนาด
2026-12-29 เริ่ม 3.19 บันทึกวิเคราะห์ฝั่งเกมตามคำขอและเตรียมปล่อย 4.0.7 หลังทดสอบ ดู docs/phases/3.19-sender-diagnostics.md
2026-12-29 เฟส 3.19 เพิ่มปุ่มส่งออก Logs ที่ตั้งค่า ต้องอ่านได้เฉพาะ loopback รวมไฟล์เก่าและใหม่เป็น JSONL ทดสอบดาวน์โหลดจริงและป้องกันไม่ให้อ่าน path อื่น. 3.18 แยก benchmark สำเร็จครบ 32 ชุด Intel UHD บันทึก dist/validation/phase-3.18-bounded.jsonl
2026-12-29 3.19 implemented บันทึกและส่งออกจาก components/pulselink/crates/pulselink-studio/src/{main,screen,server,video_log}.rs และ ui/index.html รุ่นใน manifests/lock/installer ตรง 4.0.7. cargo test --workspace --offline --locked ผ่าน 146 ข้าม 4 รวมหมุนไฟล์รวมสองรุ่นและ timing. scripts/test-stream-smoothness.py กับ test-studio-ui.mjs เพิ่ม --ui --logs. รอทดสอบจริงก่อนปล่อย
2026-12-29 3.19 build ผ่าน libobs 4/4 แต่ Edge Runtime.evaluate timeout 10s ที่ scripts/test-studio-ui.mjs. ยังไม่ปล่อย เพิ่มตำแหน่งตรวจและขยาย timeout ของ runner เป็น 25s เพื่อระบุสาเหตุ
2026-12-29 3.19 ผ่านในเครื่อง 4.0.7 · cargo 146 ผ่าน ข้าม 4, Inno 6.7.3, python scripts/test-obs.py 4/4 clean shutdown, python scripts/test-stream-smoothness.py --preview --ui --logs --check-update ซ้ำผ่าน Edge ดาวน์โหลด JSONL จาก loopback จริง 4026 packets 4 samples ไม่พบ IP หรือ token ใน fixture. ครั้งแรก timeout ไม่ยืนยันสาเหตุ. หลังทดสอบ idle 3.014s CPU 0% WS 162.5MiB รวมผลเปิด encoder แล้ว ไม่เทียบกับ idle เริ่มใหม่. หลักฐาน dist/validation/phase-3.19-{tests,build,smoke,live2}.txt. ยังไม่ยืนยันสองเครื่อง/ไลฟ์จริง. ย้อนด้วย 4.0.6. ขั้นต่อไปตรวจ Release และเก็บไฟล์จากเกมจริง
2026-12-29 เผยแพร่ [v4.0.7](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.0.7) แล้วที่ 58f5154 ตรวจ GitHub SHA256 ทั้ง 6 ไฟล์ตรงและ tag ตรง. Setup b21eb9259dd222c2cc901ae86391a11d47c29485465ecd2b2a1dcafc3f2b0627. หลังปล่อยทันที Sender เห็น 4.0.6 ชั่วคราว ต่อมา API latest เห็น 4.0.7 และทดสอบ Sender 4.0.6 จาก Release ที่ยืนยัน hash ในโปรไฟล์แยกได้ state available 4.0.7 (dist/validation/phase-3.19-from406.txt). ไม่ติดตั้งจริง. ขั้นต่อไปเล่นเกม 1080p60 สองเครื่องและส่งออก Logs พร้อม OBS Stats ช่วงมีอาการ. ย้อนด้วย v4.0.6
2026-12-29 3.20 แก้ปัญหาจาก logs 4.0.7 region 1916x1080 H264 gpu_path false 51/51 samples, 60→26.6 และ 120→28.9 fps. OBS เดิม 4.0.5 Moonlight CPU BGRA overflow ซ้อน. เป้าหมาย 4.0.8 เพิ่มความสำเร็จ D3D11 และปรับ fallback ทดสอบ 1916/1920, log สาเหตุ, ลดการเปิดซ้อน, ตรวจ cargo/build/OBS/loopback และตรวจสองเครื่องเมื่อเข้าถึงได้. เสี่ยง DPB/ภาพเพี้ยนหรือการตั้งค่าหาย ห้ามข้าม privacy. ย้อนด้วย 4.0.7 และสำรองก่อนปรับ OBS. ตรวจ setup 4.0.7 hash ตรง handoff
2026-12-29 เฟส 3.20 เพิ่มแก้คลิกขวาออกจากถาดแล้วหน้าต่างยังค้างและเปิดใหม่หลังอัปเดต. ตรวจเฉพาะ UI ของแอป ห้ามปิด browser อื่น. ตรวจ process หลัง quit และทดสอบ helper. พบ installed plugin ProgramData hash รุ่น 4.0.5 เครื่องเกม API timeout. เป้าทดสอบใช้ loopback และสำรองไฟล์จริงก่อนปรับ
2026-12-29 3.20 v4.0.8 implemented + verified locally: D3D11 LUID match + 16-px align retry + `ReturnSurface` tracked sample + `d3d_fallback`/`d3d_aligned16` diagnostics + `UdpSendWorker` (cap=4) + async strided sysmem fallback + UI version reload & `/api/ui/lifecycle` SSE + Sender `-WindowStyle Normal` relaunch + OBS auto-check on Tools open / topbar & overview update UI / `obs64.exe` Normal relaunch + `moonlight_video_risk`. `cargo test --workspace --offline --locked` 154/0/4 (0 warnings); `1916x1080` D3D11 crop `d3d_bound=true`; `build.ps1` + Inno `6.7.3` PASS (`68d2ad0c541b880005f8ac8c004d13b96167074b59fa053e9cfd8aa2170ab5e4`); `test-obs.py` 4/4 (`v4.0.8`); `test-stream-smoothness.py --preview --ui --logs --check-update` PASS (`gpu_path=true, js_errors=[]`); SSE quit `EXIT_RC=0`. Backup `4.0.5` DLL at `dist/backups/phase-3.20-obs-plugin/pulselune-obs.dll`; ProgramData overwrite blocked by non-elevated shell (`UnauthorizedAccessException`). Pending RTX 3060 two-PC verification after `v4.0.8` update.
2026-12-29 3.20 Local OBS plugin updated to v4.0.8 via UAC (`EXIT_CODE=0`), SHA-256 verified `7eb37c8c9a39222159d961a5f1c0da8f822b1f5a3a2319617c9e56bb3d1e4aef` (`C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll`). Backup of 4.0.5 remains at `dist/backups/phase-3.20-obs-plugin/pulselune-obs.dll`.

## 2026-12-29 — เฟส 3.21 (`v4.0.9`): Direct NVENC D3D11 Zero-Copy & Stable FPS
- **หลักฐานจาก RTX 3060 (`v4.0.8`, 111 samples):** `mft0` และ `mft1` ถูก Windows Media Foundation GRL บล็อก (`0xC00D715F MF_E_GRL_VERSION_TOO_LOW`) แม้ที่ `1280×720@60` ทำให้ตกไป `mft2` (`aw0`, `0x80004001 E_NOTIMPL`, `gpu_path: false`) และ `1916×1080@120` แกว่ง `9.7–66.8 FPS` (`enc_avg 21.38 ms`, `max 231.2 ms`)
- **สิ่งที่แก้ไข:**
  - เพิ่ม `components/pulselink/crates/pulselink-studio/src/nvenc.rs` (dynamic load `nvEncodeAPI64.dll` เฉพาะ NVIDIA `VendorId == 0x10DE`, ไม่ผ่าน MF/GRL, ใช้ `GpuColorConverter` เดิม, ABI verify ผ่าน `gcc` จาก official `nvEncodeAPI.h n12.0.16.0`, `PRESET_P1` + `ULTRA_LOW_LATENCY` + `CBR` + `0 B-frames` + `repeatSPSPPS` + zero-reopen `nvEncReconfigureEncoder`)
  - ปรับ `h264_mf.rs`: try Direct NVENC ก่อน MF, ข้าม `IMFActivate` ที่ `ActivateObject` พังไปแล้ว, เพิ่ม vendor tag (`nv`/`intel`/`amd`/`ms`/`other`), `backend_name()`, `nvenc_failure_code()`
  - ปรับ `screen.rs`: ขยาย `can_direct_hw` ให้รับ cropped `Region`/`Window` ข้าม RAM copy 8.3 MB, เพิ่ม event `nvenc_fallback` และฟิลด์ `"encoder_backend"` ใน `sample` JSONL
  - Bump version `4.0.8 → 4.0.9` ทั้ง 4 `Cargo.toml`, `Cargo.lock`, `installer/PulseLune.iss`, `ui/index.html`
- **ผลตรวจ (i5-12500H / Intel UHD / Win11 26200 / libobs 33.0.3):**
  - JS `node` syntax check: `index.html` & `tools_ui.html` PASS
  - `cargo test --workspace --offline --locked --quiet`: **154 passed, 0 failed, 4 ignored, 0 warnings**
  - `scripts/build.ps1` + Inno Setup `6.7.3`: **0 warnings (`11.016 s`)** (`Setup` SHA-256 `5a0c92b8f2b38221c39ee1ea8732c3bff9d5ffda3e4c50beefe2540f1c165d91`)
  - `test-obs.py`: **4/4 PASS** (`v4.0.9`, `Clean shutdown`)
  - `test-stream-smoothness.py --preview --ui --logs --check-update`: **PASS** (`encoder_backend="mf_d3d11"`, `gpu_path=true`, `js_errors=[]`, `idle 0.0325% CPU`)
- **ข้อจำกัด / ขั้นต่อไป:** เครื่องพัฒนาไม่มี RTX 3060 จึงยังไม่ยืนยัน `nvenc_d3d11` บนฮาร์ดแวร์จริง — รอติดตั้ง `v4.0.9` บนทั้งสองเครื่องแล้วตรวจ `"encoder_backend": "nvenc_d3d11"` และกราฟ FPS 60/120 จริง. Rollback: `v4.0.8`
- **2026-12-29 (UAC install `v4.0.9` OBS plugin):** สำรอง `4.0.8` (`dist/backups/phase-3.21-obs-plugin/pulselune-obs.dll`), ติดตั้ง `4.0.9` ไปที่ `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` (`EXIT_CODE=0`, `MATCH=True`, SHA-256 `d036e157038998169e8e6f129bac81e66dd3caf7c40314afc83ac9292a3055f9`).
- **2026-12-29 (ผลจริง RTX 3060 `v4.0.9`):** **Direct NVENC D3D11 zero-copy ทำงานสำเร็จรอบแรก** (`encoder_backend: "nvenc_d3d11"`, `gpu_path: true`, `fault/drop/retry = 0`). `1916×1080@60`: **`59.7/59.9/60.6 fps`, `enc 1.93 ms`, `pli 0`**. `1916×1080@120`: **`59.9/78.5/110.4 fps`, `enc 1.86 ms`**, พบคอขวดจริงคือ `dxgi_timeout=1,716` + `cursor_only=604` (`cap+to ≈ 119` เกม/จอป้อนไม่ถึง 120 เฟรมใหม่จริง) และภาพ OBS ฝั่งสตรีมหลังจบ log พบ Wi-Fi PLI/FEC storm (`FEC 173`, `PLI 47`, `Decode 35.80 ms`).

## 2026-12-29 — เฟส 3.22 (`v4.0.10`): Anti-Stall Wi-Fi, Periodic Freeze Fix & Smart PLI Backoff
- แก้ `win_rt.rs` (`WlanStreamingGuard` ปิด/คืน `background_scan_enabled = 2`), `nvenc.rs` (`vbvBufferSize` 1.5 เฟรม), `screen.rs` (Wi-Fi cap `18 Mbps`, ABR `0.80/0.45/+0.05@6`, dynamic keyframe pacing `75%`, PLI cooldown `500/250 ms`, accurate `over_budget`), `screen_zerocopy.rs` + `lib.rs` (exponential PLI backoff `350→1200 / 220→880 ms`, Wi-Fi `stale_limit 320 ms`, ลบ duplicate PLI spam).
- ผลตรวจ (i5-12500H / Intel UHD / Win11 26200 / libobs 33.0.3): `cargo test --workspace --offline --locked --quiet` **154 passed, 0 failed, 4 ignored, 0 warnings**, Inno `6.7.3` `7.250 s`, `test-obs.py` **4/4 `v4.0.10`**, `test-stream-smoothness.py` **PASS** (`gpu_path=true, js_errors=[], idle 0.0324% CPU`).
- Rollback: `v4.0.9`. รอทดสอบจริงสองเครื่อง 10–15 นาที.
- **2026-12-29 (UAC install `v4.0.10` OBS plugin):** สำรอง `4.0.9` (`dist/backups/phase-3.22-obs-plugin/pulselune-obs.dll`), ติดตั้ง `4.0.10` ไปที่ `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` (`EXIT_CODE=0`, `MATCH=True`, SHA-256 `c6ef147f39e299da55cd1eb8205109fa270fc5e607fc5163d97ef55f246dbd70`).

## 2026-12-29 — เฟส 3.23 (`v4.0.11`): GPU Zero-Copy Mouse Cursor Compositor
- เพิ่ม `components/pulselink/crates/pulselink-studio/src/cursor.rs` (DXGI `GetFramePointerShape` ครบ `MONOCHROME`/`COLOR`/`MASKED_COLOR`, `GpuCursorRenderer` HLSL quad ผ่าน `d3dcompiler_47.dll`, CPU blend fallback).
- เชื่อมเข้า `h264_mf.rs`, `nvenc.rs`, `screen.rs` (รวม cache `last_gpu_tex` ให้เมาส์ขยับลื่นแม้เดสก์ท็อปนิ่ง).
- ผลตรวจ (i5-12500H / Intel UHD / Win11 26200 / libobs 33.0.3): `cargo test --workspace --offline --locked --quiet` **157 passed, 0 failed, 4 ignored, 0 warnings** (รวม real GPU blend test), Inno `6.7.3` `3.735 s`, `test-obs.py` **4/4 `v4.0.11`**, `test-stream-smoothness.py` **PASS** (`packets=2648, gpu_path=true, js_errors=[], idle 0.0% CPU`).
- Rollback: `v4.0.10`.

## 2026-12-29 — เฟส 3.24 (`v4.0.12`): OBS FPS Sync & Misleading Badge Fix
- `screen_zerocopy.rs`: เปลี่ยน `skip_output` จาก `!q.items.is_empty()` → `q.items.len() >= 3` กันตัดเฟรมทิ้งเมื่อ Wi-Fi packet bunching 1–2 เฟรม
- `tools_ui.html`: ป้าย `ช้า (SW)` เฉพาะเมื่อ `JPEG` หรือ `!is_hw_decoder` (ใช้ `FPS ต่ำ` บน `HW GPU` ที่ `fps < 28`), ล้าง `Failed to fetch` อัตโนมัติบน `#statusLine` เมื่อ `/api/state` กลับมาปกติ
- ผลตรวจ: JS OK, `pulselink-obs` **41 passed, 0 failed, 1 ignored, 0 warnings**, Inno `6.7.3` `3.422 s`, `test-obs.py` **4/4 `v4.0.12`**.
- Rollback: `v4.0.11`.
- **2026-12-29 (UAC install `v4.0.12` OBS plugin):** สำรอง `4.0.10` (`dist/backups/phase-3.24-obs-plugin/pulselune-obs.dll`), ติดตั้ง `4.0.12` ไปที่ `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` (`EXIT_CODE=0`, `MATCH=True`, SHA-256 `95a03167501553de8ed4a35a61683f8d7b942ea8c499718fc343e27b15313e66`).


## 2026-12-29 · 3.25 · PulseLune Deck 4 แท็บ + Visual Editor 3 คอลัมน์ + Launcher & Stream Chat (`v4.1.0`) · implemented / tested ในเครื่อง
- คำขอผู้ใช้ (`/grill-me` 5 ข้อ): 4 แท็บมือถือ (`PulseLune` | `มิกเซอร์` | `แอป` | `แชท` + `BRB`), Editor 3 คอลัมน์สไตล์ UR-DECK ใน Studio, เปิดโปรแกรม/โฟลเดอร์/URL/System Macro เลือกปลายทาง `Sender`/`OBS`/`Both` แบบ PC-owned allowlist, แท็บแชทสตรีมหลายช่อง (Twitch/YouTube/Kick + ปุ่มเปิดแท็บใหม่/เปิดบนคอมสตรีม), สิทธิ์ `apps` ปิดเป็นค่าเริ่มต้น
- ไฟล์ที่เปลี่ยน: `launcher.rs` (ใหม่), `main.rs`, `deck.rs`, `control_bridge.rs` (`"launch_local"`), `server.rs` (`launch_btn:`, `open_chat_pc:`, `sys:`, max 16 pages & URL validation), `ui/index.html`, `ui/glass.css`, `ui/deck.html`, 4 `Cargo.toml`s, `Cargo.lock`, `installer/PulseLune.iss`
- แก้ระหว่างทาง: แยก action นำทางโฟลเดอร์ Deck เป็น `nav_folder:` เพื่อไม่ชนกับ `folder:` เปิดโฟลเดอร์ Windows
- ผลตรวจจริง (stream PC i5-12500H / Intel UHD / Win11 Build 26200): `check_ui_v410.py` PASS (`index.html` 45, `deck.html` 30, `tools_ui.html` 10 symbols), `cargo test --workspace --offline` PASS (0 failed, 0 warnings), `scripts/build.ps1` + Inno Setup `6.7.3` PASS (`3.453 s`, 0 warnings), `test-obs.py` PASS (`libobs 33.0.3`, 4/4 `v4.1.0`, `Clean shutdown`), `test-stream-smoothness.py --preview --ui --logs --check-update` PASS (`js_errors: []`, `gpu_path: true`, `idle 0.0% CPU`)
- ข้อจำกัด: ยังไม่ได้ทดสอบมือถือจริงบน LAN และยังไม่ได้ทดสอบเปิดโปรแกรม/Twitch chat ข้าม 2 เครื่องจริง; Rollback ใช้ `v4.0.12`
- ขั้นต่อไป: commit + tag `v4.1.0` + push + publish GitHub Release และเสนออัปเดต DLL ฝั่ง OBS ในเครื่องผ่าน UAC

## 2026-12-29 · 3.25 · อัปเดตปลั๊กอิน OBS ในเครื่องเป็น `v4.1.0` ผ่าน UAC · เสร็จสมบูรณ์
- สำรอง `v4.0.12` (`95a03167501553de8ed4a35a61683f8d7b942ea8c499718fc343e27b15313e66`) ไว้ที่ `dist/backups/phase-3.25-obs-plugin/pulselune-obs.dll`
- ติดตั้ง `dist/stage/obs/pulselune-obs.dll` → `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` (`EXIT_CODE=0`, `MATCH=True`, SHA-256 `49aa433986ac0f8db2bd85a4c32668bae5d62ca6d06e4d06988d7800b2a93880`)
- หมายเหตุ: `obs64.exe` ไม่ได้รันอยู่ขณะอัปเดต · พร้อมเปิด OBS Studio ใช้งาน `v4.1.0` ได้ทันที

## 2026-12-29 · 3.26 · เร่งความเร็วและความลื่นหน้าต่างปลั๊กอิน OBS (`v4.1.1`) · implemented / tested ในเครื่อง
- ปัญหาที่แก้: `/api/state` บล็อก Qt UI thread (`inspect_obs_scene_health`), เรียก Win32 `detect_obs_link_type` ทุกรอบ, `Connection: close` + `no-store` บนฟอนต์/ไอคอน 8 ไฟล์, `WouldBlock` sleep `10 ms`, เปิด Edge ซ้ำเมื่อกดเมนูซ้ำ, DOM thrashing ใน `tools_ui.html`
- ไฟล์ที่เปลี่ยน: `telemetry.rs`, `tools_panel.rs`, `tools_ui.html`, `ui/index.html`, 4 `Cargo.toml`s, `Cargo.lock`, `installer/PulseLune.iss`
- ผลตรวจจริง: `check_ui_v410.py` PASS, `cargo test -p pulselink-obs --offline` 42 passed / 0 failed / 1 ignored / 0 warnings, `scripts/build.ps1` + Inno `6.7.3` PASS (`3.485 s`, 0 warnings)
- Rollback: ใช้ `v4.1.0`

## 2026-12-29 · 3.26 · อัปเดตปลั๊กอิน OBS ในเครื่องเป็น `v4.1.1` ผ่าน UAC · เสร็จสมบูรณ์
- สำรอง `v4.1.0` (`49aa433986ac0f8db2bd85a4c32668bae5d62ca6d06e4d06988d7800b2a93880`) ไว้ที่ `dist/backups/phase-3.26-obs-plugin/pulselune-obs.dll`
- ติดตั้ง `dist/stage/obs/pulselune-obs.dll` → `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` (`EXIT_CODE=0`, `MATCH=True`, SHA-256 `e7826932ac8b6927c390f3ad094417c3520efe5dee8a61ae0e4b580a1333f572`)
- หมายเหตุ: `obs64.exe` ไม่ได้รันอยู่ขณะอัปเดต · พร้อมเปิด OBS Studio ทดสอบความเร็วหน้าต่าง `Tools → PulseLune Settings`

## 2026-12-29 · 3.27 · แก้จอกระพริบ Alt-Tab, FPS Drop เครื่องเกม, ดีเลย์เสียง & แชท Twitch (`v4.1.2`) · implemented / tested ในเครื่อง
- แก้ `screen.rs` (`last_gpu_valid`, `last_cursor_drawn`, `should_emit_cursor_only_frame`, ข้าม `CopyResource` เมื่อซ่อนเมาส์, ผ่อน `refresh_privacy_rects` `250→500 ms`), `audio.rs` (รายงาน `IncludePid` error, ลด process loopback buffer `20→10 ms` + fallback `20 ms`, `PerAppRouted` drain สูงสุด `4` เฟรม, ผ่อน `enumerate_audio_apps` `1500→3500 ms`), `ui/index.html` (ผ่อน `/api/meters` poll `45→150 ms` overview / `45→80 ms` audio / `100→250 ms` other / `150→250 ms` lite, Twitch URL normalizer รวมลิงก์ไม่มี `https://`), `ui/deck.html` (`extractTwitchChannel`, `isTwitchHostAllowed`, `safeChatUrls`, `referrerpolicy="strict-origin-when-cross-origin"`, `#chatLanNotice` popout/PC card สำหรับ HTTP LAN).
- อาการเสียงเกม/เพลงไม่เข้าก่อนหน้านี้ผู้ใช้ยืนยันหายแล้วหลังกดอนุมัติแอปใน Strict Privacy (`กันแอปใหม่`).
- ผลตรวจจริง (stream PC i5-12500H / Intel UHD / Win11 Build 26200 / libobs 33.0.3): `check_ui_v410.py` PASS (`index.html` 45, `deck.html` 30, `tools_ui.html` 10 symbols), `TWITCH_URL_TESTS_OK`, `cargo test --workspace --offline` **161 passed, 0 failed, 4 ignored, 0 warnings**, `scripts/build.ps1` + Inno `6.7.3` PASS (`6.094 s`, 0 warnings), `test-obs.py` **4/4 `v4.1.2` `Clean shutdown`**.
- SHA-256: Setup `ca4a7c48f4fabbd5b6e6ab177d30b5980808c8d3bdbcc9fda85ff8e563433956`, Sender `a2058034cd757624447fe8b2eb3c0d84171c3e53c1875ac62f63d8de99e74bea`, OBS DLL `56ad72b12ebf401a11e85230fac4da2a64e7f8f7d41ff9d45ec21495d65590ca`.
- ข้อจำกัด: ยังไม่ยืนยันบนเครื่องเกม RTX 3060 จริงหลังอัปเดต · OBS DLL ในเครื่องยังเป็น `v4.1.1` จนกว่าผู้ใช้จะสั่งอัปเดตผ่าน UAC · Rollback: `v4.1.1`.
2026-12-29 เริ่ม 3.28 จาก 4.1.2 ที่ตรวจ binary แล้ว ดู docs/phases/3.28-stream-and-moonlight.md. เป้าหมายปุ่มหยุด Moonlight, OBS Tools หลัง restart, 120fps และเสียงช้า.
2026-12-29 3.28 implemented: Sender แจ้ง Moonlight หน้าแรกและปุ่มเฉพาะ local/paired OBS, authenticated bridge stop_moonlight กัน live/record/quit host, OBS shell lifecycle และปรับเสียงทีละ -10ms, ปรับ cadence กับเพดาน auto Wi-Fi แบบมีเงื่อนไข. เตรียมทดสอบและปรับ scene 4.1.2 หลังสำรอง เฉพาะ hidden_behavior ของ Moonlight และ jitter ของ PulseLune จาก 15 เป็น 10ms เท่าค่าเริ่มต้น. โควตาการอนุมัติครั้งก่อนทำให้คำสั่งยังไม่ได้แก้ฉากจริง.
2026-12-29 3.28 สำรอง Untitled.pre413.bak นอก repo. ตรวจครั้งแรกพบ jitter 8 จุด จึงยกเลิกก่อนเขียนแล้วแยก 4 PulseLink ออก ตรวจ JSON หลังแก้เฉพาะ 4 PulseLune jitter_ms=10 และ Moonlight hidden_behavior=1. cargo test --workspace --offline --locked ผ่าน 164 ข้าม 4 (8/43/12/101) รวม bridge guards, panel auth+close, FPS phase และ Wi-Fi Auto. หลักฐาน dist/validation/phase-3.28-tests.txt. ขั้นต่อไปตรวจ UI mock, build, libobs และการติดตั้ง

2026-12-29 3.28 build.ps1 ผ่าน Setup 9c09c4e9… libobs test-obs.py clean shutdown, test-stream-smoothness.py --preview --ui --logs ผ่าน mock ปุ่ม Moonlight, preview, persistence, export 2082 packets 3 samples บน i5-12500H UHD. ผู้ใช้ยืนยัน Latest และติดตั้ง OBS. Replace ใน ProgramData ครั้งแรก access denied ตรวจ SHA เดิม 56ad72b1… ยังครบ จะใช้สิทธิ์ admin สำรองและตรวจ DLL แล้วปล่อย GitHub. ยังไม่มีผล RTX 3060 สองเครื่อง

2026-12-29 3.28 UAC รอบแรก exit 1 ไฟล์เดิมยังตรง 4.1.2 จะส่งคำสั่งบรรทัดเดียวพร้อมรหัสแยกขั้นและตรวจ hash

2026-12-29 3.28 ติดตั้งแล้ว C:/ProgramData/obs-studio/plugins/pulselune-obs/pulselune-obs.dll SHA256 f5ad8333ec108334a34e5c66369445cdf307a164cb40835a9a386b18787496f8 ผ่าน UAC. ย้อนเมื่อ OBS ปิดด้วยไฟล์ข้างกัน pulselune-obs.dll.pre413.bak (56ad72b1…) และ Untitled.pre413.bak. test-obs.py --plugin ที่ติดตั้ง 4/4 v4.1.3 clean shutdown, node --check ทั้งสอง UI ผ่าน. เพิ่ม CHANGELOG.md. ต่อไปเผยแพร่ 6 assets ตรวจ digest และรอทดสอบสองเครื่องจริง รวมการปิด panel เมื่ออัปเดตครั้งถัดไป

2026-12-29 3.28 เผยแพร่แล้ว [v4.1.3](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.1.3) tag 4cffb01 ตรงกับ release commit. ตรวจ GitHub Latest public draft=false, 6 assets SHA256 ตรงครบ รวม source ZIP 192 ไฟล์ที่อยู่ใน git เท่านั้น. ลิงก์ภายใน 3.28 จาก HANDOFF, CHANGELOG, index ผ่าน. TCP Sender 48380 ไม่ตอบใน 2.5s จึงยังไม่ได้อัปเดตเครื่องเกมหรือวัด Twitch จริง. ต่อไปทดสอบ RTX 3060 เคลื่อนไหว 15 นาที 1080p60/120 วัด FPS และ A/V พร้อมทดสอบปิด Moonlight และอัปเดต panel จริง. ย้อนด้วย 4.1.2 และไฟล์สำรองข้างต้น


## 2026-12-29 · 3.29 · แก้ First-Run Wizard เด้งกลับขั้น 1 เมื่อกดถัดไป · implemented / tested ในเครื่อง (ยังไม่ release)
- สาเหตุ: `refresh(force=false)` ใน `components/pulselink/ui/index.html` เรียก `if(!s.config.setup_completed)showWizard(1)` ทุกครั้งที่ `force === true` ทำให้เวลาผู้ใช้กดถัดไป (ขั้น 2/3/4) หรือปรับค่าที่เพิ่ม `config_version` (`d.v`) แล้วรอบ poll `/api/meters` เรียก `refresh(true)` ตัว wizard เด้งกลับขั้น `1. เชื่อม OBS` ทันที
- แก้: เก็บ `const firstInit=!initialized;` และเรียก `showWizard(1)` เฉพาะตอนเปิดหน้าครั้งแรก (`if(firstInit&&!s.config.setup_completed)showWizard(1)`), พร้อมเพิ่ม regression check ใน `scripts/test-studio-ui.mjs` ไล่ขั้น `1 → 2 → 3 → 4 → 5` ขณะ `setup_completed: false` และยิง `refresh(true)` ตรวจว่าไม่เด้งกลับขั้น 1
- ผลตรวจจริง: `node --check` + `vm.Script` PASS (`INDEX_JS_OK`), `cargo build --release --offline --locked -p pulselink-studio` PASS (`0` warnings, `4m 33s`, SHA-256 `2f06a379a7dc2becd29155c19eddd41310e10f950182b720dfe790b03c618ba8`), `python scripts/test-stream-smoothness.py --exe components/pulselink/target/release/PulseLuneSender.exe --report dist/validation/phase-3.29-live.json --ui` PASS (`js_errors: []`, `idle 3.011s 0.0973% CPU / 32.02 MiB WS`).
- ข้อจำกัด: ยังไม่ bump version / ไม่ทับ `dist/stage/` ของ `v4.1.3` / ไม่ commit/release (ผู้ใช้ระบุ "บัคแรก" จึงรอเก็บรายการบั๊กอื่นก่อนรวมปล่อย); ไม่ได้รัน `cargo test --workspace` เพราะแก้เฉพาะ JS; ยังไม่ได้ทดสอบกับไมค์จริง HyperX SoloCast.
- ย้อนกลับ: คืนบรรทัด `refresh()` ใน `components/pulselink/ui/index.html` หรือ commit `8cfc053`. ขั้นถัดไป: รอรับบั๊กถัดไปจากผู้ใช้ หรือออก `v4.1.4` หากต้องการปล่อยเลย.

## 2026-12-29 · 3.30 · แก้ DXGI Capture Cadence 120 FPS, แยก Telemetry และตรวจ HEVC Decode · implemented / tested ในเครื่อง (ยังไม่ release)
- วินิจฉัย log จริง `v4.1.3` (`1080p120`, `nvenc_d3d11`, `gpu_path: true`, `wifi: true`, `peer_hevc: false`): ช่วงท้าย 20s วิ่ง `119.9–120.2 FPS` (`captured=120–121`, `dxgi_merged=45–46` → จอ ~165 Hz, `0` drops, `0` PLI ที่ 20–22 Mbps); ช่วง `60–62 FPS` มี `captured=61–64`, `dxgi_merged=0`, `cursor_only=0`, `dxgi_timeout=53–58`, `dxgi_wait.max=9.0–9.4 ms`, `over_budget=7–21` (false over_budget เพราะ `tick.elapsed()` รวมเวลาบล็อก `AcquireNextFrame(8)` เข้าไปด้วย).
- ตรวจสดเครื่องเกม `192.168.1.39:48380` (`v4.1.3`, `streaming: true`, `frame_ms: 10`) ↔ OBS PID `9060` (`1920x1080 @ 120/1`, `Intel Wi-Fi 6 AX201 649 Mbps`, ช่วงนิ่ง `RX=9.13 Mbps`). พิสูจน์ `peer_hevc=false`: Windows 11 เครื่องสตรีมไม่มีแพ็กเกจ `Microsoft.HEVCVideoExtension` / HEVC decoder MFT แม้มีฮาร์ดแวร์ `obs_qsv11_hevc`.
- แก้: `video_log.rs` (เพิ่ม `processing`, `enqueue_wait`, `encoded`, `sent`, `cursor_only_emitted/skipped`, `fps_detail`, `cadence_state`), `screen.rs` (`monitor_hz` จาก `EnumDisplaySettingsW`, `acquire_timeout_ms` เหลือ 2 ms headroom, `capture_deadline` คง phase ตอน idle timeout, แยก `processing` จาก `dxgi_wait` สำหรับ `over_budget`/`Pacing`, ขยายเพดาน auto Wi-Fi `>=90 fps` ถึง 4 ขั้น / 26 Mbps), `video_decoder.rs` (`hevc_decode_probe_on_adapter` ตรวจ adapter จริง + retry 30s + reason), `screen_zerocopy.rs` + `telemetry.rs` (แยก `rx_fps` กับ `decode_fps` และ `hevc_probe_reason` + log เหตุผลเมื่อ `peer_hevc=false`).
- ผลตรวจจริง: `cargo test --workspace --offline --locked` **167 passed / 0 failed / 4 ignored / 0 warnings**, release build PASS (`Sender` `0e37d1dc...`, `OBS DLL` `217d8144...`), `test-obs.py` **4/4 `Clean shutdown`**, `test-stream-smoothness.py --ui --logs` PASS (`js_errors: []`, JSONL fields ใหม่ครบ, `idle 3.003s 0.0% CPU`).
- ข้อจำกัด: ยังไม่ได้อัปเดต/restart `obs64.exe` หรือปล่อย `v4.1.4`, และยังไม่มีผลทดสอบเกมเคลื่อนไหวต่อเนื่อง 15 นาทีสองเครื่องจริง (`>=114 FPS`, `A/V <=40 ms`, `P95 <=100 ms`). ย้อนกลับที่ commit `8cfc053`.

## 2026-12-29 · 3.31 · ปล่อย `v4.1.4` & คู่มือแยกเครื่องพร้อมภาพประกอบ 20 ภาพ · tested ในเครื่อง (กำลัง publish)
- Bump `4.1.3 → 4.1.4` ครบ 4 crates, `Cargo.lock`, `installer/PulseLune.iss`, `ui/index.html`, `CHANGELOG.md`.
- แก้ race ใน `scripts/test-studio-ui.mjs` หลัง reload ให้รอ `&& displayReady` ก่อนเรียก `saveScreen()`.
- เพิ่มคู่มือไทยแยกเครื่องครบวงจร: `docs/guides/README.md`, `docs/guides/gaming-pc-setup-th.md`, `docs/guides/streaming-pc-setup-th.md` และภาพประกอบ 20 ภาพใน `docs/guides/images/` (`GUIDE_LINKS_CHECK { total: 26, broken: 0 }`).
- ผลตรวจจริง `v4.1.4`: `cargo test --workspace --offline --locked` **167 passed / 0 failed / 4 ignored / 0 warnings**, `scripts/build.ps1` + Inno `6.7.3` (`10.703 s`, `0` warnings), `test-obs.py` **4/4 `v4.1.4` `Clean shutdown`**, `test-stream-smoothness.py --ui --logs` PASS (`js_errors: []`, `packets: 981`, `samples: 3`, `idle 3.002s 0.0% CPU / 210.09 MiB WS`).
- SHA-256: Setup `383226d760b73b68c04655ccfbf716bfe05982bc89ad4a200bed477fa82324b0`, Sender `69020a17ad5e334bc81e8222cb0055fbc5512b5242de7e175233e36e4801853f`, OBS DLL `e5ff1c7592480f234b73a478e40af089ff441207d18c9ae5ac8617da7aeac4e8`.
- ข้อจำกัด: `obs64.exe` (PID 9060) ยังเปิดใช้งานอยู่ จึงไม่ฆ่าโปรเซสเพื่อแทนที่ DLL โดยไม่ขออนุญาต · ยังไม่ยืนยันเกมเคลื่อนไหวต่อเนื่อง 15 นาทีสองเครื่องจริง.
- เผยแพร่แล้ว: [v4.1.4](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.1.4) (Latest, `draft=false`, `prerelease=false`, commit/tag `4e4a1e8`) ครบ 6 assets SHA-256 ตรงกันทั้งหมด (`Setup` `383226d7...`, `source.zip` `7eae3da2...`, `Sender` `69020a17...`, `OBS DLL` `e5ff1c75...`, `NOTICES` `ec9b0a5b...`, `SHA256SUMS` `448ca1e1...`). ขั้นต่อไป: อัปเดตทั้งสองเครื่อง (ปิด OBS ก่อนแทนที่ DLL หรือใช้ปุ่มอัปเดตใน Tools Panel) และทดสอบเกมเคลื่อนไหว 15 นาที 1080p120.

## 2026-12-29 · 3.31 · อัปเดต `pulselune-obs.dll` ในเครื่องเป็น `v4.1.4` สำเร็จ
- ตรวจ OBS log ล่าสุด (`2026-12-29 15-03-03.txt`): `v4.1.3` โหลดปกติ (`2.356 ms`) และเชื่อมต่อ `48380` ได้ จากนั้น OBS ปิดตัวลงปกติที่ `15:03:57` (ไม่พบ lockfile หรือพอร์ต `48286/48287` ชน)
- สำรอง `v4.1.3` (`f5ad8333...`) → `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll.pre414.bak` และติดตั้ง `v4.1.4` (`2,931,200 B`, SHA-256 `e5ff1c7592480f234b73a478e40af089ff441207d18c9ae5ac8617da7aeac4e8`) ตรงกับ GitHub Release `v4.1.4`
- ตรวจโหลดไฟล์ที่ติดตั้งจริง: `test-obs.py --plugin "C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll"` → **4/4 `[PulseLune] v4.1.4` `Clean shutdown`**
- ขั้นต่อไป: ให้ผู้ใช้เปิด OBS ทดสอบ `Tools → PulseLune Settings` และอัปเดตเครื่องเกมเป็น `v4.1.4`

## 2026-12-29 · 3.32 · P0 Network Optimization (draft `v4.1.5`) · implemented / tested ในเครื่อง (ยังไม่ bump / ยังไม่เผยแพร่)
- วิเคราะห์ `docs/reports/PulseLune-Sender-2026-12-29T08-08-05-750Z.jsonl` พบต้นตอกระตุกบน `v4.1.4`: OBS `screen_zerocopy.rs` ล้าง `DecodeQueue` บน `expire_stale`/`take_pli` แม้ `send_pli` อยู่ใน backoff, Sender ยิง P-frame เฉลี่ย `13.3–13.8` shards (`<=20`) แบบไม่ pace ลง Wi-Fi, `pli_cd` `500 ms` ไม่ตรงกับ OBS `350 ms`, ABR ลดจาก startup PLI ทั้งที่ `drops==0`, และ `fec_k=4` เพิ่ม overhead ~`33%`
- แก้ไขครบ 10 หัวข้อใน `pulselink-proto/{lib.rs,win_rt.rs}`, `pulselink-obs/{telemetry.rs,screen_zerocopy.rs,control_bridge.rs,tools_ui.html}`, `pulselink-studio/{net_bench.rs,main.rs,screen.rs,server.rs}`, และ `ui/{index.html,l10n.js}` (ดูรายละเอียดใน `docs/phases/3.32-wifi-pacing-and-pli-freeze-fix.md`)
- ผลตรวจจริง (`i5-12500H / Intel UHD / Win11 25H2 Build 26200 / AX201`): JS syntax 3/3 PASS, `cargo test --workspace --offline --locked` **173 passed / 0 failed / 4 ignored / 0 warnings** (`8 DSP + 44 OBS + 13 proto + 108 Sender` รวมเมทริกซ์จำลอง 60 สถานการณ์ + recovery `<= 5 s`), `cargo build --release --workspace --offline --locked` **0 warnings**, `test-obs.py` **4/4 `Clean shutdown`**, `test-stream-smoothness.py --ui --logs` **PASS** (`idle 0.0% CPU`), live `/api/net/metrics` อ่าน `Intel(R) Wi-Fi 6 AX201 160MHz` `link_speed_mbps=685` ได้จริงผ่าน `iphlpapi` fallback
- ข้อจำกัด: `signal_pct=0` เมื่อปิด Location Services บน Win11 25H2 (`WlanQueryInterface(7)` คืน `5`), ยังไม่ทดสอบสองเครื่องจริง (`192.168.1.39 ↔ 192.168.1.41`), ยังไม่ bump/tag/release และยังไม่ทับ DLL ของ `obs64.exe` ที่เปิดอยู่
- **2026-12-29 · Release `v4.1.5` Published & Local OBS Plugin Upgraded:** bump `4.1.4 → 4.1.5`, `scripts/build.ps1` (Inno Setup `6.7.3`, `6.516 s`, 0 warnings), commit `2780bf6` / annotated tag `v4.1.5` pushed, GitHub Release Latest (`https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.1.5`) verified 6/6 assets (`Setup` `e61f57f7...`, `source.zip` `55ab9d30...`, `Sender` `7c62adc1...`, `OBS DLL` `d9a9c241...`), local `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` upgraded (`MATCH=True`, backup `.pre415.bak`, `libobs 33.0.3` 4/4 `v4.1.5` `Clean shutdown`). Report: `docs/reports/2026-12-29-v4.1.5-chatgpt-handoff.md`.

## 2026-12-29 · 3.33 · แก้ `Tools → PulseLune Settings` เปิดไม่ขึ้นใน OBS + ติดตั้งใหม่สะอาด (`v4.1.6` local) · implemented / tested / installed locally
- สาเหตุ/ข้อเท็จจริงที่พบ: `HKLM\...\AppCompatFlags\Layers` ตั้ง `obs64.exe` เป็น `~ RUNASADMIN`; มี `PulseLink v2.1.3` (`pulselink-obs\bin\64bit\pulselink-obs.dll`) กับ `PulseLune v4.1.5` โหลดซ้อนกัน และมี `.bak` ค้าง 4 ไฟล์ใน `pulselune-obs`; โค้ด `PulseLune` `tools_panel.rs`/`lib.rs` ไม่มี OBS log ตอนลงทะเบียน/คลิก/เปิด browser, ใช้ `CREATE_NO_WINDOW` กับ GUI browser, เรียกเปิด browser บน OBS UI thread, ไม่ตรวจ `IsWindowVisible`/`IsIconic`, และไม่มี fallback จาก Edge ไป Chrome/`ShellExecuteW`
- ไฟล์ที่เปลี่ยน: `components/pulselink/crates/pulselink-obs/src/{lib.rs,tools_panel.rs}`, bump `4.1.5 → 4.1.6` ใน `Cargo.toml` 4 ไฟล์ + `Cargo.lock` + `installer/PulseLune.iss` + `components/pulselink/ui/index.html`, `docs/phases/3.33-obs-tools-panel-launch-fix.md`, `docs/phases/README.md`, `HANDOFF.md`
- ผลตรวจ: `cargo test --workspace --offline` (แก้ `ShellExecuteW` `hwnd: *mut c_void` ให้ `0 warnings`) **174 passed / 0 failed / 4 ignored** (`8 DSP + 45 OBS + 13 proto + 108 Sender`), `scripts/build.ps1` + Inno `6.7.3` (`5.094 s`, `0 warnings`, Setup `f6df19b0...`, DLL `a59fdcf4...`), ถอนไฟล์เก่าและติดตั้งใหม่สะอาดที่ `C:\ProgramData\obs-studio\plugins\pulselune-obs\pulselune-obs.dll` (`MATCH=True`, ลบ `.bak` 4 ไฟล์, สำรอง `v4.1.5` ที่ `dist/backups/phase-3.33-pre/pulselune-obs-4.1.5.dll`, ไม่แตะ `pulselink-obs.dll` `F24220DA...`), `test-obs.py` **4/4 `[PulseLune] v4.1.6` `OK` + `Clean shutdown`**
- ข้อจำกัด: ยังไม่ยืนยันการคลิกเปิดจริงใน OBS GUI (รอผู้ใช้เปิดทดสอบ) และยังไม่ commit/tag/publish GitHub Release `v4.1.6` · พบ `PulseLune Studio 3.4.3` (HKCU) ค้างใน Add/Remove Programs แยกจาก `4.1.5` (HKLM)


## 2026-12-29 · 3.34 · Production Dual-PC Hardening (`v4.1.7`) · implemented / tested in local / installer built
- รักษา Phase 3.33 (`v4.1.6` local) ครบทั้งหมด; สำรอง OBS Profile `Untitled` (`dist/backups/phase-3.34-obs/basic.ini.pre334`) และปรับ `FPSType=1 → 0` (`60 FPS`)
- แก้ต้นตอจริงจาก OBS log `2026-12-29 16-12-14.txt`, Sender JSONL `v4.1.4` Session 3 และ 3-agent audit: `tools_panel.rs` wrong-window focus bug, `capture_deadline()` busy-spin, `PLKS` seq dedup + consume-once, `VKIND_PONG`, anti-spiral `adaptive_fec_k`, `EnqueueOutcome` post-socket-send accounting, `direct_hw` crop+ABR, `nvenc`/`h264_mf`/`cursor` alloc/leak fixes, adaptive `10..200 Mbps` benchmark (`net_bench.rs` + `control_bridge.rs`), `win_rt::query_link_for_peer` + SSID redaction, `GpuJitterFifo` jitter deviation + stop GOP KF flush + KF timeout `>=80 ms`, `audio.rs` `SILENT` phase + `BUS_RETURN` peer/QoS/`Option<u32>` + `ClockDriftAsrc` f32, persistent rotating `BufWriter` logs (`3×4 MB`) + 5 export endpoints incl. pure-Rust `.zip`
- ผลตรวจจริง (`i5-12500H / Intel UHD / Win11 25H2 Build 26200 / AX201 / libobs 33.0.3`): JS syntax OK, `cargo test --workspace --offline --locked` **177 passed, 0 failed, 4 ignored, 0 warnings** (`8 DSP + 45 OBS + 13 proto + 111 Sender`), `scripts/build.ps1` + Inno `6.7.3` **`5.625 s`**, `test-obs.py` **4/4 `v4.1.7` `Clean shutdown`**, `test-stream-smoothness.py --ui --logs` **PASS** (`packets: 1476`, `js_errors: []`, `idle 3.003s / 0.1626% CPU`), live `/api/net/metrics` (`measured_capacity_mbps: null`, `location_services_denied: true`), `/api/logs/audio` (`HTTP 200`), `/api/logs/bundle` (`HTTP 200, PK\x03\x04`)
- Release artifacts (`dist/stage/SHA256SUMS.txt`): Setup `02bd2d917d8321514c18b0d7560d256dfa20fbbb149078818744978a39bb8586`, Source `92cd90edc66237063cefdb3156c340c1e3d2330e5a32fc30fb0c5143652df979`, Sender `85efa1a52fcbbea8f95de5509635b1ce8d6aa5b73fb1d25d7854ec81036c9772`, OBS DLL `5d093f18ff4dda777e1f749287aedc5c67b43ea8ff2930877f862133920502a7`, Notices `ec9b0a5b22d9de595e25c975a865dcd3ce33e7767bd052963b4e6bc1b0b783a9`
- ข้อจำกัด & งานค้าง: `pulselune-obs.dll` `C:\ProgramData\...` ต้อง UAC Admin (`Access denied`), เครื่องเกม (`192.168.1.39`) ยังรัน `v4.1.5`, ยังไม่ทดสอบเกม 15 นาทีสองเครื่อง + Flash/Beep A/V sync, ยังไม่ commit/publish GitHub Latest · รายงาน: `docs/reports/2026-12-29-v4.1.7-chatgpt-handoff.md`
- **อัปเดต Release (2026-12-29):** commit/tag `ab94be2` / `v4.1.7` และเผยแพร่ GitHub Release [`v4.1.7`](https://github.com/puripong1st/PulseLune-Studio/releases/tag/v4.1.7) (Latest, `draft=false, prerelease=false`, 6 assets ตรวจ `remote_digest` ตรง 100%) แล้ว (ไม่รวม `.jsonl` ส่วนตัว)
