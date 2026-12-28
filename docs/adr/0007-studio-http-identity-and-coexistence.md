# แยก HTTP ของ PulseLune จาก PulseLink และตรวจตัวตนก่อนเปิด UI

2026-12-28 · เฟส [3.13](../phases/3.13-stream-smoothness-audit.md) · ผู้ใช้ยืนยัน coexistence และรักษาค่าเดิมทั้งสองโปรแกรม

## ปัญหา
PulseLune และ PulseLink ใช้ HTTP 48280 ร่วมกัน แม้แยก UDP/settings/mutex แล้ว เมื่อ bind ไม่สำเร็จ PulseLune เดิมยังเปิด localhost พอร์ตนั้น จึงอาจแสดงหน้า PulseLink แทน ไม่ใช่หลักฐานว่าตัวโปรแกรมเขียนทับกันทุกส่วน

## การตัดสินใจ
- ใช้ HTTP เริ่มต้น 48380 สำหรับ PulseLune; PulseLink เดิมคง 48280 และไม่แก้ original project
- settings schema 5 ย้ายเฉพาะ HTTP default เดิม 48280 พร้อมสำรอง bytes เดิม `settings.pre-4.0.1.json`; รักษาพอร์ต custom และ privacy/mute/device/profile ทั้งหมด
- OBS source ที่จำ default เก่าย้ายไป 48380; beacon ที่ประกาศพอร์ตจริงยังใช้ได้ ต้องอัปเดต Sender และ plugin เป็นคู่ ส่วน Deck/bookmark เดิมต้องเปิด URL ใหม่
- เปิด UI ต่อเมื่อ localhost `/api/identity` ตอบ product `pulselune-studio`, API 1; endpoint ไม่มี settings/secrets และไม่เปิดบน LAN
- bind ล้มเหลวให้รายงานข้อผิดพลาดและออก ห้ามเปิดเว็บอีกแอป; identity probe ทำเฉพาะเวลาเปิด UI มี deadline ไม่เพิ่ม background polling
- installer ใช้ `/ROLE=gaming|streaming|both` จาก updater เพื่อรักษาบทบาท ไม่เดาจากการมี OBS เพียงอย่างเดียว

## ผลและข้อจำกัด
- ต้องปรับ firewall TCP Sender เป็น 48380 และแก้ URL ที่ผู้ใช้เก็บเอง ไม่มี redirect บน 48280 เพราะจะชน PulseLink ซ้ำ
- รุ่นเก่าที่ไม่มี identity endpoint จะไม่ผ่านการเปิด UI จาก binary ใหม่ ให้ปิดรุ่นเก่าและเปิดรุ่นใหม่
- ตัวเลข two-PC latency/smoothness ยังต้องตรวจจริงตามเฟส 3.13 การย้ายพอร์ตไม่พิสูจน์ว่าความหน่วงผ่านเกณฑ์
