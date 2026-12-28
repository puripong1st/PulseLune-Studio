# รายการตรวจรับที่ต้องใช้อุปกรณ์จริงภายนอก (ยังไม่ทดสอบ)

## เกณฑ์ปัจจุบัน · 2026-12-28 · เฟส 3.13 / local hotfix 4.0.1

รายการรุ่น 1.0 ด้านล่างเก็บเป็นประวัติ เกณฑ์รอบใหม่อยู่ใน [เฟส 3.13](phases/3.13-stream-smoothness-audit.md) และ [ADR 0007](adr/0007-studio-http-identity-and-coexistence.md)

- [ ] หยุดไลฟ์/อัดจริงก่อนอัปเกรด ตรวจ hash ของ Setup แล้วติดตั้ง **4.0.1 ทั้ง Sender และ OBS plugin** ด้วยบทบาทของแต่ละเครื่อง ไม่เลือก Both เพียงเพราะเครื่องเกมมี OBS
- [ ] ยืนยันรุ่นที่กำลังรันจาก UI/Tools แยกจากชื่อ Setup และซอร์ส; HTTP PulseLune ใหม่ `48380`, PulseLink เดิม `48280`; เปิด Deck/bookmark ด้วย URL ใหม่
- [ ] เปิด PulseLink และ PulseLune สลับลำดับ ทั้งคู่ต้องเป็น UI ของตัวเอง ตรวจ custom ports, mute/privacy/device/profile และ backup `settings.pre-4.0.1.json`; ห้ามส่งออก tokens
- [ ] บนเครื่องเกม ฉากเกมเดิม/ความละเอียดเดิม วัดปิดแชร์ เปิดแชร์ 1080p60 และเปิด preview แยกรอบ ให้ warm-up เท่ากัน เก็บ game frame-time p99 พร้อม CPU/GPU/RAM/I/O; เป้าหมาย p99 เมื่อแชร์แย่ลงไม่เกิน 5% จาก baseline
- [ ] ฝั่ง OBS เก็บ render/encoding missed frames, decode time และ CPU/GPU/RAM แยกจากเครื่องเกม ไม่ใช้ค่าเฉลี่ย CPU ฝั่งเดียวแทนผลเกม
- [ ] ทดสอบ LAN ต่อเนื่องอย่างน้อย 15 นาทีด้วย marker ภาพ/เสียงสังเคราะห์ที่ปลายทาง วัด video latency p95 <=100 ms และ A/V offset <=40 ms แยก mic delay/video delay; RTT ไม่ใช่ end-to-end latency
- [ ] ทวน Wi-Fi แยกจาก LAN: congestion/recovery ต้องลด bitrate ก่อนความละเอียด คง FPS เป้าหมาย UI แสดงเหตุผล ปิด adaptive แล้วคืนค่าที่เลือก และ restart แล้วยังจำ bitrate ceiling เดิม
- [ ] ทวน display/window/region preview, จอนิ่ง, Alt+Tab, start/stop, privacy/panic และ shared-texture fallback บน GPU ของทั้งคู่ พร้อมตรวจเสียงไมค์/return จริง
- [ ] อัปเกรดจากรุ่นเก่า ตรวจ UAC ยกเลิก/ยอมรับ, helper เปิดไม่สำเร็จ, OBS เริ่มไลฟ์ระหว่างดาวน์โหลด และ rollback เมื่อแทนที่ไฟล์ไม่สำเร็จ โดยใช้ไฟล์ทดสอบก่อน ไม่ทดลองทำเสียกลางไลฟ์จริง

หลักฐานรอบ 2026-12-28: อ่านสถานะเครื่องเกม `4.0.0` และตรวจ diagnostic UDP ตอบ `15/15` ได้แล้ว ยังไม่ใช่ผลตรวจรับแพตช์ `4.0.1` และยังไม่ได้วัด game p99/video p95/A-V จริง

เอกสารนี้แยกชัดระหว่างสิ่งที่ทดสอบผ่านแล้วบนเครื่องพัฒนาเดียว กับสิ่งที่ต้องใช้เครื่องที่สองหรือฮาร์ดแวร์จริงก่อนปรับรุ่นเป็น `1.0.0` (Final Signed Release)

## 1. สภาพแวดล้อมเครื่องพัฒนาปัจจุบัน

- เครื่องเดียว (บทบาทเครื่องสตรีม): 12th Gen Intel Core i5-12500H (12C/16T), RAM ~8 GB (7,885 MB usable), Intel UHD Graphics, Windows 11 Build 26200, libobs `33.0.3`
- ไม่มีไมโครโฟนต่ออยู่, ไม่มีเครื่องเกมเครื่องที่สอง, ไม่มีมือถือ iOS/Android ในวงทดสอบ, ไม่มีใบรับรองลงนามโค้ด (Code Signing Certificate)

## 2. ทดสอบสองเครื่องจริง (Phase 0.9)

- [ ] ติดตั้ง `PulseLune-Studio-1.0.0-rc.1-Setup.exe` บทบาท **Gaming PC** บนเครื่องเกม และ **Streaming PC** บนเครื่องสตรีม (ตรวจ Windows สะอาดก่อนอัปเกรด)
- [ ] ใช้ฉากเกมเดิม เทียบ: ปิดแชร์ / เปิดแชร์ / เปิด PulseLune Deck / เปิด Replay
- [ ] ทดสอบผ่าน **Wi-Fi** ก่อน แล้วทำซ้ำผ่าน **LAN**
- [ ] เก็บค่าแยกทั้งสองเครื่อง: CPU %, GPU %, RAM, game frame time p99, end-to-end audio/video latency, OBS missed frames, disk write bytes
- [ ] ทดสอบสายหลุด/ต่อใหม่, เปลี่ยนจอ, ถอดจอ, Alt+Tab เกมเต็มจอ, หน้าต่างชื่อซ้ำ และเปิด `Panic Mode` ขณะเชื่อมต่อหลุด
- [ ] ทดสอบ `source_id` สองแหล่งภาพพร้อมกันในโหมดขั้นสูง ปิดภาพรองแล้วภาพหลักต้องทำงานต่อ

## 3. เสียงจริงและไมค์จริง (Phase 0.4)

- [ ] ทดสอบ isolated per-app input route เมื่อเปิด privacy หรือ `obs_muted` (ปัจจุบัน native process-tree จะ hold เสียงแอปเพื่อความปลอดภัย)
- [ ] ทดสอบไมค์หลักบนเครื่องเกมจริง: ถอด/เสียบกลับขณะพูดและขณะ Mute (ตรวจว่าไม่สลับไปไมค์อื่นและไม่ปลด Mute เอง)
- [ ] ตรวจเสียงซ้ำเมื่อใช้ร่วมกับ Moonlight OBS (ยืนยันคำเตือน duplicate audio ใน preflight)

## 4. PulseLune Deck บนมือถือจริง (Phase 0.7)

- [ ] พิสูจน์การเชื่อถือใบรับรอง **HTTPS/TLS** บน iOS Safari และ Android Chrome ใน LAN โดยไม่ให้ผู้ใช้กดข้ามคำเตือน
- [ ] จับคู่ด้วย PIN/QR ใช้ครั้งเดียว, เพิกถอนสิทธิ์จากเครื่องหลักแล้วสั่งงานไม่ได้ทันที
- [ ] ทดสอบกดซ้ำ/เครือข่ายหลุด/เชื่อมใหม่ (ไม่มีคำสั่งเก่าเล่นซ้ำ และ Mute ซ้ำไม่ปลดเสียง)
- [ ] เชื่อม OBS WebSocket/control bridge เพื่อทดสอบเปลี่ยนฉาก บันทึก และยืนยันเริ่ม/หยุดไลฟ์จริง

## 5. เตรียมจำหน่าย 1.0.0 จริง (Phase 1.0)

- [ ] ลงนามโค้ด `PulseLune-Sender.exe`, `pulselune-obs.dll`, และตัวติดตั้งด้วยใบรับรองที่เชื่อถือได้
- [ ] ทดสอบติดตั้งใหม่ / อัปเกรดจาก `0.3.1` / ถอนการติดตั้ง / ย้อนรุ่น บน Windows สะอาดทั้งสองบทบาท
- [ ] ตรวจ `THIRD-PARTY-NOTICES.txt` และ `SHA256SUMS` หลังลงนามอีกครั้งก่อนเผยแพร่
