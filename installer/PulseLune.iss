; PulseLune Studio Windows Installer v3.4.1 (Inno Setup 6.7.3)
; Obsidian Dark theme + 1-click visual Role Cards + OBS auto-detection + role-scoped Firewall

#define AppVersion "3.4.1"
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

[Languages]
Name: "thai"; MessagesFile: "compiler:Languages\Thai.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
; Thai
thai.RolePageTitle=เครื่องนี้ใช้งานแบบไหน?
thai.RolePageSub=คลิกเลือกเพียงครั้งเดียว — ระบบตรวจ OBS ในเครื่องให้แล้ว
thai.Recommended=(แนะนำสำหรับเครื่องนี้)
thai.RoleGamingTitle=เครื่องเล่นเกม (Gaming PC)
thai.RoleGamingHint=ส่งภาพ 60–120 FPS เสียงแยกช่อง กล้อง และ PulseLune Deck ไปยังเครื่องสตรีม
thai.RoleStreamTitle=เครื่องสตรีมที่มี OBS (Streaming PC)
thai.RoleStreamHint=ติดตั้งปลั๊กอินรับภาพ/เสียงเข้า OBS Studio พร้อม Control Bridge และ Tools Panel
thai.RoleBothTitle=ใช้ทั้งคู่ในเครื่องเดียว (All-in-One)
thai.RoleBothHint=ติดตั้งทั้งโปรแกรมส่งและปลั๊กอิน OBS เหมาะสำหรับสตรีมเครื่องเดียวหรือทดสอบ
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
thai.TaskFirewall=เปิดกฎ Windows Firewall เฉพาะเครือข่าย Private / LAN (ตามบทบาทที่เลือก)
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
english.RolePageSub=Click one option — OBS installation is checked automatically.
english.Recommended=(Recommended for this PC)
english.RoleGamingTitle=Gaming PC (Sender)
english.RoleGamingHint=Sends 60-120 FPS video, separated audio, webcam and PulseLune Deck to your streaming PC.
english.RoleStreamTitle=Streaming PC with OBS (Receiver)
english.RoleStreamHint=Installs the OBS video/audio receiver plugin, Control Bridge and Tools panel.
english.RoleBothTitle=Both roles on this PC (All-in-One)
english.RoleBothHint=Installs both Sender and OBS plugin for single-PC streaming or local testing.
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
english.TaskFirewall=Configure Private/LAN Windows Firewall rules for selected role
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
; Role-scoped Windows Firewall rules (Private/LAN only) + program allow rules covering ephemeral UDP video sockets
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio TCP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio UDP"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio Sender"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio OBS"""; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio TCP"" dir=in action=allow protocol=TCP localport=48280 profile=private"; Flags: runhidden waituntilterminated; Components: gaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio Sender"" dir=in action=allow program=""{app}\PulseLune-Sender.exe"" protocol=UDP profile=private"; Flags: runhidden waituntilterminated; Components: gaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio UDP"" dir=in action=allow protocol=UDP localport=48303,48309 profile=private"; Flags: runhidden waituntilterminated; Components: gaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio TCP"" dir=in action=allow protocol=TCP localport=48286 profile=private"; Flags: runhidden waituntilterminated; Components: streaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio UDP"" dir=in action=allow protocol=UDP localport=48300-48302,48304,48309 profile=private"; Flags: runhidden waituntilterminated; Components: streaming; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""PulseLune Studio OBS"" dir=in action=allow program=""{code:GetObsExe}"" protocol=UDP profile=private"; Flags: runhidden waituntilterminated; Components: streaming; Tasks: firewall; Check: ObsExeExists
Filename: "{app}\PulseLune-Sender.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchSender}"; Components: gaming; Flags: nowait postinstall skipifsilent runasoriginaluser
Filename: "{code:GetObsExe}"; WorkingDir: "{code:GetObsDir}"; Description: "{cm:LaunchObs}"; Components: streaming; Flags: nowait postinstall skipifsilent runasoriginaluser; Check: ObsExeExists
Filename: "ms-settings:network-status"; Description: "{cm:OpenNetSettings}"; Flags: shellexec nowait postinstall skipifsilent unchecked; Check: IsNetworkPublic

[UninstallRun]
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio TCP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwTcp"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio UDP"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwUdp"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio Sender"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwSender"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""PulseLune Studio OBS"""; Flags: runhidden waituntilterminated; RunOnceId: "DelFwObs"

[Code]
var
  RolePage: TWizardPage;
  BtnGaming, BtnStream, BtnBoth: TNewButton;
  AdvCheck: TNewCheckBox;
  ObsInfoLabel: TNewStaticText;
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
  TmpFile := ExpandConstant('{tmp}\pl_net.txt');
  Cmd := '-NoProfile -NonInteractive -WindowStyle Hidden -Command "' +
    '$p = (Get-NetConnectionProfile | Where-Object {$_.IPv4Connectivity -eq ''Internet'' -or $_.NetworkCategory -ne $null} | Select-Object -First 1).NetworkCategory; ' +
    '$ip = (Get-NetIPAddress -AddressFamily IPv4 | Where-Object {$_.IPAddress -notlike ''127.*'' -and $_.IPAddress -notlike ''169.254.*'' -and $_.InterfaceAlias -notmatch ''vEthernet|Loopback|VirtualBox|VMware|Tailscale|ZeroTier''} | Select-Object -First 1).IPAddress; ' +
    'Set-Content -Path ''' + TmpFile + ''' -Value @($p, $ip)"';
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

procedure RoleBtnClick(Sender: TObject);
begin
  if Sender = BtnGaming then ApplyRole('gaming')
  else if Sender = BtnStream then ApplyRole('streaming')
  else ApplyRole('both');
  WizardForm.NextButton.OnClick(WizardForm.NextButton);
end;

procedure InitializeWizard;
var
  Y: Integer;
  W: Integer;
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

  RolePage := CreateCustomPage(wpWelcome, CustomMessage('RolePageTitle'), CustomMessage('RolePageSub'));
  W := RolePage.SurfaceWidth;
  Y := ScaleY(4);

  BtnGaming := TNewButton.Create(RolePage);
  BtnGaming.Parent := RolePage.Surface;
  BtnGaming.Style := bsCommandLink;
  BtnGaming.Left := 0;
  BtnGaming.Top := Y;
  BtnGaming.Width := W;
  BtnGaming.Height := ScaleY(66);
  BtnGaming.Font.Size := 10;
  if not CachedObsFound then
    BtnGaming.Caption := CustomMessage('RoleGamingTitle') + '  ' + CustomMessage('Recommended')
  else
    BtnGaming.Caption := CustomMessage('RoleGamingTitle');
  BtnGaming.CommandLinkHint := CustomMessage('RoleGamingHint');
  BtnGaming.OnClick := @RoleBtnClick;
  Y := Y + BtnGaming.Height + ScaleY(8);

  BtnStream := TNewButton.Create(RolePage);
  BtnStream.Parent := RolePage.Surface;
  BtnStream.Style := bsCommandLink;
  BtnStream.Left := 0;
  BtnStream.Top := Y;
  BtnStream.Width := W;
  BtnStream.Height := ScaleY(66);
  BtnStream.Font.Size := 10;
  if CachedObsFound then
    BtnStream.Caption := CustomMessage('RoleStreamTitle') + '  ' + CustomMessage('Recommended')
  else
    BtnStream.Caption := CustomMessage('RoleStreamTitle');
  BtnStream.CommandLinkHint := CustomMessage('RoleStreamHint');
  BtnStream.OnClick := @RoleBtnClick;
  Y := Y + BtnStream.Height + ScaleY(8);

  BtnBoth := TNewButton.Create(RolePage);
  BtnBoth.Parent := RolePage.Surface;
  BtnBoth.Style := bsCommandLink;
  BtnBoth.Left := 0;
  BtnBoth.Top := Y;
  BtnBoth.Width := W;
  BtnBoth.Height := ScaleY(62);
  BtnBoth.Font.Size := 10;
  BtnBoth.Caption := CustomMessage('RoleBothTitle');
  BtnBoth.CommandLinkHint := CustomMessage('RoleBothHint');
  BtnBoth.OnClick := @RoleBtnClick;
  Y := Y + BtnBoth.Height + ScaleY(12);

  ObsInfoLabel := TNewStaticText.Create(RolePage);
  ObsInfoLabel.Parent := RolePage.Surface;
  ObsInfoLabel.Left := 0;
  ObsInfoLabel.Top := Y;
  ObsInfoLabel.Width := W;
  ObsInfoLabel.WordWrap := True;
  if CachedObsFound then
    ObsInfoLabel.Caption := CustomMessage('ObsFound') + ' ' + CachedObsExe
  else
    ObsInfoLabel.Caption := CustomMessage('ObsMissing');
  Y := Y + ScaleY(28);

  AdvCheck := TNewCheckBox.Create(RolePage);
  AdvCheck.Parent := RolePage.Surface;
  AdvCheck.Left := 0;
  AdvCheck.Top := Y;
  AdvCheck.Width := W;
  AdvCheck.Caption := CustomMessage('AdvancedCheck');
  AdvCheck.Checked := False;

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
  if (CurPageID = RolePage.ID) and (not AdvCheck.Checked) then
    ApplyRole(SelectedRole);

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
  RoleTxt, PortsTxt, NetTxt, ObsTxt: string;
begin
  QueryNetworkOnce;
  if WizardIsComponentSelected('gaming') and WizardIsComponentSelected('streaming') then
  begin
    RoleTxt := CustomMessage('TypeBoth');
    PortsTxt := 'TCP 48280, 48286 | UDP 48300-48304, 48309 + app/OBS UDP video';
  end
  else if WizardIsComponentSelected('streaming') then
  begin
    RoleTxt := CustomMessage('TypeStreaming');
    PortsTxt := 'TCP 48286 | UDP 48300-48302, 48304, 48309 + obs64.exe UDP video';
  end
  else
  begin
    RoleTxt := CustomMessage('TypeGaming');
    PortsTxt := 'TCP 48280 | UDP 48303, 48309 + PulseLune-Sender.exe UDP control';
  end;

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
    CustomMessage('ReadyObs') + ':' + NewLine + Space + ObsTxt + NewLine + NewLine +
    CustomMessage('ReadyPorts') + ':' + NewLine + Space + PortsTxt + NewLine + NewLine +
    CustomMessage('ReadyNet') + ':' + NewLine + Space + NetTxt + NewLine;

  if WizardIsComponentSelected('streaming') then
    Result := Result + NewLine + 'OBS Plugin:' + NewLine + Space + ExpandConstant('{commonappdata}\obs-studio\plugins\pulselune-obs\pulselune-obs.dll') + NewLine;
  if WizardIsComponentSelected('gaming') and (MemoDirInfo <> '') then
    Result := Result + NewLine + MemoDirInfo + NewLine;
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
    NextStepsPage.MsgLabel.Caption := Body;
  end;
end;
