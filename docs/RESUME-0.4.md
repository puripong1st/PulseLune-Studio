# รับช่วง 0.4 หลังผู้ใช้สั่งหยุด

2026-12-23 · ผู้ใช้บอกให้พอและให้ AI ตัวอื่นทำต่อ จึงหยุดเพิ่มฟีเจอร์ ไม่มี process build/test ที่ยังรันอยู่

อ่าน [AGENTS](../AGENTS.md), [HANDOFF](../HANDOFF.md), [เฟส](phases/0.4.md), [ประวัติ](PROGRESS.md), [คู่มือ](testing-0.4.md), [ADR 0005](adr/0005-profile-mix-and-microphone-permissions.md), [ADR 0006](adr/0006-audio-model-and-native-capability.md), `.agents/skills/karpathy-guidelines/SKILL.md` และ `.agents/skills/low-resource-engineering/SKILL.md` ก่อนแก้

## คำสั่งล่าสุดที่มีผล

- ทำตามเฟส 0.4 ถึง 1.0 เมื่อเฟสผ่านให้รายงานแล้วถามก่อนเฟสถัดไป ขณะนี้ **0.4 ยังไม่ผ่านครบ ห้ามข้าม 0.5**
- เครื่องพัฒนานี้เป็น **เครื่องสตรีม ไม่มีไมค์** ผู้ใช้อนุญาตทดสอบเสียงด้วยแบบจำลองและตัดไมค์สำรอง ข้อมูลประวัติที่ว่าไมค์สองตัวพร้อมตรวจถูกแทนที่แล้ว
- ไม่ถือ model ว่าเป็นผลเสียงจริงหรือสองเครื่อง รักษาทรัพยากรเกมและ OBS ไม่แก้ต้นฉบับโครงการภายนอก

## บนดิสก์ทำอะไรแล้ว

- รุ่นซอร์ส Sender/OBS `0.4.0-dev.2`, settings schema 2 ไมค์ใช้เฉพาะ `mic_device_id`; `mic_backup_device_id` ถูกละเว้นและไม่ส่งออก สำรอง schema 1 เป็น `settings.pre-0.4-audio.json` ก่อนเขียน schema 0 ใช้ `settings.pre-0.4.json`
- `mixer.rs`: global headphone/link/mutes, OBS levels ในโปรไฟล์, transaction adapter Windows/fake device, simulator `/api/audio/simulate` ที่ไม่เปิดอุปกรณ์/เล่นเสียง/เขียนค่าจริง
- `audio_simulation.rs`: สัญญาณสังเคราะห์ PCM/UDP, 2 มิกซ์, private/Panic, mic loss/return และ Mic Receiver อย่างเดียว
- `audio.rs`: Windows session volume เฉพาะแอป ไม่แตะ master, ไม่ปรับ shared session เป็นแอปเดียว, COM อยู่นอก config lock, revision ก่อน commit/rollback เฉพาะ field; native privacy gate ใน topology และ packet dispatch
- **native app input ยังไม่รองรับครบ** process-tree รวมลูกและไม่ได้พิสูจน์ pre-session input เมื่อ private_new_apps/รายการส่วนตัวมีผล จึง hold app capture/packets (ค่าเริ่มต้นไม่มีเสียงแอปจริง) ไมค์ที่อนุญาตแยกได้ ไม่ติดตั้ง/bundle driver ไม่อ้าง model ว่าแก้ native แล้ว
- เพิ่ม flag `obs_mic_active` กับ `needs_microphone_devices()` ให้พบไมค์เมื่อมีเฉพาะ Mic Receiver และ UI ปิด โดยไม่เพิ่มรอบ scanner เดิมประมาณ 4 วินาที
- UI: มิกเซอร์สองฝั่ง, simulator dialog, Adaptive panels/tabs/search, Liquid Glass scrollbar, state sync ทุกช่องแทนเฉพาะ Mic, cache options ไมค์, ปุ่มฉุกเฉินไม่ถูก simulator ขวางเมื่อเริ่มแหล่งจริง
- `ui/l10n.js` ใหม่ ใช้ event-driven observer เฉพาะ English ปิดใน Thai จำ lang ใน settings ไม่แปลชื่อผู้ใช้/อุปกรณ์/โปรไฟล์ ตัวเลือกภาษาอยู่ Settings API ปฏิเสธ locale อื่น
- `scripts/test-phase-04.py`: API/native WM_COMMAND ของ HWND/PID ทดสอบเท่านั้น, cues ปิดก่อนเริ่ม, graceful quit, ชื่อ exe สังเคราะห์เฉพาะรอบ, UI dictionary/aria/focus/profile dialog/model/dynamic states/locale roundtrip และรักษาชื่อผู้ใช้

## ผลจริงและช่องว่าง

- Rust **42 ผ่าน** (5 DSP + 6 OBS + 4 proto + 27 Sender), `dist/04-completion-rust.log` นอก sandbox รวม Mic-only discovery gate
- API/native commands Mute ซ้ำทุกช่อง/profile/Panic/ไม่ปลด Mute และ locale restart ผ่านบนไบนารี staged รอบก่อน ตรวจ simulator ไม่แก้ config/disk, link/reset/mute/invalid values/schema backup ผ่าน
- UI **36 cases บนไบนารีรอบก่อน localization/state-sync ล่าสุด** เคยผ่าน: 390/1180, Chromium scale 100/125/150%, 1/20/100 แอป `dist/04-audio-api-ui-final.log` ผลเก่านี้ **ไม่ใช่ full-matrix ของ source ล่าสุด**
- English/source-only 1180×780 ผ่านทั้ง copy/aria/dialog/dynamic statuses/user-name preservation/focus; source-only **390×500 ผ่านหลังแก้ compact layout**:
  `python scripts/test-phase-04.py --ui-single --ui-source --ui-single-width 390 --ui-height 500`
  **ไม่ใช่ embedded-binary result หรือ Windows DPI จริง**
- 390×500 รอบก่อนแก้ล้ม `FAIL panel mixer`; แก้ CSS จอสั้นให้ซ่อนบรรทัดช่วยและย่อพื้นที่คำเตือนที่ยังเลื่อน/focus อ่านได้ คง Panic ปุ่มหลัก
- เคยได้ `/api/app_route` 500 หนึ่งครั้งตอน setup; รอบนั้นไม่เก็บ error body จึงยังไม่รู้สาเหตุ ทวน API/source UI ต่อมาผ่าน เพิ่ม error detail แบบ redact workspace ใน test แล้ว **ห้ามอ้างว่าแก้สาเหตุหรือเพิ่ม timeout**
- libobs 33.0.3 โหลด dev.2 ผ่านสาม Source/Audio Return `dist/04-audio-obs-final.log`; ไม่ติดตั้งทับ DLL/scene ผู้ใช้
- idle snapshot 20.15s dev.2 รอบก่อน UI/flag ล่าสุด CPU 0.0097% ของเครื่อง, peak WS 14.57 MiB/private 3.79 MiB, write bytes 0 (`dist/04-audio-idle-verified.json`) ไม่ใช่ benchmark source ล่าสุด/เกม/สองเครื่อง
- เครื่องสตรีม i5-12500H/16 logical, RAM 8,269,017,088 bytes, Intel UHD driver 30.0.101.1660, Windows 11 build 26200; ไม่มีผล GPU/p99/latency/เกม/สองเครื่อง/ไมค์ฮาร์ดแวร์/Windows DPI จริง/คลิก tray ด้วยมือ

## ห้ามสับสน source กับ binary/package

- release target Sender SHA256 `9d3c5018270daf214cd431da8755a8dee8ccf16c7830f5cb2db8946de4f92cf4`
- staged `dist/dev-0.4-audio/sender/PulseLune-Sender.exe` SHA256 `6911d2e8684ddabb9300c15889440c736b8f20414a96c9e319f1659a74ecc052` **ไม่ตรง target และไม่ตรง source ล่าสุด**
- OBS target/staged SHA256 ตรงกัน `7848fe9e72f576571551f3403d245ad765971c1e2b20c10c6a0ddfaac9a364f6`
- build target สำเร็จรอบ `dist/04-completion-build.log` แต่ source UI compact viewport มีแก้ภายหลัง จึงยังต้อง build/copy/hash/test ใหม่
- ยังไม่ได้แพ็ก source ZIP/manifest/SHA256 รอบนี้ให้ตรง source ล่าสุด ชุด `dist/dev-0.4/` dev.1 เป็นประวัติ ไม่ใช่ source ล่าสุด ตัวติดตั้ง 0.3.1 เดิมไม่ถูกทับ `scripts/build.ps1` ตั้งใจปฏิเสธ version mismatch จน installer/source พร้อมกัน

## งานถัดไปที่คิดไว้แต่ยังไม่ได้แก้โค้ด

หัวข้อ `Mute fail-closed และ capture cost` ในเฟสเป็น **planned เท่านั้น** ผู้ใช้สั่งหยุดระหว่างวิเคราะห์:

1. `SharedState::set_mic_muted()` และ `/api/config` ยัง save ก่อน commit Mic Mute ทำให้ failed-save Mute อาจไม่มีผล ต้องออกแบบ Mute-on ให้ตัด runtime/packet ก่อน I/O และคง Mute เมื่อ save fail; Unmute ต้องรอ save สำเร็จ เพิ่มการทดสอบ corrupt settings/failed unmute ไม่อ้าง durability หลัง restart หากเขียนไม่ได้
2. ยังไม่มี fast atomic Mic mute gate ที่ packet dispatcher (มีเฉพาะ streaming/app privacy gate)
3. `requires_isolated_app_capture()` ยังไม่รวม `app_controls.obs_muted` จึงต้องทวนกรณี muted child ใต้ parent เมื่อปิด privacy filters
4. `any_custom_vol` ยังใช้ `!cfg.app_controls.is_empty()` ซึ่งอาจบังคับ per-app workers แม้ระดับทั้งหมดปกติ ควรจำกัดให้เฉพาะเงื่อนไขที่จำเป็น
5. `ExcludePid` worker ยัง fallback ไป `activate_default_render()` หาก process exclusion ไม่รองรับ ต้องพิจารณาหยุดแทนเพื่อไม่ส่ง cue/return/mic-monitor ของ Sender เอง

อย่าเขียนเอกสารว่า 5 ข้อนี้ implemented/tested แล้ว ไม่มีการแก้โค้ดข้อเหล่านี้ก่อนหยุด

## ลำดับรับช่วง

1. ตรวจ source/disk กับบันทึกนี้ อย่าใช้ความจำจากแชต สำรองก่อนแก้โครงสร้าง/แพ็กเกจ
2. แก้/ทดสอบ Mute fail-closed ข้างบนให้จบก่อนถือว่างานเสียงปลอดภัย
3. `cargo test --manifest-path components/pulselink/Cargo.toml --workspace --locked --offline` ภายใน sandbox อาจติด UDP/filesystem ทวนภายนอกโดยไม่เพิ่ม timeout
4. `cargo build --manifest-path components/pulselink/Cargo.toml --release --locked --offline -p pulselink-studio -p pulselink-obs` **รอจบก่อนคัดลอก** ไป dist/dev-0.4-audio แล้วตรวจ hash
5. `python scripts/test-phase-04.py --ui` **ไม่ใส่ --ui-source** สำหรับตรวจ embedded UI/full matrix ล่าสุด; ทวน `--ui-single --ui-single-width 390 --ui-height 500` กับไบนารีด้วย
6. `python scripts/test-obs.py --plugin dist/dev-0.4-audio/obs/pulselune-obs.dll` และวัดทรัพยากรตามขอบเขตที่ทำได้
7. พิสูจน์ isolated native input ก่อนรับรองเสียงจริง ไม่ปิด privacy guard เพื่อให้ดูทำงาน และยังต้องทดสอบ Windows/สองเครื่องจริงก่อนปล่อย
8. แพ็ก source/licenses/manifest/SHA256 ให้ตรงกับไบนารี แล้วตรวจ links/ZIP ทุกไฟล์กับ workspace อัปเดตเฟส/HANDOFF/PROGRESS ทุก checkpoint

คืนค่า: ปิด Sender/OBS สำรอง settings ปัจจุบันก่อนคืนรุ่น/ค่าเก่าที่ตรงกัน สำเนารอบนี้ `dist/backups/phase-0.4-audio-start/` และ `dist/backups/phase-0.4-l10n-start/`; ไม่ลบประวัติ ไม่แก้ต้นฉบับโครงการภายนอก ไม่มี credentials/pairing codes ในบันทึกนี้
