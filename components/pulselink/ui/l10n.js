// Translate product copy only. User names, device names and editable values stay exact.
window.PulseLocale=(()=>{
 const en={
  "แชร์หน้าจอ":"Screen sharing","เสียง":"Audio","กล้อง":"Camera","การเชื่อมต่อ":"Connection","ตั้งค่า":"Settings","เมนูหลัก":"Main navigation",
  "กำลังตรวจสอบ":"Checking","กำลังตรวจสอบอุปกรณ์…":"Checking devices…","กำลังตรวจสถานะ…":"Checking status…",
  "เริ่มแชร์หน้าจอ":"Start sharing screen","หยุดแชร์":"Stop sharing","ภาพจากเครื่องเกม":"Gaming PC video","ค้นหาจอใหม่":"Refresh displays",
  "หน้าจอที่จะแชร์":"Display to share","หน้าจอ":"Display","คุณภาพการส่ง":"Video quality","เลือกคุณภาพ":"Choose quality",
  "ประหยัด":"Eco","สมดุล":"Balanced","ลื่นไหล":"Smooth","ปรับคุณภาพอัตโนมัติเมื่อส่งภาพไม่ทัน":"Adapt quality when video cannot keep up",
  "ตั้งค่าภาพขั้นสูง":"Advanced video settings","ความกว้างสูงสุด":"Maximum width","เฟรมต่อวินาที":"Frames per second","เฟรมเรต":"Frame rate",
  "คุณภาพ JPEG":"JPEG quality","ค่าสูงใช้เครือข่ายและ CPU มากขึ้น":"Higher values use more network and CPU",
  "เชื่อมต่อ OBS":"Connect OBS","เชื่อม OBS":"OBS PC","กล้องพักอยู่ — กด \"เปิดตัวอย่าง\" เพื่อเช็กภาพ":"Camera idle — click \"Open preview\" to test","IP เครื่องสตรีมที่อนุญาต":"Allowed streaming PC IP","เลือกเครื่องที่พบ หรือกรอก IPv4":"Choose a discovered PC or enter IPv4",
  "IP เครื่องเกมสำหรับใส่ใน OBS":"Gaming PC IP to enter in OBS","คัดลอก IP":"Copy IP","คัดลอก IP เครื่องเกม":"Copy gaming PC IP",
  "วิธีเพิ่มแหล่งภาพใน OBS ›":"Add a video source in OBS ›","ใช้เฉพาะเครือข่ายที่ไว้ใจได้ ภาพและเสียงยังไม่เข้ารหัส":"Trusted networks only. Video and audio are not encrypted yet.",
  "ภาพที่ส่ง":"Video sent","อัตราส่งข้อมูล":"Data rate","คุณภาพ JPEG ที่ใช้":"Current JPEG quality","ความละเอียด":"Resolution",
  "ตั้งค่าบนเครื่องสตรีม":"Set up the streaming PC","ปิดแอพ":"Quit","ปิดหน้าต่าง":"Close dialog","ปิดโปรแกรมถาวร":"Quit application",
  "ปิด OBS แล้วติดตั้ง PulseLune Studio โดยเลือก":"Close OBS and install PulseLune Studio with","เปิด OBS ไปที่ Sources กด + แล้วเลือก":"Open OBS, go to Sources, click + and select",
  "ตั้ง Sender IPv4 เป็น":"Set Sender IPv4 to","และ Sender TCP port เป็น":"and Sender TCP port to","แล้วเปิดการมองเห็นของ Source":"then make the source visible",
  "กลับมาที่เครื่องเกม ระบุ IP เครื่องสตรีม แล้วกดเริ่มแชร์ ตรวจภาพใน OBS ก่อนเริ่มไลฟ์":"On the gaming PC, enter the streaming PC IP and start sharing. Check OBS video before going live.",
  "หากเชื่อมต่อไม่ได้ ให้ตรวจว่าอยู่ในเครือข่ายเดียวกัน และไฟร์วอลล์อนุญาตการรับภาพจากเครื่องสตรีม":"If connection fails, check both PCs are on the same network and the firewall allows video reception from the streaming PC.",
  "มิกเซอร์":"Mixer","ไมค์":"Mic","รายแอป":"Apps","แผงเสียง":"Audio panels","ควบคุมเสียงเกม แชต เพลง และไมโครโฟน":"Control game, chat, music and microphone audio",
  "โปรไฟล์":"Profile","ย้อน / ทำซ้ำมิกซ์":"Undo / redo mix","ชื่อโปรไฟล์ใหม่":"New profile name","สร้าง":"Create","เริ่มส่งเสียง":"Start sending audio","หยุดส่งเสียง":"Stop sending audio",
  "ไมโครโฟน":"Microphone","ไมค์เครื่องเกม":"Gaming PC microphone","อุปกรณ์":"Device","อุปกรณ์ไมโครโฟน":"Microphone device",
  "ไม่เลือกไมค์":"No microphone selected","ไมค์ที่เลือกไม่พร้อม · เงียบ":"Selected microphone unavailable · silent",
  "เลือกไมค์บนเครื่องเกมเท่านั้น หากไม่พบไมค์ที่เลือกจะเงียบ เครื่องสตรีมไม่ต้องมีไมค์":"Choose a microphone on the gaming PC. If it is missing, output stays silent. The streaming PC needs no microphone.",
  "ทดสอบไมค์":"Test microphone","หยุดทดสอบไมค์":"Stop microphone test","การทดสอบจะเล่นเสียงกลับที่เครื่องเกม":"The microphone test plays back on the gaming PC",
  "ลักษณะเสียง":"Voice preset","ธรรมชาติ":"Raw","ออกอากาศ":"Broadcast","ออกอากาศ (แนะนำ)":"Broadcast (Recommended)","ชัดเจน":"Crisp","กำหนดเอง":"Custom","กำหนดเอง (คงค่าเดิม)":"Custom (keep current)",
  "ไมโครโฟนขั้นสูง":"Advanced microphone settings","โหมดรับเสียง":"Input mode","ตรวจจับเสียงพูด":"Voice activity","เปิดตลอด":"Always open","กดเพื่อพูด":"Push to talk",
  "ปุ่มกดเพื่อพูด":"Push-to-talk key","ปุ่ม PTT":"PTT key","เกณฑ์เสียงพูด (dB)":"Voice threshold (dB)","เกณฑ์ (dB)":"Threshold (dB)",
  "ลดเสียงรบกวน RNNoise":"RNNoise noise reduction","กรองความถี่ต่ำ":"High-pass filter","เปิด EQ":"Enable EQ","เปิด Compressor":"Enable compressor","Compressor":"Compressor","Limiter":"Limiter","เปิด Limiter":"Enable limiter",
  "ลดเสียงขณะพูด":"Duck audio while speaking","ช่องที่ลดเสียง":"Channels to duck","ช่องที่ลด":"Duck target","ลดลง (dB)":"Reduction (dB)",
  "เกม":"Game","แชต":"Chat","เพลง":"Music","ส่วนตัว":"Private","เกม + แชต":"Game + chat","เกม + เพลง":"Game + music","แชต + เพลง":"Chat + music","ทุกช่อง":"All channels","ระดับลดเสียง (dB)":"Duck amount (dB)",
  "บันทึกไมค์":"Save microphone","เสียงรายแอป":"Per-app audio","แยกหูฟังกับ OBS การปรับหูฟังเปลี่ยนเสียงของแอปใน Windows เท่านั้น ไม่เปลี่ยนเสียงระบบทั้งหมด":"Separate headphones and OBS. Headphone controls change this app in Windows, not the system master volume.",
  "ให้แอปใหม่เป็นส่วนตัว":"Keep new apps private","ปิดเสียง":"Mute","ปิดเสียงแล้ว":"Muted","เปิดอยู่":"Live","ปิดเสียง OBS":"Mute OBS","ปิดเสียงหูฟัง":"Mute headphones",
  "หูฟัง":"Headphones","กันเสียงทุกโปรไฟล์":"Private in every profile","กันส่วนตัว":"Private lock","เชื่อมระดับ 0–100%":"Link levels 0–100%","เชื่อมระดับ":"Link levels","คืนระดับ 100%":"Reset levels to 100%","คืน 100%":"Reset to 100%",
  "จำค่าหูฟังไว้ · ใช้เมื่อแอปมีเซสชันเสียง":"Headphone setting saved · applies when an audio session is available","เปิดเกมหรือเล่นเสียงจากแอป เพื่อให้ปรากฏในรายการนี้":"Open a game or play app audio to list it here",
  "เลือกกล้องสำหรับ PulseLune Camera Receiver ใน OBS":"Choose a camera for PulseLune Camera Receiver in OBS","ตั้งค่ากล้อง":"Camera settings","เปิดใช้งานกล้อง":"Enable camera","เลือกกล้อง":"Choose camera","กล้องค่าเริ่มต้น":"Default camera",
  "กลับภาพแนวนอน":"Mirror video","ปิดภาพเพื่อความเป็นส่วนตัว":"Hide video for privacy","บันทึกค่ากล้อง":"Save camera settings",
  "ตัวอย่างภาพ":"Preview","เปิดกล้องเฉพาะเมื่อมีผู้รับหรือเปิดตัวอย่าง":"The camera opens only for a receiver or an enabled preview","เปิดตัวอย่าง":"Open preview","ปิดตัวอย่าง":"Close preview","ตัวอย่างกล้อง":"Camera preview","ตัวอย่างหน้าจอ":"Screen preview","กล้องพักอยู่":"Camera on standby","กล้องทำงาน":"Camera active",
  "ตั้งค่าเครื่องสตรีมและเครือข่าย":"Set up the streaming PC and network","เครือข่าย":"Network","IPv4 ของเครื่อง OBS":"OBS PC IPv4","IPv4 เครื่อง OBS":"OBS PC IPv4",
  "โหมดเครือข่าย":"Network mode","อัตโนมัติ":"Automatic","เปิด FEC สำหรับเสียง":"Enable audio FEC","ขนาดเฟรมเสียง":"Audio frame size","บันทึกเครือข่าย":"Save network settings","สถานะเครื่องเกม":"Gaming PC status","ชื่อเครื่อง":"PC name",
  "ใช้เครือข่ายที่เชื่อถือได้ และอนุญาตพอร์ต 48280 บนเครื่องเกมสำหรับการรับภาพ":"Use a trusted network and allow port 48280 on the gaming PC for video reception",
  "ตัวเลือกการทำงานของ Sender":"Sender preferences","การทำงาน":"Behavior","ลดเอฟเฟกต์กระจกเพื่อประหยัดทรัพยากร":"Reduce glass effects to save resources","เริ่มส่งเสียงอัตโนมัติ":"Start sending audio automatically","พักการส่งเสียงเมื่อ OBS ไม่ได้เชื่อมต่อ":"Stand by when OBS is disconnected","เปิดเสียงย้อนกลับ":"Enable return audio","บันทึกการตั้งค่า":"Save settings",
  "สลับโปรไฟล์ตามเกม":"Switch profiles by game","ระบุชื่อไฟล์เกมและโปรไฟล์ที่ต้องการใช้":"Enter a game executable and its profile","ชื่อไฟล์ .exe":"Executable name (.exe)","เพิ่มรายการ":"Add rule","ลบ":"Remove",
  "PulseLune Deck ในเครื่อง":"Local PulseLune Deck","ปิดไมค์":"Mute mic","เปิดไมค์":"Unmute mic","ฉุกเฉิน":"Panic","ออกจากโหมดฉุกเฉิน":"Exit Panic Mode","โหมดฉุกเฉิน · หยุดแหล่ง PulseLune":"Panic Mode · PulseLune sources stopped","ไมค์ปิด":"Mic muted","ไมค์ไม่ปิดเสียง":"Mic not muted",
  "ตรวจการเปลี่ยนมิกซ์":"Review mix changes","Mute รายการส่วนตัว กล้อง และสิทธิ์เริ่มแชร์คงค่าปัจจุบัน":"Mutes, privacy, camera and sharing permissions keep their current settings","Mute รายการส่วนตัว และสิทธิ์แชร์คงค่าเดิม":"Mutes, privacy and sharing permissions stay unchanged",
  "ยกเลิก":"Cancel","ใช้มิกซ์นี้":"Apply this mix","เกม → OBS":"Game → OBS","แชต → OBS":"Chat → OBS","เพลง → OBS":"Music → OBS","ไมค์ → OBS":"Mic → OBS","ช่องเสียงรายแอป":"Per-app buses","ระดับเสียง OBS":"OBS level","ระดับหูฟัง":"Headphone level","ระดับเสียงรายแอป":"Per-app levels","การปรับแต่งไมโครโฟน":"Microphone processing","มิกซ์ตรงกับค่าปัจจุบัน":"The mix already matches the current settings",
  "ทดลองมิกเซอร์โดยไม่ใช้ไมค์":"Try the mixer without a microphone","ทดลองมิกเซอร์จำลอง":"Silent Mixer Simulation","แบบจำลองเงียบ · ไม่เปลี่ยนค่าจริง":"Silent model · live settings stay unchanged","ทดลองมิกเซอร์":"Try the mixer","ปิดแบบจำลอง":"Close simulation",
  "สัญญาณจำลองเท่านั้น ไม่กระทบเสียงจริง":"Simulated signals only. Live audio and settings stay unchanged.",
  "จำลอง Panic · หยุดเสียงไป OBS":"Simulate Panic · stop OBS audio","จำลอง Panic":"Simulate Panic","แชตจำลอง":"Simulated chat","เกมจำลอง":"Simulated game","แอปใหม่จำลอง":"Simulated new app","แอปจำลอง":"Simulated app","ช่องเสียงจำลอง":"Simulated audio bus","ยังไม่อนุญาต":"Not allowed yet",
  "พักเสียงแอปเพื่อความเป็นส่วนตัว: แหล่งเสียง Windows รวมโปรเซสลูก จึงยังแยกสิทธิ์ไม่ได้ แบบจำลองมิกเซอร์ผ่านแล้ว แต่ยังไม่ใช่เสียงแอปจริง ไมค์ที่อนุญาตยังแยกได้":"App audio held for privacy: the Windows source includes child processes and cannot isolate their permissions. The mixer model is tested; real app capture is not certified. The approved microphone is separate.",
  "ชนิดแหล่งภาพ":"Source type","ทั้งจอ":"Full display","หน้าต่าง/เกมเฉพาะ":"Specific window or game","พื้นที่บนจอ":"Screen region","หน้าต่างที่ล็อกไว้":"Locked window","ดูตัวอย่างภาพตามสั่ง":"Request preview","กันภาพแอปนี้ทุกโปรไฟล์":"Block this app's video globally","เลือกหน้าต่างที่เปิดอยู่":"Choose an open window","ตัวอย่างภาพแหล่งที่จะแชร์":"Selected video source preview","ดูตัวอย่างไม่ได้":"Preview unavailable",
  "อัปเดตโปรแกรม":"Updates","พร้อมตรวจสอบรุ่นล่าสุดจาก GitHub Releases":"Ready to check GitHub Releases","Token สำหรับคลังส่วนตัว (ไม่บังคับ)":"Private repo token (optional)","Token คลังส่วนตัว (ไม่จำเป็นแล้ว)":"Private repo token (no longer needed)","GitHub Fine-grained PAT (อ่านอย่างเดียว)":"GitHub fine-grained PAT (read-only)","บันทึก Token":"Save token","ตรวจอัปเดต":"Check for updates","ดาวน์โหลดและติดตั้ง":"Download and install","กำลังตรวจอัปเดต…":"Checking for updates…","กำลังดาวน์โหลดและตรวจ SHA256…":"Downloading and verifying SHA256…",
  "ตรวจความพร้อม GPU และเครือข่าย":"GPU and network readiness","กดปุ่มเพื่อตรวจการ์ดจอและตัวเข้ารหัสจริง":"Click to probe your real GPU and encoders","ตรวจ GPU / Encoder":"Probe GPU / Encoder","ทดสอบความหน่วงเครือข่าย":"Test network latency",
  "PulseLune Deck (มือถือ / แท็บเล็ต)":"PulseLune Deck (phone / tablet)","แผงควบคุมของ PulseLune เอง ไม่ต้องติดตั้งแอปเสริม ไม่พึ่ง UR-DECK":"Native PulseLune control deck — no extra app or UR-DECK needed","ลิงก์เปิดบนเครือข่ายเดียวกัน":"Open on your local network","เปิด PulseLune Deck":"Open PulseLune Deck","สร้างรหัสจับคู่ PIN":"Generate pairing PIN","ยกเลิกสิทธิ์":"Revoke","ยกเลิกสิทธิ์แล้ว":"Access revoked","สร้างรหัส PIN ใช้ครั้งเดียวแล้ว":"One-time pairing PIN generated",
  "ตัวช่วยตั้งค่า 60 วินาที":"60-Second Setup","ยังไม่ได้จับคู่กับปลั๊กอิน OBS":"Not paired with the OBS plugin yet","ยังไม่ได้จับคู่กับปลั๊กอิน OBS — ใช้งานเสียงและภาพได้ทันทีหลังเลือกเครื่องสตรีม":"OBS Control Bridge not paired — audio and video work right after picking your streaming PC",
  "ฉาก OBS":"OBS scene","สลับฉาก":"Switch scene","บันทึก Replay":"Save Replay","เริ่มอัดคลิป":"Start Recording","หยุดอัดคลิป":"Stop Recording","อัปเดตสถานะ":"Refresh status","อัปเดตสถานะ OBS":"Refresh OBS status","ยกเลิกการจับคู่":"Unpair","จับคู่ OBS Bridge (LAN / 2 เครื่อง)":"Pair OBS Bridge (LAN / 2 PCs)","IP เครื่อง OBS":"OBS PC IP","Bridge PIN 6 หลัก":"6-digit Bridge PIN","จับคู่ด้วย PIN":"Pair with PIN","จับคู่อัตโนมัติ (เครื่องเดียวกัน)":"Auto-pair (same PC)",
  "สแกนด้วยกล้องมือถือเพื่อเปิดและกรอก PIN อัตโนมัติ (ใช้ได้ครั้งเดียว 120 วินาที)":"Scan with your phone camera to open and auto-fill the PIN (single-use, 120s)","เชื่อมต่อเครื่องเกมกับ OBS และสร้าง PulseLune Deck บนมือถือในไม่กี่ขั้นตอน":"Link your gaming PC to OBS and set up PulseLune Deck on your phone in a few steps",
  "1. เชื่อมต่อเครื่องสตรีม (OBS PC)":"1. Connect Streaming PC (OBS)","เปิด OBS Studio บนเครื่องสตรีมที่มีปลั๊กอิน PulseLune Studio — ระบบค้นหาอัตโนมัติบนพอร์ต 48309":"Open OBS Studio with the PulseLune plugin on your streaming PC — auto-discovery runs on port 48309",
  "หรือกรอก IPv4 เครื่องสตรีมด้วยตัวเอง":"Or enter the streaming PC IPv4 manually","หรือระบุ IP เครื่องสตรีม":"Or enter streaming PC IP","เช่น 192.168.1.41":"e.g. 192.168.1.41","กำลังค้นหาเครื่องสตรีมในเครือข่าย…":"Searching for streaming PCs on LAN…","กำลังค้นหาเครื่องสตรีมบนพอร์ต 48309…":"Searching for streaming PCs on port 48309…","กำลังค้นหา OBS อัตโนมัติ (พอร์ต 48309)…":"Auto-discovering OBS PCs (port 48309)…",
  "2. ตั้งค่าแชร์หน้าจอ & ทดสอบภาพจริง":"2. Configure Screen & Preview","เลือกจอที่ต้องการส่งเข้า OBS และความลื่นไหลเริ่มต้น (แนะนำ 60 FPS GPU Zero-Copy)":"Choose the display to send to OBS and target frame rate (60 FPS GPU Zero-Copy recommended)",
  "60 FPS (แนะนำ)":"60 FPS (Recommended)","กด \"ดูภาพตัวอย่างตอนนี้\" เพื่อเช็กภาพก่อนเริ่ม":"Click \"Preview screen now\" to verify before starting",
  "3. ตั้งค่าไมโครโฟน & ทดสอบเสียง":"3. Configure Microphone & Test","เลือกไมค์หลักบนเครื่องเกมและลักษณะเสียงที่ต้องการ (ข้ามได้หากไม่มีไมค์)":"Pick your Gaming PC microphone and voice tone (skip if you have no mic)",
  "4. ตั้งค่ากล้อง (ข้ามได้)":"4. Configure Camera (Optional)","เปิดใช้เฉพาะเมื่อต้องการส่งเว็บแคมจากเครื่องเกมไปเข้า OBS":"Enable only if relaying your Gaming PC webcam into OBS",
  "5. จับคู่ PulseLune Deck บนมือถือ (ไม่บังคับ)":"5. Pair PulseLune Deck on Mobile (Optional)","สแกน QR ด้วยกล้องมือถือ เพื่อคุมไมค์ ฉาก OBS และฟีดเดอร์ 4 ช่องได้ทันที":"Scan the QR with your phone camera to control mic, OBS scenes and 4-bus faders",
  "หรือกดเสร็จสิ้นแล้วค่อยกลับมาตั้งค่าในหน้า กล้อง & Deck ภายหลัง":"Or click Finish and set it up later in Camera & Deck",
  "ยังไม่เชื่อมต่อ":"Not connected","สลับฉาก OBS แล้ว":"Switched OBS scene","บันทึก Replay แล้ว":"Replay saved","เริ่มบันทึกใน OBS แล้ว":"OBS recording started","หยุดบันทึกใน OBS แล้ว":"OBS recording stopped","ยืนยันหยุดบันทึกวิดีโอใน OBS?":"Confirm stopping OBS recording?","ยกเลิกการจับคู่ OBS แล้ว":"OBS bridge unpaired","จับคู่ OBS Bridge สำเร็จ":"OBS Bridge paired","จับคู่ OBS เครื่องเดียวกันสำเร็จ":"Local OBS Bridge paired","ตั้งค่าฉาก OBS เสร็จแล้ว":"OBS scene setup complete","Panic BRB ทำงานทั้งเครื่องเกมและ OBS แล้ว":"Panic BRB engaged on both Gaming PC and OBS",
  "ตรวจพร้อมไลฟ์ในคลิกเดียว":"Quick pre-live check","วาดกรอบปิดบัง (Privacy Mask)":"Draw Privacy Mask","วาดกรอบเลือกพื้นที่ (Crop)":"Draw Crop Region","ล้างกรอบปิดบัง":"Clear masks","โหมดวาดกรอบ":"Draw mode","ตัวเข้ารหัส / คุณภาพ":"Codec / Quality","กราฟ FPS / Mbps สด":"Live FPS / Mbps trend","ปรับแต่งปุ่ม PulseLune Deck":"Customize PulseLune Deck","โหลดผังปุ่ม":"Load layout","เพิ่มปุ่ม":"Add button","บันทึกผัง Deck":"Save Deck layout","เพิ่มกรอบปิดบังแล้ว":"Privacy mask added","ตั้งกรอบ Crop พื้นที่แล้ว":"Crop region saved","ล้างกรอบปิดบังแล้ว":"Privacy masks cleared","โหลดผังปุ่ม Deck แล้ว":"Deck layout loaded","บันทึกผัง Deck แล้ว":"Deck layout saved","กดโหลดผังปุ่มก่อน":"Load layout first","กรอกชื่อปุ่มและคำสั่งให้ครบ":"Enter both button label and action",
  "ตัวเข้ารหัส (Codec)":"Encoder (Codec)","อัตโนมัติ (แนะนำ · GPU 0-Copy)":"Auto (Recommended · GPU 0-Copy)","อัตโนมัติ (GPU 0-Copy)":"Auto (GPU 0-Copy)","H.264 Hardware":"H.264 Hardware","H.264 HW":"H.264 HW","HEVC / H.265 Hardware":"HEVC / H.265 Hardware","HEVC / H.265 HW":"HEVC / H.265 HW","CPU JPEG สำรอง":"CPU JPEG fallback","บิตเรต (Mbps · 0 = อัตโนมัติ)":"Bitrate (Mbps · 0 = Auto)",
  "โปรโตคอลส่งภาพ":"Video transport","อัตโนมัติ (UDP + FEC + PLI)":"Auto (UDP + FEC + PLI)","UDP + FEC (Wi-Fi / LAN หน่วงต่ำ)":"UDP + FEC (Low-latency Wi-Fi / LAN)","UDP + FEC (หน่วงต่ำสุด)":"UDP + FEC (Lowest latency)","TCP (เครือข่ายจำกัด Firewall)":"TCP (Strict firewall fallback)","TCP (Strict Firewall)":"TCP (Strict Firewall)",
  "ปิดโปรแกรม":"Quit","เชื่อมต่อเครื่องนี้":"Connect this PC","เครื่อง OBS ที่พบในเครือข่าย":"Discovered OBS PCs","จับคู่เครื่องเดียวกันทันที (1 คลิก)":"Pair same PC (1-click)","ตรวจสถานะอีกครั้ง":"Refresh status","อัปเดตทันที (ไม่ต้องติดตั้งใหม่)":"Update now (in-app silent)",
  "หน้าแรก":"Home","กล้อง & Deck":"Camera & Deck","ศูนย์ควบคุม":"Control Center","เริ่มแชร์จอ + เสียง":"Start Screen + Audio","หยุดทั้งหมด":"Stop All","ฉุกเฉิน BRB":"Panic BRB","ออกจากฉุกเฉิน":"Exit Panic","ตัวช่วยตั้งค่า":"Setup Wizard","เสร็จสิ้น — เข้าหน้าหลัก":"Finish — Open Console","ข้ามขั้นนี้":"Skip step","ย้อนกลับ":"Back","ถัดไป":"Next","ข้ามไปหน้าหลัก":"Skip to Console","ตั้งค่าเริ่มต้นทีละขั้นตอน (ทำแค่ครั้งแรก)":"Step-by-step first-run setup (one time only)","เครื่องสตรีม (OBS)":"Streaming PC (OBS)","ภาพที่ส่งออก":"Video Output","การส่งข้อมูล":"Transport","IP เครื่องเกมนี้":"Gaming PC IP","IP เครื่องเกม:":"Gaming PC IP:","ตรวจพร้อมไลฟ์":"Pre-live Check","มิกเซอร์ด่วน (4 ช่อง)":"Quick Mixer (4 buses)","ลื่นสุด":"Ultra Smooth","สมดุล (แนะนำ)":"Balanced (Recommended)","ดูตัวอย่าง":"Preview","กด \"ดูตัวอย่าง\" เพื่อดูภาพหรือวาดกรอบปิดบัง":"Click \"Preview\" to inspect or draw privacy masks","ล้างกรอบ":"Clear masks","กำลังตรวจ":"Checking","กำลังไลฟ์":"LIVE","รอ OBS":"Waiting OBS","รอ OBS…":"Waiting OBS…","รอเริ่ม":"Standby","พักอยู่":"Idle","กำลังค้นหา":"Scanning","ยังไม่เลือก":"Not selected","ติดต่อไม่ได้":"Unreachable","เปิด Setup 5 ขั้นตอน":"Open 5-Step Setup","บันทึกระบบ":"Save System","โหมดประหยัดสุด":"Ultra-Low Resource Mode","ทดสอบความหน่วง":"Latency Test","หยุดแชร์จอ/เสียงก่อนทดสอบความหน่วง":"Stop active screen/audio sharing before running latency test","ตรวจ GPU":"Probe GPU","อัปเดตทันที":"Update Now","เสียง & มิกเซอร์":"Audio & Mixer","แยกเกม แชต เพลง ไมค์ และปรับเสียงหูฟังแยกจาก OBS":"Separate game, chat, music and mic with independent headphone levels","ทดลองแบบจำลอง":"Simulate","มิกเซอร์ 4 ช่อง":"4-Bus Mixer","ย้อนค่า":"Undo","ไมค์หลัก (เครื่องเกม)":"Primary Mic (Gaming PC)","ปรับแต่ง DSP ขั้นสูง (RNNoise / EQ / Duck)":"Advanced DSP (RNNoise / EQ / Duck)","กรองความถี่ต่ำ (HPF 80 Hz)":"High-pass filter (80 Hz)","เปิด EQ 3 ย่าน":"3-band EQ","ลดเสียงขณะพูด (Auto-Duck)":"Auto-duck while speaking","กันแอปใหม่":"Keep new apps private","กล้อง & PulseLune Deck":"Camera & PulseLune Deck","จัดการเว็บแคมเครื่องเกมและแผงควบคุมมือถือในที่เดียว":"Manage gaming PC webcam relay and native mobile deck","กล้อง (Webcam Relay)":"Camera (Webcam Relay)","ปิดภาพส่วนตัว":"Privacy hide","เปิดบนเครื่องนี้":"Open locally","สร้าง QR / PIN":"Generate QR / PIN","สแกนด้วยกล้องมือถือ — รหัสใช้ได้ครั้งเดียว 120 วินาที":"Scan with phone camera — single-use code, 120 s","สแกน QR ด้วยกล้องมือถือ หรือเปิดที่หน้า /deck แล้วกรอกรหัส PIN":"Scan the QR with your phone camera, or open /deck and enter the PIN",
  "ระบบ เครือข่าย โปรไฟล์เกม และการอัปเดต":"System, network, game profiles and updates","ทั่วไป & เครือข่าย":"General & Network","อัปเดต & ทดสอบระบบ":"Updates & Diagnostics","พร้อมตรวจอัปเดตจาก GitHub สาธารณะ (ฟรี ไม่ต้องใช้ Token)":"Ready to check public GitHub Releases (free, no token needed)","พร้อมตรวจอัปเดต":"Ready to check for updates","ตรวจการ์ดจอและการเข้ารหัสจริง":"Check real GPU and hardware encoders","เพิ่ม":"Add","ยกเลิกจับคู่":"Unpair","เชื่อมต่อ":"Connect","ไม่ใช้ไมค์":"No microphone","เริ่มแชร์เข้า OBS":"Start sharing to OBS","ทดสอบเริ่มแชร์เข้า OBS":"Test sharing to OBS","ดูภาพตัวอย่างตอนนี้":"Preview screen now","เลือกเครื่องนี้":"Select this PC","พร้อมเชื่อมต่อเครื่องสตรีมและเริ่มไลฟ์":"Ready to link streaming PC and go live","เลือกจอและเริ่มส่งภาพเข้า OBS":"Choose a display and start sending video to OBS","แหล่งภาพ & ความลื่นไหล":"Source & Smoothness","โปรไฟล์ความเร็ว":"Speed Profile","ปรับคุณภาพอัตโนมัติเมื่อเครือข่ายแกว่ง":"Auto-adjust quality on unstable network","ตั้งค่าขั้นสูง (Codec / Transport / Bitrate)":"Advanced (Codec / Transport / Bitrate)","ตัวเข้ารหัส":"Encoder","บิตเรต (Mbps · 0 = auto)":"Bitrate (Mbps · 0 = auto)","คุณภาพ JPEG สำรอง":"Fallback JPEG quality","ตัวอย่างภาพ & กรอบปิดบัง":"Preview & Privacy Masks","กราฟ FPS และ Mbps":"FPS & Mbps chart","ไมค์ปิดอยู่":"Mic muted","ไมค์พร้อมทำงาน":"Mic ready","โหมดฉุกเฉิน BRB · หยุดส่งทั้งหมด":"Panic BRB · All outputs stopped","เปิดใช้งานกล้องแล้ว":"Camera enabled","ปิดอยู่ — กดข้ามขั้นนี้หรือถัดไปได้เลย":"Disabled — skip or continue anytime","เริ่มส่งเสียงอัตโนมัติเมื่อเปิดแอพ":"Auto-start audio on launch","พักเสียงอัตโนมัติเมื่อ OBS ปิด":"Auto-standby when OBS closes","เปิดเสียงย้อนกลับจาก OBS":"Enable return audio from OBS",
  "เริ่มต้นแบบจับมือทำ":"Guided setup","เชื่อมต่อ OBS ให้เสร็จก่อน (3 ขั้นตอน)":"Connect OBS first (3 easy steps)","ข้ามไปหน้าตั้งค่าทั้งหมด":"Skip to full settings","เลือกแล้ว":"Selected","เครื่องเดียวกัน":"Same PC","เชื่อมต่อ IP นี้":"Connect this IP","เริ่มแชร์หน้าจอ + เสียงเลย!":"Start screen + audio now!","เปลี่ยน IP":"Change IP","ส่งไปที่:":"Target OBS PC:","กำหนด IP เอง (ขั้นสูง)":"Override IP manually (advanced)",
  "แหล่ง Windows นี้ยังแยกหูฟังจากเสียงจับก่อนมิกซ์ไม่ได้ การลดหูฟังขณะส่งแอปเข้า OBS จะถูกปฏิเสธ":"This Windows source cannot isolate headphone attenuation from captured audio. Headphone attenuation is refused while that app is sent to OBS.",
  "ค้นหาการตั้งค่าทุกหน้า":"Search all settings","เช่น ไมค์ กล้อง เครือข่าย":"For example: microphone, camera, network","ไม่พบการตั้งค่าที่ตรงกัน":"No matching settings","ภาษา":"Language",
  "ตรวจสอบการแชร์":"Check sharing","ตรวจการแชร์":"Check sharing","กำลังส่งภาพ":"Sending video","กำลังเตรียมภาพ":"Preparing video","กำลังรอ OBS":"Waiting for OBS","เชื่อมต่อแล้ว":"Connected","ยังไม่เชื่อมต่อ OBS":"OBS disconnected","กำลังเริ่มจับภาพ":"Starting capture","เชื่อมต่อแล้ว กดเริ่มเพื่อแชร์ทั้งจอ":"Connected. Start to share the whole display.","เลือกจอและระบุ IP เครื่องสตรีมเพื่อส่งภาพเข้า OBS":"Choose a display and streaming PC IP to send video to OBS","เลือกจอที่ต้องการแชร์":"Choose a display to share","จอเดิมไม่พร้อม กรุณาเลือกจอใหม่":"Previous display unavailable. Choose another display.","ไม่พบจอภาพ":"No displays found","เครือข่ายภายใน":"Local network",
  "ค่าเริ่มต้น":"Default","· ปิดอยู่":"· not running","(ปิดอยู่)":"(not running)","(เชื่อมต่ออยู่)":"(connected)","ไม่ส่งออก":"Not sent","กำลังบันทึก…":"Saving…","บันทึก":"Save","บันทึกแล้ว":"Saved","บันทึกไม่สำเร็จ":"Save failed","ยังไม่บันทึก":"Unsaved","คัดลอก IP แล้ว":"IP copied","ยังไม่พบ IP":"No IP found yet","เปลี่ยนมิกซ์แล้ว":"Mix changed","คืนมิกซ์แล้ว โดยรักษา Mute และรายการส่วนตัว":"Mix restored; mutes and privacy preserved","สร้างโปรไฟล์แล้ว":"Profile created","บันทึกไมค์แล้ว":"Microphone saved","บันทึกลักษณะเสียงแล้ว":"Voice preset saved","เพิ่มรายการแล้ว":"Rule added","ลบรายการแล้ว":"Rule removed","บันทึกกล้องแล้ว":"Camera saved","บันทึกเครือข่ายแล้ว":"Network settings saved","บันทึกการตั้งค่าแล้ว":"Settings saved","บันทึกระดับเสียงแล้ว":"Level saved","เปลี่ยนสถานะเสียงแล้ว":"Audio state changed","เปิดใช้งานกล้องและปิดโหมดความเป็นส่วนตัวก่อน":"Enable the camera and turn off camera privacy first",
  "กรุณาระบุชื่อโปรไฟล์":"Enter a profile name","ระบุชื่อโปรไฟล์":"Enter a profile name","กรุณาระบุชื่อไฟล์เกม":"Enter the game executable name","ระบุชื่อไฟล์ .exe":"Enter the executable name (.exe)","กรุณาระบุ IPv4 ที่ถูกต้อง":"Enter a valid IPv4 address","กรุณาระบุ IPv4 ของเครื่อง OBS ก่อน":"Enter the OBS PC IPv4 address first","กรุณาระบุ IPv4 เช่น 192.168.1.41":"Enter a valid IPv4, e.g. 192.168.1.41","กรุณาเลือกจอที่พร้อมใช้งาน":"Choose an available display","กรุณาเลือกจอภาพ":"Choose a display","ตรวจสอบ IPv4 ของเครื่อง OBS":"Check the OBS PC IPv4 address","ตรวจสอบ IPv4 เครื่องสตรีม":"Check the streaming PC IPv4","เปิด PulseLune Screen Receiver ใน OBS เพื่อรับภาพ":"Open PulseLune Screen Receiver in OBS to receive video","ตรวจสอบ Sender ในถาดระบบก่อนแชร์":"Check Sender in the system tray before sharing","ติดต่อ Sender ไม่ได้":"Cannot reach Sender","เชื่อมต่อไม่ได้":"Cannot connect","เกิดข้อผิดพลาด":"An error occurred",
  "กลับไปขั้นที่ 1 เพื่อเลือกเครื่องสตรีมก่อน":"Go back to Step 1 and select your streaming PC first","ต่ำสุด 2 Mbps (0 = อัตโนมัติ)":"Minimum 2 Mbps (0 = Auto)",
  "หยุดแหล่งจริงก่อนเปิดแบบจำลอง":"Stop live sources before opening the simulation","ปิดแบบจำลองเพราะเริ่มแหล่งจริงแล้ว":"Simulation closed because a live source started","หยุดแหล่ง PulseLune แล้ว · แหล่งที่ต่อ OBS โดยตรงต้องตรวจแยก":"PulseLune sources stopped. Check sources connected directly to OBS separately.",
  "ออกจากโหมดฉุกเฉิน? ภาพและเสียงยังหยุดอยู่ ต้องเริ่มแชร์อีกครั้งเอง":"Exit Panic Mode? Video and audio stay stopped. Start sharing again explicitly.","ออกจากโหมดฉุกเฉิน?":"Exit Panic Mode?",
  "เปิดโหมดประหยัดสุดแล้ว":"Ultra-low resource mode enabled","ปิดโหมดประหยัดสุดแล้ว":"Ultra-low resource mode disabled",
  "เกราะบังข้อมูลส่วนตัว (Privacy Shield)":"Privacy Shield","เปิด Privacy Shield (GPU ClearView 0-Copy)":"Enable Privacy Shield (GPU ClearView 0-Copy)",
  "ตรวจจับรหัสผ่าน ธนาคาร แชต และ 2FA อัตโนมัติ":"Auto-detect passwords, banking, chat & 2FA","คำค้นหน้าต่างเพิ่มเติม (คั่นด้วยจุลภาค)":"Extra window keywords (comma-separated)","เช่น wallet, secret, private":"e.g. wallet, secret, private",
  "บันทึก Privacy Shield":"Save Privacy Shield","บันทึก Privacy Shield แล้ว":"Privacy Shield saved",
  "คุมเสียง/ไมค์":"Audio / Mic","สลับฉาก OBS":"OBS Scenes","อัดคลิป / Replay":"Record / Replay","เริ่ม/หยุดไลฟ์":"Go Live / End","สิทธิ์ของรหัส QR":"QR code permissions",
  "ถามยืนยันก่อนกด":"Confirm before firing","หน้า Deck":"Deck page","ทั้งหมด":"All","โหลดผัง":"Load layout","บันทึกผัง":"Save layout","ย้ายขึ้น":"Move up","ย้ายลง":"Move down","คำสั่งไม่ถูกต้อง":"Invalid Deck action",
  "จับคู่อุปกรณ์":"Pair Device","สแกน QR จาก PulseLune Studio บนคอม หรือกรอกรหัส PIN 6 หลัก":"Scan the QR from PulseLune Studio on your PC or enter the 6-digit PIN",
  "ชื่ออุปกรณ์ เช่น มือถือข้างคีย์บอร์ด":"Device name, e.g. Desk Phone","ชื่ออุปกรณ์":"Device name","เชื่อมต่อ Deck":"Connect Deck","สแกน QR สำเร็จ — กดเชื่อมต่อ Deck ได้เลย":"QR scanned — tap Connect Deck",
  "ปุ่มคุม":"Keys","กันจอมือถือดับ":"Keep screen awake","สลับภาษา TH/EN":"Switch language TH/EN","จอ":"Awake","ไม่ดับ":"On",
  "ปิด/เปิดไมค์":"Toggle Mic","ปิด/เปิดกล้อง":"Toggle Camera","ฉาก PulseLune BRB":"BRB Scene","ปิดเสียงเกม":"Mute Game",
  "เบราว์เซอร์ไม่รองรับ Wake Lock":"Browser does not support Wake Lock","เรียบร้อย":"Done","ยืนยัน":"Confirm",
  "ยังไม่ได้จับคู่ OBS Control Bridge — จับคู่ในหน้าแรกบนคอมก่อน":"OBS Control Bridge is not paired yet — pair it from Home on your PC first",
  "ติดต่อ OBS ไม่ได้ — เปิด OBS Studio บนเครื่องสตรีม":"OBS is unreachable — open OBS Studio on your streaming PC",
  "ไม่พบฉากใน OBS":"No scenes found in OBS","ออฟไลน์":"Offline","ส่งสัญญาณ":"Sender","อัดอยู่":"REC","ไลฟ์":"LIVE","โคเดก":"Codec","อัตรา":"Rate","เกราะ":"Shield","เปิด":"ON","ดับ":"CLOSED","เงียบ":"MUTED",
  "เปิดโหมดฉุกเฉิน BRB ทันที?":"Engage Panic BRB immediately?","ปิดโปรแกรม PulseLune Studio ทั้งหมด?":"Quit PulseLune Studio completely?",
  "เปิดโหมดฉุกเฉิน BRB แล้ว":"Panic BRB engaged","เปลี่ยนโปรไฟล์แล้ว":"Profile applied","ย้อนค่ามิกซ์แล้ว":"Mix restored","เปลี่ยนโทนเสียงแล้ว":"Voice preset applied",
  "เลือกไมค์แล้ว":"Microphone selected","บันทึกตั้งค่าแล้ว":"Settings saved","บันทึก Token แล้ว":"Token saved",
  "กรอกชื่อและคำสั่ง":"Enter both label and action","กดโหลดผังก่อน":"Load layout first","ตั้งกรอบ Crop แล้ว":"Crop region saved","ล้างกรอบแล้ว":"Masks cleared",
  "เริ่มแชร์หน้าจอ + เสียงแล้ว":"Started screen + audio sharing","ระบุ IPv4 เครื่องสตรีมก่อน":"Enter the streaming PC IPv4 first",
  "ระบุ IPv4 ให้ถูกต้อง":"Enter a valid IPv4 address","กรุณากรอก IPv4 ที่ถูกต้อง":"Enter a valid IPv4 address",
  "ยังไม่พบหน้าจอ":"No display detected","เลือกหน้าจอก่อน":"Choose a display first","ดูตัวอย่างไม่สำเร็จ":"Preview failed",
  "IP นี้คือเครื่องเกมตัวเอง — ใช้ IP ของเครื่องสตรีมแทน":"This IP belongs to the gaming PC — enter the streaming PC IP instead",
  "เลือกเครื่องเดียวกันแล้ว":"Selected same PC","สลับฉากแล้ว":"Scene switched","เริ่มอัดคลิปแล้ว":"Recording started","หยุดอัดแล้ว":"Recording stopped",
  "ยืนยันหยุดบันทึกวิดีโอ?":"Confirm stopping recording?","กำลังดาวน์โหลดและติดตั้งอัตโนมัติ…":"Downloading and installing update…",
  "ยังไม่พบ OBS อื่น — เปิด OBS ที่มีปลั๊กอิน PulseLune Studio (พอร์ต 48309) หรือกรอก IP ด้านล่าง":"No OBS PC discovered yet — open OBS with the PulseLune plugin (port 48309) or enter IP below",
  "ปิด PulseLune Studio เรียบร้อยแล้ว":"PulseLune Studio has closed",
  "ส่งคำสั่งปิดโปรแกรมไม่สำเร็จ — ลองคลิกขวาไอคอนในถาดระบบแล้วเลือกออก":"Could not quit cleanly — right-click the tray icon and choose Quit",
  "อัปเดตตามโปรไฟล์":"Updated from profile","พร้อมไลฟ์":"Ready to go live","จับคู่แล้ว":"Paired","ยังไม่จับคู่":"Not paired",
  "ไมค์คลิป":"Mic clipping","Panic เปิดอยู่":"Panic active","สีฟ้า: FPS · สีเขียว:":"Blue: FPS · Green:","ไอคอนปุ่ม":"Button icon","สีปุ่ม":"Button color",
  "ชื่อปุ่ม (TH)":"Label (TH)","ชื่อปุ่ม (EN)":"Label (EN)","คำสั่ง Deck":"Deck action"
 };
 let language="th",observer=null;
 const originals=new WeakMap(),attributes=new WeakMap();
 const skip=el=>!el||el.closest("script,style,svg,[data-no-i18n]");
 function text(value){
  if(language!=="en"||!value)return value;
  const trim=value.trim(),direct=en[trim];
  if(direct)return value.replace(trim,direct);
  const rules=[
   [/^ระดับเสียง (เกม|แชต|เพลง|ไมโครโฟน|ไมค์)$/,(_,label)=>"Audio level: "+en[label]],
   [/^จอ (\d+)(.*)$/,"Display $1$2"],[/^(\d+) จอพร้อมใช้$/,"$1 displays ready"],[/^(\d+) จอ$/,"$1 displays"],
   [/^(\d+) กรอบ$/,"$1 masks"],[/^พบ (\d+) เครื่อง$/,"$1 PCs found"],
   [/^พบเครื่อง OBS (\d+) เครื่อง — กดเลือกด้านบน$/,"Found $1 OBS PC(s) — pick one above"],
   [/^เลือกเครื่องสตรีมแล้ว: (.+)$/,"Streaming PC selected: $1"],
   [/^เลือกเครื่องสตรีม (.+) แล้ว$/,"Selected streaming PC $1"],
   [/^เริ่มส่งภาพและเสียงไปที่ (.+) แล้ว$/,"Sending video and audio to $1"],
   [/^กำลังส่งไปยัง (.+)$/,"Streaming to $1"],[/^กำลังส่งภาพและเสียงไปที่ (.+)$/,"Streaming video and audio to $1"],
   [/^พร้อมเริ่มแชร์ไปยัง (.+)$/,"Ready to share to $1"],
   [/^รอ OBS \((.+)\) ต่อเข้าที่ (.+)$/,"Waiting for OBS ($1) to connect at $2"],
   [/^พบ OBS Bridge ที่ (.+) · กรอก PIN เพื่อเชื่อม$/,"OBS Bridge found at $1 · enter PIN to pair"],
   [/^ติดต่อ OBS ไม่ได้ \((.+)\)$/,"OBS unreachable ($1)"],
   [/^เชื่อมต่อ OBS แล้ว · (.+)$/,"OBS connected · $1"],
   [/^พบเวอร์ชันใหม่ (.+) — อัปเดตผ่านแอพได้เลย ไม่ต้องติดตั้งใหม่$/,"New version $1 available — update in-app without reinstalling"],
   [/^พบหน้าต่างอ่อนไหว (\d+)$/,"$1 sensitive window(s) detected"],
   [/^ควรตรวจ: (.+)$/,"Review: $1"],
   [/^(.+) · ปิดอยู่$/,"$1 · not running"],[/^(.+) \(ปิดอยู่\)$/,"$1 (not running)"],[/^(.+) \(เชื่อมต่ออยู่\)$/,"$1 (connected)"],
   [/^Windows ปัจจุบัน (.+)$/,(_,rest)=>"Windows now "+rest.replace(/ · ปิดเสียง$/," · muted")],[/ · ปิดเสียง$/," · muted"],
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
