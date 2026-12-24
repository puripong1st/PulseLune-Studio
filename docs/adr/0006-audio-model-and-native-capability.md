# แยกแบบจำลองมิกเซอร์จากขีดจำกัดแหล่งเสียงจริง

2026-12-23 · 0.4.0-dev.2 · แบบจำลองที่ผู้ใช้อนุญาต ไม่ใช่ผลสองเครื่อง

ผู้ใช้อนุญาตทดสอบเสียงด้วยแบบจำลอง และตัดไมค์สำรองได้ จึงใช้ไมค์หลักที่ระบุ ID ตัวเดียว เมื่อหายให้เงียบ ไม่เลือก default หรืออุปกรณ์อื่น เก็บฟิลด์ไมค์สำรองเดิมเฉพาะในสำเนาก่อน migration ไม่ใช้และไม่ส่งออกในค่าปัจจุบัน

มิกเซอร์เก็บ OBS 0–200% ในโปรไฟล์ ส่วนระดับหูฟัง 0–100%, การเชื่อมระดับและ Mute รายแอปอยู่ในค่ากลาง การเชื่อมระดับใช้ช่วงร่วม 0–100% ไม่ปลด Mute และการคืนระดับไม่เปลี่ยน Mute

การปรับหูฟังจริงใช้ ISimpleAudioVolume ของ session ที่ตรงแอปเท่านั้น ไม่เปลี่ยน master endpoint แยกสิทธิ์จำระดับกับจำ Mute เพื่อไม่ปลด Windows Mute เมื่อผู้ใช้ปรับแค่ระดับ ตรวจ session ใหม่บน scanner เดิม จำกัดชุด session ID ที่จำไว้ 512 รายการ ไม่เพิ่ม COM ใน audio hot path เมื่อบันทึกล้มเหลวคืน snapshot ของ session ที่เปลี่ยนและรายงานหากคืนไม่ครบ

[GetProcessId ของ Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getprocessid) มีสถานะ AUDCLNT_S_NO_SINGLE_PROCESS ซึ่ง binding ระดับสูงอาจถือเป็น success จึงตรวจ HRESULT จริงและไม่ปรับ headphone volume ของ session ที่แชร์ข้ามโปรเซสเหมือนเป็นแอปเดียว

[process loopback ของ Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/audioclientactivationparams/ne-audioclientactivationparams-process_loopback_mode) รวมเสียงโปรเซสลูก จึงไม่ถือการสแกนรายชื่อก่อนหน้าเป็นหลักฐานว่ากันเสียงแรกของลูกได้ เมื่อ private_new_apps หรือรายการส่วนตัวมีผล โปรแกรม **พัก native app capture ทั้งช่อง** และระงับแพ็กเก็ตแอปที่จุดส่งด้วย atomic gate ค่าเริ่มต้นจึงพักเสียงแอป ไมค์ที่อนุญาตแยกจากข้อจำกัดนี้ UI/API บอกขีดจำกัดอย่างชัดเจน

แหล่ง native ปัจจุบันยังไม่รับรองการจับก่อน session volume/Mute จึงปฏิเสธการลดหรือปิดหูฟังที่อาจเปลี่ยนสัญญาณแอปที่กำลังส่งจริง ห้ามชดเชย gain แล้วอ้างกู้เสียงที่หายเพราะ Mute ได้ ข้อนี้ต้องใช้ isolated input/virtual audio route ที่พิสูจน์แล้วก่อนใช้งานจริง ยังไม่ได้ติดตั้ง เพิ่ม หรือ bundle driver ใด

แบบจำลอง `/api/audio/simulate` รับ input ที่แยกแอปแล้ว สูงสุด 8 แอป ใช้ AppControls และ app_obs_gain เดียวกับ core คำนวณผลแบบ on-demand ไม่เขียน settings ไม่เปิด device ไม่ส่งเสียงออก หน้า UI ระบุว่าจำลอง ไม่ใช่มิเตอร์จริง การทดสอบ PCM/UDP ใช้ข้อมูล sine สังเคราะห์ใน RAM ไม่เก็บหรือเล่นเพลงและเสียงสนทนา

ผลจำลองผ่านอนุญาตให้ประเมิน core, API และผังปุ่มได้ แต่ไม่ถือว่า native input รองรับครบ ไม่ปิด gate สำหรับเสียงจริงหรือยืนยันพร้อมไลฟ์ และไม่ถือว่าเฟส 0.4 ผ่าน native ทุกเกณฑ์
