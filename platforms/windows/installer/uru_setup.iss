; ==============================================================================
; URU Archiving Suite - Windows Modern Single-File Installer
; Project Architect: Saleesh (https://github.com/saleesh4u)
; Target Platform: Windows 10 / Windows 11 (64-bit Native)
; Compiler: Inno Setup 6 / Inno Setup 7
; ==============================================================================

#define AppName "URU - Universal aRchiving Utility"
#define ShortAppName "URU"
#define AppVersion "0.3.0"
#define AppPublisher "Saleesh"
#define AppURL "https://github.com/saleesh4u"
#define AppSponsorURL "https://github.com/sponsors/saleesh4u"
#define AppExeName "UruApp.exe"
#define CliExeName "uru.exe"
#define SourceDir "..\..\..\release_windows"

[Setup]
AppId={{8B5C9E1A-9321-4F44-B52A-3D90DF812C44}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppSponsorURL}
AppUpdatesURL={#AppURL}/releases
DefaultDirName={autopf}\URU
DefaultGroupName={#ShortAppName}
AllowNoIcons=yes
OutputDir=..\..\..\dist_installer
OutputBaseFilename=UruSetup-v{#AppVersion}-win64
SetupIconFile={#SourceDir}\uru.ico
UninstallDisplayIcon={app}\uru.ico
Compression=lzma2/ultra64
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
ArchitecturesAllowed=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
WizardStyle=modern
WizardResizable=no
DisableWelcomePage=no
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#AppVersion}.0
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName} Setup
VersionInfoCopyright=Copyright (C) 2026 {#AppPublisher}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Types]
Name: "full"; Description: "Full Installation (All tools, documentation & PDK)"
Name: "standard"; Description: "Standard Installation (GUI, CLI & Runtime)"
Name: "custom"; Description: "Custom Installation"; Flags: iscustom

[Components]
Name: "core"; Description: "URU Desktop GUI & Core Archiving Engine"; Types: full standard custom; Flags: fixed
Name: "cli"; Description: "URU Command-Line Interface (uru.exe)"; Types: full standard custom
Name: "docs"; Description: "Offline Documentation & Knowledge Center"; Types: full standard custom
Name: "pdk"; Description: "Plugin Development Kit (PDK Headers, Rust/C Examples & Templates)"; Types: full
Name: "plugins"; Description: "Optional Acceleration Packs & Plugins"; Types: full custom
Name: "plugins\audio"; Description: "Audio PCM Filter Capability Pack (uru_audio_pcm.dll)"; Types: full custom

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "Shortcuts:"; Components: core
Name: "startmenu"; Description: "Create Start Menu program group"; GroupDescription: "Shortcuts:"; Components: core
Name: "shellext"; Description: "Integrate with Windows Explorer right-click context menu (UruShellExt.dll)"; GroupDescription: "Windows Integration:"; Components: core
Name: "addtopath"; Description: "Add URU CLI to User PATH (allows typing 'uru' in any PowerShell or Command Prompt)"; GroupDescription: "Windows Integration:"; Components: cli
Name: "assoc_zur"; Description: "Associate .zur (Next-Gen ZUR Archive)"; GroupDescription: "File Associations:"; Components: core
Name: "assoc_zip"; Description: "Associate .zip (Universal Standard Zip Archive)"; GroupDescription: "File Associations:"; Components: core
Name: "assoc_tar"; Description: "Associate .tar, .tar.zst, .tar.gz (POSIX Tarballs)"; GroupDescription: "File Associations:"; Components: core
Name: "monthlyupdates"; Description: "Check online for updates once a month [Recommended]"; GroupDescription: "Maintenance:"

[Files]
; Core Windows Desktop Executable & Dependencies
Source: "{#SourceDir}\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\{#CliExeName}"; DestDir: "{app}"; Flags: ignoreversion; Components: cli
Source: "{#SourceDir}\uru.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\uru-sfx.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\UruShellExt.dll"; DestDir: "{app}"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "{#SourceDir}\uru.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\zur.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\D3DCompiler_47_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\PenImc_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\PresentationNative_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\vcruntime140_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\wpfgfx_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion

; Language Localization Packs
Source: "{#SourceDir}\Languages\*"; DestDir: "{app}\languages"; Flags: ignoreversion recursesubdirs createallsubdirs

; Documentation
Source: "{#SourceDir}\docs\*"; DestDir: "{app}\docs"; Flags: ignoreversion recursesubdirs createallsubdirs; Components: docs

; Plugin Development Kit (PDK)
Source: "{#SourceDir}\pdk\*"; DestDir: "{app}\pdk"; Flags: ignoreversion recursesubdirs createallsubdirs; Components: pdk

; Optional Plugins / Capability Packs
Source: "{#SourceDir}\plugins\*"; DestDir: "{app}\plugins"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist; Components: plugins

; Shell scripts and associations reference
Source: "{#SourceDir}\install.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\register_shell.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\register_shell.reg"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\unregister_shell.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\clean_uru_residues.bat"; DestDir: "{app}"; Flags: ignoreversion

[UninstallDelete]
Type: files; Name: "{app}\UruShellExt.dll"
Type: files; Name: "{app}\*.dll"
Type: files; Name: "{app}\*.exe"
Type: files; Name: "{app}\*.ico"
Type: files; Name: "{app}\*.bat"
Type: files; Name: "{app}\*.reg"
Type: files; Name: "{app}\*.json"
Type: files; Name: "{app}\*.txt"
Type: files; Name: "{app}\*.dat"
Type: files; Name: "{app}\*.log"
Type: filesandordirs; Name: "{app}\languages"
Type: filesandordirs; Name: "{app}\Languages"
Type: filesandordirs; Name: "{app}\docs"
Type: filesandordirs; Name: "{app}\pdk"
Type: filesandordirs; Name: "{app}\plugins"
Type: dirifempty; Name: "{app}"

[Icons]
Name: "{autoprograms}\{#ShortAppName}\{#AppName}"; Filename: "{app}\{#AppExeName}"; IconFilename: "{app}\uru.ico"; Tasks: startmenu; Check: Not IsPortableMode
Name: "{autoprograms}\{#ShortAppName}\URU Command Line (CLI)"; Filename: "{cmd}"; Parameters: "/k ""{app}\{#CliExeName}"" --help"; IconFilename: "{app}\uru.ico"; Tasks: startmenu; Components: cli; Check: Not IsPortableMode
Name: "{autoprograms}\{#ShortAppName}\Uninstall {#ShortAppName}"; Filename: "{uninstallexe}"; Tasks: startmenu; Check: Not IsPortableMode
Name: "{autodesktop}\{#ShortAppName}"; Filename: "{app}\{#AppExeName}"; IconFilename: "{app}\uru.ico"; Tasks: desktopicon; Check: Not IsPortableMode

[Run]
; unchecked by default so the installer closes without automatically launching unless the user explicitly checks the box
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent unchecked

; ==============================================================================
; PASCAL SCRIPT: SCANNING, UPGRADE VS CLEAN, DEFAULTS VS ADVANCED, BILLBOARD & SPONSOR
; ==============================================================================
[Code]

// Win32 API Imports
function SendMessageTimeout(hWnd: HWND; Msg: Cardinal; wParam: Cardinal; lParam: String; fuFlags: Cardinal; uTimeout: Cardinal; var lpdwResult: Cardinal): LongInt;
external 'SendMessageTimeoutW@user32.dll stdcall';

procedure SHChangeNotify(wEventId: LongInt; uFlags: Cardinal; dwItem1, dwItem2: Cardinal);
external 'SHChangeNotify@shell32.dll stdcall';

function GetTickCount: DWORD;
external 'GetTickCount@kernel32.dll stdcall';

const
  WM_SETTINGCHANGE = $001A;
  SMTO_ABORTIFHUNG = $0002;
  SHCNE_ASSOCCHANGED = $08000000;
  SHCNF_IDLIST = $0000;

var
  // Existing Installation Scan Variables
  ExistingInstallFound: Boolean;
  ExistingInstallPath: string;
  ExistingVersion: string;
  ExistingUninstallExe: string;

  // Existing Install Dialog Page
  ExistingInstallPage: TWizardPage;
  RbUpgrade: TNewRadioButton;
  RbCleanInstall: TNewRadioButton;
  PnlExistingInfo: TPanel;
  LblExistingInfo: TLabel;
  LblUpgradeDesc: TNewStaticText;
  LblCleanDesc: TNewStaticText;

  // Setup Mode Choice Page (Defaults vs Advanced)
  ModePage: TWizardPage;
  RbDefaults: TNewRadioButton;
  RbAdvanced: TNewRadioButton;
  LblDefaultsDesc: TNewStaticText;
  LblAdvancedDesc: TNewStaticText;

  // Advanced Type Choice Page (Standard System vs Portable)
  AdvTypePage: TWizardPage;
  RbAdvStandard: TNewRadioButton;
  RbAdvPortable: TNewRadioButton;
  LblAdvStandardDesc: TNewStaticText;
  LblAdvPortableDesc: TNewStaticText;

  // Interactive Feature Showcase on Welcome Page
  BbPanel: TPanel;
  BbTitleLabel: TLabel;
  BbDescLabel: TNewStaticText;
  BbCounterLabel: TLabel;
  BbPrevBtn: TNewButton;
  BbNextBtn: TNewButton;
  CurrentSlideIndex: Integer;
  LastSlideTick: DWORD;

  // Finished Sponsor Box
  FinishedSponsorPanel: TPanel;
  BtnSponsorDonate: TNewButton;

function IsPortableMode: Boolean;
begin
  Result := (RbAdvanced <> nil) and RbAdvanced.Checked and (RbAdvPortable <> nil) and RbAdvPortable.Checked;
end;

function IsDefaultsMode: Boolean;
begin
  Result := (RbDefaults <> nil) and RbDefaults.Checked;
end;

function BoolToJson(B: Boolean): string;
begin
  if B then
    Result := 'true'
  else
    Result := 'false';
end;

// ==============================================================================
// SCAN SYSTEM FOR EXISTING INSTALLATIONS
// ==============================================================================
function ScanForExistingInstallation: Boolean;
var
  AppKey: string;
  Val: string;
  CandidatePath: string;
begin
  Result := False;
  ExistingInstallFound := False;
  ExistingInstallPath := '';
  ExistingVersion := 'Unknown';
  ExistingUninstallExe := '';

  AppKey := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{8B5C9E1A-9321-4F44-B52A-3D90DF812C44}_is1';

  // 1. Check HKCU Inno Uninstall registry
  if RegQueryStringValue(HKEY_CURRENT_USER, AppKey, 'InstallLocation', Val) and (Val <> '') and DirExists(Val) and FileExists(Val + '\{#AppExeName}') then
  begin
    ExistingInstallPath := Val;
    Result := True;
  end
  else if RegQueryStringValue(HKEY_CURRENT_USER, AppKey, 'Inno Setup: App Path', Val) and (Val <> '') and DirExists(Val) and FileExists(Val + '\{#AppExeName}') then
  begin
    ExistingInstallPath := Val;
    Result := True;
  end;

  // 2. Check HKLM Inno Uninstall registry
  if not Result then
  begin
    if RegQueryStringValue(HKEY_LOCAL_MACHINE, AppKey, 'InstallLocation', Val) and (Val <> '') and DirExists(Val) and FileExists(Val + '\{#AppExeName}') then
    begin
      ExistingInstallPath := Val;
      Result := True;
    end
    else if RegQueryStringValue(HKEY_LOCAL_MACHINE, AppKey, 'Inno Setup: App Path', Val) and (Val <> '') and DirExists(Val) and FileExists(Val + '\{#AppExeName}') then
    begin
      ExistingInstallPath := Val;
      Result := True;
    end;
  end;

  // 3. Check well-known default locations
  if not Result then
  begin
    CandidatePath := ExpandConstant('{autopf}\URU');
    if FileExists(CandidatePath + '\{#AppExeName}') then
    begin
      ExistingInstallPath := CandidatePath;
      Result := True;
    end;
  end;

  if not Result then
  begin
    CandidatePath := 'C:\URU';
    if FileExists(CandidatePath + '\{#AppExeName}') then
    begin
      ExistingInstallPath := CandidatePath;
      Result := True;
    end;
  end;

  // 4. Retrieve version and uninstaller path if found
  if Result then
  begin
    ExistingInstallFound := True;
    if RegQueryStringValue(HKEY_CURRENT_USER, AppKey, 'DisplayVersion', Val) and (Val <> '') then
      ExistingVersion := Val
    else if RegQueryStringValue(HKEY_LOCAL_MACHINE, AppKey, 'DisplayVersion', Val) and (Val <> '') then
      ExistingVersion := Val
    else
      ExistingVersion := 'v0.1.0 - v0.3.0';

    if RegQueryStringValue(HKEY_CURRENT_USER, AppKey, 'QuietUninstallString', Val) and (Val <> '') then
      ExistingUninstallExe := RemoveQuotes(Val)
    else if RegQueryStringValue(HKEY_CURRENT_USER, AppKey, 'UninstallString', Val) and (Val <> '') then
      ExistingUninstallExe := RemoveQuotes(Val)
    else if FileExists(ExistingInstallPath + '\unins000.exe') then
      ExistingUninstallExe := ExistingInstallPath + '\unins000.exe';
  end;
end;

// ==============================================================================
// BILLBOARD FEATURE SLIDESHOW DEFINITION
// ==============================================================================
procedure UpdateBillboardSlide(Index: Integer);
begin
  if BbCounterLabel <> nil then
    BbCounterLabel.Caption := Format('Feature %d of 9', [Index + 1]);

  case Index of
    0:
      begin
        BbTitleLabel.Caption := '🚀  ZUR High-Efficiency Container';
        BbDescLabel.Caption := 'Content-defined chunking (FastCDC), stream deduplication, and BLAKE3 multi-hash integrity verification.';
      end;
    1:
      begin
        BbTitleLabel.Caption := '⚡  Hardware Vector (SIMD) Acceleration';
        BbDescLabel.Caption := 'Automatically probes AVX-512, AVX2, and AES-NI hardware vector extensions for gigabyte-per-second throughput.';
      end;
    2:
      begin
        BbTitleLabel.Caption := '🔍  Live In-Archive Quick-Look Previews';
        BbDescLabel.Caption := 'Instant image rendering, document/code viewing, and PRONOM format identification directly from archive streams without extracting.';
      end;
    3:
      begin
        BbTitleLabel.Caption := '💿  Native Windows Virtual Drive Mount (WinFsp)';
        BbDescLabel.Caption := 'Mount any .ZUR, .ZIP, or .TAR archive as a user-mode Windows drive letter (Z:) with zero disk footprint.';
      end;
    4:
      begin
        BbTitleLabel.Caption := '📊  Semantic Archive Diff & Delta Chains';
        BbDescLabel.Caption := 'Content-aware archive comparison showing similarity percentages, net byte deltas, and file format migration tracking.';
      end;
    5:
      begin
        BbTitleLabel.Caption := '🧠  Dynamic System RAM Governor';
        BbDescLabel.Caption := 'Continuously monitors available system RAM and throttles threads to prevent PC freezing and Out-Of-Memory thrashing.';
      end;
    6:
      begin
        BbTitleLabel.Caption := '🛡️  Zero-Trust Security & Quarantine';
        BbDescLabel.Caption := 'Built-in path sanitization prevents zip-slip exploits and cloaked executable masquerade attacks.';
      end;
    7:
      begin
        BbTitleLabel.Caption := '🔌  Modular Plugin Architecture';
        BbDescLabel.Caption := 'Load external capability packages (.npack) for hardware acceleration, CUDA offloading, and domain transforms.';
      end;
    8:
      begin
        BbTitleLabel.Caption := '⌨️  High-Performance Systems CLI';
        BbDescLabel.Caption := 'Run ''uru'' from Terminal, Command Prompt, or PowerShell for batch automation, diff comparisons, and forensic audits.';
      end;
  end;

  if BbDescLabel <> nil then
    BbDescLabel.AdjustHeight;
end;

procedure OnPrevSlideClick(Sender: TObject);
begin
  CurrentSlideIndex := (CurrentSlideIndex + 8) mod 9;
  UpdateBillboardSlide(CurrentSlideIndex);
end;

procedure OnNextSlideClick(Sender: TObject);
begin
  CurrentSlideIndex := (CurrentSlideIndex + 1) mod 9;
  UpdateBillboardSlide(CurrentSlideIndex);
end;

// ==============================================================================
// DONATION / SPONSOR BUTTON HANDLER
// ==============================================================================
procedure OnSponsorButtonClick(Sender: TObject);
var
  ErrorCode: Integer;
begin
  ShellExec('open', '{#AppSponsorURL}', '', '', SW_SHOWNORMAL, ewNoWait, ErrorCode);
end;

// ==============================================================================
// WIZARD INITIALIZATION
// ==============================================================================
procedure InitializeWizard;
var
  SponsorLabel: TNewStaticText;
  SponsorTitle: TLabel;
  PageWidth: Integer;
begin
  PageWidth := ScaleX(430);

  // A. SCAN SYSTEM FOR EXISTING INSTALLATIONS
  ScanForExistingInstallation;

  // B. CREATE EXISTING INSTALLATION DETECTED PAGE
  ExistingInstallPage := CreateCustomPage(wpWelcome, 'Existing Installation Detected', 'Choose how to handle the existing copy of URU on this system');

  PnlExistingInfo := TPanel.Create(ExistingInstallPage);
  PnlExistingInfo.Parent := ExistingInstallPage.Surface;
  PnlExistingInfo.Left := ScaleX(8);
  PnlExistingInfo.Top := ScaleY(4);
  PnlExistingInfo.Width := PageWidth + ScaleX(10);
  PnlExistingInfo.Height := ScaleY(54);
  PnlExistingInfo.BevelKind := bkFlat;
  PnlExistingInfo.BevelOuter := bvNone;
  PnlExistingInfo.ParentBackground := False;

  LblExistingInfo := TLabel.Create(PnlExistingInfo);
  LblExistingInfo.Parent := PnlExistingInfo;
  LblExistingInfo.Left := ScaleX(12);
  LblExistingInfo.Top := ScaleY(8);
  LblExistingInfo.Width := PageWidth - ScaleX(14);
  LblExistingInfo.Height := ScaleY(40);
  LblExistingInfo.StyleElements := LblExistingInfo.StyleElements - [seFont];

  if IsDarkInstallMode then
  begin
    PnlExistingInfo.Color := StrToColor('#1E293B');
    LblExistingInfo.Font.Color := StrToColor('#F1F5F9');
  end
  else
  begin
    PnlExistingInfo.Color := StrToColor('#F1F5F9');
    LblExistingInfo.Font.Color := StrToColor('#0F172A');
  end;

  LblExistingInfo.Caption :=
    'Previous URU installation detected:' + #13#10 +
    '📁 Path: ' + ExistingInstallPath + #13#10 +
    '🏷️ Version: ' + ExistingVersion;

  RbUpgrade := TNewRadioButton.Create(ExistingInstallPage);
  RbUpgrade.Parent := ExistingInstallPage.Surface;
  RbUpgrade.Left := ScaleX(8);
  RbUpgrade.Top := ScaleY(68);
  RbUpgrade.Width := ScaleX(420);
  RbUpgrade.Height := ScaleY(22);
  RbUpgrade.Font.Style := [fsBold];
  RbUpgrade.Font.Size := 9;
  RbUpgrade.Caption := '🔄 Upgrade / In-Place Update (Recommended)';
  RbUpgrade.Checked := True;

  LblUpgradeDesc := TNewStaticText.Create(ExistingInstallPage);
  LblUpgradeDesc.AutoSize := False;
  LblUpgradeDesc.Left := ScaleX(28);
  LblUpgradeDesc.Top := ScaleY(92);
  LblUpgradeDesc.Width := ScaleX(395);
  LblUpgradeDesc.WordWrap := True;
  LblUpgradeDesc.Caption :=
    'Updates all core executables and libraries to v{#AppVersion}. Your personal configuration and settings are preserved.';
  LblUpgradeDesc.Parent := ExistingInstallPage.Surface;
  LblUpgradeDesc.AdjustHeight;

  RbCleanInstall := TNewRadioButton.Create(ExistingInstallPage);
  RbCleanInstall.Parent := ExistingInstallPage.Surface;
  RbCleanInstall.Left := ScaleX(8);
  RbCleanInstall.Top := ScaleY(134);
  RbCleanInstall.Width := ScaleX(420);
  RbCleanInstall.Height := ScaleY(22);
  RbCleanInstall.Font.Style := [fsBold];
  RbCleanInstall.Font.Size := 9;
  RbCleanInstall.Caption := '🧹 Clean Installation';

  LblCleanDesc := TNewStaticText.Create(ExistingInstallPage);
  LblCleanDesc.AutoSize := False;
  LblCleanDesc.Left := ScaleX(28);
  LblCleanDesc.Top := ScaleY(158);
  LblCleanDesc.Width := ScaleX(395);
  LblCleanDesc.WordWrap := True;
  LblCleanDesc.Caption :=
    'Completely unregisters and cleans out the previous installation before installing a fresh, pristine copy of URU.';
  LblCleanDesc.Parent := ExistingInstallPage.Surface;
  LblCleanDesc.AdjustHeight;

  // C. CREATE MODE SELECTION PAGE (Defaults vs Advanced)
  ModePage := CreateCustomPage(ExistingInstallPage.ID, 'Installation Mode', 'Choose how you would like to install URU - Universal aRchiving Utility');

  RbDefaults := TNewRadioButton.Create(ModePage);
  RbDefaults.Parent := ModePage.Surface;
  RbDefaults.Left := ScaleX(8);
  RbDefaults.Top := ScaleY(14);
  RbDefaults.Width := ScaleX(420);
  RbDefaults.Height := ScaleY(22);
  RbDefaults.Font.Style := [fsBold];
  RbDefaults.Font.Size := 10;
  RbDefaults.Caption := 'Default Settings (Recommended)';
  RbDefaults.Checked := True;

  LblDefaultsDesc := TNewStaticText.Create(ModePage);
  LblDefaultsDesc.AutoSize := False;
  LblDefaultsDesc.Left := ScaleX(28);
  LblDefaultsDesc.Top := ScaleY(40);
  LblDefaultsDesc.Width := ScaleX(395);
  LblDefaultsDesc.WordWrap := True;
  LblDefaultsDesc.Caption :=
    'Fast, recommended setup with complete Windows integration. Installs Desktop GUI, CLI in PATH, Explorer context menus, and archive file associations (.zur, .zip, .tar).';
  LblDefaultsDesc.Parent := ModePage.Surface;
  LblDefaultsDesc.AdjustHeight;

  RbAdvanced := TNewRadioButton.Create(ModePage);
  RbAdvanced.Parent := ModePage.Surface;
  RbAdvanced.Left := ScaleX(8);
  RbAdvanced.Top := ScaleY(96);
  RbAdvanced.Width := ScaleX(420);
  RbAdvanced.Height := ScaleY(22);
  RbAdvanced.Font.Style := [fsBold];
  RbAdvanced.Font.Size := 10;
  RbAdvanced.Caption := 'Advanced Installation';

  LblAdvancedDesc := TNewStaticText.Create(ModePage);
  LblAdvancedDesc.AutoSize := False;
  LblAdvancedDesc.Left := ScaleX(28);
  LblAdvancedDesc.Top := ScaleY(122);
  LblAdvancedDesc.Width := ScaleX(395);
  LblAdvancedDesc.WordWrap := True;
  LblAdvancedDesc.Caption :=
    'Full granular control: Choose between System Installation and Portable Installation, select target folder, shortcuts, and integrations.';
  LblAdvancedDesc.Parent := ModePage.Surface;
  LblAdvancedDesc.AdjustHeight;

  // D. CREATE ADVANCED TYPE PAGE (System vs Portable)
  AdvTypePage := CreateCustomPage(ModePage.ID, 'Advanced Setup Type', 'Select the target deployment architecture');

  RbAdvStandard := TNewRadioButton.Create(AdvTypePage);
  RbAdvStandard.Parent := AdvTypePage.Surface;
  RbAdvStandard.Left := ScaleX(8);
  RbAdvStandard.Top := ScaleY(14);
  RbAdvStandard.Width := ScaleX(420);
  RbAdvStandard.Height := ScaleY(22);
  RbAdvStandard.Font.Style := [fsBold];
  RbAdvStandard.Font.Size := 10;
  RbAdvStandard.Caption := 'System Installation';
  RbAdvStandard.Checked := True;

  LblAdvStandardDesc := TNewStaticText.Create(AdvTypePage);
  LblAdvStandardDesc.AutoSize := False;
  LblAdvStandardDesc.Left := ScaleX(28);
  LblAdvStandardDesc.Top := ScaleY(40);
  LblAdvStandardDesc.Width := ScaleX(395);
  LblAdvStandardDesc.WordWrap := True;
  LblAdvStandardDesc.Caption :=
    'Installs into your system directory, registers an uninstaller in Windows Apps & Features, and enables Explorer right-click integration and shortcuts.';
  LblAdvStandardDesc.Parent := AdvTypePage.Surface;
  LblAdvStandardDesc.AdjustHeight;

  RbAdvPortable := TNewRadioButton.Create(AdvTypePage);
  RbAdvPortable.Parent := AdvTypePage.Surface;
  RbAdvPortable.Left := ScaleX(8);
  RbAdvPortable.Top := ScaleY(96);
  RbAdvPortable.Width := ScaleX(420);
  RbAdvPortable.Height := ScaleY(22);
  RbAdvPortable.Font.Style := [fsBold];
  RbAdvPortable.Font.Size := 10;
  RbAdvPortable.Caption := 'Portable Installation';

  LblAdvPortableDesc := TNewStaticText.Create(AdvTypePage);
  LblAdvPortableDesc.AutoSize := False;
  LblAdvPortableDesc.Left := ScaleX(28);
  LblAdvPortableDesc.Top := ScaleY(122);
  LblAdvPortableDesc.Width := ScaleX(395);
  LblAdvPortableDesc.WordWrap := True;
  LblAdvPortableDesc.Caption :=
    'Extracts a clean, self-contained portable folder (ideal for USB flash drives or external SSDs). Skips all registry modifications, shortcuts, and shell extensions.';
  LblAdvPortableDesc.Parent := AdvTypePage.Surface;
  LblAdvPortableDesc.AdjustHeight;

  // E. CREATE INTERACTIVE FEATURE SHOWCASE (On Initial Welcome Screen)
  WizardForm.WelcomeLabel2.AutoSize := False;
  WizardForm.WelcomeLabel2.WordWrap := True;
  WizardForm.WelcomeLabel2.Left := WizardForm.WelcomeLabel1.Left;
  WizardForm.WelcomeLabel2.Width := WizardForm.WelcomePage.Width - WizardForm.WelcomeLabel2.Left - ScaleX(16);
  WizardForm.WelcomeLabel2.Top := ScaleY(86);
  WizardForm.WelcomeLabel2.Height := ScaleY(44);
  WizardForm.WelcomeLabel2.Caption :=
    'This will install URU - Universal aRchiving Utility {#AppVersion} on your computer.' + #13#10 +
    'Click Next to continue, or Cancel to exit Setup.';

  BbPanel := TPanel.Create(WizardForm.WelcomePage);
  BbPanel.Parent := WizardForm.WelcomePage;
  BbPanel.Left := WizardForm.WelcomeLabel2.Left;
  BbPanel.Top := WizardForm.WelcomeLabel2.Top + WizardForm.WelcomeLabel2.Height + ScaleY(8);
  BbPanel.Width := WizardForm.WelcomeLabel2.Width;
  BbPanel.Height := ScaleY(138);
  BbPanel.BevelKind := bkFlat;
  BbPanel.BevelOuter := bvNone;
  BbPanel.ParentBackground := False;

  BbTitleLabel := TLabel.Create(BbPanel);
  BbTitleLabel.Parent := BbPanel;
  BbTitleLabel.Left := ScaleX(14);
  BbTitleLabel.Top := ScaleY(10);
  BbTitleLabel.Width := BbPanel.Width - ScaleX(100);
  BbTitleLabel.Font.Style := [fsBold];
  BbTitleLabel.Font.Size := 9;
  BbTitleLabel.StyleElements := BbTitleLabel.StyleElements - [seFont];

  BbCounterLabel := TLabel.Create(BbPanel);
  BbCounterLabel.Parent := BbPanel;
  BbCounterLabel.Left := BbPanel.Width - ScaleX(85);
  BbCounterLabel.Top := ScaleY(11);
  BbCounterLabel.Width := ScaleX(72);
  BbCounterLabel.Alignment := taRightJustify;
  BbCounterLabel.Font.Size := 8;
  BbCounterLabel.Font.Style := [fsBold];
  BbCounterLabel.StyleElements := BbCounterLabel.StyleElements - [seFont];

  BbDescLabel := TNewStaticText.Create(BbPanel);
  BbDescLabel.AutoSize := False;
  BbDescLabel.Left := ScaleX(14);
  BbDescLabel.Top := ScaleY(34);
  BbDescLabel.Width := BbPanel.Width - ScaleX(28);
  BbDescLabel.WordWrap := True;
  BbDescLabel.Font.Size := 9;
  BbDescLabel.StyleElements := BbDescLabel.StyleElements - [seFont];
  BbDescLabel.Parent := BbPanel;

  if IsDarkInstallMode then
  begin
    BbPanel.Color := StrToColor('#1E293B');
    BbTitleLabel.Font.Color := StrToColor('#F8FAFC');
    BbDescLabel.Font.Color := StrToColor('#CBD5E1');
    BbCounterLabel.Font.Color := StrToColor('#38BDF8');
  end
  else
  begin
    BbPanel.Color := StrToColor('#F1F5F9');
    BbTitleLabel.Font.Color := StrToColor('#0F172A');
    BbDescLabel.Font.Color := StrToColor('#1E293B');
    BbCounterLabel.Font.Color := StrToColor('#0284C7');
  end;

  BbPrevBtn := TNewButton.Create(BbPanel);
  BbPrevBtn.Parent := BbPanel;
  BbPrevBtn.Left := ScaleX(14);
  BbPrevBtn.Top := ScaleY(104);
  BbPrevBtn.Width := ScaleX(70);
  BbPrevBtn.Height := ScaleY(24);
  BbPrevBtn.Caption := '◀ Prev';
  BbPrevBtn.OnClick := @OnPrevSlideClick;

  BbNextBtn := TNewButton.Create(BbPanel);
  BbNextBtn.Parent := BbPanel;
  BbNextBtn.Left := ScaleX(90);
  BbNextBtn.Top := ScaleY(104);
  BbNextBtn.Width := ScaleX(70);
  BbNextBtn.Height := ScaleY(24);
  BbNextBtn.Caption := 'Next ▶';
  BbNextBtn.OnClick := @OnNextSlideClick;

  CurrentSlideIndex := 0;
  UpdateBillboardSlide(0);

  // F. CREATE FINISHED SPONSOR CALLOUT CARD (On Finished Page)
  WizardForm.FinishedLabel.AutoSize := False;
  WizardForm.FinishedLabel.WordWrap := True;
  WizardForm.FinishedLabel.Left := WizardForm.FinishedHeadingLabel.Left;
  WizardForm.FinishedLabel.Width := WizardForm.FinishedPage.Width - WizardForm.FinishedHeadingLabel.Left - ScaleX(16);
  WizardForm.FinishedLabel.Top := ScaleY(86);
  WizardForm.FinishedLabel.Height := ScaleY(44);
  WizardForm.FinishedLabel.Caption :=
    'Setup has finished installing URU on your computer.' + #13#10 +
    'Click Finish to complete installation.';

  FinishedSponsorPanel := TPanel.Create(WizardForm.FinishedPage);
  FinishedSponsorPanel.Parent := WizardForm.FinishedPage;
  FinishedSponsorPanel.ParentBackground := False;
  FinishedSponsorPanel.BevelKind := bkFlat;
  FinishedSponsorPanel.BevelOuter := bvNone;
  FinishedSponsorPanel.Left := WizardForm.FinishedHeadingLabel.Left;
  FinishedSponsorPanel.Top := WizardForm.FinishedLabel.Top + WizardForm.FinishedLabel.Height + ScaleY(8);
  FinishedSponsorPanel.Width := WizardForm.FinishedLabel.Width;
  FinishedSponsorPanel.Height := ScaleY(104);

  SponsorTitle := TLabel.Create(FinishedSponsorPanel);
  SponsorTitle.Parent := FinishedSponsorPanel;
  SponsorTitle.StyleElements := SponsorTitle.StyleElements - [seFont];
  SponsorTitle.Left := ScaleX(12);
  SponsorTitle.Top := ScaleY(8);
  SponsorTitle.Width := FinishedSponsorPanel.Width - ScaleX(24);
  SponsorTitle.Font.Style := [fsBold];
  SponsorTitle.Font.Size := 9;
  SponsorTitle.Caption := 'Universal aRchiving Utility (URU) Development';

  SponsorLabel := TNewStaticText.Create(FinishedSponsorPanel);
  SponsorLabel.Parent := FinishedSponsorPanel;
  SponsorLabel.StyleElements := SponsorLabel.StyleElements - [seFont];
  SponsorLabel.AutoSize := False;
  SponsorLabel.WordWrap := True;
  SponsorLabel.Left := ScaleX(12);
  SponsorLabel.Top := ScaleY(28);
  SponsorLabel.Width := FinishedSponsorPanel.Width - ScaleX(24);
  SponsorLabel.Height := ScaleY(38);
  SponsorLabel.Font.Size := 8;
  SponsorLabel.Caption :=
    'URU is proudly developed as free, open-source software by Project Architect Saleesh. ' +
    'Support continuous algorithmic research, hardware SIMD optimizations, and maintenance.';

  if IsDarkInstallMode then
  begin
    FinishedSponsorPanel.Color := StrToColor('#064E3B');
    SponsorTitle.Font.Color := StrToColor('#34D399');
    SponsorLabel.Font.Color := StrToColor('#E2E8F0');
  end
  else
  begin
    FinishedSponsorPanel.Color := StrToColor('#F0FDF4');
    SponsorTitle.Font.Color := StrToColor('#166534');
    SponsorLabel.Font.Color := StrToColor('#334155');
  end;

  BtnSponsorDonate := TNewButton.Create(FinishedSponsorPanel);
  BtnSponsorDonate.Parent := FinishedSponsorPanel;
  BtnSponsorDonate.Left := ScaleX(12);
  BtnSponsorDonate.Top := ScaleY(70);
  BtnSponsorDonate.Width := FinishedSponsorPanel.Width - ScaleX(24);
  BtnSponsorDonate.Height := ScaleY(26);
  BtnSponsorDonate.Caption := '💚  Sponsor / Donate (github.com/sponsors/saleesh4u)';
  BtnSponsorDonate.OnClick := @OnSponsorButtonClick;

  if WizardForm.RunList <> nil then
  begin
    WizardForm.RunList.Left := FinishedSponsorPanel.Left;
    WizardForm.RunList.Top := FinishedSponsorPanel.Top + FinishedSponsorPanel.Height + ScaleY(8);
    WizardForm.RunList.Width := FinishedSponsorPanel.Width;
    WizardForm.RunList.Height := ScaleY(36);
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpFinished then
  begin
    WizardForm.FinishedLabel.AutoSize := False;
    WizardForm.FinishedLabel.WordWrap := True;
    WizardForm.FinishedLabel.Left := WizardForm.FinishedHeadingLabel.Left;
    WizardForm.FinishedLabel.Width := WizardForm.FinishedPage.Width - WizardForm.FinishedHeadingLabel.Left - ScaleX(16);
    WizardForm.FinishedLabel.Top := ScaleY(86);
    WizardForm.FinishedLabel.Height := ScaleY(44);
    WizardForm.FinishedLabel.Caption :=
      'Setup has completed installing URU on your computer.' + #13#10 +
      'Click Finish to complete installation.';

    FinishedSponsorPanel.Left := WizardForm.FinishedHeadingLabel.Left;
    FinishedSponsorPanel.Top := WizardForm.FinishedLabel.Top + WizardForm.FinishedLabel.Height + ScaleY(8);
    FinishedSponsorPanel.Width := WizardForm.FinishedLabel.Width;

    if WizardForm.RunList <> nil then
    begin
      WizardForm.RunList.Left := FinishedSponsorPanel.Left;
      WizardForm.RunList.Top := FinishedSponsorPanel.Top + FinishedSponsorPanel.Height + ScaleY(8);
      WizardForm.RunList.Width := FinishedSponsorPanel.Width;
      WizardForm.RunList.Height := ScaleY(36);
    end;
  end
  else if CurPageID = wpWelcome then
  begin
    WizardForm.WelcomeLabel2.AutoSize := False;
    WizardForm.WelcomeLabel2.WordWrap := True;
    WizardForm.WelcomeLabel2.Left := WizardForm.WelcomeLabel1.Left;
    WizardForm.WelcomeLabel2.Width := WizardForm.WelcomePage.Width - WizardForm.WelcomeLabel2.Left - ScaleX(16);
    WizardForm.WelcomeLabel2.Top := ScaleY(86);
    WizardForm.WelcomeLabel2.Height := ScaleY(44);
    WizardForm.WelcomeLabel2.Caption :=
      'This will install URU - Universal aRchiving Utility {#AppVersion} on your computer.' + #13#10 +
      'Click Next to continue, or Cancel to exit Setup.';

    BbPanel.Left := WizardForm.WelcomeLabel2.Left;
    BbPanel.Top := WizardForm.WelcomeLabel2.Top + WizardForm.WelcomeLabel2.Height + ScaleY(8);
    BbPanel.Width := WizardForm.WelcomeLabel2.Width;
  end;
end;

// ==============================================================================
// DYNAMIC PAGE SKIPPING BASED ON SCAN RESULTS, DEFAULTS & PORTABLE
// ==============================================================================
function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := False;

  // 1. Skip ExistingInstallPage if no prior installation was found
  if (ExistingInstallPage <> nil) and (PageID = ExistingInstallPage.ID) then
  begin
    Result := not ExistingInstallFound;
    Exit;
  end;

  // 2. If user selected "Defaults", skip all customization pages and proceed directly to installation!
  if IsDefaultsMode then
  begin
    if (PageID = AdvTypePage.ID) or
       (PageID = wpSelectDir) or
       (PageID = wpSelectComponents) or
       (PageID = wpSelectProgramGroup) or
       (PageID = wpSelectTasks) then
    begin
      Result := True;
      Exit;
    end;
  end
  else
  begin
    // User selected "Advanced":
    if IsPortableMode then
    begin
      // Portable mode needs wpSelectDir, but skips Start Menu, Components, and Tasks
      if (PageID = wpSelectComponents) or
         (PageID = wpSelectProgramGroup) or
         (PageID = wpSelectTasks) then
      begin
        Result := True;
        Exit;
      end;
    end;
  end;
end;

// ==============================================================================
// NEXT BUTTON INTERCEPTION (PRE-SET TARGET PATH ON UPGRADE)
// ==============================================================================
function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;

  if (ExistingInstallPage <> nil) and (CurPageID = ExistingInstallPage.ID) then
  begin
    if (RbUpgrade <> nil) and RbUpgrade.Checked and (ExistingInstallPath <> '') then
    begin
      // Pre-set destination folder to the existing installation directory
      WizardForm.DirEdit.Text := ExistingInstallPath;
    end;
  end;
end;

// ==============================================================================
// ROTATING BILLBOARD DURING INSTALLATION (PAUSES 4.5 SECONDS PER SLIDE)
// ==============================================================================
procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
begin
  // Billboard showcase is now located on the initial Welcome screen for unhurried reading
end;

// ==============================================================================
// USER PATH INTEGRATION (HKCU\Environment\Path) WITH WIN32 BROADCAST
// ==============================================================================
procedure AddAppToUserPath(AppPath: string);
var
  CurrentPath: string;
  NewPath: string;
  Res: Cardinal;
begin
  AppPath := RemoveBackslashUnlessRoot(AppPath);
  if RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', CurrentPath) then
  begin
    if Pos(Uppercase(AppPath), Uppercase(CurrentPath)) = 0 then
    begin
      if CurrentPath <> '' then
        NewPath := CurrentPath + ';' + AppPath
      else
        NewPath := AppPath;

      if RegWriteStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', NewPath) then
      begin
        SendMessageTimeout(HWND_BROADCAST, WM_SETTINGCHANGE, 0, 'Environment', SMTO_ABORTIFHUNG, 2000, Res);
      end;
    end;
  end
  else
  begin
    if RegWriteStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', AppPath) then
    begin
      SendMessageTimeout(HWND_BROADCAST, WM_SETTINGCHANGE, 0, 'Environment', SMTO_ABORTIFHUNG, 2000, Res);
    end;
  end;
end;

procedure RemoveAppFromUserPath(AppPath: string);
var
  CurrentPath: string;
  NewPath: string;
  P: Integer;
  Res: Cardinal;
begin
  AppPath := RemoveBackslashUnlessRoot(AppPath);
  if RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', CurrentPath) then
  begin
    P := Pos(Uppercase(AppPath), Uppercase(CurrentPath));
    if P > 0 then
    begin
      NewPath := CurrentPath;
      StringChangeEx(NewPath, AppPath + ';', '', True);
      StringChangeEx(NewPath, ';' + AppPath, '', True);
      StringChangeEx(NewPath, AppPath, '', True);

      if RegWriteStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', NewPath) then
      begin
        SendMessageTimeout(HWND_BROADCAST, WM_SETTINGCHANGE, 0, 'Environment', SMTO_ABORTIFHUNG, 2000, Res);
      end;
    end;
  end;
end;

// ==============================================================================
// REGISTER FILE ASSOCIATIONS (.zur, .zip, .tar.zst, .tar.gz, .tar)
// Note: Dynamic right-click context menus are handled 100% by UruShellExt.dll
// ==============================================================================
procedure RegisterFileAssoc(Ext: string; AppExePath: string; IconPath: string; CliExePath: string);
var
  ProgId: string;
  ClassesRoot: string;
begin
  if Ext = '.zur' then
    ProgId := 'URU.Archive.zur'
  else
    ProgId := 'URU.Archive';
  ClassesRoot := 'Software\Classes';

  // 1. ProgId definition
  RegWriteStringValue(HKEY_CURRENT_USER, ClassesRoot + '\' + ProgId, '', 'URU Compressed Archive');
  RegWriteStringValue(HKEY_CURRENT_USER, ClassesRoot + '\' + ProgId + '\DefaultIcon', '', IconPath + ',0');
  RegWriteStringValue(HKEY_CURRENT_USER, ClassesRoot + '\' + ProgId + '\shell\open\command', '', '"' + AppExePath + '" "%1"');

  // 2. Extension mapping
  RegWriteStringValue(HKEY_CURRENT_USER, ClassesRoot + '\' + Ext, '', ProgId);
end;

procedure UnregisterFileAssoc(Ext: string);
begin
  RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\' + Ext);
  RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\SystemFileAssociations\' + Ext + '\shell\URU');
end;

// ==============================================================================
// INSTALLATION EXECUTION & POST-INSTALLATION HOOKS
// ==============================================================================
procedure CurStepChanged(CurStep: TSetupStep);
var
  AppDir: string;
  AppExe: string;
  CliExe: string;
  AppIcon: string;
  ZurIcon: string;
  ShellExtDll: string;
  SettingsFile: string;
  SettingsJson: string;
  ResultCode: Integer;
  UpdatesEnabled: Boolean;
begin
  if CurStep = ssInstall then
  begin
    // Reset billboard slideshow timer
    LastSlideTick := GetTickCount;
    CurrentSlideIndex := 0;
    UpdateBillboardSlide(0);

    // CLEAN INSTALLATION HANDLING: Remove previous installation before extracting new files
    if ExistingInstallFound and (RbCleanInstall <> nil) and RbCleanInstall.Checked then
    begin
      WizardForm.StatusLabel.Caption := 'Removing previous installation...';

      // 1. Run previous uninstaller silently if available
      if (ExistingUninstallExe <> '') and FileExists(ExistingUninstallExe) then
      begin
        Exec(ExistingUninstallExe, '/SILENT /NORESTART /SUPPRESSMSGBOXES', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      end;

      // 2. Unregister previous COM shell server if still registered
      if FileExists(ExistingInstallPath + '\UruShellExt.dll') then
      begin
        Exec('regsvr32.exe', '/u /s "' + ExistingInstallPath + '\UruShellExt.dll"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      end;

      // 3. Remove old configuration files if clean install was requested
      DeleteFile(ExistingInstallPath + '\settings.json');
      DeleteFile(ExistingInstallPath + '\theme.txt');
      DeleteFile(ExistingInstallPath + '\last_dir.txt');
    end;
  end
  else if CurStep = ssPostInstall then
  begin
    AppDir := ExpandConstant('{app}');
    AppExe := ExpandConstant('{app}\{#AppExeName}');
    CliExe := ExpandConstant('{app}\{#CliExeName}');
    AppIcon := ExpandConstant('{app}\uru.ico');
    ZurIcon := ExpandConstant('{app}\zur.ico');
    ShellExtDll := ExpandConstant('{app}\UruShellExt.dll');
    SettingsFile := ExpandConstant('{app}\settings.json');

    // PORTABLE MODE HANDLING
    if IsPortableMode then
    begin
      // Mark as portable
      SaveStringToFile(ExpandConstant('{app}\portable.dat'), '1', False);

      // Create local settings with updates enabled and no preloaded plugins
      SettingsJson :=
        '{' + #13#10 +
        '  "CheckForUpdatesMonthly": true,' + #13#10 +
        '  "AssocZur": true,' + #13#10 +
        '  "AssocZip": true,' + #13#10 +
        '  "AssocTarZst": true,' + #13#10 +
        '  "AssocTarGz": true,' + #13#10 +
        '  "AssocTar": true,' + #13#10 +
        '  "AddCliToPath": false' + #13#10 +
        '}';
      SaveStringToFile(SettingsFile, SettingsJson, False);
      Exit;
    end;

    // STANDARD / DEFAULTS MODE HANDLING
    UpdatesEnabled := True;
    if not IsDefaultsMode then
    begin
      UpdatesEnabled := WizardIsTaskSelected('monthlyupdates');
    end;

    // 1. Write or Update settings.json (preserve existing custom fields if upgrading)
    if not (ExistingInstallFound and (RbUpgrade <> nil) and RbUpgrade.Checked and FileExists(SettingsFile)) then
    begin
      SettingsJson :=
        '{' + #13#10 +
        '  "CheckForUpdatesMonthly": ' + BoolToJson(UpdatesEnabled) + ',' + #13#10 +
        '  "AssocZur": true,' + #13#10 +
        '  "AssocZip": true,' + #13#10 +
        '  "AssocTarZst": true,' + #13#10 +
        '  "AssocTarGz": true,' + #13#10 +
        '  "AssocTar": true,' + #13#10 +
        '  "AddCliToPath": true' + #13#10 +
        '}';
      SaveStringToFile(SettingsFile, SettingsJson, False);
    end;

    // 2. Register COM In-Process Shell Extension (UruShellExt.dll)
    // Dynamic context menu for both Classic Windows Explorer and Windows 11 Modern Explorer
    if IsDefaultsMode or WizardIsTaskSelected('shellext') then
    begin
      // Purge any legacy static subcommands that would otherwise override the dynamic COM extension
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\*\shell\URU\shell');
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\Directory\shell\URU\shell');
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\Folder\shell\URU\shell');
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\Drive\shell\URU\shell');
      RegDeleteValue(HKEY_CURRENT_USER, 'Software\Classes\*\shell\URU', 'SubCommands');
      RegDeleteValue(HKEY_CURRENT_USER, 'Software\Classes\Directory\shell\URU', 'SubCommands');
      RegDeleteValue(HKEY_CURRENT_USER, 'Software\Classes\Folder\shell\URU', 'SubCommands');
      RegDeleteValue(HKEY_CURRENT_USER, 'Software\Classes\Drive\shell\URU', 'SubCommands');

      if FileExists(ShellExtDll) then
      begin
        Exec('regsvr32.exe', '/s "' + ShellExtDll + '"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      end;
    end;

    // 3. Add to User PATH
    if IsDefaultsMode or WizardIsTaskSelected('addtopath') then
    begin
      AddAppToUserPath(AppDir);
    end;

    // 4. Register File Associations
    if IsDefaultsMode or WizardIsTaskSelected('assoc_zur') then
      RegisterFileAssoc('.zur', AppExe, ZurIcon, CliExe);

    if IsDefaultsMode or WizardIsTaskSelected('assoc_zip') then
      RegisterFileAssoc('.zip', AppExe, AppIcon, CliExe);

    if IsDefaultsMode or WizardIsTaskSelected('assoc_tar') then
    begin
      RegisterFileAssoc('.tar.zst', AppExe, AppIcon, CliExe);
      RegisterFileAssoc('.tzst', AppExe, AppIcon, CliExe);
      RegisterFileAssoc('.tar.gz', AppExe, AppIcon, CliExe);
      RegisterFileAssoc('.tgz', AppExe, AppIcon, CliExe);
      RegisterFileAssoc('.tar', AppExe, AppIcon, CliExe);
    end;

    // 5. Notify Explorer of Shell/Association Changes
    SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, 0, 0);
  end;
end;

// ==============================================================================
// NUCLEAR ZERO-RESIDUE REGISTRY & SYSTEM PURGE ENGINE
// ==============================================================================
procedure PurgeUruFromHive(RootKey: Integer);
begin
  // 1. Modern Windows 11 Shell verbs (ExplorerCommandHandler)
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\*\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Directory\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Folder\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Drive\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Directory\Background\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\AllFilesystemObjects\shell\URU');

  // 2. Classic shellex ContextMenuHandlers (both 'UruShellExt' and 'URU')
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\*\shellex\ContextMenuHandlers\UruShellExt');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Directory\shellex\ContextMenuHandlers\UruShellExt');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Folder\shellex\ContextMenuHandlers\UruShellExt');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Drive\shellex\ContextMenuHandlers\UruShellExt');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Directory\Background\shellex\ContextMenuHandlers\UruShellExt');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\UruShellExt');

  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\*\shellex\ContextMenuHandlers\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Directory\shellex\ContextMenuHandlers\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Folder\shellex\ContextMenuHandlers\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Drive\shellex\ContextMenuHandlers\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Directory\Background\shellex\ContextMenuHandlers\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\URU');

  // 3. COM In-Process Server CLSID registrations
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\CLSID\{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\CLSID\{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}');

  // 4. File ProgIDs
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URU.Archive');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Uru.Archive.zur');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUzurl');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUzip');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUtarzst');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUtargz');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUtar');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUtgz');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUtzst');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUiso');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URU7z');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\URUrar');

  // 5. SystemFileAssociations
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\SystemFileAssociations\.zur\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\SystemFileAssociations\.zip\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\SystemFileAssociations\.tar.zst\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\SystemFileAssociations\.tzst\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\SystemFileAssociations\.tar.gz\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\SystemFileAssociations\.tgz\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\SystemFileAssociations\.tar\shell\URU');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\.zur');
end;

// ==============================================================================
// CLEAN UNINSTALLATION & SYSTEM RESTORATION
// ==============================================================================
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  AppDir: string;
  ShellExtDll: string;
  ResultCode: Integer;
begin
  if CurUninstallStep = usUninstall then
  begin
    AppDir := ExpandConstant('{app}');
    ShellExtDll := ExpandConstant('{app}\UruShellExt.dll');

    // 1. Terminate any running instances of URU
    Exec('taskkill.exe', '/f /im UruApp.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    Exec('taskkill.exe', '/f /im uru.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);

    // 2. Unregister COM In-Process Server (calls DllUnregisterServer)
    if FileExists(ShellExtDll) then
    begin
      Exec('regsvr32.exe', '/u /s "' + ShellExtDll + '"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    end;

    // 3. Nuclear Purge from both HKEY_CURRENT_USER and HKEY_LOCAL_MACHINE
    PurgeUruFromHive(HKEY_CURRENT_USER);
    PurgeUruFromHive(HKEY_LOCAL_MACHINE);

    // 4. Remove from Approved Shell Extensions whitelist in HKLM
    RegDeleteValue(HKEY_LOCAL_MACHINE, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Approved', '{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}');
    RegDeleteValue(HKEY_LOCAL_MACHINE, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Approved', '{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}');

    // 5. Multi-User Hive Deep Purge via PowerShell
    // Ensures that when uninstaller runs elevated under Administrator, the standard user's hive in HKEY_USERS is also wiped bit-for-bit
    Exec('powershell.exe', '-NoProfile -ExecutionPolicy Bypass -Command "Get-ChildItem -Path ''Registry::HKEY_USERS'' -ErrorAction SilentlyContinue | ForEach-Object { $uc = Join-Path $_.PSPath ''Software\Classes''; if (Test-Path -LiteralPath $uc) { @(''*'', ''Directory'', ''Folder'', ''Drive'', ''Directory\Background'', ''AllFilesystemObjects'') | ForEach-Object { Remove-Item -LiteralPath \"$uc\$_\shell\URU\" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath \"$uc\$_\shellex\ContextMenuHandlers\UruShellExt\" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath \"$uc\$_\shellex\ContextMenuHandlers\URU\" -Recurse -Force -ErrorAction SilentlyContinue; }; Remove-Item -LiteralPath \"$uc\CLSID\{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}\" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath \"$uc\CLSID\{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}\" -Recurse -Force -ErrorAction SilentlyContinue; @(''URU.Archive'', ''Uru.Archive.zur'', ''URUzurl'', ''URUzip'', ''URUtar'', ''URUtargz'', ''URUtarzst'', ''URUtgz'', ''URUtzst'') | ForEach-Object { Remove-Item -LiteralPath \"$uc\$_\" -Recurse -Force -ErrorAction SilentlyContinue; }; } }"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);

    // 6. Clean User & System PATH
    RemoveAppFromUserPath(AppDir);

    // 7. Flush Explorer Shell Associations
    SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, 0, 0);
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    AppDir := ExpandConstant('{app}');
    ShellExtDll := ExpandConstant('{app}\UruShellExt.dll');

    // Clean user configuration and cache files from AppData (%APPDATA%\URU and %LOCALAPPDATA%\URU)
    DelTree(ExpandConstant('{userappdata}\URU'), True, True, True);
    DelTree(ExpandConstant('{localappdata}\URU'), True, True, True);
    DelTree(ExpandConstant('{localappdata}\Temp\URU'), True, True, True);

    // Clean application directory tree
    DelTree(AppDir, True, True, True);
    RemoveDir(AppDir);

    // Remove any leftover desktop/startmenu shortcuts
    DeleteFile(ExpandConstant('{autodesktop}\{#ShortAppName}.lnk'));
    DelTree(ExpandConstant('{autoprograms}\{#ShortAppName}'), True, True, True);

    // Notify Explorer of change
    SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, 0, 0);
  end;
end;
