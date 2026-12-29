# PulseLune Deck (`v4.1.1`)

แผงควบคุมมือถือและตัวจัดผังปุ่มใน **PulseLune Studio** เพื่อให้สตรีมเมอร์ควบคุมทั้งเครื่องเกม (`Sender`), เครื่องสตรีม (`OBS`), โปรแกรม/โฟลเดอร์/URL แบบ allowlist และดูแชทสตรีมจากมือถือผ่าน LAN โดยไม่ต้องซื้อ Stream Deck หรือสมัครบัญชี

[เหตุผลที่พัฒนาเอง](adr/0004-native-deck.md) · [เฟส 3.25 (v4.1.0)](phases/3.25-deck-editor-apps-and-chat.md) · [ข้อกำหนดผลิตภัณฑ์](audio-and-capture.md)

## สิ่งที่นำมาศึกษา

ศึกษาแนวคิดการจัดปุ่มแบบ 3 คอลัมน์จากคอมพิวเตอร์และการเปิดหน้ากดปุ่มจากมือถือจาก [UR-DECK](https://github.com/eAzTea/ur-desk) แต่พัฒนา UI, ไอคอน SVG, ข้อความ TH/EN, ซอร์ส Rust และโปรโตคอลของ **PulseLune Studio** เองทั้งหมด ตัวติดตั้งไม่ต้องดาวน์โหลดหรือเรียก UR-DECK

## หน้ามือถือ 4 แท็บ + `BRB` คงที่ (`ui/deck.html`)

เปิดใช้งานผ่าน `http://<Gaming-PC-IP>:48380/deck` (สแกน QR หรือกรอก PIN 6 หลักแบบใช้ครั้งเดียว หมดอายุ 120 วินาที):

| แท็บล่าง | หน้าที่หลัก | ผู้ทำงาน |
|---|---|---|
| **`PulseLune`** | ปุ่มคุมสตรีม/ไมค์/กล้อง/โปรไฟล์ + **ฉาก OBS** (สลับฉาก / Replay / อัดคลิป) + โฟลเดอร์ซ้อน (`nav_folder:` / `back`) + กริด `Columns × Rows` | `Sender` / `OBS` |
| **`มิกเซอร์`** | เฟดเดอร์แนวตั้ง 4 ช่อง (`Game` / `Chat` / `Music` / `Mic`) พร้อมหลอด VU สดและปุ่ม Mute | `Sender` |
| **`แอป`** | เปิดโปรแกรม (`.exe`), โฟลเดอร์ Windows, URL `http(s)` และคำสั่งระบบ 9 ตัว (Media Play/Pause/Next/Prev/Mute, Screenshot, Show Desktop, Task Manager, Emoji Panel, Clipboard History) — ว่างสะอาดเป็นค่าเริ่มต้น ไม่มีแอป hardcoded | `Sender` / `OBS` / `Both` |
| **`แชท`** | แสดงแชทสตรีมหลายช่อง (Twitch / YouTube / Kick / Custom URL) Auto-append `parent=` สำหรับ Twitch embed iframe พร้อมปุ่ม **`เปิดแท็บใหม่`** และ **`เปิดบนคอมสตรีม`** | มือถือ / `OBS` |
| **`BRB` (คงที่)** | ปุ่มฉุกเฉินเข้าถึงได้ทุกแท็บ — ระงับสัญญาณฝั่งเครื่องเกมและสลับ OBS ไปฉาก `PulseLune BRB` ทันที | ทั้งสองเครื่อง |

## Visual Deck Editor 3 คอลัมน์ใน Studio (`ui/index.html`)

เปิดจากหน้า **กล้อง & Deck → เปิด Deck Editor (3 คอลัมน์)** (ธีม Obsidian Dark):
- **ซ้าย (Action Palette):** ค้นหาและคลิกเพื่อเพิ่มปุ่ม — นำทาง (`nav_folder:`, `back`), PulseLune, OBS Studio, เปิดโปรแกรม/โฟลเดอร์/URL และคำสั่งระบบ Windows
- **กลาง (Live Phone Preview):** พรีวิวหน้าจอมือถือจริง, แท็บหน้า/โฟลเดอร์, จัดเรียง `ซ้าย`/`ขวา`/`ลบ` และกำหนด `Columns × Rows` (`1–6 × 1–4`, สูงสุด 16 หน้า / 24 ปุ่มต่อหน้า)
- **ขวา (Inspector & Stream Chat):** แก้ไขชื่อ TH/EN, ไอคอน SVG Grid, สีปุ่ม, ปลายทาง (`Sender`/`OBS`/`Both`), สิทธิ์, ยืนยันก่อนกด, path/URL + จัดการช่องแชทสตรีม + Export/Import JSON (ปลอด token/PIN)

## ความปลอดภัยและสิทธิ์ (`deck.rs`, `launcher.rs`, `control_bridge.rs`)

- **PC-Owned Allowlist:** มือถือส่งได้เฉพาะ `launch_btn:<id>` หรือ `open_chat_pc:<id>` เท่านั้น (ไม่รับ path/URL/คำสั่งดิบจากมือถือ)
- **Native Win32 (0 shell spawn):** เปิดไฟล์/โฟลเดอร์/URL ด้วย `ShellExecuteW` และคีย์ลัดด้วย `keybd_event` โดยตรง ไม่เรียก `cmd.exe`/`powershell.exe`
- **สิทธิ์แยก `apps`:** ปิดเป็นค่าเริ่มต้น (`false`) สำหรับ QR/อุปกรณ์ที่จับคู่ใหม่ เช่นเดียวกับ `broadcast`
- **Schema 3:** รองรับผัง Schema 2 เดิมอัตโนมัติพร้อมค่าเริ่มต้นที่ปลอดภัย
- **ข้อจำกัด LAN:** `/deck` ยังใช้ **plain HTTP** — ใช้เฉพาะเครือข่ายบ้าน LAN/Wi-Fi ที่เชื่อถือได้ ห้ามเปิดพอร์ตออกอินเทอร์เน็ต

## สถานะการตรวจ

- Unit tests (`deck.rs` + `control_bridge.rs`): **ผ่านครบ 0 warnings** (`apps` perm gate, `launch_local` auth/validation, `is_safe_http_url`, Schema 2→3 compat, secret-free export)
- JS syntax + SVG symbol check (`index.html`, `deck.html`): **PASS**
- **ยังรอตรวจจริง:** เปิดบนมือถือจริงผ่าน LAN และทดสอบ `ShellExecuteW` / Twitch chat ข้าม 2 เครื่องจริง
