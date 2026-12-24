// Translate product copy only. User names, device names and editable values stay exact.
window.PulseLocale=(()=>{
 const en={
  "แชร์หน้าจอ":"Screen sharing","เสียง":"Audio","กล้อง":"Camera","การเชื่อมต่อ":"Connection","ตั้งค่า":"Settings","เมนูหลัก":"Main navigation",
  "กำลังตรวจสอบ":"Checking","กำลังตรวจสอบอุปกรณ์…":"Checking devices…","เริ่มแชร์หน้าจอ":"Start sharing screen","หยุดแชร์":"Stop sharing",
  "ภาพจากเครื่องเกม":"Gaming PC video","ค้นหาจอใหม่":"Refresh displays","หน้าจอที่จะแชร์":"Display to share","คุณภาพการส่ง":"Video quality","เลือกคุณภาพ":"Choose quality",
  "ประหยัด":"Eco","สมดุล":"Balanced","ลื่นไหล":"Smooth","ปรับคุณภาพอัตโนมัติเมื่อส่งภาพไม่ทัน":"Adapt quality when video cannot keep up",
  "ตั้งค่าภาพขั้นสูง":"Advanced video settings","ความกว้างสูงสุด":"Maximum width","เฟรมต่อวินาที":"Frames per second","คุณภาพ JPEG":"JPEG quality","ค่าสูงใช้เครือข่ายและ CPU มากขึ้น":"Higher values use more network and CPU",
  "เชื่อมต่อ OBS":"Connect OBS","IP เครื่องสตรีมที่อนุญาต":"Allowed streaming PC IP","เลือกเครื่องที่พบ หรือกรอก IPv4":"Choose a discovered PC or enter IPv4","IP เครื่องเกมสำหรับใส่ใน OBS":"Gaming PC IP to enter in OBS","คัดลอก IP":"Copy IP",
  "วิธีเพิ่มแหล่งภาพใน OBS ›":"Add a video source in OBS ›","ใช้เฉพาะเครือข่ายที่ไว้ใจได้ ภาพและเสียงยังไม่เข้ารหัส":"Trusted networks only. Video and audio are not encrypted yet.",
  "ภาพที่ส่ง":"Video sent","อัตราส่งข้อมูล":"Data rate","คุณภาพ JPEG ที่ใช้":"Current JPEG quality","ตั้งค่าบนเครื่องสตรีม":"Set up the streaming PC","ปิด":"Close",
  "ปิด OBS แล้วติดตั้ง PulseLune Studio โดยเลือก":"Close OBS and install PulseLune Studio with","เปิด OBS ไปที่ Sources กด + แล้วเลือก":"Open OBS, go to Sources, click + and select",
  "ตั้ง Sender IPv4 เป็น":"Set Sender IPv4 to","และ Sender TCP port เป็น":"and Sender TCP port to","แล้วเปิดการมองเห็นของ Source":"then make the source visible",
  "กลับมาที่เครื่องเกม ระบุ IP เครื่องสตรีม แล้วกดเริ่มแชร์ ตรวจภาพใน OBS ก่อนเริ่มไลฟ์":"On the gaming PC, enter the streaming PC IP and start sharing. Check OBS video before going live.",
  "หากเชื่อมต่อไม่ได้ ให้ตรวจว่าอยู่ในเครือข่ายเดียวกัน และไฟร์วอลล์อนุญาตการรับภาพจากเครื่องสตรีม":"If connection fails, check both PCs are on the same network and the firewall allows video reception from the streaming PC.",
  "มิกเซอร์":"Mixer","ไมค์":"Mic","รายแอป":"Apps","แผงเสียง":"Audio panels","ควบคุมเสียงเกม แชต เพลง และไมโครโฟน":"Control game, chat, music and microphone audio",
  "โปรไฟล์":"Profile","ย้อน / ทำซ้ำมิกซ์":"Undo / redo mix","ชื่อโปรไฟล์ใหม่":"New profile name","สร้าง":"Create","เริ่มส่งเสียง":"Start sending audio","หยุดส่งเสียง":"Stop sending audio",
  "ไมโครโฟน":"Microphone","ไมค์เครื่องเกม":"Gaming PC microphone","อุปกรณ์":"Device","ไม่เลือกไมค์":"No microphone selected","ไมค์ที่เลือกไม่พร้อม · เงียบ":"Selected microphone unavailable · silent",
  "เลือกไมค์บนเครื่องเกมเท่านั้น หากไม่พบไมค์ที่เลือกจะเงียบ เครื่องสตรีมไม่ต้องมีไมค์":"Choose a microphone on the gaming PC. If it is missing, output stays silent. The streaming PC needs no microphone.",
  "ทดสอบไมค์":"Test microphone","หยุดทดสอบไมค์":"Stop microphone test","การทดสอบจะเล่นเสียงกลับที่เครื่องเกม":"The microphone test plays back on the gaming PC",
  "ลักษณะเสียง":"Voice preset","ธรรมชาติ":"Raw","ออกอากาศ":"Broadcast","ชัดเจน":"Crisp","กำหนดเอง":"Custom","ไมโครโฟนขั้นสูง":"Advanced microphone settings",
  "โหมดรับเสียง":"Input mode","ตรวจจับเสียงพูด":"Voice activity","เปิดตลอด":"Always open","กดเพื่อพูด":"Push to talk","ปุ่มกดเพื่อพูด":"Push-to-talk key","เกณฑ์เสียงพูด (dB)":"Voice threshold (dB)",
  "ลดเสียงรบกวน RNNoise":"RNNoise noise reduction","กรองความถี่ต่ำ":"High-pass filter","เปิด EQ":"Enable EQ","เปิด Compressor":"Enable compressor","เปิด Limiter":"Enable limiter",
  "ลดเสียงขณะพูด":"Duck audio while speaking","ช่องที่ลดเสียง":"Channels to duck","เกม":"Game","แชต":"Chat","เพลง":"Music","ส่วนตัว":"Private","เกม + แชต":"Game + chat","เกม + เพลง":"Game + music","แชต + เพลง":"Chat + music","ทุกช่อง":"All channels","ระดับลดเสียง (dB)":"Duck amount (dB)",
  "บันทึกไมค์":"Save microphone","เสียงรายแอป":"Per-app audio","แยกหูฟังกับ OBS การปรับหูฟังเปลี่ยนเสียงของแอปใน Windows เท่านั้น ไม่เปลี่ยนเสียงระบบทั้งหมด":"Separate headphones and OBS. Headphone controls change this app in Windows, not the system master volume.",
  "ให้แอปใหม่เป็นส่วนตัว":"Keep new apps private","ปิดเสียง":"Mute","ปิดเสียง OBS":"Mute OBS","ปิดเสียงหูฟัง":"Mute headphones","หูฟัง":"Headphones","กันเสียงทุกโปรไฟล์":"Private in every profile","เชื่อมระดับ 0–100%":"Link levels 0–100%","เชื่อมระดับ":"Link levels","คืนระดับ 100%":"Reset levels to 100%","คืน 100%":"Reset to 100%",
  "จำค่าหูฟังไว้ · ใช้เมื่อแอปมีเซสชันเสียง":"Headphone setting saved · applies when an audio session is available","เปิดเกมหรือเล่นเสียงจากแอป เพื่อให้ปรากฏในรายการนี้":"Open a game or play app audio to list it here",
  "เลือกกล้องสำหรับ PulseLune Camera Receiver ใน OBS":"Choose a camera for PulseLune Camera Receiver in OBS","ตั้งค่ากล้อง":"Camera settings","เปิดใช้งานกล้อง":"Enable camera","กล้องค่าเริ่มต้น":"Default camera","ความละเอียด":"Resolution","กลับภาพแนวนอน":"Mirror video","ปิดภาพเพื่อความเป็นส่วนตัว":"Hide video for privacy","บันทึกค่ากล้อง":"Save camera settings",
  "ตัวอย่างภาพ":"Preview","เปิดกล้องเฉพาะเมื่อมีผู้รับหรือเปิดตัวอย่าง":"The camera opens only for a receiver or an enabled preview","เปิดตัวอย่าง":"Open preview","ปิดตัวอย่าง":"Close preview","ตัวอย่างกล้อง":"Camera preview","กล้องพักอยู่":"Camera on standby",
  "ตั้งค่าเครื่องสตรีมและเครือข่าย":"Set up the streaming PC and network","เครือข่าย":"Network","IPv4 ของเครื่อง OBS":"OBS PC IPv4","โหมดเครือข่าย":"Network mode","อัตโนมัติ":"Automatic","เปิด FEC สำหรับเสียง":"Enable audio FEC","ขนาดเฟรมเสียง":"Audio frame size","บันทึกเครือข่าย":"Save network settings","สถานะเครื่องเกม":"Gaming PC status","ชื่อเครื่อง":"PC name","ใช้เครือข่ายที่เชื่อถือได้ และอนุญาตพอร์ต 48280 บนเครื่องเกมสำหรับการรับภาพ":"Use a trusted network and allow port 48280 on the gaming PC for video reception",
  "ตัวเลือกการทำงานของ Sender":"Sender preferences","การทำงาน":"Behavior","ลดเอฟเฟกต์กระจกเพื่อประหยัดทรัพยากร":"Reduce glass effects to save resources","เริ่มส่งเสียงอัตโนมัติ":"Start sending audio automatically","พักการส่งเสียงเมื่อ OBS ไม่ได้เชื่อมต่อ":"Stand by when OBS is disconnected","เปิดเสียงย้อนกลับ":"Enable return audio","บันทึกการตั้งค่า":"Save settings","สลับโปรไฟล์ตามเกม":"Switch profiles by game","ระบุชื่อไฟล์เกมและโปรไฟล์ที่ต้องการใช้":"Enter a game executable and its profile","ชื่อไฟล์ .exe":"Executable name (.exe)","เพิ่มรายการ":"Add rule","ลบ":"Remove",
  "PulseLune Deck ในเครื่อง":"Local PulseLune Deck","ปิดไมค์":"Mute mic","เปิดไมค์":"Unmute mic","ฉุกเฉิน":"Panic","ออกจากโหมดฉุกเฉิน":"Exit Panic Mode","โหมดฉุกเฉิน · หยุดแหล่ง PulseLune":"Panic Mode · PulseLune sources stopped","ไมค์ปิด":"Mic muted","ไมค์ไม่ปิดเสียง":"Mic not muted",
  "ตรวจการเปลี่ยนมิกซ์":"Review mix changes","Mute รายการส่วนตัว กล้อง และสิทธิ์เริ่มแชร์คงค่าปัจจุบัน":"Mutes, privacy, camera and sharing permissions keep their current settings","ยกเลิก":"Cancel","ใช้มิกซ์นี้":"Apply this mix","เกม → OBS":"Game → OBS","แชต → OBS":"Chat → OBS","เพลง → OBS":"Music → OBS","ไมค์ → OBS":"Mic → OBS","ช่องเสียงรายแอป":"Per-app buses","ระดับเสียง OBS":"OBS level","ระดับหูฟัง":"Headphone level","ระดับเสียงรายแอป":"Per-app levels","การปรับแต่งไมโครโฟน":"Microphone processing","มิกซ์ตรงกับค่าปัจจุบัน":"The mix already matches the current settings",
  "ทดลองมิกเซอร์โดยไม่ใช้ไมค์":"Try the mixer without a microphone","แบบจำลองเงียบ · ไม่เปลี่ยนค่าจริง":"Silent model · live settings stay unchanged","ทดลองมิกเซอร์":"Try the mixer","ปิดแบบจำลอง":"Close simulation","สัญญาณจำลองเท่านั้น ไม่มีเสียงออก ไม่ใช้ไมค์ และไม่บันทึกค่าจริง แถบด้านล่างแสดงความแรงสัญญาณจำลอง":"Simulated signals only. No sound, microphone or live setting changes. The bars show simulated signal strength.",
  "จำลอง Panic · หยุดเสียงไป OBS":"Simulate Panic · stop OBS audio","แชตจำลอง":"Simulated chat","เกมจำลอง":"Simulated game","แอปใหม่จำลอง":"Simulated new app","แอปจำลอง":"Simulated app","ช่องเสียงจำลอง":"Simulated audio bus","ยังไม่อนุญาต":"Not allowed yet",
  "พักเสียงแอปเพื่อความเป็นส่วนตัว: แหล่งเสียง Windows รวมโปรเซสลูก จึงยังแยกสิทธิ์ไม่ได้ แบบจำลองมิกเซอร์ผ่านแล้ว แต่ยังไม่ใช่เสียงแอปจริง ไมค์ที่อนุญาตยังแยกได้":"App audio held for privacy: the Windows source includes child processes and cannot isolate their permissions. The mixer model is tested; real app capture is not certified. The approved microphone is separate.",
  "ชนิดแหล่งภาพ":"Source type","ทั้งจอ":"Full display","หน้าต่าง/เกมเฉพาะ":"Specific window or game","พื้นที่บนจอ":"Screen region","หน้าต่างที่ล็อกไว้":"Locked window","ดูตัวอย่างภาพตามสั่ง":"Request preview","กันภาพแอปนี้ทุกโปรไฟล์":"Block this app's video globally","เลือกหน้าต่างที่เปิดอยู่":"Choose an open window","ตัวอย่างภาพแหล่งที่จะแชร์":"Selected video source preview","ดูตัวอย่างไม่ได้":"Preview unavailable",
  "อัปเดตโปรแกรม":"Updates","พร้อมตรวจสอบรุ่นล่าสุดจาก GitHub Releases":"Ready to check GitHub Releases","Token สำหรับคลังส่วนตัว (ไม่บังคับ)":"Private repo token (optional)","GitHub Fine-grained PAT (อ่านอย่างเดียว)":"GitHub fine-grained PAT (read-only)","บันทึก Token":"Save token","ตรวจอัปเดต":"Check for updates","ดาวน์โหลดและติดตั้ง":"Download and install","กำลังตรวจอัปเดต…":"Checking for updates…","กำลังดาวน์โหลดและตรวจ SHA256…":"Downloading and verifying SHA256…",
  "ตรวจความพร้อม GPU และเครือข่าย":"GPU and network readiness","กดปุ่มเพื่อตรวจการ์ดจอและตัวเข้ารหัสจริง":"Click to probe your real GPU and encoders","ตรวจ GPU / Encoder":"Probe GPU / Encoder","ทดสอบความหน่วงเครือข่าย":"Test network latency","PulseLune Deck (มือถือ / แท็บเล็ต)":"PulseLune Deck (phone / tablet)","แผงควบคุมของ PulseLune เอง ไม่ต้องติดตั้งแอปเสริม ไม่พึ่ง UR-DECK":"Native PulseLune control deck — no extra app or UR-DECK needed","ลิงก์เปิดบนเครือข่ายเดียวกัน":"Open on your local network","เปิด PulseLune Deck":"Open PulseLune Deck","สร้างรหัสจับคู่ PIN":"Generate pairing PIN","ยกเลิกสิทธิ์":"Revoke","ยกเลิกสิทธิ์แล้ว":"Access revoked","สร้างรหัส PIN ใช้ครั้งเดียวแล้ว":"One-time pairing PIN generated",
  "ตัวช่วยตั้งค่า 60 วินาที":"60-Second Setup","ยังไม่ได้จับคู่กับปลั๊กอิน OBS":"Not paired with the OBS plugin yet","ฉาก OBS":"OBS scene","สลับฉาก":"Switch scene","บันทึก Replay":"Save Replay","เริ่มอัดคลิป":"Start Recording","หยุดอัดคลิป":"Stop Recording","อัปเดตสถานะ":"Refresh status","ยกเลิกการจับคู่":"Unpair","จับคู่ OBS Bridge (LAN / 2 เครื่อง)":"Pair OBS Bridge (LAN / 2 PCs)","IP เครื่อง OBS":"OBS PC IP","Bridge PIN 6 หลัก":"6-digit Bridge PIN","จับคู่ด้วย PIN":"Pair with PIN","จับคู่อัตโนมัติ (เครื่องเดียวกัน)":"Auto-pair (same PC)","สแกนด้วยกล้องมือถือเพื่อเปิดและกรอก PIN อัตโนมัติ (ใช้ได้ครั้งเดียว 120 วินาที)":"Scan with your phone camera to open and auto-fill the PIN (single-use, 120s)","เชื่อมต่อเครื่องเกมกับ OBS และสร้าง PulseLune Deck บนมือถือในไม่กี่ขั้นตอน":"Link your gaming PC to OBS and set up PulseLune Deck on your phone in a few steps","1. เชื่อมต่อ OBS Control Bridge":"1. Connect OBS Control Bridge","2. สร้างฉาก OBS และฉาก BRB อัตโนมัติ":"2. Auto-create OBS & BRB scenes","เพิ่ม Game / Chat / Mic / Music / Webcam / Screen และฉาก PulseLune BRB":"Adds Game / Chat / Mic / Music / Webcam / Screen sources and the PulseLune BRB scene","ตั้งค่าฉาก OBS ในคลิกเดียว":"One-click OBS scene setup","3. ตรวจ GPU และความหน่วงเครือข่าย":"3. Probe GPU and network latency","ตรวจตัวเข้ารหัสจริงและ latency ก่อนเริ่มไลฟ์":"Checks real hardware encoders and latency before going live","ตรวจความพร้อมตอนนี้":"Check readiness now","4. สแกน QR เปิด PulseLune Deck บนมือถือ":"4. Scan QR to open PulseLune Deck","คุมไมค์ ฉาก OBS Replay และ Panic BRB จากมือถือได้เลย":"Control mic, OBS scenes, Replay and Panic BRB from your phone","สร้าง QR Code":"Generate QR Code","จับคู่เครื่องเดียวกันทันที":"Auto-pair same PC now","ยังไม่เชื่อมต่อ":"Not connected","สลับฉาก OBS แล้ว":"Switched OBS scene","บันทึก Replay แล้ว":"Replay saved","เริ่มบันทึกใน OBS แล้ว":"OBS recording started","หยุดบันทึกใน OBS แล้ว":"OBS recording stopped","ยืนยันหยุดบันทึกวิดีโอใน OBS?":"Confirm stopping OBS recording?","ยกเลิกการจับคู่ OBS แล้ว":"OBS bridge unpaired","จับคู่ OBS Bridge สำเร็จ":"OBS Bridge paired","จับคู่ OBS เครื่องเดียวกันสำเร็จ":"Local OBS Bridge paired","ตั้งค่าฉาก OBS เสร็จแล้ว":"OBS scene setup complete","Panic BRB ทำงานทั้งเครื่องเกมและ OBS แล้ว":"Panic BRB engaged on both Gaming PC and OBS",
  "ตรวจพร้อมไลฟ์ในคลิกเดียว":"Quick pre-live check","วาดกรอบปิดบัง (Privacy Mask)":"Draw Privacy Mask","วาดกรอบเลือกพื้นที่ (Crop)":"Draw Crop Region","ล้างกรอบปิดบัง":"Clear masks","โหมดวาดกรอบ":"Draw mode","ตัวเข้ารหัส / คุณภาพ":"Codec / Quality","กราฟ FPS / Mbps สด":"Live FPS / Mbps trend","ปรับแต่งปุ่ม PulseLune Deck":"Customize PulseLune Deck","โหลดผังปุ่ม":"Load layout","เพิ่มปุ่ม":"Add button","บันทึกผัง Deck":"Save Deck layout","เพิ่มกรอบปิดบังแล้ว":"Privacy mask added","ตั้งกรอบ Crop พื้นที่แล้ว":"Crop region saved","ล้างกรอบปิดบังแล้ว":"Privacy masks cleared","โหลดผังปุ่ม Deck แล้ว":"Deck layout loaded","บันทึกผัง Deck แล้ว":"Deck layout saved","กดโหลดผังปุ่มก่อน":"Load layout first","กรอกชื่อปุ่มและคำสั่งให้ครบ":"Enter both button label and action",
  "ตัวเข้ารหัส (Codec)":"Encoder (Codec)","อัตโนมัติ (แนะนำ · GPU 0-Copy)":"Auto (Recommended · GPU 0-Copy)","H.264 Hardware":"H.264 Hardware","HEVC / H.265 Hardware":"HEVC / H.265 Hardware","CPU JPEG สำรอง":"CPU JPEG fallback","บิตเรต (Mbps · 0 = อัตโนมัติ)":"Bitrate (Mbps · 0 = Auto)",
  "โปรโตคอลส่งภาพ":"Video transport","อัตโนมัติ (UDP + FEC + PLI)":"Auto (UDP + FEC + PLI)","UDP + FEC (Wi-Fi / LAN หน่วงต่ำ)":"UDP + FEC (Low-latency Wi-Fi / LAN)","TCP (เครือข่ายจำกัด Firewall)":"TCP (Strict firewall fallback)",
  "ปิดโปรแกรม":"Quit","เชื่อมต่อเครื่องนี้":"Connect this PC","เครื่อง OBS ที่พบในเครือข่าย":"Discovered OBS PCs","จับคู่เครื่องเดียวกันทันที (1 คลิก)":"Pair same PC (1-click)","ตรวจสถานะอีกครั้ง":"Refresh status","อัปเดตทันที (ไม่ต้องติดตั้งใหม่)":"Update now (in-app silent)",
  "แหล่ง Windows นี้ยังแยกหูฟังจากเสียงจับก่อนมิกซ์ไม่ได้ การลดหูฟังขณะส่งแอปเข้า OBS จะถูกปฏิเสธ":"This Windows source cannot isolate headphone attenuation from captured audio. Headphone attenuation is refused while that app is sent to OBS.",
  "ค้นหาการตั้งค่าทุกหน้า":"Search all settings","เช่น ไมค์ กล้อง เครือข่าย":"For example: microphone, camera, network","ไม่พบการตั้งค่าที่ตรงกัน":"No matching settings","ภาษา":"Language",
  "ตรวจสอบการแชร์":"Check sharing","กำลังส่งภาพ":"Sending video","กำลังเตรียมภาพ":"Preparing video","กำลังรอ OBS":"Waiting for OBS","เชื่อมต่อแล้ว":"Connected","ยังไม่เชื่อมต่อ OBS":"OBS disconnected","กำลังเริ่มจับภาพ":"Starting capture","เชื่อมต่อแล้ว กดเริ่มเพื่อแชร์ทั้งจอ":"Connected. Start to share the whole display.","เลือกจอและระบุ IP เครื่องสตรีมเพื่อส่งภาพเข้า OBS":"Choose a display and streaming PC IP to send video to OBS","เลือกจอที่ต้องการแชร์":"Choose a display to share","จอเดิมไม่พร้อม กรุณาเลือกจอใหม่":"Previous display unavailable. Choose another display.","ไม่พบจอภาพ":"No displays found","เครือข่ายภายใน":"Local network",
  "ค่าเริ่มต้น":"Default","· ปิดอยู่":"· not running","ไม่ส่งออก":"Not sent","กำลังบันทึก…":"Saving…","บันทึกแล้ว":"Saved","บันทึกไม่สำเร็จ":"Save failed","ยังไม่บันทึก":"Unsaved","คัดลอก IP แล้ว":"IP copied","ยังไม่พบ IP":"No IP found yet","เปลี่ยนมิกซ์แล้ว":"Mix changed","คืนมิกซ์แล้ว โดยรักษา Mute และรายการส่วนตัว":"Mix restored; mutes and privacy preserved","สร้างโปรไฟล์แล้ว":"Profile created","บันทึกไมค์แล้ว":"Microphone saved","บันทึกลักษณะเสียงแล้ว":"Voice preset saved","เพิ่มรายการแล้ว":"Rule added","ลบรายการแล้ว":"Rule removed","บันทึกกล้องแล้ว":"Camera saved","บันทึกเครือข่ายแล้ว":"Network settings saved","บันทึกการตั้งค่าแล้ว":"Settings saved","บันทึกระดับเสียงแล้ว":"Level saved","เปลี่ยนสถานะเสียงแล้ว":"Audio state changed","เปิดใช้งานกล้องและปิดโหมดความเป็นส่วนตัวก่อน":"Enable the camera and turn off camera privacy first",
  "กรุณาระบุชื่อโปรไฟล์":"Enter a profile name","กรุณาระบุชื่อไฟล์เกม":"Enter the game executable name","กรุณาระบุ IPv4 ที่ถูกต้อง":"Enter a valid IPv4 address","กรุณาระบุ IPv4 ของเครื่อง OBS ก่อน":"Enter the OBS PC IPv4 address first","กรุณาเลือกจอที่พร้อมใช้งาน":"Choose an available display","ตรวจสอบ IPv4 ของเครื่อง OBS":"Check the OBS PC IPv4 address","เปิด PulseLune Screen Receiver ใน OBS เพื่อรับภาพ":"Open PulseLune Screen Receiver in OBS to receive video","ตรวจสอบ Sender ในถาดระบบก่อนแชร์":"Check Sender in the system tray before sharing","ติดต่อ Sender ไม่ได้":"Cannot reach Sender","เชื่อมต่อไม่ได้":"Cannot connect","เกิดข้อผิดพลาด":"An error occurred",
  "หยุดแหล่งจริงก่อนเปิดแบบจำลอง":"Stop live sources before opening the simulation","ปิดแบบจำลองเพราะเริ่มแหล่งจริงแล้ว":"Simulation closed because a live source started","หยุดแหล่ง PulseLune แล้ว · แหล่งที่ต่อ OBS โดยตรงต้องตรวจแยก":"PulseLune sources stopped. Check sources connected directly to OBS separately.","ออกจากโหมดฉุกเฉิน? ภาพและเสียงยังหยุดอยู่ ต้องเริ่มแชร์อีกครั้งเอง":"Exit Panic Mode? Video and audio stay stopped. Start sharing again explicitly."
 };
 let language="th",observer=null;
 const originals=new WeakMap(),attributes=new WeakMap();
 const skip=el=>!el||el.closest("script,style,svg,[data-no-i18n]");
 function text(value){
  if(language!=="en"||!value)return value;
  const trim=value.trim(),direct=en[trim];
  if(direct)return value.replace(trim,direct);
  const rules=[
   [/^ระดับเสียง (เกม|แชต|เพลง|ไมโครโฟน)$/,(_,label)=>"Audio level: "+en[label]],
   [/^จอ (\d+)(.*)$/,"Display $1$2"],[/^(\d+) จอ$/,"$1 displays"],[/^พบ (\d+) เครื่อง$/,"$1 PCs found"],
   [/^(.+) · ปิดอยู่$/,"$1 · not running"],[/^Windows ปัจจุบัน (.+)$/,(_,rest)=>"Windows now "+rest.replace(/ · ปิดเสียง$/," · muted")],[/ · ปิดเสียง$/," · muted"],
   [/^กล้องทำงาน · (\d+) ผู้รับใน OBS$/,"Camera active · $1 OBS receivers"],[/^ช่องเสียง (.+)$/,"Audio bus: $1"],
   [/^หูฟัง ([\d.]+%) · OBS ([\d.]+%) ของสัญญาณเต็ม$/,"Headphones $1 · OBS $2 of full scale"],
   [/^กำลังส่งทั้งจอไปยัง (.*)$/,"Sending the whole display to $1"],[/^สูงสุด (.*)$/,"Up to $1"],
   [/^(.+) จะเปลี่ยนตามโปรไฟล์$/,"$1 will follow the profile"],
   [/^obs_level เปอร์เซ็นต์ (.*)$/,"OBS level (%): $1"],[/^headphone_level เปอร์เซ็นต์ (.*)$/,"Headphone level (%): $1"],
   [/^ระดับเสียง (.*)$/,"Audio level: $1"],[/^ส่งเข้า OBS (.*)$/,"Send to OBS: $1"],[/^เปอร์เซ็นต์ (.*)$/,"Level (%): $1"]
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
