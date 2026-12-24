#define AppVersion "2.0.0-alpha.1"
#define Stage "..\dist\stage"

[Setup]
AppId={{9E7BB849-3D09-40F9-99D4-AD6BD7862B78}
AppName=PulseLune Studio
AppVersion={#AppVersion}
AppVerName=PulseLune Studio {#AppVersion}
AppPublisher=PulseLune Studio
DefaultDirName={autopf}\PulseLune Studio
DefaultGroupName=PulseLune Studio
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
PrivilegesRequired=admin
SetupIconFile=..\assets\pulselune.ico
WizardImageFile=wizard-large.bmp
WizardSmallImageFile=wizard-small.bmp
WizardStyle=modern
OutputDir=..\dist
OutputBaseFilename=PulseLune-Studio-{#AppVersion}-Setup
Compression=lzma2/max
SolidCompression=yes
UninstallDisplayIcon={app}\pulselune.ico
CloseApplications=yes
RestartApplications=no
ShowLanguageDialog=yes

[Languages]
Name: "thai"; MessagesFile: "compiler:Languages\Thai.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
thai.TypeGaming=เครื่องเล่นเกม (Gaming PC) — ส่งภาพ เสียง และกล้อง
thai.TypeStreaming=เครื่องสตรีมที่มี OBS (Streaming PC) — รับภาพ เสียง และคุมฉาก
thai.TypeBoth=ใช้ทั้งคู่ในเครื่องเดียว (ทดสอบ / สตรีมเครื่องเดียว)
thai.TypeCustom=กำหนดเอง (Custom)
thai.CompGaming=PulseLune Sender — แอปฝั่งเครื่องเล่นเกม (กิน CPU/GPU ต่ำมาก)
thai.CompStreaming=PulseLune OBS Plugin + Control Bridge — ปลั๊กอินรับภาพ/เสียงและควบคุม OBS
thai.TaskFirewall=เพิ่มกฎ Windows Firewall อัตโนมัติ (เฉพาะเครือข่าย Private/LAN เท่านั้น)
thai.TaskDesktop=สร้างไอคอนทางลัด PulseLune Studio บนหน้าจอ Desktop
thai.TaskStartup=เปิด PulseLune Sender อัตโนมัติพร้อม Windows (ไม่บังคับ)
thai.RolePageTitle=เลือกบทบาทของเครื่องนี้
thai.RolePageSub=อธิบายความแตกต่างเพื่อให้ติดตั้งได้ถูกเครื่องใน 1 นาที
thai.RolePageBody=PulseLune Studio แยกทำงาน 2 บทบาทเพื่อไม่ให้เกมกระตุก:%n%n• เครื่องเล่นเกม (Gaming PC):%n  ติดตั้งเฉพาะ PulseLune Sender (ทำงานเงียบในถาดระบบ ~16 MB RAM)%n  ใช้ส่งภาพ H.264/HEVC (หรือ JPEG สำรอง), เสียง, กล้อง และ Privacy Shield%n%n• เครื่องสตรีมที่มี OBS (Streaming PC):%n  ติดตั้งเฉพาะปลั๊กอิน PulseLune OBS (ตำแหน่งมาตรฐาน OBS 33+)%n  รับภาพ/เสียงความหน่วงต่ำ + OBS Control Bridge + Tools → PulseLune Settings%n%n• ใช้ทั้งคู่ในเครื่องเดียว:%n  เหมาะสำหรับทดลองใช้งานหรือสตรีมแบบเครื่องเดียว%n%nหมายเหตุ: กฎ Firewall ที่ตัวติดตั้งเพิ่มจะเปิดเฉพาะเครือข่าย Private/LAN เพื่อความปลอดภัย
thai.NextPageTitle=ขั้นต่อไปหลังติดตั้งเสร็จ
thai.NextPageSub=ทำตามขั้นตอนสั้น ๆ นี้เพื่อเริ่มใช้งานทันที
thai.NextGaming=ฝั่งเครื่องเล่นเกม (Gaming PC):%n1. เปิด PulseLune Sender จากไอคอน Desktop หรือถาดระบบ%n2. กดปุ่ม "ตัวช่วยตั้งค่า 60 วินาที"%n3. กรอก IP เครื่องสตรีม + Bridge PIN แล้วกดสร้างฉาก/QR สำหรับมือถือ Deck
thai.NextStreaming=ฝั่งเครื่องสตรีม (Streaming PC):%n1. เปิด OBS Studio%n2. ไปที่เมนู Tools → PulseLune Settings%n3. กด "สร้าง Bridge PIN" เพื่อจับคู่กับเครื่องเล่นเกม (หรือกด Auto-Setup สร้างฉากอัตโนมัติ)
thai.ObsRunningWarn=ตรวจพบว่า OBS Studio (obs64.exe) กำลังทำงานอยู่%nแนะนำให้ปิด OBS ก่อนติดตั้งหรืออัปเดตปลั๊กอิน เพื่อให้ไฟล์ถูกเขียนทับครบถ้วน%n%nต้องการดำเนินการต่อหรือไม่?
thai.LaunchSender=เปิด PulseLune Sender ทันที

english.TypeGaming=Gaming PC — Sends video, audio and webcam
english.TypeStreaming=Streaming PC with OBS — Receives streams and hosts Control Bridge
english.TypeBoth=Both roles on this PC (single-PC or local testing)
english.TypeCustom=Custom
english.CompGaming=PulseLune Sender — Ultra-light gaming PC tray app
english.CompStreaming=PulseLune OBS Plugin + Control Bridge — OBS 33+ receivers
english.TaskFirewall=Add Windows Firewall rules automatically (Private/LAN profile only)
english.TaskDesktop=Create a Desktop shortcut for PulseLune Studio
english.TaskStartup=Launch PulseLune Sender automatically with Windows (optional)
english.RolePageTitle=Choose this PC's role
english.RolePageSub=Simple explanation so you install the right part on each PC
english.RolePageBody=PulseLune Studio splits work into two roles so games stay smooth:%n%n• Gaming PC:%n  Installs PulseLune Sender (~16 MB RAM idle tray autopilot).%n  Sends HW H.264/HEVC (with JPEG fallback), audio, camera, and Privacy Shield.%n%n• Streaming PC (OBS):%n  Installs the flat OBS 33+ plugin (no Legacy warning).%n  Includes low-latency receivers, Control Bridge, and Tools → PulseLune Settings.%n%n• Both roles on this PC:%n  Best for local testing or single-PC setups.%n%nNote: Firewall rules created by setup allow Private/LAN networks only (never Public).
english.NextPageTitle=What to do next
english.NextPageSub=Follow these quick steps right after setup completes
english.NextGaming=Gaming PC:%n1. Open PulseLune Sender from the Desktop shortcut or system tray.%n2. Click "60-Second Setup".%n3. Pair with your Streaming PC using its IP + Bridge PIN and scan the mobile Deck QR.
english.NextStreaming=Streaming PC (OBS):%n1. Open OBS Studio.%n2. Go to Tools → PulseLune Settings.%n3. Click "Bridge Pair PIN" to pair your Gaming PC (or Auto-Setup to build scenes).
english.ObsRunningWarn=OBS Studio (obs64.exe) appears to be running.%nClosing OBS first ensures the plugin DLL updates cleanly.%n%nContinue anyway?
english.LaunchSender=Launch PulseLune Sender now

[Types]
Name: "gaming"; Description: "{cm:TypeGaming}"
Name: "streaming"; Description: "{cm:TypeStreaming}"
Name: "both"; Description: "{cm:TypeBoth}"
Name: "custom"; Description: "{cm:TypeCustom}"; Flags: iscustom

[Components]
Name: "gaming"; Description: "{cm:CompGaming}"; Types: both gaming custom
Name: "streaming"; Description: "{cm:CompStreaming}"; Types: both streaming custom

[Tasks]
Name: "firewall"; Description: "{cm:TaskFirewall}"; Flags: checkedonce
Name: "desktopicon"; Description: "{cm:TaskDesktop}"; Components: gaming
Name: "autostart"; Description: "{cm:TaskStartup}"; Components: gaming; Flags: unchecked

[Files]
Source: "..\assets\pulselune.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\HANDOFF.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\GLOSSARY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-PulseLink.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\LICENSE-Moonlight.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\assets\LICENSE-Sarabun.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "{#Stage}\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\docs\pulselune-deck.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "..\docs\audio-and-capture.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "{#Stage}\sender\PulseLune-Sender.exe"; DestDir: "{app}"; Components: gaming; Flags: ignoreversion
Source: "{#Stage}\obs\pulselune-obs.dll"; DestDir: "{commonappdata}\obs-studio\plugins\pulselune-obs"; Components: streaming; Flags: ignoreversion

[InstallDelete]
Type: files; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin\64bit\pulselune-obs.dll"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin\64bit"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin"

[Icons]
Name: "{group}\PulseLune Quick Start"; Filename: "{app}\README.md"
Name: "{group}\PulseLune Sender"; Filename: "{app}\PulseLune-Sender.exe"; Components: gaming; IconFilename: "{app}\pulselune.ico"
Name: "{autodesktop}\PulseLune Studio"; Filename: "{app}\PulseLune-Sender.exe"; Components: gaming; Tasks: desktopicon; IconFilename: "{app}\pulselune.ico"
Name: "{group}\Uninstall PulseLune Studio"; Filename: "{uninstallexe}"

[Registry]
Root: HKLM64; Subkey: "Software\PulseLune Studio"; ValueType: dword; ValueName: "ReceiversV3"; ValueData: 1; Components: streaming; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "PulseLuneSender"; ValueData: """{app}\PulseLune-Sender.exe"""; Components: gaming; Tasks: autostart; Flags: uninsdeletevalue

[Run]
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio TCP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio TCP"" dir=in action=allow protocol=TCP localport=48280,48286 profile=private"; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio UDP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "netsh"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio UDP"" dir=in action=allow protocol=UDP localport=48200-48209 profile=private"; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{app}\PulseLune-Sender.exe"; Description: "{cm:LaunchSender}"; Components: gaming; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio TCP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwTcp"
Filename: "netsh"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio UDP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwUdp"

[Code]
var
  RoleInfoPage: TOutputMsgWizardPage;
  NextStepsPage: TOutputMsgWizardPage;

function IsObsRunning: Boolean;
var
  ExitCode: Integer;
begin
  Result := False;
  if Exec(ExpandConstant('{cmd}'), '/C tasklist /FI "IMAGENAME eq obs64.exe" /NH | find /I "obs64.exe" >NUL', '', SW_HIDE, ewWaitUntilTerminated, ExitCode) then
    Result := (ExitCode = 0);
end;

procedure InitializeWizard;
begin
  RoleInfoPage := CreateOutputMsgPage(
    wpWelcome,
    ExpandConstant('{cm:RolePageTitle}'),
    ExpandConstant('{cm:RolePageSub}'),
    ExpandConstant('{cm:RolePageBody}')
  );
  NextStepsPage := CreateOutputMsgPage(
    wpInstalling,
    ExpandConstant('{cm:NextPageTitle}'),
    ExpandConstant('{cm:NextPageSub}'),
    ExpandConstant('{cm:NextGaming}')
  );
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpSelectComponents) and WizardIsComponentSelected('streaming') then
  begin
    if not WizardSilent and IsObsRunning then
    begin
      if MsgBox(ExpandConstant('{cm:ObsRunningWarn}'), mbConfirmation, MB_YESNO) = IDNO then
        Result := False;
    end;
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
var
  Txt: String;
begin
  if CurPageID = NextStepsPage.ID then
  begin
    Txt := '';
    if WizardIsComponentSelected('gaming') then
      Txt := ExpandConstant('{cm:NextGaming}');
    if WizardIsComponentSelected('streaming') then
    begin
      if Txt <> '' then Txt := Txt + #13#10#13#10;
      Txt := Txt + ExpandConstant('{cm:NextStreaming}');
    end;
    NextStepsPage.MsgLabel.Caption := Txt;
  end;
end;
