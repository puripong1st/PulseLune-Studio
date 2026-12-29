; PulseLune Studio Windows Installer v4.0.12 (Inno Setup 6.7.3)
; Obsidian Dark theme + explicit RadioButton Role selection + OBS auto-detection + LocalSubnet Firewall (Private+Public Wi-Fi)

#define AppVersion "4.0.12"
#define Stage "..\dist\stage"
#define DefaultObsExe "{commonpf64}\obs-studio\bin\64bit\obs64.exe"

[Setup]
AppId={{9E7BB849-3D09-40F9-99D4-AD6BD7862B78}
AppName=PulseLune Studio
AppVersion={#AppVersion}
AppVerName=PulseLune Studio {#AppVersion}
AppPublisher=PulseLune Studio
AppPublisherURL=https://github.com/puripong1st/PulseLune-Studio
AppMutex=Local\PulseLuneStudioSingleInstance
DefaultDirName={autopf}\PulseLune Studio
DefaultGroupName=PulseLune Studio
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
PrivilegesRequired=admin
OutputDir=..\dist
OutputBaseFilename=PulseLune-Studio-{#AppVersion}-Setup
SetupIconFile=..\assets\pulselune.ico
UninstallDisplayIcon={app}\pulselune.ico
WizardStyle=modern dark
WizardSizePercent=115,115
WizardImageFile=wizard-large.bmp
WizardSmallImageFile=wizard-small.bmp
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
ShowLanguageDialog=yes
UsePreviousSetupType=no
UsePreviousTasks=no

[Languages]
Name: "thai"; MessagesFile: "compiler:Languages\Thai.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
; Thai
thai.RolePageTitle=เครื่องนี้ใช้งานแบบไหน?
thai.RolePageSub=เลือกบทบาทที่ต้องการด้านล่าง แล้วกด "ถัดไป" เพื่อตรวจสรุปก่อนติดตั้ง
thai.Recommended=(แนะนำสำหรับเครื่องนี้)
thai.RoleGamingTitle=เครื่องเล่นเกม (Gaming PC)
thai.RoleGamingHint=ส่งภาพ 60–120 FPS เสียงแยกช่อง กล้อง และ PulseLune Deck ไปยังเครื่องสตรีม
thai.RoleStreamTitle=เครื่องสตรีมที่มี OBS (Streaming PC)
thai.RoleStreamHint=ติดตั้งปลั๊กอินรับภาพ/เสียงเข้า OBS Studio พร้อม Control Bridge และ Tools Panel
thai.RoleBothTitle=ใช้ทั้งคู่ในเครื่องเดียว (All-in-One)
thai.RoleBothHint=ติดตั้งทั้งโปรแกรมส่งและปลั๊กอิน OBS เหมาะสำหรับสตรีมเครื่องเดียวหรือทดสอบ
thai.SummaryWillGaming=จะติดตั้งเฉพาะ: โปรแกรมเครื่องเล่นเกม (PulseLune-Sender.exe)%nจะไม่ติดตั้ง: ปลั๊กอิน OBS (pulselune-obs.dll)
thai.SummaryWillStream=จะติดตั้งเฉพาะ: ปลั๊กอิน OBS (pulselune-obs.dll)%nจะไม่ติดตั้ง: โปรแกรมเครื่องเล่นเกม (PulseLune-Sender.exe)
thai.SummaryWillBoth=จะติดตั้งทั้งคู่:%n  • โปรแกรมเครื่องเล่นเกม (PulseLune-Sender.exe)%n  • ปลั๊กอิน OBS (pulselune-obs.dll)
thai.LeftoverObsNote=หมายเหตุ: พบ pulselune-obs.dll เดิมบนเครื่องนี้%n(ตัวติดตั้งจะไม่แตะต้องไฟล์นั้น)
thai.LeftoverSenderNote=หมายเหตุ: พบ PulseLune-Sender.exe เดิมบนเครื่องนี้%n(ตัวติดตั้งจะไม่แตะต้องและไม่อัปเดตไฟล์นั้น)
thai.NoCompSelected=กรุณาเลือกอย่างน้อย 1 ส่วนประกอบก่อนดำเนินการต่อ
thai.ReadyInstall=สิ่งที่จะติดตั้งจริง
thai.ReadyDocsDir=โฟลเดอร์เอกสาร/ตัวถอนการติดตั้ง
thai.AdvancedCheck=แสดงตัวเลือกขั้นสูง (เลือกโฟลเดอร์ติดตั้ง / Components เอง)
thai.ObsFound=ตรวจพบ OBS Studio:
thai.ObsMissing=ไม่พบ OBS Studio ในเครื่องนี้ (ถ้าเป็นเครื่องสตรีม กรุณาติดตั้ง OBS ก่อน)
thai.NetPrivate=เครือข่ายปัจจุบัน: Private (พร้อมใช้งาน LAN)
thai.NetPublic=คำเตือน: เครือข่ายปัจจุบันเป็น Public — อาจถูก Firewall บล็อก ให้เปลี่ยนเป็น Private
thai.NetUnknown=เครือข่าย: ไม่สามารถตรวจสอบโปรไฟล์อัตโนมัติได้
thai.TypeGaming=เครื่องเล่นเกม (Gaming PC)
thai.TypeStreaming=เครื่องสตรีมที่มี OBS (Streaming PC)
thai.TypeBoth=ใช้ทั้งคู่ในเครื่องเดียว
thai.TypeCustom=กำหนดเอง (ขั้นสูง)
thai.CompGaming=โปรแกรมเครื่องเล่นเกม (PulseLune-Sender.exe)
thai.CompStreaming=ปลั๊กอินรับภาพ/เสียง OBS (pulselune-obs.dll)
thai.TaskFirewall=เปิดกฎ Windows Firewall เฉพาะวง LAN เดียวกัน (LocalSubnet — รองรับ Private และ Public Wi-Fi)
thai.TaskDesktop=สร้างไอคอน PulseLune Studio บนหน้าจอ Desktop
thai.TaskStartup=เปิด PulseLune Studio แบบซ่อนลงถาดระบบ (--tray) เมื่อเริ่ม Windows
thai.ObsRunningWarn=ตรวจพบ OBS Studio กำลังทำงานอยู่%n%nกรุณาปิด OBS ก่อนติดตั้งหรืออัปเดตปลั๊กอินเพื่อให้แทนที่ไฟล์ได้สมบูรณ์ กด "ใช่" เพื่อดำเนินการต่อ หรือ "ไม่" เพื่อยกเลิก
thai.LaunchSender=เปิด PulseLune Studio ทันที
thai.LaunchObs=เปิด OBS Studio ทันที
thai.OpenNetSettings=เปิดหน้าตั้งค่าเครือข่าย Windows (เปลี่ยน Public เป็น Private)
thai.ReadyRole=บทบาทที่เลือก
thai.ReadyObs=สถานะ OBS Studio
thai.ReadyPorts=พอร์ต Firewall ที่จะเปิด
thai.ReadyNet=สถานะเครือข่าย LAN
thai.NextTitle=ติดตั้งเรียบร้อยแล้ว!
thai.NextSub=ขั้นตอนถัดไปเพื่อเริ่มใช้งาน
thai.NextGaming=เครื่องเล่นเกม:%n  1. เปิด PulseLune Studio แล้วทำตามตัวช่วยตั้งค่า 5 ขั้นตอน%n  2. ระบบจะค้นหาเครื่องสตรีมใน LAN อัตโนมัติ (พอร์ต UDP 48309)
thai.NextStreaming=เครื่องสตรีม (OBS):%n  1. เปิด OBS Studio → เมนู Tools → PulseLune Settings%n  2. กด "สร้าง Source ครบชุดใน OBS (1 คลิก)" และกด "สร้าง Bridge PIN" เพื่อจับคู่%n  3. (ระบบล้างไฟล์ปลั๊กอินเก่าใน bin\64bit ให้อัตโนมัติแล้ว โดยไม่แตะ PulseLink)

; English
english.RolePageTitle=How will this PC be used?
english.RolePageSub=Select one role below, then click Next to review before installing.
english.Recommended=(Recommended for this PC)
english.RoleGamingTitle=Gaming PC (Sender)
english.RoleGamingHint=Sends 60-120 FPS video, separated audio, webcam and PulseLune Deck to your streaming PC.
english.RoleStreamTitle=Streaming PC with OBS (Receiver)
english.RoleStreamHint=Installs the OBS video/audio receiver plugin, Control Bridge and Tools panel.
english.RoleBothTitle=Both roles on this PC (All-in-One)
english.RoleBothHint=Installs both Sender and OBS plugin for single-PC streaming or local testing.
english.SummaryWillGaming=Will install ONLY: Gaming PC Sender (PulseLune-Sender.exe)%nWill NOT install: OBS Plugin (pulselune-obs.dll)
english.SummaryWillStream=Will install ONLY: OBS Plugin (pulselune-obs.dll)%nWill NOT install: Gaming PC Sender (PulseLune-Sender.exe)
english.SummaryWillBoth=Will install BOTH:%n  - Gaming PC Sender (PulseLune-Sender.exe)%n  - OBS Plugin (pulselune-obs.dll)
english.LeftoverObsNote=Note: existing pulselune-obs.dll detected%n(Setup will leave it untouched)
english.LeftoverSenderNote=Note: existing PulseLune-Sender.exe detected%n(Setup will leave it untouched and NOT update it)
english.NoCompSelected=Please select at least one component before continuing.
english.ReadyInstall=What will be installed
english.ReadyDocsDir=Docs / Uninstaller folder
english.AdvancedCheck=Show advanced options (choose folder / components manually)
english.ObsFound=OBS Studio detected:
english.ObsMissing=OBS Studio not detected (install OBS first if this is your Streaming PC)
english.NetPrivate=Active network: Private (LAN ready)
english.NetPublic=Warning: Active network is Public — Firewall may block LAN traffic. Switch to Private.
english.NetUnknown=Network profile could not be verified automatically.
english.TypeGaming=Gaming PC (Sender)
english.TypeStreaming=Streaming PC with OBS (Receiver)
english.TypeBoth=Both roles on this PC
english.TypeCustom=Custom (Advanced)
english.CompGaming=Gaming PC Sender (PulseLune-Sender.exe)
english.CompStreaming=OBS Receiver Plugin + Control Bridge (pulselune-obs.dll)
english.TaskFirewall=Configure Windows Firewall rules for local LAN only (LocalSubnet — Private & Public Wi-Fi)
english.TaskDesktop=Create a PulseLune Studio desktop shortcut
english.TaskStartup=Start PulseLune Studio silently in tray (--tray) at Windows login
english.ObsRunningWarn=OBS Studio is currently running.%n%nPlease close OBS before updating the plugin so files replace cleanly. Click Yes to continue or No to cancel.
english.LaunchSender=Launch PulseLune Studio now
english.LaunchObs=Launch OBS Studio now
english.OpenNetSettings=Open Windows network settings (switch Public to Private)
english.ReadyRole=Selected role
english.ReadyObs=OBS Studio status
english.ReadyPorts=Firewall ports to open
english.ReadyNet=LAN network status
english.NextTitle=Installation complete!
english.NextSub=Quick next steps
english.NextGaming=Gaming PC:%n  1. Launch PulseLune Studio and follow the 5-step setup wizard.%n  2. Your Streaming PC will be discovered automatically on UDP 48309.
english.NextStreaming=Streaming PC (OBS):%n  1. Open OBS Studio -> Tools -> PulseLune Settings.%n  2. Click One-Click Auto-Setup and generate a Bridge Pair PIN.%n  3. Legacy PulseLune bin\64bit files were cleaned up safely (PulseLink untouched).

[Types]
Name: "gaming"; Description: "{cm:TypeGaming}"
Name: "streaming"; Description: "{cm:TypeStreaming}"
Name: "both"; Description: "{cm:TypeBoth}"
Name: "custom"; Description: "{cm:TypeCustom}"; Flags: iscustom

[Components]
Name: "gaming"; Description: "{cm:CompGaming}"; Types: both gaming custom
Name: "streaming"; Description: "{cm:CompStreaming}"; Types: both streaming custom

[Tasks]
Name: "firewall"; Description: "{cm:TaskFirewall}"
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
; Safely remove legacy PulseLune bin\64bit DLL + orphaned v0.1.0 source zip (never touches PulseLink!)
Type: files; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin\64bit\pulselune-obs.dll"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin\64bit"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin"
Type: files; Name: "{app}\source\PulseLune-Studio-0.1.0-source.zip"
Type: dirifempty; Name: "{app}\source"

[UninstallDelete]
Type: files; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\pulselune-obs.dll.bak"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin\64bit"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs"

[Icons]
Name: "{group}\PulseLune Quick Start"; Filename: "{app}\README.md"
Name: "{group}\PulseLune Studio"; Filename: "{app}\PulseLune-Sender.exe"; IconFilename: "{app}\pulselune.ico"; Components: gaming
Name: "{autodesktop}\PulseLune Studio"; Filename: "{app}\PulseLune-Sender.exe"; IconFilename: "{app}\pulselune.ico"; Components: gaming; Tasks: desktopicon
Name: "{group}\Uninstall PulseLune Studio"; Filename: "{uninstallexe}"
Name: "{commonstartup}\PulseLune Studio"; Filename: "{app}\PulseLune-Sender.exe"; Parameters: "--tray"; IconFilename: "{app}\pulselune.ico"; Components: gaming; Tasks: autostart

[Run]
; Role-scoped Windows Firewall rules (LocalSubnet only — works on Windows 11 default Public Wi-Fi without internet exposure!)
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio TCP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio UDP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio Sender"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio Sender TCP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio Sender UDP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio OBS"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio OBS TCP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio OBS UDP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio Sender TCP"" dir=in action=allow protocol=TCP localport=48380 remoteip=localsubnet profile=private,public"; Flags: runhidden waituntilterminated; Components: gaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio Sender"" dir=in action=allow program=""{app}\PulseLune-Sender.exe"" protocol=UDP remoteip=localsubnet profile=private,public"; Flags: runhidden waituntilterminated; Components: gaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio Sender UDP"" dir=in action=allow protocol=UDP localport=48300-48304,48309 remoteip=localsubnet profile=private,public"; Flags: runhidden waituntilterminated; Components: gaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio OBS TCP"" dir=in action=allow protocol=TCP localport=48286 remoteip=localsubnet profile=private,public"; Flags: runhidden waituntilterminated; Components: streaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio OBS UDP"" dir=in action=allow protocol=UDP localport=48300-48302,48304,48309 remoteip=localsubnet profile=private,public"; Flags: runhidden waituntilterminated; Components: streaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio OBS"" dir=in action=allow program=""{code:GetObsExe}"" protocol=UDP remoteip=localsubnet profile=private,public"; Flags: runhidden waituntilterminated; Components: streaming; Tasks: firewall; Check: ObsExeExists
Filename: "{app}\PulseLune-Sender.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchSender}"; Components: gaming; Flags: nowait postinstall skipifsilent runasoriginaluser
Filename: "{code:GetObsExe}"; WorkingDir: "{code:GetObsDir}"; Description: "{cm:LaunchObs}"; Components: streaming; Flags: nowait postinstall skipifsilent runasoriginaluser; Check: ObsExeExists
Filename: "ms-settings:network-status"; Description: "{cm:OpenNetSettings}"; Flags: shellexec nowait postinstall skipifsilent unchecked; Check: IsNetworkPublic

[UninstallRun]
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio TCP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwTcp"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio UDP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwUdp"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio Sender"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwSender"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio Sender TCP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwSenderTcp"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio Sender UDP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwSenderUdp"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio OBS"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwObs"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio OBS TCP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwObsTcp"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio OBS UDP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwObsUdp"

[Code]
var
  RolePage: TWizardPage;
  RbGaming, RbStream, RbBoth: TNewRadioButton;
  HintGaming, HintStream, HintBoth: TNewStaticText;
  RoleDivider: TBevel;
  AdvCheck: TNewCheckBox;
  ObsInfoLabel: TNewStaticText;
  SummaryLabel: TNewStaticText;
  NextStepsPage: TOutputMsgWizardPage;
  SelectedRole: string;
  CachedObsFound: Boolean;
  CachedObsExe: string;
  CachedObsDir: string;
  CachedNetState: string; // 'private', 'public', 'unknown'
  CachedLanIp: string;
  NetChecked: Boolean;

function DetectObsInstall: string;
var
  BaseDir, Candidate: string;
begin
  Result := '';
  Candidate := ExpandConstant('{#DefaultObsExe}');
  if FileExists(Candidate) then
  begin
    Result := Candidate;
    Exit;
  end;
  if RegQueryStringValue(HKEY_LOCAL_MACHINE, 'SOFTWARE\OBS Studio', '', BaseDir) then
  begin
    Candidate := RemoveBackslashUnlessRoot(Trim(BaseDir)) + '\bin\64bit\obs64.exe';
    if FileExists(Candidate) then
    begin
      Result := Candidate;
      Exit;
    end;
  end;
  if RegQueryStringValue(HKEY_LOCAL_MACHINE, 'SOFTWARE\WOW6432Node\OBS Studio', '', BaseDir) then
  begin
    Candidate := RemoveBackslashUnlessRoot(Trim(BaseDir)) + '\bin\64bit\obs64.exe';
    if FileExists(Candidate) then
    begin
      Result := Candidate;
      Exit;
    end;
  end;
  Candidate := ExpandConstant('{commonpf32}\Steam\steamapps\common\OBS Studio\bin\64bit\obs64.exe');
  if FileExists(Candidate) then
    Result := Candidate;
end;

function GetObsExe(Param: string): string;
begin
  Result := CachedObsExe;
end;

function GetObsDir(Param: string): string;
begin
  Result := CachedObsDir;
end;

function ObsExeExists: Boolean;
begin
  Result := CachedObsFound;
end;

function IsNetworkPublic: Boolean;
begin
  Result := CachedNetState = 'public';
end;

procedure QueryNetworkOnce;
var
  TmpFile, Cmd: string;
  ResCode: Integer;
  Lines: TArrayOfString;
  I: Integer;
begin
  if NetChecked then Exit;
  NetChecked := True;
  CachedNetState := 'unknown';
  CachedLanIp := '-';
  TmpFile := AddBackslash(GetTempDir) + 'pl_net.txt';
  Cmd := '-NoProfile -NonInteractive -WindowStyle Hidden -Command "' +
    '$addr = Get-NetIPAddress -AddressFamily IPv4 | Where-Object { $_.IPAddress -notlike ''127.*'' -and $_.IPAddress -notlike ''169.254.*'' -and $_.InterfaceAlias -notmatch ''vEthernet|Loopback|VirtualBox|VMware|Tailscale|ZeroTier'' } | Select-Object -First 1; ' +
    '$p = if ($addr) { (Get-NetConnectionProfile -InterfaceIndex $addr.InterfaceIndex -ErrorAction SilentlyContinue | Select-Object -First 1).NetworkCategory } else { (Get-NetConnectionProfile | Select-Object -First 1).NetworkCategory }; ' +
    '$ip = if ($addr) { $addr.IPAddress } else { '''' }; ' +
    'Set-Content -LiteralPath ([IO.Path]::Combine([IO.Path]::GetTempPath(), ''pl_net.txt'')) -Value @($p, $ip)"';
  if Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'), Cmd, '', SW_HIDE, ewWaitUntilTerminated, ResCode) then
  begin
    if LoadStringsFromFile(TmpFile, Lines) then
    begin
      if GetArrayLength(Lines) >= 1 then
      begin
        if CompareText(Trim(Lines[0]), 'Private') = 0 then CachedNetState := 'private'
        else if CompareText(Trim(Lines[0]), 'Public') = 0 then CachedNetState := 'public';
      end;
      if GetArrayLength(Lines) >= 2 then
        if Trim(Lines[1]) <> '' then CachedLanIp := Trim(Lines[1]);
    end;
    DeleteFile(TmpFile);
  end;
  I := 0;
end;

function IsObsRunning: Boolean;
var
  ResCode: Integer;
begin
  Result := False;
  if Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -WindowStyle Hidden -Command "if (Get-Process obs64 -ErrorAction SilentlyContinue) { exit 0 } else { exit 1 }"',
    '', SW_HIDE, ewWaitUntilTerminated, ResCode) then
    Result := (ResCode = 0);
end;

procedure ApplyRole(const Role: string);
begin
  SelectedRole := Role;
  if Role = 'gaming' then
  begin
    WizardSelectComponents('gaming,!streaming');
    if WizardForm.TypesCombo.Items.Count > 0 then
      WizardForm.TypesCombo.ItemIndex := 0;
  end
  else if Role = 'streaming' then
  begin
    WizardSelectComponents('!gaming,streaming');
    if WizardForm.TypesCombo.Items.Count > 1 then
      WizardForm.TypesCombo.ItemIndex := 1;
  end
  else
  begin
    WizardSelectComponents('gaming,streaming');
    if WizardForm.TypesCombo.Items.Count > 2 then
      WizardForm.TypesCombo.ItemIndex := 2;
  end;
end;

function CurrentAppDir: string;
begin
  if (WizardForm <> nil) and (WizardForm.DirEdit <> nil) and (Trim(WizardForm.DirEdit.Text) <> '') then
    Result := RemoveBackslashUnlessRoot(Trim(WizardForm.DirEdit.Text))
  else
    Result := RemoveBackslashUnlessRoot(ExpandConstant('{autopf}\PulseLune Studio'));
end;

function EstimateWrappedLines(const TextVal: string; const MaxCharsPerLine: Integer): Integer;
var
  I, LineLen, Lines: Integer;
  Ch: Char;
begin
  Lines := 1;
  LineLen := 0;
  for I := 1 to Length(TextVal) do
  begin
    Ch := TextVal[I];
    if Ch = #10 then
    begin
      Lines := Lines + 1;
      LineLen := 0;
    end
    else if Ch <> #13 then
    begin
      LineLen := LineLen + 1;
      if (MaxCharsPerLine > 0) and (LineLen > MaxCharsPerLine) then
      begin
        Lines := Lines + 1;
        LineLen := 1;
      end;
    end;
  end;
  Result := Lines;
end;

procedure SetWrappedText(Lbl: TNewStaticText; const LeftPos, TopPos, BoxWidth: Integer; const TextVal: string; const MaxCharsPerLine: Integer);
var
  LineCount, LineH: Integer;
begin
  Lbl.AutoSize := False;
  Lbl.WordWrap := True;
  Lbl.Caption := TextVal;
  LineCount := EstimateWrappedLines(TextVal, MaxCharsPerLine);
  LineH := ScaleY(16);
  Lbl.SetBounds(LeftPos, TopPos, BoxWidth, LineCount * LineH + ScaleY(2));
end;

procedure RelayoutRolePage;
var
  Y, W, Indent: Integer;
begin
  W := RolePage.SurfaceWidth;
  Indent := ScaleX(22);
  Y := ScaleY(4);

  RbGaming.SetBounds(0, Y, W, ScaleY(19));
  Y := Y + RbGaming.Height + ScaleY(1);
  SetWrappedText(HintGaming, Indent, Y, W - Indent, CustomMessage('RoleGamingHint'), 92);
  Y := Y + HintGaming.Height + ScaleY(6);

  RbStream.SetBounds(0, Y, W, ScaleY(19));
  Y := Y + RbStream.Height + ScaleY(1);
  SetWrappedText(HintStream, Indent, Y, W - Indent, CustomMessage('RoleStreamHint'), 92);
  Y := Y + HintStream.Height + ScaleY(6);

  RbBoth.SetBounds(0, Y, W, ScaleY(19));
  Y := Y + RbBoth.Height + ScaleY(1);
  SetWrappedText(HintBoth, Indent, Y, W - Indent, CustomMessage('RoleBothHint'), 92);
  Y := Y + HintBoth.Height + ScaleY(8);

  RoleDivider.SetBounds(0, Y, W, ScaleY(2));
  Y := Y + ScaleY(8);

  if CachedObsFound then
    SetWrappedText(ObsInfoLabel, 0, Y, W, CustomMessage('ObsFound') + ' ' + CachedObsExe, 94)
  else
    SetWrappedText(ObsInfoLabel, 0, Y, W, CustomMessage('ObsMissing'), 94);
  Y := Y + ObsInfoLabel.Height + ScaleY(6);

  SetWrappedText(SummaryLabel, ScaleX(12), Y, W - ScaleX(12), SummaryLabel.Caption, 90);
  Y := Y + SummaryLabel.Height + ScaleY(8);

  AdvCheck.SetBounds(0, Y, W, ScaleY(22));
end;

procedure UpdateRoleSummary;
var
  Txt, ObsDllPath, SenderExePath: string;
begin
  ObsDllPath := ExpandConstant('{commonappdata}\obs-studio\plugins\pulselune-obs\pulselune-obs.dll');
  SenderExePath := CurrentAppDir + '\PulseLune-Sender.exe';
  if RbGaming.Checked then
  begin
    Txt := CustomMessage('SummaryWillGaming');
    if FileExists(ObsDllPath) then
      Txt := Txt + #13#10 + CustomMessage('LeftoverObsNote');
  end
  else if RbStream.Checked then
  begin
    Txt := CustomMessage('SummaryWillStream');
    if FileExists(SenderExePath) then
      Txt := Txt + #13#10 + CustomMessage('LeftoverSenderNote');
  end
  else
    Txt := CustomMessage('SummaryWillBoth');
  SummaryLabel.Caption := Txt;
  RelayoutRolePage;
end;

procedure RoleRadioClick(Sender: TObject);
begin
  if RbGaming.Checked then ApplyRole('gaming')
  else if RbStream.Checked then ApplyRole('streaming')
  else ApplyRole('both');
  UpdateRoleSummary;
end;

procedure InitializeWizard;
var
  RequestedRole: string;
begin
  CachedObsExe := DetectObsInstall;
  CachedObsFound := CachedObsExe <> '';
  if CachedObsFound then
    CachedObsDir := ExtractFileDir(CachedObsExe)
  else
    CachedObsDir := '';
  NetChecked := False;
  CachedNetState := 'unknown';
  CachedLanIp := '-';

  if CachedObsFound then
    SelectedRole := 'streaming'
  else
    SelectedRole := 'gaming';
  RequestedRole := Lowercase(ExpandConstant('{param:ROLE|}'));
  if (RequestedRole = 'gaming') or (RequestedRole = 'streaming') or (RequestedRole = 'both') then
    SelectedRole := RequestedRole;

  RolePage := CreateCustomPage(wpWelcome, CustomMessage('RolePageTitle'), CustomMessage('RolePageSub'));

  RbGaming := TNewRadioButton.Create(RolePage);
  RbGaming.Parent := RolePage.Surface;
  RbGaming.Font.Style := [fsBold];
  if not CachedObsFound then
    RbGaming.Caption := CustomMessage('RoleGamingTitle') + '  ' + CustomMessage('Recommended')
  else
    RbGaming.Caption := CustomMessage('RoleGamingTitle');
  RbGaming.OnClick := @RoleRadioClick;

  HintGaming := TNewStaticText.Create(RolePage);
  HintGaming.Parent := RolePage.Surface;

  RbStream := TNewRadioButton.Create(RolePage);
  RbStream.Parent := RolePage.Surface;
  RbStream.Font.Style := [fsBold];
  if CachedObsFound then
    RbStream.Caption := CustomMessage('RoleStreamTitle') + '  ' + CustomMessage('Recommended')
  else
    RbStream.Caption := CustomMessage('RoleStreamTitle');
  RbStream.OnClick := @RoleRadioClick;

  HintStream := TNewStaticText.Create(RolePage);
  HintStream.Parent := RolePage.Surface;

  RbBoth := TNewRadioButton.Create(RolePage);
  RbBoth.Parent := RolePage.Surface;
  RbBoth.Font.Style := [fsBold];
  RbBoth.Caption := CustomMessage('RoleBothTitle');
  RbBoth.OnClick := @RoleRadioClick;

  HintBoth := TNewStaticText.Create(RolePage);
  HintBoth.Parent := RolePage.Surface;

  RoleDivider := TBevel.Create(RolePage);
  RoleDivider.Parent := RolePage.Surface;
  RoleDivider.Shape := bsTopLine;

  ObsInfoLabel := TNewStaticText.Create(RolePage);
  ObsInfoLabel.Parent := RolePage.Surface;

  SummaryLabel := TNewStaticText.Create(RolePage);
  SummaryLabel.Parent := RolePage.Surface;

  AdvCheck := TNewCheckBox.Create(RolePage);
  AdvCheck.Parent := RolePage.Surface;
  AdvCheck.Caption := CustomMessage('AdvancedCheck');
  AdvCheck.Checked := False;

  if SelectedRole = 'streaming' then
    RbStream.Checked := True
  else if SelectedRole = 'both' then
    RbBoth.Checked := True
  else
    RbGaming.Checked := True;
  ApplyRole(SelectedRole);
  UpdateRoleSummary;

  NextStepsPage := CreateOutputMsgPage(
    wpInstalling,
    CustomMessage('NextTitle'),
    CustomMessage('NextSub'),
    ''
  );
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := False;
  if not AdvCheck.Checked then
  begin
    if PageID = wpSelectComponents then
      Result := True
    else if (PageID = wpSelectDir) and (SelectedRole = 'streaming') then
      Result := True;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if CurPageID = RolePage.ID then
  begin
    if RbGaming.Checked then SelectedRole := 'gaming'
    else if RbStream.Checked then SelectedRole := 'streaming'
    else SelectedRole := 'both';
    ApplyRole(SelectedRole);
  end;

  if (CurPageID = wpSelectComponents) and (not WizardIsComponentSelected('gaming')) and (not WizardIsComponentSelected('streaming')) then
  begin
    MsgBox(CustomMessage('NoCompSelected'), mbError, MB_OK);
    Result := False;
    Exit;
  end;

  if (CurPageID = wpReady) and (not WizardSilent) then
  begin
    if WizardIsComponentSelected('streaming') and IsObsRunning then
    begin
      if MsgBox(CustomMessage('ObsRunningWarn'), mbConfirmation, MB_YESNO) <> IDYES then
        Result := False;
    end;
  end;
end;

function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo, MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
var
  RoleTxt, PortsTxt, NetTxt, ObsTxt, InstallTxt, ObsDllPath, SenderExePath: string;
begin
  QueryNetworkOnce;
  ObsDllPath := ExpandConstant('{commonappdata}\obs-studio\plugins\pulselune-obs\pulselune-obs.dll');
  SenderExePath := CurrentAppDir + '\PulseLune-Sender.exe';
  if WizardIsComponentSelected('gaming') and WizardIsComponentSelected('streaming') then
  begin
    RoleTxt := CustomMessage('TypeBoth');
    InstallTxt := CustomMessage('SummaryWillBoth');
    PortsTxt := 'TCP 48380, 48286 | UDP 48300-48304, 48309 + app/OBS UDP (LocalSubnet)';
  end
  else if WizardIsComponentSelected('streaming') then
  begin
    RoleTxt := CustomMessage('TypeStreaming');
    InstallTxt := CustomMessage('SummaryWillStream');
    if FileExists(SenderExePath) then
      InstallTxt := InstallTxt + #13#10 + CustomMessage('LeftoverSenderNote');
    PortsTxt := 'TCP 48286 | UDP 48300-48302, 48304, 48309 + obs64.exe UDP (LocalSubnet)';
  end
  else
  begin
    RoleTxt := CustomMessage('TypeGaming');
    InstallTxt := CustomMessage('SummaryWillGaming');
    if FileExists(ObsDllPath) then
      InstallTxt := InstallTxt + #13#10 + CustomMessage('LeftoverObsNote');
    PortsTxt := 'TCP 48380 | UDP 48300-48304, 48309 + PulseLune-Sender.exe UDP (LocalSubnet)';
  end;

  StringChangeEx(InstallTxt, #13#10, NewLine + Space, True);

  if CachedObsFound then
    ObsTxt := CachedObsExe
  else
    ObsTxt := CustomMessage('ObsMissing');

  if CachedNetState = 'private' then
    NetTxt := CustomMessage('NetPrivate') + ' (' + CachedLanIp + ')'
  else if CachedNetState = 'public' then
    NetTxt := CustomMessage('NetPublic') + ' (' + CachedLanIp + ')'
  else
    NetTxt := CustomMessage('NetUnknown') + ' (' + CachedLanIp + ')';

  Result := CustomMessage('ReadyRole') + ':' + NewLine + Space + RoleTxt + NewLine + NewLine +
    CustomMessage('ReadyInstall') + ':' + NewLine + Space + InstallTxt + NewLine + NewLine +
    CustomMessage('ReadyObs') + ':' + NewLine + Space + ObsTxt + NewLine + NewLine +
    CustomMessage('ReadyPorts') + ':' + NewLine + Space + PortsTxt + NewLine + NewLine +
    CustomMessage('ReadyNet') + ':' + NewLine + Space + NetTxt + NewLine;

  if WizardIsComponentSelected('streaming') then
    Result := Result + NewLine + 'OBS Plugin:' + NewLine + Space + ObsDllPath + NewLine;
  if WizardIsComponentSelected('gaming') and (MemoDirInfo <> '') then
    Result := Result + NewLine + MemoDirInfo + NewLine
  else if not WizardIsComponentSelected('gaming') then
    Result := Result + NewLine + CustomMessage('ReadyDocsDir') + ':' + NewLine + Space + CurrentAppDir + NewLine;
  if MemoTasksInfo <> '' then
    Result := Result + NewLine + MemoTasksInfo + NewLine;
end;

procedure CurPageChanged(CurPageID: Integer);
var
  Body: string;
begin
  if CurPageID = NextStepsPage.ID then
  begin
    Body := '';
    if WizardIsComponentSelected('gaming') then
      Body := Body + CustomMessage('NextGaming');
    if WizardIsComponentSelected('streaming') then
    begin
      if Body <> '' then Body := Body + #13#10#13#10;
      Body := Body + CustomMessage('NextStreaming');
    end;
    NextStepsPage.MsgLabel.AutoSize := False;
    NextStepsPage.MsgLabel.WordWrap := True;
    NextStepsPage.MsgLabel.SetBounds(0, 0, NextStepsPage.SurfaceWidth, NextStepsPage.SurfaceHeight - ScaleY(4));
    NextStepsPage.MsgLabel.Caption := Body;
  end;
end;
