// Translate product copy only. User names, device names and editable values stay exact.
window.PulseLocale=(()=>{
 const en={
  "ข้ามไปเนื้อหาหลัก":"Skip to main content",
  "แชร์หน้าจอ":"Screen sharing","เสียง":"Audio","กล้อง":"Camera","การเชื่อมต่อ":"Connection","ตั้งค่า":"Settings","เมนูหลัก":"Main navigation",
  "กำลังตรวจสอบ":"Checking","กำลังตรวจสอบอุปกรณ์…":"Checking devices…","กำลังตรวจสถานะ…":"Checking status…",
  "เริ่มแชร์หน้าจอ":"Start sharing screen","หยุดแชร์":"Stop sharing","ภาพจากเครื่องเกม":"Gaming PC video","ค้นหาจอใหม่":"Refresh displays",
  "หน้าจอที่จะแชร์":"Display to share","หน้าจอ":"Display","คุณภาพการส่ง":"Video quality","เลือกคุณภาพ":"Choose quality",
  "ประหยัด":"Eco","สมดุล":"Balanced","ลื่นไหล":"Smooth","ปรับคุณภาพอัตโนมัติเมื่อส่งภาพไม่ทัน":"Adapt quality when video cannot keep up",
  "ความกว้างสูงสุด":"Maximum width","เฟรมต่อวินาที":"Frames per second","เฟรมเรต":"Frame rate",
  "คุณภาพ JPEG":"JPEG quality","ค่าสูงใช้เครือข่ายและ CPU มากขึ้น":"Higher values use more network and CPU",
  "เชื่อมต่อ OBS":"Connect OBS","เชื่อม OBS":"OBS PC","เลือกเครื่องที่พบ หรือกรอก IPv4":"Choose a discovered PC or enter IPv4",
  "คัดลอก IP":"Copy IP","คัดลอก IP เครื่องเกม":"Copy gaming PC IP","คัดลอกลิงก์":"Copy URL","คัดลอกลิงก์แล้ว":"URL copied",
  "ภาพที่ส่ง":"Video sent","อัตราส่งข้อมูล":"Data rate","ความละเอียด":"Resolution",
  "ปิดแอพ":"Quit","ปิดหน้าต่าง":"Close dialog","ปิดโปรแกรมถาวร":"Quit application",
  "มิกเซอร์":"Mixer","ไมค์":"Mic","รายแอป":"Apps","โปรไฟล์":"Profile","ชื่อโปรไฟล์ใหม่":"New profile name","สร้าง":"Create","เปลี่ยนชื่อ":"Rename","ลบโปรไฟล์":"Delete",
  "เริ่มส่งเสียง":"Start sending audio","หยุดส่งเสียง":"Stop sending audio",
  "ไมโครโฟน":"Microphone","ไมค์เครื่องเกม":"Gaming PC microphone","อุปกรณ์":"Device","อุปกรณ์ไมโครโฟน":"Microphone device",
  "ไม่เลือกไมค์":"No microphone selected","ยังไม่ได้เลือกไมค์":"No mic selected",
  "ทดสอบไมค์":"Test mic","หยุดทดสอบไมค์":"Stop test","เสียงทดสอบจะเล่นกลับที่เครื่องเกม (ใส่หูฟังเพื่อกันเสียงสะท้อน)":"Test audio plays back on your Gaming PC (wear headphones to avoid echo)",
  "ลักษณะเสียง":"Voice preset","ธรรมชาติ":"Raw","ออกอากาศ":"Broadcast","ออกอากาศ (แนะนำ)":"Broadcast (Recommended)","ชัดเจน":"Crisp","กำหนดเอง":"Custom","กำหนดเอง (คงค่าเดิม)":"Custom (keep current)",
  "โหมดรับเสียง":"Input mode","ตรวจจับเสียงพูด":"Voice activity","เปิดตลอด":"Always open","กดเพื่อพูด":"Push to talk",
  "ปุ่ม PTT":"PTT key","เกณฑ์ (dB)":"Threshold (dB)","ลดเสียงรบกวน RNNoise":"Noise suppression (RNNoise)","กรองความถี่ต่ำ (HPF 80 Hz)":"Low-cut filter (80 Hz)","เปิด EQ 3 ย่าน":"3-band EQ",
  "Compressor":"Compressor","Limiter":"Limiter","ลดเสียงขณะพูด (Auto-Duck)":"Auto-duck while speaking","ช่องที่ลด":"Duck target","ลดลง (dB)":"Reduction (dB)",
  "เกม":"Game","แชต":"Chat","เพลง":"Music","ส่วนตัว":"Private","เกม + แชต":"Game + chat","เกม + เพลง":"Game + music","แชต + เพลง":"Chat + music","ทุกช่อง":"All channels",
  "บันทึกไมค์":"Save mic","เสียงรายแอป":"Per-app audio","กันแอปใหม่":"Keep new apps private","แสดงเฉพาะแอพที่เปิดอยู่":"Running apps only","ค้นหาแอพ…":"Filter apps…",
  "ปิดเสียง":"Mute","ปิดเสียงแล้ว":"Muted","เปิดอยู่":"On","หูฟัง":"Headphones","กันส่วนตัว":"Private lock","เชื่อมระดับ":"Link levels","คืน 100%":"Reset 100%",
  "ดับเบิลคลิกเพื่อคืนค่า 100% · เกิน 100% คือขยายเสียง (Boost)":"Double-click slider to reset to 100% · above 100% boosts volume",
  "เชื่อมระดับ = ปรับ OBS และหูฟังพร้อมกัน · กันส่วนตัว = ซ่อนจากสตรีมทุกโปรไฟล์":"Link levels moves OBS & headphones together · Private lock hides the app from OBS in every profile",
  "ไม่ส่งเข้า OBS — ได้ยินเฉพาะในหูฟัง":"Muted from OBS — headphones only",
  "เปิดเกมหรือเล่นเสียงจากแอป เพื่อให้ปรากฏในรายการนี้":"Open a game or play audio from an app to list it here",
  "เปิดใช้งานกล้อง":"Enable camera","เลือกกล้อง":"Choose camera","กล้องค่าเริ่มต้น":"Default camera","กลับภาพแนวนอน":"Mirror video","ปิดภาพเพื่อความเป็นส่วนตัว":"Privacy blackout",
  "เปิดตัวอย่าง":"Open preview","ปิดตัวอย่าง":"Close preview","ตัวอย่างกล้อง":"Camera preview","ตัวอย่างหน้าจอ":"Screen preview","กล้องพักอยู่":"Camera idle",
  "กล้องพักอยู่ — กด \"เปิดตัวอย่าง\" เพื่อเช็กภาพ":"Camera idle — click \"Open preview\" to test",
  "เปิดกล้องและปิดโหมดซ่อนภาพก่อนดูตัวอย่าง":"Enable camera and turn off Privacy blackout before previewing",
  "เครือข่าย":"Network","IPv4 เครื่อง OBS":"OBS PC IPv4","โหมดเครือข่าย":"Network mode","อัตโนมัติ":"Automatic",
  "กันแพ็กเก็ตหาย (แนะนำสำหรับ Wi-Fi)":"Packet-loss protection (recommended on Wi-Fi)","ขนาดเฟรมเสียง":"Audio delay buffer","10 ms (แนะนำ)":"10 ms (Recommended)",
  "บันทึก":"Save","ยกเลิกการแก้ไข":"Discard","มีการเปลี่ยนแปลงที่ยังไม่บันทึก":"You have unsaved changes","ยกเลิก":"Cancel","ยืนยัน":"Confirm",
  "เริ่มส่งเสียงอัตโนมัติเมื่อเปิดแอพ":"Auto-start audio on launch","พักเสียงอัตโนมัติเมื่อ OBS ปิด":"Stand by when OBS closes","เปิดเสียงย้อนกลับจาก OBS":"Send OBS alerts back to headphones",
  "สลับโปรไฟล์ตามเกม":"Switch profiles by game","ชื่อไฟล์ .exe":"Executable (.exe)","เพิ่ม":"Add","ลบ":"Remove","นำออกจากรายการ":"Remove from list",
  "ปิดไมค์":"Mute mic","เปิดไมค์":"Unmute mic","ฉุกเฉิน BRB":"Panic BRB","ออกจากฉุกเฉิน":"Exit Panic","ออกจากโหมดฉุกเฉิน?":"Exit Panic Mode?",
  "ตรวจการเปลี่ยนมิกซ์":"Review mix changes","Mute รายการส่วนตัว และสิทธิ์แชร์คงค่าเดิม":"Mutes, privacy and sharing permissions stay unchanged",
  "ใช้มิกซ์นี้":"Apply this mix","เกม → OBS":"Game → OBS","แชต → OBS":"Chat → OBS","เพลง → OBS":"Music → OBS","ไมค์ → OBS":"Mic → OBS","ช่องเสียงรายแอป":"Per-app buses","ระดับเสียง OBS":"OBS level","ระดับหูฟัง":"Headphone level","ระดับเสียงรายแอป":"Per-app levels","การปรับแต่งไมโครโฟน":"Microphone processing","ลดเสียงขณะพูด":"Auto-duck","มิกซ์ตรงกับค่าปัจจุบัน":"The mix already matches the current settings",
  "ทดลองมิกเซอร์จำลอง":"Silent Mixer Simulation","ทดลองแบบจำลอง":"Simulate","สัญญาณจำลองเท่านั้น ไม่กระทบเสียงจริง":"Simulated signals only. Live audio and settings stay unchanged.","จำลอง Panic":"Simulate Panic","แชตจำลอง":"Simulated chat","เกมจำลอง":"Simulated game","แอปจำลอง":"Simulated app",
  "พักเสียงแอปเพื่อความเป็นส่วนตัว: แหล่งเสียง Windows รวมโปรเซสลูก จึงยังแยกสิทธิ์ไม่ได้ แบบจำลองมิกเซอร์ผ่านแล้ว แต่ยังไม่ใช่เสียงแอปจริง ไมค์ที่อนุญาตยังแยกได้":"App audio held for privacy: the Windows source includes child processes and cannot isolate their permissions. The mixer model is tested; real app capture is not certified. The approved microphone is separate.",
  "ชนิดแหล่งภาพ":"Source type","ทั้งจอ":"Full display","หน้าต่าง/เกมเฉพาะ":"Specific window or game","พื้นที่บนจอ":"Screen region","หน้าต่างที่ล็อกไว้":"Locked window","รีเฟรชหน้าต่าง":"Refresh windows","เลือกหน้าต่างที่เปิดอยู่":"Choose an open window",
  "อัปเดตโปรแกรม":"Updates","พร้อมตรวจอัปเดตจาก GitHub สาธารณะ (ฟรี)":"Ready to check public GitHub Releases (free)","พร้อมตรวจอัปเดต":"Ready to check for updates","ตรวจอัปเดต":"Check updates","อัปเดตทันที":"Update now","กำลังตรวจอัปเดต…":"Checking for updates…","กำลังดาวน์โหลดและติดตั้งอัตโนมัติ…":"Downloading and installing update…",
  "ตรวจ GPU":"Check GPU","ทดสอบความหน่วง":"Test network","ปรับค่าที่แนะนำอัตโนมัติ":"Apply recommended settings","ตรวจการ์ดจอและการเข้ารหัสจริง":"Check GPU encoder & LAN/Wi-Fi readiness",
  "PulseLune Deck (มือถือ / แท็บเล็ต)":"PulseLune Deck (phone / tablet)","เปิดบนเครื่องนี้":"Open locally","สร้าง QR / PIN":"Generate QR / PIN","ยกเลิกสิทธิ์":"Revoke","ยกเลิกสิทธิ์อุปกรณ์นี้?":"Revoke this device's access?",
  "สิทธิ์นี้ใช้กับ QR Code ที่สร้างใหม่เท่านั้น":"Permissions apply to newly scanned QR codes only",
  "สแกนด้วยกล้องมือถือ — รหัสใช้ได้ครั้งเดียว":"Scan with phone camera — single-use code",
  "สแกน QR ด้วยกล้องมือถือ หรือเปิดหน้า /deck แล้วกรอก PIN":"Scan QR with phone camera, or open /deck and enter the PIN",
  "ยังไม่ได้จับคู่กับปลั๊กอิน OBS — ใช้งานเสียงและภาพได้ทันทีหลังเลือกเครื่องสตรีม":"Not paired with OBS Control Bridge yet — video & audio still work right after selecting your streaming PC",
  "ดู PIN 6 หลักได้ใน OBS Studio → Tools → PulseLune Settings":"Find the 6-digit PIN in OBS Studio → Tools → PulseLune Settings",
  "ฉาก OBS":"OBS Scenes","สลับฉาก":"Switch scene","บันทึก Replay":"Save Replay","เริ่มอัดคลิป":"Start Rec","หยุดอัดคลิป":"Stop Rec","อัปเดตสถานะ OBS":"Refresh OBS status","ยกเลิกจับคู่":"Unpair","ยกเลิกการจับคู่ OBS Bridge?":"Unpair OBS Control Bridge?","IP เครื่อง OBS":"OBS PC IP","Bridge PIN 6 หลัก":"6-digit Bridge PIN","จับคู่ด้วย PIN":"Pair with PIN","จับคู่อัตโนมัติ":"Auto-pair",
  "1. เชื่อมต่อเครื่องสตรีม (OBS PC)":"1. Connect Streaming PC (OBS)","เปิด OBS Studio บนเครื่องสตรีมที่มีปลั๊กอิน PulseLune Studio — ค้นหาอัตโนมัติบน LAN":"Open OBS Studio with the PulseLune plugin on your streaming PC — auto-discovery runs on LAN",
  "ยังไม่มีปลั๊กอิน OBS บนเครื่องสตรีม?":"Need the OBS plugin on your streaming PC?",
  "ดาวน์โหลดและรัน PulseLune-Studio-Setup.exe บนเครื่องสตรีม แล้วเลือก Streaming PC จากนั้นเปิด OBS Studio":"Run PulseLune-Studio-Setup.exe on your streaming PC, choose Streaming PC, then open OBS Studio",
  "หรือกรอก IPv4 เครื่องสตรีมด้วยตัวเอง":"Or enter your streaming PC IPv4 manually","หรือระบุ IP เครื่องสตรีม":"Or enter streaming PC IP","เช่น 192.168.1.50":"e.g. 192.168.1.50","ค้นหาใหม่":"Rescan","กำลังค้นหาเครื่องสตรีม…":"Searching for streaming PCs…","กำลังค้นหา OBS อัตโนมัติ…":"Auto-discovering OBS PCs…",
  "2. ตั้งค่าแชร์หน้าจอ & ทดสอบภาพจริง":"2. Configure Screen & Preview","เลือกจอที่จะส่งเข้า OBS และความลื่นไหล (แนะนำ 60 FPS GPU Zero-Copy)":"Choose the display to share and frame rate (60 FPS GPU Zero-Copy recommended)","60 FPS (แนะนำ)":"60 FPS (Recommended)",
  "กด \"ดูภาพตัวอย่างตอนนี้\" เพื่อเช็กภาพก่อนเริ่ม":"Click \"Preview screen now\" to check before starting","ทดสอบส่งภาพ + เสียงไป OBS":"Test screen + audio to OBS",
  "3. ตั้งค่าไมโครโฟน & ทดสอบเสียง":"3. Configure Microphone & Test","เลือกไมค์หลักบนเครื่องเกมและลักษณะเสียง (ข้ามได้หากไม่มีไมค์)":"Pick your Gaming PC microphone and voice tone (skip if you have no mic)",
  "4. ตั้งค่ากล้อง (ข้ามได้)":"4. Configure Camera (Optional)","เปิดใช้เฉพาะเมื่อต้องการส่งเว็บแคมจากเครื่องเกมไปเข้า OBS":"Enable only if sending your Gaming PC webcam into OBS",
  "5. จับคู่ PulseLune Deck บนมือถือ (ไม่บังคับ)":"5. Pair PulseLune Deck on Mobile (Optional)","สแกน QR ด้วยกล้องมือถือ เพื่อคุมไมค์ ฉาก OBS และฟีดเดอร์ 4 ช่องได้ทันที":"Scan the QR with your phone camera to control mic, OBS scenes and 4-bus faders",
  "หรือกดเสร็จสิ้นแล้วค่อยกลับมาตั้งค่าในหน้า กล้อง & Deck ภายหลัง":"Or click Finish and set it up later in Camera & Deck",
  "วาดกรอบปิดบัง (Privacy Mask)":"Draw Privacy Mask","วาดกรอบเลือกพื้นที่ (Crop)":"Draw Crop Region","ล้างกรอบ":"Clear masks","ล้างกรอบปิดบังทั้งหมด?":"Clear all privacy masks?","กด \"ดูตัวอย่าง\" ก่อนเพื่อเริ่มวาดกรอบปิดบังหรือเลือกพื้นที่":"Click \"Preview\" first to draw privacy masks or crop a region","โหมดวาดกรอบ":"Draw mode",
  "ตัวเข้ารหัส (Codec)":"Encoder (Codec)","อัตโนมัติ (GPU 0-Copy)":"Auto (GPU 0-Copy)","H.264 HW":"H.264 HW","HEVC / H.265 HW":"HEVC / H.265 HW","CPU JPEG สำรอง":"CPU JPEG fallback","บิตเรต (Mbps · 0 = auto)":"Bitrate (Mbps · 0 = auto)","0 = อัตโนมัติ · หรือกรอก 2–100 Mbps":"0 = Auto · or enter 2–100 Mbps",
  "โปรโตคอลส่งภาพ":"Video transport","อัตโนมัติ (UDP + FEC + PLI)":"Auto (UDP + FEC + PLI)","UDP + FEC (หน่วงต่ำสุด)":"UDP + FEC (Lowest latency)","TCP (Strict Firewall)":"TCP (Strict Firewall)",
  "เชื่อมต่อเครื่องนี้":"Connect this PC","เครื่อง OBS ที่พบในเครือข่าย":"Discovered OBS PCs","หน้าแรก":"Home","กล้อง & Deck":"Camera & Deck","ศูนย์ควบคุม":"Control Center","เริ่มแชร์จอ + เสียง":"Start Screen + Audio","หยุดทั้งหมด":"Stop All",
  "ตัวช่วยตั้งค่า":"Setup Wizard","เสร็จสิ้น — เข้าหน้าหลัก":"Finish — Open Console","ข้ามขั้นนี้":"Skip step","ย้อนกลับ":"Back","ถัดไป":"Next","ข้ามไปหน้าหลัก":"Skip to Console","ตั้งค่าเริ่มต้นทีละขั้นตอน (ทำแค่ครั้งแรก)":"Step-by-step first-run setup (one time only)",
  "เครื่องสตรีม (OBS)":"Streaming PC (OBS)","ภาพที่ส่งออก":"Video Output","การส่งข้อมูล":"Transport","IP เครื่องเกมนี้":"Gaming PC IP","IP เครื่องเกม:":"Gaming PC IP:","ตรวจพร้อมไลฟ์":"Pre-live Check","มิกเซอร์ด่วน (4 ช่อง)":"Quick Mixer (4 buses)","มิกเซอร์เต็ม & รายแอป →":"Full mixer & apps →",
  "ลื่นสุด":"Ultra Smooth","สมดุล (แนะนำ)":"Balanced (Recommended)","ดูตัวอย่าง":"Preview","กำลังตรวจ":"Checking","กำลังไลฟ์":"LIVE","รอ OBS":"Waiting OBS","รอ OBS…":"Waiting OBS…","รอเริ่ม":"Standby","พักอยู่":"Idle","กำลังค้นหา":"Scanning","ยังไม่เลือก":"Not selected","ติดต่อไม่ได้":"Unreachable","พร้อม":"Ready","ต้องตั้งค่า":"Setup needed","ใช้งานได้":"OK","ออฟไลน์":"Offline",
  "โหมดประหยัดสุด":"Ultra-Low Resource Mode","เสียง & มิกเซอร์":"Audio & Mixer","แยกเกม แชต เพลง ไมค์ และปรับเสียงหูฟังแยกจาก OBS":"Separate game, chat, music and mic with independent headphone levels",
  "มิกเซอร์ 4 ช่อง":"4-Bus Mixer","ย้อนค่า":"Undo","ไมค์หลัก (เครื่องเกม)":"Primary Mic (Gaming PC)","ปรับแต่ง DSP ขั้นสูง (RNNoise / EQ / Duck)":"Advanced DSP (RNNoise / EQ / Duck)",
  "กล้อง & PulseLune Deck":"Camera & PulseLune Deck","จัดการเว็บแคมเครื่องเกมและแผงควบคุมมือถือในที่เดียว":"Manage your Gaming PC webcam and mobile control deck",
  "ระบบ เครือข่าย โปรไฟล์เกม และการอัปเดต":"System, network, game profiles and updates","ทั่วไป & เครือข่าย":"General & Network","อัปเดต & ทดสอบระบบ":"Updates & Diagnostics","การตั้งค่าเครือข่ายขั้นสูง":"Advanced network settings",
  "พร้อมเชื่อมต่อเครื่องสตรีมและเริ่มไลฟ์":"Ready to link your streaming PC and go live","เลือกจอและเริ่มส่งภาพเข้า OBS":"Choose a display and start sending video to OBS",
  "แหล่งภาพ & ความลื่นไหล":"Source & Smoothness","โปรไฟล์ความเร็ว":"Speed Profile","ปรับคุณภาพอัตโนมัติเมื่อเครือข่ายแกว่ง":"Auto-adjust quality on unstable network","ตั้งค่าขั้นสูง (Codec / Transport / Bitrate)":"Advanced (Codec / Transport / Bitrate)","ตัวเข้ารหัส":"Encoder","คุณภาพ JPEG สำรอง":"Fallback JPEG quality","ตัวอย่างภาพ & กรอบปิดบัง":"Preview & Privacy Masks","กราฟ FPS และ Mbps":"FPS & Mbps chart",
  "ไมค์ปิดอยู่":"Mic muted","ไมค์พร้อมทำงาน":"Mic ready","โหมดฉุกเฉิน BRB · หยุดส่งทั้งหมด":"Panic BRB · All outputs stopped","เปิดใช้งานกล้องแล้ว":"Camera enabled","ปิดอยู่ — กดข้ามขั้นนี้หรือถัดไปได้เลย":"Disabled — skip or continue anytime",
  "เครื่องเดียวกัน":"Same PC","เลือกแล้ว":"Selected","เปลี่ยน IP":"Change IP","ส่งไปที่:":"Target OBS PC:","กำหนด IP เอง (ขั้นสูง)":"Override IP manually (advanced)",
  "ค้นหาการตั้งค่า…":"Search settings…","ไม่พบการตั้งค่าที่ตรงกัน":"No matching settings","ภาษา":"Language","คีย์ลัด":"Keyboard shortcuts","สลับไมค์":"Toggle mic","สลับหน้า":"Switch tab","ปิดหน้าต่าง / ยกเลิกลาก":"Close dialog / cancel drag","ยืนยันช่องกรอก":"Submit field",
  "ตรวจสอบการแชร์":"Check sharing","ตรวจการแชร์":"Check sharing","เชื่อมต่อแล้ว":"Connected","ยังไม่เชื่อมต่อ":"Not connected","ไม่พบจอภาพ":"No displays found",
  "กำลังบันทึก…":"Saving…","บันทึกแล้ว":"Saved","บันทึกไม่สำเร็จ":"Save failed","คัดลอก IP แล้ว":"IP copied","ยังไม่พบ IP":"No IP found yet","เปลี่ยนมิกซ์แล้ว":"Mix changed","ย้อนค่ามิกซ์แล้ว":"Mix restored","สร้างโปรไฟล์แล้ว":"Profile created","เปลี่ยนชื่อโปรไฟล์แล้ว":"Profile renamed","ลบโปรไฟล์แล้ว":"Profile deleted","ลบโปรไฟล์นี้?":"Delete this profile?","บันทึกไมค์แล้ว":"Microphone saved","เปลี่ยนโทนเสียงแล้ว":"Voice preset applied","บันทึกกล้องแล้ว":"Camera saved","บันทึกเครือข่ายแล้ว":"Network saved","บันทึกตั้งค่าแล้ว":"Settings saved","บันทึกระดับเสียงแล้ว":"Level saved","เลือกไมค์แล้ว":"Microphone selected","เพิ่มรายการแล้ว":"Rule added","ลบรายการแล้ว":"Rule removed","นำแอพออกแล้ว":"App removed",
  "กรุณาระบุชื่อโปรไฟล์":"Enter a profile name","ระบุชื่อโปรไฟล์":"Enter a profile name","ระบุชื่อไฟล์ .exe":"Enter an executable ending in .exe","กรุณาระบุ IPv4 ที่ถูกต้อง":"Enter a valid IPv4 address","กรุณาระบุ IPv4 เช่น 192.168.1.50":"Enter a valid IPv4, e.g. 192.168.1.50","กรุณาเลือกจอภาพ":"Choose a display","ตรวจสอบ IPv4 เครื่องสตรีม":"Check the streaming PC IPv4","ระบุ IPv4 เครื่องสตรีมก่อน":"Enter the streaming PC IPv4 first","หยุดแชร์จอ/เสียงก่อนทดสอบความหน่วง":"Stop screen/audio sharing before running network test",
  "กลับไปขั้นที่ 1 เพื่อเลือกเครื่องสตรีมก่อน":"Go back to Step 1 and select your streaming PC first","ต่ำสุด 2 Mbps (0 = อัตโนมัติ)":"Minimum 2 Mbps (0 = Auto)",
  "เปิดโหมดประหยัดสุดแล้ว":"Ultra-low resource mode enabled","ปิดโหมดประหยัดสุดแล้ว":"Ultra-low resource mode disabled",
  "เกราะบังข้อมูลส่วนตัว (Privacy Shield)":"Privacy Shield","ปิดบังหน้าต่างธนาคาร/รหัสผ่าน/2FA อัตโนมัติ":"Automatically blackout banking, passwords & 2FA windows","คำค้นหน้าต่างเพิ่มเติม (คั่นด้วยจุลภาค)":"Extra window keywords (comma-separated)","เช่น wallet, secret, private":"e.g. wallet, secret, private","บันทึก Privacy Shield แล้ว":"Privacy Shield saved",
  "คุมเสียง/ไมค์":"Audio / Mic","สลับฉาก OBS":"OBS Scenes","อัดคลิป / Replay":"Record / Replay","เริ่ม/หยุดไลฟ์":"Go Live / End","สิทธิ์ของรหัส QR":"QR code permissions","สิทธิ์ที่ต้องใช้":"Required permission","ถามยืนยันก่อนกด":"Confirm before firing","หน้า Deck":"Deck page","ทั้งหมด":"All","โหลดผัง":"Load layout","บันทึกผัง":"Save layout","ย้ายขึ้น":"Move up","ย้ายลง":"Move down","เพิ่มปุ่ม":"Add button","เพิ่มปุ่มแรก":"Add first button","ปรับแต่งปุ่ม PulseLune Deck":"Customize PulseLune Deck",
  "ชื่อปุ่ม (TH)":"Label (TH)","ชื่อปุ่ม (EN)":"Label (EN)","คำสั่ง Deck":"Deck action","ไอคอนปุ่ม":"Button icon","สีปุ่ม":"Button color","กรอกชื่อปุ่มและเลือกคำสั่ง":"Enter label and choose an action","โหลดผังปุ่ม Deck แล้ว":"Deck layout loaded","บันทึกผัง Deck แล้ว":"Deck layout saved",
  "จับคู่อุปกรณ์":"Pair Device","สแกน QR จาก PulseLune Studio บนคอม หรือกรอกรหัส PIN 6 หลัก":"Scan the QR from PulseLune Studio on your PC or enter the 6-digit PIN","ชื่ออุปกรณ์ เช่น มือถือข้างคีย์บอร์ด":"Device name, e.g. Desk Phone","ชื่ออุปกรณ์":"Device name","เชื่อมต่อ Deck":"Connect Deck","สแกน QR สำเร็จ — กดเชื่อมต่อ Deck ได้เลย":"QR scanned — tap Connect Deck",
  "ปุ่มคุม":"Keys","กันจอมือถือดับ":"Keep screen awake","สลับภาษา TH/EN":"Switch language TH/EN","จอ":"Awake","ไม่ดับ":"On","เบราว์เซอร์ไม่รองรับ Wake Lock":"Browser does not support Wake Lock","เรียบร้อย":"Done","ออกจากระบบ Deck":"Unpair this phone","ออกจากระบบ Deck เครื่องนี้?":"Unpair this phone from PulseLune?",
  "สถานะการเชื่อมต่อ":"Connection status","ลองเชื่อมต่อใหม่":"Retry connection","เปิดโหมดฉุกเฉิน BRB ทันที?":"Engage Panic BRB immediately?","ปิดโปรแกรม PulseLune Studio ทั้งหมด?":"Quit PulseLune Studio completely?","เปิดโหมดฉุกเฉิน BRB แล้ว":"Panic BRB engaged","ปิด PulseLune Studio เรียบร้อยแล้ว":"PulseLune Studio has closed","ส่งคำสั่งปิดโปรแกรมไม่สำเร็จ — ลองคลิกขวาไอคอนในถาดระบบแล้วเลือกออก":"Could not quit cleanly — right-click the tray icon and choose Quit",
  "ยังไม่ได้จับคู่ OBS Control Bridge — จับคู่ในหน้าแรกบนคอมก่อน":"OBS Control Bridge is not paired yet — pair it from Home on your PC first","ติดต่อ OBS ไม่ได้ — เปิด OBS Studio บนเครื่องสตรีม":"OBS is unreachable — open OBS Studio on your streaming PC","ไม่พบฉากใน OBS":"No scenes found in OBS","พร้อมใช้":"Good","พอใช้":"Fair","ควรปรับ":"Needs tuning",
  "สลับแล้ว":"Switched","สลับฉากแล้ว":"Scene switched","บันทึก Replay แล้ว":"Replay saved","เริ่มอัดคลิปแล้ว":"Recording started","หยุดอัดแล้ว":"Recording stopped","ยืนยันหยุดบันทึกวิดีโอ?":"Confirm stopping recording?","ยืนยันหยุดบันทึกวิดีโอใน OBS?":"Confirm stopping OBS recording?","ยืนยันเริ่ม/หยุดไลฟ์?":"Confirm starting or stopping live stream?",
  "IP นี้คือเครื่องเกมตัวเอง — ใช้ IP ของเครื่องสตรีมแทน":"This IP belongs to the gaming PC — enter the streaming PC IP instead","เลือกเครื่องเดียวกันแล้ว":"Selected same PC","ยังไม่พบหน้าจอ":"No display detected","เลือกหน้าจอก่อน":"Choose a display first","ดูตัวอย่างไม่สำเร็จ":"Preview failed","ดูตัวอย่างไม่ได้":"Preview unavailable","เกิดข้อผิดพลาด":"An error occurred","เชื่อมต่อไม่ได้":"Cannot connect",
  "เพิ่มกรอบปิดบังแล้ว":"Privacy mask added","ตั้งกรอบ Crop แล้ว":"Crop region saved","ล้างกรอบแล้ว":"Masks cleared","อัปเดตตามโปรไฟล์":"Updated from profile","พร้อมไลฟ์":"Ready to go live","จับคู่แล้ว":"Paired","ยังไม่จับคู่":"Not paired","ไมค์คลิป":"Mic clipping","Panic เปิดอยู่":"Panic active","สีฟ้า: FPS · สีเขียว:":"Blue: FPS · Green:","ส่งสัญญาณ":"Sender","ดีเลย์":"Delay","ดี":"Good","พร้อมพูด":"Ready","กำลังพูด":"Speaking",
  "มีค่าไมค์ที่ยังไม่บันทึก — ต้องการสลับโทนเสียงและล้างค่าเดิมไหม?":"You have unsaved mic tweaks — apply this preset and replace them?",
  "ยังไม่พบ OBS อื่น — เปิด OBS ที่มีปลั๊กอิน PulseLune Studio หรือกรอก IP ด้านล่าง":"No OBS PC found yet — open OBS with the PulseLune plugin or enter the IP below",
  "แสดง":"Show","ซ่อน":"Hide","บันทึกทั้งหมด":"Save changes","ทิ้งการแก้ไข":"Discard","เริ่มแชร์หน้าจอ + เสียงแล้ว":"Started screen + audio sharing","ใช้ค่าที่แนะนำแล้ว":"Applied recommended settings",
  "เลือกเครื่องสตรีมด้านล่างเพื่อเริ่มใช้งาน":"Choose your streaming PC below to get started",
  "เลือกเครื่องนี้":"Select this PC",
  "สลับไมค์ (Mic Toggle)":"Mic Toggle",
  "สลับกล้อง (Cam Privacy)":"Camera Privacy Toggle",
  "อัดคลิป (Record Toggle)":"Record Toggle",
  "ไลฟ์สด (Live Toggle)":"Live Toggle",
  "สลับฉาก OBS…":"Switch OBS Scene…",
  "ปิดเสียงเกม":"Mute Game",
  "หยุดแชร์ภาพ":"Stop Sharing",
  "เครื่องนี้:":"This PC:",
  "รายละเอียดเชิงเทคนิค":"Technical details",
  "ตรวจจับรหัสผ่าน ธนาคาร แชต และ 2FA อัตโนมัติ":"Automatically shields passwords, banking, chat & 2FA",
  "ชื่อฉาก OBS":"OBS scene name",
  "สลับไมค์ (Ctrl+Shift+M)":"Toggle mic (Ctrl+Shift+M)",
  "PIN 6 หลัก":"6-digit PIN",
  "กดโหลดผังก่อน":"Load the Deck layout first",
  "จับคู่ OBS Bridge สำเร็จ":"OBS Bridge paired",
  "จับคู่เครื่องเดียวกันสำเร็จ":"Local OBS paired",
  "เปลี่ยนโปรไฟล์แล้ว":"Profile switched",
  "กล้องทำงาน":"Camera active",
  "ปิดกล้องอยู่":"Cam Off",
  "ซ่อนกล้องอยู่":"Cam Hidden",
  "ย้อนกรอบล่าสุด":"Undo last",
  "กู้คืนแอพแล้ว":"App restored",
  "พร้อมเชื่อมต่อ":"Reachable",
  "ยังติดต่อไม่ได้":"Not reachable yet",
  "พบใน LAN (UDP 48309)":"Found on LAN (UDP 48309)",
  "พบใน LAN":"Found on LAN",
  "ทดสอบการเชื่อมต่อ":"Test Connection",
  "คัดลอกคำสั่งแก้ไข Firewall":"Copy Firewall Fix (PowerShell)",
  "คะแนน":"Score",
  "ไม่มีการตอบกลับ UDP":"No UDP response",
  "OBS Bridge TCP 48286 ตอบปกติ":"OBS Bridge TCP 48286 is reachable",
  "เวลา Windows สองเครื่องต่างกันเกิน 15 วินาที — กด Sync time ใน Windows":"Windows clocks differ by >15s — sync system time on both PCs",
  "รหัสจับคู่ OBS หมดอายุหรือถูกยกเลิก — สร้าง PIN 6 หลักใหม่ใน OBS":"OBS pairing token expired or revoked — generate a new 6-digit PIN in OBS",
  "ยังไม่ได้เลือกเครื่องสตรีม":"Streaming PC not selected yet",
  "คำเตือน: เครือข่ายนี้ตั้งเป็น Public — Windows Firewall อาจบล็อก PulseLune กดปุ่มคัดลอกคำสั่งแก้ไข Firewall แล้วรันใน Admin PowerShell":"Warning: active network is Public — Windows Firewall may block PulseLune. Copy the Firewall fix and run in Admin PowerShell.",
  "คัดลอกคำสั่ง PowerShell แก้ Firewall แล้ว (วางใน Admin PowerShell)":"Copied Firewall fix (paste in Admin PowerShell)",
  "กรุณากรอก PIN ตัวเลข 6 หลัก":"Enter the 6-digit numeric PIN",
  "ถูกปฏิเสธ (10061)":"Refused (10061)",
  "หมดเวลา (10060)":"Timed out (10060)",
  "จับคู่ OBS Bridge เพื่อควบคุมฉาก อัดคลิป และใช้งานบนมือถือ":"Pair OBS Control Bridge to switch scenes, record, and use Mobile Deck",
  "จับคู่ OBS Bridge (ข้ามได้)":"Pair OBS Bridge (optional)",
  "ค่าที่แนะนำจะปรับ:":"Recommended settings will apply:"
 };
 let language="th",observer=null;
 const originals=new WeakMap(),attributes=new WeakMap();
 const skip=el=>!el||el.closest("script,style,svg,[data-no-i18n]");
 function text(value){
  if(language!=="en"||!value)return value;
  const trim=value.trim(),direct=en[trim];
  if(direct)return value.replace(trim,direct);
  const rules=[
   [/^ปิดเสียง (เกม|แชต|เพลง|ไมโครโฟน|ไมค์)$/,(_,l)=>"Mute "+en[l]],
   [/^ระดับเสียง (เกม|แชต|เพลง|ไมโครโฟน|ไมค์)$/,(_,l)=>en[l]+" volume"],
   [/^ปิดเสียง OBS (.+)$/,"Mute OBS for $1"],
   [/^ปิดเสียงหูฟัง (.+)$/,"Mute headphones for $1"],
   [/^ระดับเสียง OBS (.+)$/,"OBS volume for $1"],
   [/^เปอร์เซ็นต์ OBS (.+)$/,"OBS volume (%) for $1"],
   [/^ระดับเสียง หูฟัง (.+)$/,"Headphone volume for $1"],
   [/^เปอร์เซ็นต์ หูฟัง (.+)$/,"Headphone volume (%) for $1"],
   [/^ช่องเสียง (.+)$/,"Audio bus for $1"],
   [/^จอ (\d+)(.*)$/,"Display $1$2"],
   [/^1 จอพร้อมใช้$/,"1 display ready"],
   [/^(\d+) จอพร้อมใช้$/,"$1 displays ready"],
   [/^(\d+) จอ$/,"$1 displays"],
   [/^(\d+) กรอบ$/,"$1 masks"],
   [/^พบ (\d+) เครื่อง$/,"$1 PCs found"],
   [/^พบเครื่อง OBS (\d+) เครื่อง — กดเลือกด้านบน$/,"Found $1 OBS PC(s) — pick one above"],
   [/^เลือกเครื่องสตรีมแล้ว: (.+)$/,"Streaming PC selected: $1"],
   [/^เลือกเครื่องสตรีม (.+) แล้ว$/,"Selected streaming PC $1"],
   [/^เริ่มส่งภาพและเสียงไปที่ (.+) แล้ว$/,"Sending video and audio to $1"],
   [/^กำลังส่งไปยัง (.+)$/,"Streaming to $1"],
   [/^กำลังส่งภาพและเสียงไปที่ (.+)$/,"Streaming video and audio to $1"],
   [/^พร้อมเริ่มแชร์ไปยัง (.+)$/,"Ready to share to $1"],
   [/^รอ OBS \((.+)\) ต่อเข้าที่ (.+)$/,"Waiting for OBS ($1) to connect at $2"],
   [/^พบ OBS Bridge ที่ (.+) · กรอก PIN เพื่อเชื่อม$/,"OBS Bridge found at $1 · enter PIN to pair"],
   [/^ติดต่อ OBS ไม่ได้ \((.+)\)$/,"OBS unreachable ($1)"],
   [/^เชื่อมต่อ OBS แล้ว · (.+)$/,"OBS connected · $1"],
   [/^พบเครื่องผ่าน UDP 48309 แต่ (.+)$/,"Found via UDP 48309, but $1"],
   [/^ถูกปฏิเสธ \(10061\) ที่ (.+) — เปิด OBS Studio ที่มีปลั๊กอิน PulseLune Studio$/,"Refused (10061) at $1 — open OBS Studio with PulseLune plugin"],
   [/^หมดเวลา \(10060\) ที่ (.+) — ตรวจ Windows Firewall และเครือข่าย Public\/Private$/,"Timed out (10060) at $1 — check Windows Firewall & Public/Private profile"],
   [/^พบเวอร์ชันใหม่ (.+) — อัปเดตผ่านแอพได้เลย ไม่ต้องติดตั้งใหม่$/,"New version $1 available — update in-app"],
   [/^พบหน้าต่างอ่อนไหว (\d+)$/,"$1 sensitive window(s) detected"],
   [/^ควรตรวจ: (.+)$/,"Review: $1"],
   [/^(.+) · ปิดอยู่$/,"$1 · not running"],
   [/^\(ปิดอยู่\)$/,"(not running)"],
   [/^จับคู่แล้ว · หมดอายุใน (\d+) วิ$/,"Paired · expires in $1s"],
   [/^รหัสหมดอายุใน (\d+) วิ$/,"Code expires in $1s"],
   [/^จับภาพเมื่อ (.+)$/,"Captured at $1"],
   [/^สูงสุด (.+)$/,"Up to $1"]
  ];
  for(const [pattern,replacement] of rules)if(pattern.test(trim))return value.replace(trim,trim.replace(pattern,replacement));
  return value;
 }
 function translateNode(node){
  if(node.nodeType===Node.TEXT_NODE){
   if(skip(node.parentElement))return;
   const old=originals.get(node),source=old&&node.nodeValue===old.translated?old.source:node.nodeValue,translated=text(source);
   if(translated!==source){originals.set(node,{source,translated});if(node.nodeValue!==translated)node.nodeValue=translated}
   return;
  }
  if(node.nodeType!==Node.ELEMENT_NODE||skip(node))return;
  for(const key of ["aria-label","placeholder","title","alt"]){
   if(!node.hasAttribute(key))continue;
   const saved=attributes.get(node)||{},value=node.getAttribute(key),old=saved[key],source=old&&value===old.translated?old.source:value,translated=text(source);
   if(translated!==source){saved[key]={source,translated};attributes.set(node,saved);if(value!==translated)node.setAttribute(key,translated)}
  }
  for(const child of node.childNodes)translateNode(child);
 }
 function restore(node){
  if(node.nodeType===Node.TEXT_NODE){const saved=originals.get(node);if(saved&&node.nodeValue===saved.translated)node.nodeValue=saved.source;return}
  if(node.nodeType!==Node.ELEMENT_NODE||skip(node))return;
  const saved=attributes.get(node);if(saved)for(const [key,value]of Object.entries(saved))if(node.getAttribute(key)===value.translated)node.setAttribute(key,value.source);
  for(const child of node.childNodes)restore(child);
 }
 function set(value){
  const next=value==="en"?"en":"th";if(next===language)return;
  observer?.disconnect();observer=null;language=next;document.documentElement.lang=next;
  if(next==="th"){restore(document.body);return}
  translateNode(document.body);
  observer=new MutationObserver(records=>{for(const record of records){if(record.type==="childList")for(const node of record.addedNodes)translateNode(node);else translateNode(record.target)}});
  observer.observe(document.body,{childList:true,subtree:true,characterData:true,attributes:true,attributeFilter:["aria-label","placeholder","title","alt"]});
 }
 return{set,text};
})();
