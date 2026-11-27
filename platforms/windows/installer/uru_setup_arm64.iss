; ==============================================================================
; URU Archiving Suite - Windows Modern Single-File Installer
; Project Architect: Saleesh (https://github.com/saleesh4u)
; Project Contact: Sumatra Singularity (https://github.com/sumatrasys)
; Target Platform: Windows 10 / Windows 11 (64-bit Native)
; Compiler: Inno Setup 6 / Inno Setup 7
; ==============================================================================

#define AppName "URU - Universal aRchiving Utility"
#define ShortAppName "URU"
#define AppVersion "0.3.5-beta1"
#define AppPublisher "Sumatra Singularity"
#define AppURL "https://github.com/sumatrasys/ZUR-URU"
#define AppContactURL "https://github.com/sumatrasys"
#define AppSponsorURL "https://github.com/sponsors/saleesh4u"
#define AppExeName "UruApp.exe"
#define CliExeName "uru.exe"
#define SourceDir "..\..\..\release_windows_arm64"

; ------------------------------------------------------------------------------
; Strict Zero-Tolerance Preprocessor Assertions:
; Compilation FAILS IMMEDIATELY if any binary is missing or is an incomplete stub.
; ------------------------------------------------------------------------------
#if FileExists(SourceDir + "\" + AppExeName) == 0
  #error "Source file UruApp.exe does not exist in release_windows_arm64! Build aborted."
#endif

#if FileSize(SourceDir + "\" + AppExeName) < 50000000
  #error "Source file UruApp.exe is less than 50MB! It appears to be an uncompiled stub binary. Self-contained single-file publish is required."
#endif

#if FileExists(SourceDir + "\" + CliExeName) == 0
  #error "Source file uru.exe does not exist in release_windows_arm64! Build aborted."
#endif

#if FileSize(SourceDir + "\" + CliExeName) < 4000000
  #error "Source file uru.exe is less than 4MB! Run cargo xwin build --release first."
#endif

#if FileExists(SourceDir + "\uru.dll") == 0
  #error "Source file uru.dll does not exist in release_windows_arm64! Run cargo xwin build --release first."
#endif

#if FileExists(SourceDir + "\uru-sfx.exe") == 0
  #error "Source file uru-sfx.exe does not exist in release_windows_arm64! Run cargo xwin build --release first."
#endif

#if FileExists(SourceDir + "\UruShellExt.dll") == 0
  #error "Source file UruShellExt.dll does not exist in release_windows_arm64! Compile UruShellExt first."
#endif

#if FileExists(SourceDir + "\uru_sfx.ico") == 0
  #error "Source file uru_sfx.ico does not exist in release_windows_arm64!"
#endif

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
OutputBaseFilename=UruSetup-v{#AppVersion}-arm64
SetupIconFile={#SourceDir}\uru.ico
UninstallDisplayIcon={app}\uru.ico
Compression=lzma2/ultra64
SolidCompression=yes
ArchitecturesInstallIn64BitMode=arm64
ArchitecturesAllowed=arm64
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
WizardStyle=modern
WizardImageFile=wizard_large.bmp,wizard_large_150.bmp,wizard_large_200.bmp,wizard_large_250.bmp,wizard_large_300.bmp
WizardSmallImageFile=wizard_small.bmp,wizard_small_150.bmp,wizard_small_200.bmp,wizard_small_250.bmp,wizard_small_300.bmp
InfoBeforeFile=..\..\..\DISCLAIMER.txt
DisableWelcomePage=no
CloseApplications=no
RestartApplications=no
AlwaysRestart=no
RestartIfNeededByRun=no
VersionInfoVersion=0.3.5.0
VersionInfoTextVersion=0.3.5-beta1
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName} Setup
VersionInfoCopyright=Copyright (c) 2026 Saleesh — Sumatra Singularity. Core/CLI: Apache-2.0; GUI: GPL-3.0.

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
Name: "disable_easter_eggs"; Description: "Disable playful Easter eggs and novelty animations (Strict professional quiet mode)"; GroupDescription: "Behavior & Personality:"; Flags: unchecked
Name: "assoc_zur"; Description: "Associate .zur (Next-Gen ZUR Archive)"; GroupDescription: "File Associations:"; Components: core
Name: "assoc_zip"; Description: "Associate .zip (Universal Standard Zip Archive)"; GroupDescription: "File Associations:"; Components: core
Name: "assoc_tar"; Description: "Associate .tar, .tar.zst, .tar.gz (POSIX Tarballs)"; GroupDescription: "File Associations:"; Components: core
Name: "monthlyupdates"; Description: "Check online for updates once a month [Recommended]"; GroupDescription: "Maintenance:"

[Files]
; Core Windows Desktop Executable & Dependencies
Source: "{#SourceDir}\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\..\DISCLAIMER.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\{#CliExeName}"; DestDir: "{app}"; Flags: ignoreversion; Components: cli
Source: "{#SourceDir}\uru.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\uru-sfx.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\UruShellExt.dll"; DestDir: "{app}"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "{#SourceDir}\uru.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\zur.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\uru_sfx.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "wizard_small_light.bmp"; Flags: dontcopy
Source: "wizard_small_light_150.bmp"; Flags: dontcopy
Source: "wizard_small_light_200.bmp"; Flags: dontcopy
Source: "wizard_small_light_250.bmp"; Flags: dontcopy
Source: "wizard_small_light_300.bmp"; Flags: dontcopy
Source: "{#SourceDir}\UruApp.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\UruApp.runtimeconfig.json"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\UruApp.deps.json"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\D3DCompiler_47_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\PenImc_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\PresentationNative_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\vcruntime140_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\wpfgfx_cor3.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

; Language Localization Packs
Source: "{#SourceDir}\Languages\*"; DestDir: "{app}\languages"; Flags: ignoreversion recursesubdirs createallsubdirs

; Documentation
Source: "{#SourceDir}\docs\*"; DestDir: "{app}\docs"; Flags: ignoreversion recursesubdirs createallsubdirs; Components: docs

; Plugin Development Kit (PDK)
Source: "{#SourceDir}\pdk\*"; DestDir: "{app}\pdk"; Flags: ignoreversion recursesubdirs createallsubdirs; Components: pdk

; Optional Plugins / Capability Packs
Source: "{#SourceDir}\plugins\*"; DestDir: "{app}\plugins"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist; Components: plugins

; Shell scripts, Windows 11 Sparse Package & associations reference
Source: "{#SourceDir}\install.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\register_shell.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\register_shell.reg"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\unregister_shell.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\clean_uru_residues.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\AppxManifest.xml"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\Assets\*"; DestDir: "{app}\Assets"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "{#SourceDir}\register_sparse_package.ps1"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\unregister_sparse_package.ps1"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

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

function DwmSetWindowAttribute(hWnd: HWND; dwAttribute: DWORD; var pvAttribute: Integer; cbAttribute: DWORD): Integer;
external 'DwmSetWindowAttribute@dwmapi.dll stdcall';

function MoveFileEx(lpExistingFileName, lpNewFileName: String; dwFlags: DWORD): Boolean;
external 'MoveFileExW@kernel32.dll stdcall';

function MoveFileExNull(lpExistingFileName: String; lpNewFileName: LongInt; dwFlags: DWORD): Boolean;
external 'MoveFileExW@kernel32.dll stdcall';

function SendMessageInt(hWnd: HWND; Msg: Cardinal; wParam: LongInt; lParam: LongInt): LongInt;
external 'SendMessageW@user32.dll stdcall';

procedure Sleep(Milliseconds: LongInt);
external 'Sleep@kernel32.dll stdcall';

var
  // Global reboot prevention and user consent enforcement variables
  g_SetupRequiresRestart: Boolean;
  g_UninstallRequiresRestart: Boolean;
  g_ExplorerRestartNeeded: Boolean;
  g_DarkSmallBmpPath: String;
  g_LightSmallBmpPath: String;
  g_InfoBeforeOrigText: String;
  g_RichEditInitialized: Boolean;
  g_LastRichEditDark: Boolean;

const
  WM_SETTINGCHANGE = $001A;
  EM_SETBKGNDCOLOR = $0443;
  SMTO_ABORTIFHUNG = $0002;
  SHCNE_ASSOCCHANGED = $08000000;
  SHCNF_IDLIST = $0000;
  MOVEFILE_REPLACE_EXISTING = $00000001;
  MOVEFILE_DELAY_UNTIL_REBOOT = $00000004;
  DWMWA_USE_IMMERSIVE_DARK_MODE = 20;
  DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1 = 19;

  // Modern UI Palette (BGR TColor format: $00BBGGRR)
  DARK_PAGE_BG         = $2A170F; // RGB(15, 23, 42) -> Slate 900
  DARK_HEADER_BG       = $20110B; // RGB(11, 17, 32) -> Deep Slate 950
  DARK_CARD_BG         = $3B291E; // RGB(30, 41, 59) -> Slate 800
  DARK_INPUT_BG        = $3B291E; // RGB(30, 41, 59) -> Slate 800
  DARK_TEXT_PRIMARY    = $FCFAF8; // RGB(248, 250, 252) -> Slate 50 (Pure crisp white)
  DARK_TEXT_SECONDARY  = $CBD5E1; // RGB(225, 231, 239) -> Slate 300 (Light grey)
  DARK_ACCENT_BLUE     = $F8BD38; // RGB(56, 189, 248) -> Sky 400
  DARK_SPONSOR_BG      = $3B4E06; // Emerald dark
  DARK_SPONSOR_TITLE   = $99D334; // Emerald bright
  DARK_SPONSOR_TEXT    = $F0FDF4; // Emerald light

  LIGHT_PAGE_BG        = $FCFAF8; // RGB(248, 250, 252) -> Slate 50
  LIGHT_HEADER_BG      = $FFFFFF; // Pure White
  LIGHT_CARD_BG        = $F1F5F9; // RGB(241, 245, 249) -> Slate 100
  LIGHT_INPUT_BG       = $FFFFFF; // Pure White
  LIGHT_TEXT_PRIMARY   = $0F172A; // RGB(15, 23, 42) -> Deep Slate 900
  LIGHT_TEXT_SECONDARY = $475569; // RGB(71, 85, 105) -> Slate 600
  LIGHT_ACCENT_BLUE    = $0284C7; // Sky 600
  LIGHT_SPONSOR_BG     = $F0FDF4; // Emerald light
  LIGHT_SPONSOR_TITLE  = $166534; // Emerald dark
  LIGHT_SPONSOR_TEXT   = $14532D; // Emerald dark text

// Dynamic Runtime Theme Configuration (Dark / Light Switcher)
var
  CurrentThemeIsDark: Boolean;
  ThemeInitialized: Boolean;
  PnlThemeSelector: TPanel;
  LblThemeHeader: TLabel;
  RbThemeDark: TNewRadioButton;
  RbThemeLight: TNewRadioButton;
  LblRbThemeDark: TLabel;
  LblRbThemeLight: TLabel;

function IsDarkInstallMode: Boolean;
var
  AppsUseLightTheme: Cardinal;
begin
  if ThemeInitialized then
  begin
    Result := CurrentThemeIsDark;
    Exit;
  end;

  if RegQueryDWordValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'AppsUseLightTheme', AppsUseLightTheme) then
  begin
    Result := (AppsUseLightTheme = 0);
  end
  else
  begin
    Result := True;
  end;
end;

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
  LblRbUpgrade: TLabel;
  LblRbCleanInstall: TLabel;
  PnlExistingInfo: TPanel;
  LblExistingInfo: TLabel;
  LblUpgradeDesc: TLabel;
  LblCleanDesc: TLabel;

  // Setup Mode Choice Page (Defaults vs Advanced)
  ModePage: TWizardPage;
  RbDefaults: TNewRadioButton;
  RbAdvanced: TNewRadioButton;
  LblRbDefaults: TLabel;
  LblRbAdvanced: TLabel;
  LblDefaultsDesc: TLabel;
  LblAdvancedDesc: TLabel;

  // Advanced Type Choice Page (Standard System vs Portable)
  AdvTypePage: TWizardPage;
  RbAdvStandard: TNewRadioButton;
  RbAdvPortable: TNewRadioButton;
  LblRbAdvStandard: TLabel;
  LblRbAdvPortable: TLabel;
  LblAdvStandardDesc: TLabel;
  LblAdvPortableDesc: TLabel;

  // Interactive Feature Showcase on Welcome Page
  BbPanel: TPanel;
  BbTitleLabel: TLabel;
  BbDescLabel: TLabel;
  BbCounterLabel: TLabel;
  BbPrevBtn: TNewButton;
  BbNextBtn: TNewButton;
  CurrentSlideIndex: Integer;
  LastSlideTick: DWORD;

  // Custom Welcome & Finished Screen Labels (TLabel canvas painting guarantees high contrast)
  CustomWelcomeTitle: TLabel;
  CustomWelcomeDesc: TLabel;
  CustomFinishedTitle: TLabel;
  CustomFinishedDesc: TLabel;

  // Finished Sponsor Box
  FinishedSponsorPanel: TPanel;
  SponsorTitle: TLabel;
  SponsorLabel: TLabel;
  BtnSponsorDonate: TNewButton;

  // High-Contrast Start Menu Checkbox Label
  LblNoIconsCheck: TLabel;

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
        BbTitleLabel.Caption := '🔐  MasterKey Handle Unlocker and Live Search';
        BbDescLabel.Caption := 'Diagnose and release locked file handles on Windows, with instant real-time keyword filtering across archives.';
      end;
    4:
      begin
        BbTitleLabel.Caption := '📊  Semantic Archive Diff and Delta Chains';
        BbDescLabel.Caption := 'Content-aware archive comparison showing similarity percentages, net byte deltas, and file format migration tracking.';
      end;
    5:
      begin
        BbTitleLabel.Caption := '🧠  Dynamic System RAM Governor';
        BbDescLabel.Caption := 'Continuously monitors available system RAM and throttles threads to prevent PC freezing and Out-Of-Memory thrashing.';
      end;
    6:
      begin
        BbTitleLabel.Caption := '🛡️  Zero-Trust Security and Quarantine';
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
// RADIO BUTTON LABEL CLICK HANDLERS (SEAMLESS UX CLICK TARGETS)
// ==============================================================================
procedure OnUpgradeClick(Sender: TObject);
begin
  if RbUpgrade <> nil then RbUpgrade.Checked := True;
end;

procedure OnCleanInstallClick(Sender: TObject);
begin
  if RbCleanInstall <> nil then RbCleanInstall.Checked := True;
end;

procedure OnDefaultsClick(Sender: TObject);
begin
  if RbDefaults <> nil then RbDefaults.Checked := True;
end;

procedure OnAdvancedClick(Sender: TObject);
begin
  if RbAdvanced <> nil then RbAdvanced.Checked := True;
end;

procedure OnAdvStandardClick(Sender: TObject);
begin
  if RbAdvStandard <> nil then RbAdvStandard.Checked := True;
end;

procedure OnAdvPortableClick(Sender: TObject);
begin
  if RbAdvPortable <> nil then RbAdvPortable.Checked := True;
end;

procedure OnNoIconsCheckLabelClick(Sender: TObject);
begin
  if WizardForm.NoIconsCheck <> nil then
    WizardForm.NoIconsCheck.Checked := not WizardForm.NoIconsCheck.Checked;
end;

// ==============================================================================
// THEME SWITCHER HANDLERS (DYNAMIC LIGHT / DARK MODE TOGGLE)
// ==============================================================================
procedure ApplyModernTheme; forward;

procedure OnThemeRadioClick(Sender: TObject);
begin
  if RbThemeDark <> nil then
    CurrentThemeIsDark := RbThemeDark.Checked;
  ApplyModernTheme;
end;

procedure OnThemeDarkLblClick(Sender: TObject);
begin
  if RbThemeDark <> nil then RbThemeDark.Checked := True;
  CurrentThemeIsDark := True;
  ApplyModernTheme;
end;

procedure OnThemeLightLblClick(Sender: TObject);
begin
  if RbThemeLight <> nil then RbThemeLight.Checked := True;
  CurrentThemeIsDark := False;
  ApplyModernTheme;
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
// RECURSIVE THEME APPLIER (TRAVERSES ALL NESTED WIZARD CONTROLS)
// ==============================================================================
procedure ApplyThemeToControl(AControl: TControl; IsDark: Boolean; PrimaryText, SecondaryText, CardBg, InputBg, PageBg: TColor);
var
  i: Integer;
  WinControl: TWinControl;
begin
  if AControl = nil then Exit;

  if AControl is TLabel then
  begin
    TLabel(AControl).StyleElements := TLabel(AControl).StyleElements - [seFont];
    if (AControl = CustomWelcomeDesc) or (AControl = CustomFinishedDesc) or
       (AControl = LblUpgradeDesc) or (AControl = LblCleanDesc) or
       (AControl = LblDefaultsDesc) or (AControl = LblAdvancedDesc) or
       (AControl = LblAdvStandardDesc) or (AControl = LblAdvPortableDesc) or
       (AControl = WizardForm.PageDescriptionLabel) or (AControl = WizardForm.WelcomeLabel2) or
       (AControl = WizardForm.FinishedLabel) or (AControl = WizardForm.SelectDirBrowseLabel) or
       (AControl = WizardForm.DiskSpaceLabel) or (AControl = WizardForm.ComponentsDiskSpaceLabel) or
       (AControl = WizardForm.FileNameLabel) then
      TLabel(AControl).Font.Color := SecondaryText
    else
      TLabel(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TNewStaticText then
  begin
    TNewStaticText(AControl).StyleElements := TNewStaticText(AControl).StyleElements - [seFont];
    if (AControl = WizardForm.PageDescriptionLabel) or (AControl = WizardForm.WelcomeLabel2) or
       (AControl = WizardForm.FinishedLabel) or (AControl = WizardForm.SelectDirBrowseLabel) or
       (AControl = WizardForm.DiskSpaceLabel) or (AControl = WizardForm.ComponentsDiskSpaceLabel) or
       (AControl = WizardForm.FileNameLabel) then
      TNewStaticText(AControl).Font.Color := SecondaryText
    else
      TNewStaticText(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TNewRadioButton then
  begin
    TNewRadioButton(AControl).StyleElements := TNewRadioButton(AControl).StyleElements - [seFont, seClient];
    TNewRadioButton(AControl).ParentBackground := False;
    TNewRadioButton(AControl).Color := PageBg;
    TNewRadioButton(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TRadioButton then
  begin
    TRadioButton(AControl).StyleElements := TRadioButton(AControl).StyleElements - [seFont, seClient];
    TRadioButton(AControl).ParentBackground := False;
    TRadioButton(AControl).Color := PageBg;
    TRadioButton(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TNewCheckBox then
  begin
    TNewCheckBox(AControl).StyleElements := TNewCheckBox(AControl).StyleElements - [seFont, seClient];
    TNewCheckBox(AControl).ParentBackground := False;
    TNewCheckBox(AControl).Color := PageBg;
    TNewCheckBox(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TCheckBox then
  begin
    TCheckBox(AControl).StyleElements := TCheckBox(AControl).StyleElements - [seFont, seClient];
    TCheckBox(AControl).ParentBackground := False;
    TCheckBox(AControl).Color := PageBg;
    TCheckBox(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TNewListBox then
  begin
    TNewListBox(AControl).StyleElements := TNewListBox(AControl).StyleElements - [seFont, seClient];
    TNewListBox(AControl).Color := InputBg;
    TNewListBox(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TListBox then
  begin
    TListBox(AControl).StyleElements := TListBox(AControl).StyleElements - [seFont, seClient];
    TListBox(AControl).Color := InputBg;
    TListBox(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TNewCheckListBox then
  begin
    TNewCheckListBox(AControl).StyleElements := TNewCheckListBox(AControl).StyleElements - [seFont, seClient];
    TNewCheckListBox(AControl).Color := InputBg;
    TNewCheckListBox(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TNewMemo then
  begin
    TNewMemo(AControl).StyleElements := TNewMemo(AControl).StyleElements - [seFont, seClient];
    TNewMemo(AControl).Color := InputBg;
    TNewMemo(AControl).Font.Color := PrimaryText;
  end
  else if AControl is TRichEditViewer then
  begin
    TRichEditViewer(AControl).StyleElements := TRichEditViewer(AControl).StyleElements - [seFont, seClient];
    TRichEditViewer(AControl).Color := InputBg;
    TRichEditViewer(AControl).Font.Color := PrimaryText;
    SendMessageInt(TRichEditViewer(AControl).Handle, EM_SETBKGNDCOLOR, 0, InputBg);
  end
  else if AControl is TNewEdit then
  begin
    TNewEdit(AControl).StyleElements := TNewEdit(AControl).StyleElements - [seFont, seClient];
    TNewEdit(AControl).Color := InputBg;
    TNewEdit(AControl).Font.Color := PrimaryText;
  end;

  if AControl is TWinControl then
  begin
    WinControl := TWinControl(AControl);
    for i := 0 to WinControl.ControlCount - 1 do
    begin
      ApplyThemeToControl(WinControl.Controls[i], IsDark, PrimaryText, SecondaryText, CardBg, InputBg, PageBg);
    end;
  end;
end;

function PlainTextToThemedRtf(const PlainText: String; IsDark: Boolean): AnsiString;
var
  i, Code: Integer;
  Ch: Char;
  Body: String;
  ColorTable: String;
begin
  Body := '';
  i := 1;
  while i <= Length(PlainText) do
  begin
    Ch := PlainText[i];
    if Ch = #13 then
    begin
      if (i < Length(PlainText)) and (PlainText[i + 1] = #10) then
        i := i + 1;
      Body := Body + '\par' + #13#10;
    end
    else if Ch = #10 then
    begin
      Body := Body + '\par' + #13#10;
    end
    else if (Ch = '\') or (Ch = '{') or (Ch = '}') then
    begin
      Body := Body + '\' + Ch;
    end
    else
    begin
      Code := Ord(Ch);
      if Code > 127 then
        Body := Body + '\u' + IntToStr(Code) + '?'
      else
        Body := Body + Ch;
    end;
    i := i + 1;
  end;

  if IsDark then
    ColorTable := '{\colortbl ;\red248\green250\blue252;}'
  else
    ColorTable := '{\colortbl ;\red15\green23\blue42;}';

  Result := '{\rtf1\ansi\deff0{\fonttbl{\f0\fmodern Consolas;}}' + ColorTable + '\viewkind4\uc1\pard\cf1\f0\fs15 ' + Body + '}';
end;

// ==============================================================================
// COMPREHENSIVE THEME ENGINE (DARK / LIGHT MODE ADAPTIVE CONTRAST)
// ==============================================================================
procedure ApplyModernTheme;
var
  IsDark: Boolean;
  DarkAttr: Integer;
  HeaderBgColor: TColor;
  HeaderTitleColor: TColor;
  HeaderSubtitleColor: TColor;
  PageBgColor: TColor;
  PrimaryTextColor: TColor;
  SecondaryTextColor: TColor;
  CardBgColor: TColor;
  InputBgColor: TColor;
begin
  IsDark := IsDarkInstallMode;

  // 1. Dynamic Window Title Bar Dark Mode
  DarkAttr := 0;
  if IsDark then DarkAttr := 1;
  if WizardForm <> nil then
  begin
    if DwmSetWindowAttribute(WizardForm.Handle, DWMWA_USE_IMMERSIVE_DARK_MODE, DarkAttr, SizeOf(DarkAttr)) <> 0 then
      DwmSetWindowAttribute(WizardForm.Handle, DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1, DarkAttr, SizeOf(DarkAttr));
  end;

  if IsDark then
  begin
    HeaderBgColor := DARK_HEADER_BG;
    HeaderTitleColor := DARK_TEXT_PRIMARY;
    HeaderSubtitleColor := DARK_TEXT_SECONDARY;
    PageBgColor := DARK_PAGE_BG;
    PrimaryTextColor := DARK_TEXT_PRIMARY;
    SecondaryTextColor := DARK_TEXT_SECONDARY;
    CardBgColor := DARK_CARD_BG;
    InputBgColor := DARK_INPUT_BG;
  end
  else
  begin
    HeaderBgColor := LIGHT_HEADER_BG;
    HeaderTitleColor := LIGHT_TEXT_PRIMARY;
    HeaderSubtitleColor := LIGHT_TEXT_SECONDARY;
    PageBgColor := LIGHT_PAGE_BG;
    PrimaryTextColor := LIGHT_TEXT_PRIMARY;
    SecondaryTextColor := LIGHT_TEXT_SECONDARY;
    CardBgColor := LIGHT_CARD_BG;
    InputBgColor := LIGHT_INPUT_BG;
  end;

  // 2. Wizard Window and Form Surfaces
  WizardForm.Color := PageBgColor;
  WizardForm.InnerPage.Color := PageBgColor;
  if WizardForm.WelcomePage <> nil then
    WizardForm.WelcomePage.Color := PageBgColor;
  if WizardForm.FinishedPage <> nil then
    WizardForm.FinishedPage.Color := PageBgColor;

  // 3. Header Panel
  if WizardForm.MainPanel <> nil then
    WizardForm.MainPanel.Color := HeaderBgColor;

  if WizardForm.PageNameLabel <> nil then
  begin
    WizardForm.PageNameLabel.StyleElements := WizardForm.PageNameLabel.StyleElements - [seFont];
    WizardForm.PageNameLabel.Font.Color := HeaderTitleColor;
    WizardForm.PageNameLabel.Font.Style := [fsBold];
  end;

  if WizardForm.PageDescriptionLabel <> nil then
  begin
    WizardForm.PageDescriptionLabel.StyleElements := WizardForm.PageDescriptionLabel.StyleElements - [seFont];
    WizardForm.PageDescriptionLabel.Font.Color := HeaderSubtitleColor;
  end;

  // 4. Remove Harsh 3D Dividing Bevels
  if WizardForm.Bevel <> nil then WizardForm.Bevel.Visible := False;
  if WizardForm.Bevel1 <> nil then WizardForm.Bevel1.Visible := False;

  // 5. Left Bitmap Background & Header Small Logo (Dark vs Enclosed Light Badge)
  if WizardForm.WizardBitmapImage <> nil then
    WizardForm.WizardBitmapImage.BackColor := PageBgColor;

  if WizardForm.WizardSmallBitmapImage <> nil then
  begin
    WizardForm.WizardSmallBitmapImage.BackColor := HeaderBgColor;
    if IsDark then
    begin
      if (g_DarkSmallBmpPath <> '') and FileExists(g_DarkSmallBmpPath) then
        WizardForm.WizardSmallBitmapImage.Bitmap.LoadFromFile(g_DarkSmallBmpPath);
    end
    else
    begin
      if (g_LightSmallBmpPath <> '') and FileExists(g_LightSmallBmpPath) then
        WizardForm.WizardSmallBitmapImage.Bitmap.LoadFromFile(g_LightSmallBmpPath);
    end;
  end;

  // 6. Recursively Traverse and Theme Every Control on WizardForm
  ApplyThemeToControl(WizardForm, IsDark, PrimaryTextColor, SecondaryTextColor, CardBgColor, InputBgColor, PageBgColor);

  // 6b. Explicit RichEdit background & text-color refresh for InfoBeforeMemo / LicenseMemo
  if WizardForm.InfoBeforeMemo <> nil then
  begin
    if not g_RichEditInitialized then
    begin
      g_InfoBeforeOrigText := WizardForm.InfoBeforeMemo.Lines.Text;
      g_RichEditInitialized := True;
      g_LastRichEditDark := not IsDark;
    end;
    WizardForm.InfoBeforeMemo.StyleElements := [];
    WizardForm.InfoBeforeMemo.Color := InputBgColor;
    WizardForm.InfoBeforeMemo.Font.Color := PrimaryTextColor;
    SendMessageInt(WizardForm.InfoBeforeMemo.Handle, EM_SETBKGNDCOLOR, 0, InputBgColor);
    if g_LastRichEditDark <> IsDark then
    begin
      WizardForm.InfoBeforeMemo.RTFText := PlainTextToThemedRtf(g_InfoBeforeOrigText, IsDark);
      g_LastRichEditDark := IsDark;
    end;
  end;

  // 7. Explicit Styling for Custom Container Cards
  if PnlExistingInfo <> nil then
    PnlExistingInfo.Color := CardBgColor;

  if PnlThemeSelector <> nil then
    PnlThemeSelector.Color := CardBgColor;
  if LblThemeHeader <> nil then
    LblThemeHeader.Font.Color := PrimaryTextColor;
  if LblRbThemeDark <> nil then
  begin
    if IsDark then
      LblRbThemeDark.Font.Color := PrimaryTextColor
    else
      LblRbThemeDark.Font.Color := SecondaryTextColor;
  end;
  if LblRbThemeLight <> nil then
  begin
    if IsDark then
      LblRbThemeLight.Font.Color := SecondaryTextColor
    else
      LblRbThemeLight.Font.Color := PrimaryTextColor;
  end;
  if RbThemeDark <> nil then
    RbThemeDark.Color := CardBgColor;
  if RbThemeLight <> nil then
    RbThemeLight.Color := CardBgColor;

  if BbPanel <> nil then
    BbPanel.Color := CardBgColor;

  if IsDark then
  begin
    if BbTitleLabel <> nil then BbTitleLabel.Font.Color := DARK_TEXT_PRIMARY;
    if BbDescLabel <> nil then BbDescLabel.Font.Color := DARK_TEXT_SECONDARY;
    if BbCounterLabel <> nil then BbCounterLabel.Font.Color := DARK_ACCENT_BLUE;
    if FinishedSponsorPanel <> nil then FinishedSponsorPanel.Color := DARK_SPONSOR_BG;
    if SponsorTitle <> nil then SponsorTitle.Font.Color := DARK_SPONSOR_TITLE;
    if SponsorLabel <> nil then SponsorLabel.Font.Color := DARK_SPONSOR_TEXT;
  end
  else
  begin
    if BbTitleLabel <> nil then BbTitleLabel.Font.Color := LIGHT_TEXT_PRIMARY;
    if BbDescLabel <> nil then BbDescLabel.Font.Color := LIGHT_TEXT_SECONDARY;
    if BbCounterLabel <> nil then BbCounterLabel.Font.Color := LIGHT_ACCENT_BLUE;
    if FinishedSponsorPanel <> nil then FinishedSponsorPanel.Color := LIGHT_SPONSOR_BG;
    if SponsorTitle <> nil then SponsorTitle.Font.Color := LIGHT_SPONSOR_TITLE;
    if SponsorLabel <> nil then SponsorLabel.Font.Color := LIGHT_SPONSOR_TEXT;
  end;

  // Explicit styling for Custom Headings
  if CustomWelcomeTitle <> nil then CustomWelcomeTitle.Font.Color := PrimaryTextColor;
  if CustomWelcomeDesc <> nil then CustomWelcomeDesc.Font.Color := SecondaryTextColor;
  if CustomFinishedTitle <> nil then CustomFinishedTitle.Font.Color := PrimaryTextColor;
  if CustomFinishedDesc <> nil then CustomFinishedDesc.Font.Color := SecondaryTextColor;

  // Explicit styling for Existing Installation Detected Page
  if LblExistingInfo <> nil then LblExistingInfo.Font.Color := PrimaryTextColor;
  if LblRbUpgrade <> nil then LblRbUpgrade.Font.Color := PrimaryTextColor;
  if LblUpgradeDesc <> nil then LblUpgradeDesc.Font.Color := SecondaryTextColor;
  if LblRbCleanInstall <> nil then LblRbCleanInstall.Font.Color := PrimaryTextColor;
  if LblCleanDesc <> nil then LblCleanDesc.Font.Color := SecondaryTextColor;

  // Explicit styling for Installation Mode Selection Page
  if LblRbDefaults <> nil then LblRbDefaults.Font.Color := PrimaryTextColor;
  if LblDefaultsDesc <> nil then LblDefaultsDesc.Font.Color := SecondaryTextColor;
  if LblRbAdvanced <> nil then LblRbAdvanced.Font.Color := PrimaryTextColor;
  if LblAdvancedDesc <> nil then LblAdvancedDesc.Font.Color := SecondaryTextColor;

  // Explicit styling for Advanced Type Page
  if LblRbAdvStandard <> nil then LblRbAdvStandard.Font.Color := PrimaryTextColor;
  if LblAdvStandardDesc <> nil then LblAdvStandardDesc.Font.Color := SecondaryTextColor;
  if LblRbAdvPortable <> nil then LblRbAdvPortable.Font.Color := PrimaryTextColor;
  if LblAdvPortableDesc <> nil then LblAdvPortableDesc.Font.Color := SecondaryTextColor;

  // Surfaces of custom pages
  if (ExistingInstallPage <> nil) and (ExistingInstallPage.Surface <> nil) then
  begin
    ExistingInstallPage.Surface.Color := PageBgColor;
    ApplyThemeToControl(ExistingInstallPage.Surface, IsDark, PrimaryTextColor, SecondaryTextColor, CardBgColor, InputBgColor, PageBgColor);
  end;
  if (ModePage <> nil) and (ModePage.Surface <> nil) then
  begin
    ModePage.Surface.Color := PageBgColor;
    ApplyThemeToControl(ModePage.Surface, IsDark, PrimaryTextColor, SecondaryTextColor, CardBgColor, InputBgColor, PageBgColor);
  end;
  if (AdvTypePage <> nil) and (AdvTypePage.Surface <> nil) then
  begin
    AdvTypePage.Surface.Color := PageBgColor;
    ApplyThemeToControl(AdvTypePage.Surface, IsDark, PrimaryTextColor, SecondaryTextColor, CardBgColor, InputBgColor, PageBgColor);
  end;

  // Explicit styling for Start Menu "Don't create a Start Menu folder" Checkbox
  if LblNoIconsCheck <> nil then
    LblNoIconsCheck.Font.Color := PrimaryTextColor;
  if WizardForm.NoIconsCheck <> nil then
  begin
    WizardForm.NoIconsCheck.StyleElements := [];
    WizardForm.NoIconsCheck.ParentBackground := False;
    WizardForm.NoIconsCheck.Color := PageBgColor;
    WizardForm.NoIconsCheck.Font.Color := PrimaryTextColor;
  end;

  UpdateBillboardSlide(CurrentSlideIndex);
end;

procedure ResizeWelcomeElements;
var
  TargetLeft: Integer;
  AvailWidth: Integer;
begin
  if (CustomWelcomeTitle = nil) or (BbPanel = nil) then Exit;
  TargetLeft := WizardForm.WelcomeLabel1.Left;
  if TargetLeft < ScaleX(176) then TargetLeft := ScaleX(176);
  AvailWidth := WizardForm.WelcomePage.Width - TargetLeft - ScaleX(16);
  if AvailWidth < ScaleX(320) then AvailWidth := ScaleX(330);

  CustomWelcomeTitle.Left := TargetLeft;
  CustomWelcomeTitle.Top := ScaleY(12);
  CustomWelcomeTitle.Width := AvailWidth;
  CustomWelcomeTitle.Height := ScaleY(26);

  CustomWelcomeDesc.Left := TargetLeft;
  CustomWelcomeDesc.Top := ScaleY(42);
  CustomWelcomeDesc.Width := AvailWidth;
  CustomWelcomeDesc.Height := ScaleY(44);

  if PnlThemeSelector <> nil then
  begin
    PnlThemeSelector.Left := TargetLeft;
    PnlThemeSelector.Top := ScaleY(90);
    PnlThemeSelector.Width := AvailWidth;
    PnlThemeSelector.Height := ScaleY(28);
  end;

  BbPanel.Left := TargetLeft;
  BbPanel.Top := ScaleY(124);
  BbPanel.Width := AvailWidth;
  BbPanel.Height := ScaleY(166);

  if BbTitleLabel <> nil then
  begin
    BbTitleLabel.Left := ScaleX(12);
    BbTitleLabel.Top := ScaleY(8);
    BbTitleLabel.Width := BbPanel.Width - ScaleX(115);
    BbTitleLabel.Height := ScaleY(20);
    BbTitleLabel.ShowAccelChar := False;
  end;

  if BbCounterLabel <> nil then
  begin
    BbCounterLabel.Left := BbPanel.Width - ScaleX(95);
    BbCounterLabel.Top := ScaleY(8);
    BbCounterLabel.Width := ScaleX(85);
    BbCounterLabel.Height := ScaleY(18);
    BbCounterLabel.Alignment := taRightJustify;
    BbCounterLabel.ShowAccelChar := False;
  end;

  if BbDescLabel <> nil then
  begin
    BbDescLabel.Left := ScaleX(12);
    BbDescLabel.Top := ScaleY(32);
    BbDescLabel.Width := BbPanel.Width - ScaleX(24);
    BbDescLabel.Height := ScaleY(84);
    BbDescLabel.WordWrap := True;
    BbDescLabel.ShowAccelChar := False;
  end;

  if BbPrevBtn <> nil then
  begin
    BbPrevBtn.Left := ScaleX(12);
    BbPrevBtn.Top := ScaleY(124);
    BbPrevBtn.Width := ScaleX(76);
    BbPrevBtn.Height := ScaleY(28);
  end;

  if BbNextBtn <> nil then
  begin
    BbNextBtn.Left := ScaleX(96);
    BbNextBtn.Top := ScaleY(124);
    BbNextBtn.Width := ScaleX(76);
    BbNextBtn.Height := ScaleY(28);
  end;
end;

procedure ResizeFinishedElements;
var
  TargetLeft: Integer;
  AvailWidth: Integer;
begin
  if (CustomFinishedTitle = nil) or (FinishedSponsorPanel = nil) then Exit;
  TargetLeft := WizardForm.FinishedHeadingLabel.Left;
  if TargetLeft < ScaleX(176) then TargetLeft := ScaleX(176);
  AvailWidth := WizardForm.FinishedPage.Width - TargetLeft - ScaleX(16);
  if AvailWidth < ScaleX(320) then AvailWidth := ScaleX(330);

  CustomFinishedTitle.Left := TargetLeft;
  CustomFinishedTitle.Top := ScaleY(12);
  CustomFinishedTitle.Width := AvailWidth;
  CustomFinishedTitle.Height := ScaleY(46);

  CustomFinishedDesc.Left := TargetLeft;
  CustomFinishedDesc.Top := ScaleY(62);
  CustomFinishedDesc.Width := AvailWidth;
  CustomFinishedDesc.Height := ScaleY(36);

  FinishedSponsorPanel.Left := TargetLeft;
  FinishedSponsorPanel.Top := ScaleY(104);
  FinishedSponsorPanel.Width := AvailWidth;
  FinishedSponsorPanel.Height := ScaleY(150);

  if SponsorTitle <> nil then
  begin
    SponsorTitle.Left := ScaleX(12);
    SponsorTitle.Top := ScaleY(10);
    SponsorTitle.Width := FinishedSponsorPanel.Width - ScaleX(24);
    SponsorTitle.Height := ScaleY(18);
    SponsorTitle.ShowAccelChar := False;
  end;

  if SponsorLabel <> nil then
  begin
    SponsorLabel.Left := ScaleX(12);
    SponsorLabel.Top := ScaleY(30);
    SponsorLabel.Width := FinishedSponsorPanel.Width - ScaleX(24);
    SponsorLabel.Height := ScaleY(56);
    SponsorLabel.ShowAccelChar := False;
  end;

  if BtnSponsorDonate <> nil then
  begin
    BtnSponsorDonate.Left := ScaleX(12);
    BtnSponsorDonate.Top := ScaleY(96);
    BtnSponsorDonate.Width := FinishedSponsorPanel.Width - ScaleX(24);
    BtnSponsorDonate.Height := ScaleY(32);
    BtnSponsorDonate.Caption := '💚  Sponsor & Support Development (GitHub)';
  end;

  if WizardForm.RunList <> nil then
  begin
    WizardForm.RunList.Left := FinishedSponsorPanel.Left;
    WizardForm.RunList.Top := FinishedSponsorPanel.Top + FinishedSponsorPanel.Height + ScaleY(8);
    WizardForm.RunList.Width := FinishedSponsorPanel.Width;
    WizardForm.RunList.Height := ScaleY(36);
  end;
end;

// ==============================================================================
// WIZARD INITIALIZATION
// ==============================================================================
procedure InitializeWizard;
var
  PageWidth: Integer;
  SmallLogoW: Integer;
begin
  PageWidth := ScaleX(405);
  CurrentThemeIsDark := IsDarkInstallMode;
  ThemeInitialized := True;

  // A. SCAN SYSTEM FOR EXISTING INSTALLATIONS
  ScanForExistingInstallation;

  // B. CREATE EXISTING INSTALLATION DETECTED PAGE
  ExistingInstallPage := CreateCustomPage(wpWelcome, 'Existing Installation Detected', 'Choose how to handle the existing copy of URU on this system');

  PnlExistingInfo := TPanel.Create(ExistingInstallPage);
  PnlExistingInfo.Parent := ExistingInstallPage.Surface;
  PnlExistingInfo.Left := ScaleX(8);
  PnlExistingInfo.Top := ScaleY(4);
  PnlExistingInfo.Width := ScaleX(405);
  PnlExistingInfo.Height := ScaleY(54);
  PnlExistingInfo.BevelKind := bkFlat;
  PnlExistingInfo.BevelOuter := bvNone;
  PnlExistingInfo.ParentBackground := False;

  LblExistingInfo := TLabel.Create(PnlExistingInfo);
  LblExistingInfo.Parent := PnlExistingInfo;
  LblExistingInfo.AutoSize := False;
  LblExistingInfo.ShowAccelChar := False;
  LblExistingInfo.Left := ScaleX(12);
  LblExistingInfo.Top := ScaleY(6);
  LblExistingInfo.Width := ScaleX(380);
  LblExistingInfo.Height := ScaleY(42);
  LblExistingInfo.Caption :=
    'Previous URU installation detected:' + #13#10 +
    '📁 Path: ' + ExistingInstallPath + #13#10 +
    '🏷️ Version: ' + ExistingVersion;

  // 1. Upgrade / In-Place Radio Button + Separate TLabel for guaranteed high contrast
  RbUpgrade := TNewRadioButton.Create(ExistingInstallPage);
  RbUpgrade.Parent := ExistingInstallPage.Surface;
  RbUpgrade.Left := ScaleX(8);
  RbUpgrade.Top := ScaleY(68);
  RbUpgrade.Width := ScaleX(20);
  RbUpgrade.Height := ScaleY(20);
  RbUpgrade.Caption := '';
  RbUpgrade.Checked := True;

  LblRbUpgrade := TLabel.Create(ExistingInstallPage);
  LblRbUpgrade.Parent := ExistingInstallPage.Surface;
  LblRbUpgrade.AutoSize := False;
  LblRbUpgrade.ShowAccelChar := False;
  LblRbUpgrade.Left := ScaleX(32);
  LblRbUpgrade.Top := ScaleY(70);
  LblRbUpgrade.Width := ScaleX(380);
  LblRbUpgrade.Height := ScaleY(18);
  LblRbUpgrade.Font.Style := [fsBold];
  LblRbUpgrade.Font.Size := 9;
  LblRbUpgrade.Caption := '🔄 Upgrade / In-Place Update (Recommended)';
  LblRbUpgrade.Cursor := crHandPoint;
  LblRbUpgrade.OnClick := @OnUpgradeClick;

  LblUpgradeDesc := TLabel.Create(ExistingInstallPage);
  LblUpgradeDesc.Parent := ExistingInstallPage.Surface;
  LblUpgradeDesc.AutoSize := False;
  LblUpgradeDesc.WordWrap := True;
  LblUpgradeDesc.ShowAccelChar := False;
  LblUpgradeDesc.Left := ScaleX(32);
  LblUpgradeDesc.Top := ScaleY(92);
  LblUpgradeDesc.Width := ScaleX(380);
  LblUpgradeDesc.Height := ScaleY(38);
  LblUpgradeDesc.Caption :=
    'Updates all core executables and libraries to v{#AppVersion}. Your personal configuration and settings are preserved.';

  // 2. Clean Install Radio Button + Separate TLabel
  RbCleanInstall := TNewRadioButton.Create(ExistingInstallPage);
  RbCleanInstall.Parent := ExistingInstallPage.Surface;
  RbCleanInstall.Left := ScaleX(8);
  RbCleanInstall.Top := ScaleY(138);
  RbCleanInstall.Width := ScaleX(20);
  RbCleanInstall.Height := ScaleY(20);
  RbCleanInstall.Caption := '';

  LblRbCleanInstall := TLabel.Create(ExistingInstallPage);
  LblRbCleanInstall.Parent := ExistingInstallPage.Surface;
  LblRbCleanInstall.AutoSize := False;
  LblRbCleanInstall.ShowAccelChar := False;
  LblRbCleanInstall.Left := ScaleX(32);
  LblRbCleanInstall.Top := ScaleY(140);
  LblRbCleanInstall.Width := ScaleX(380);
  LblRbCleanInstall.Height := ScaleY(18);
  LblRbCleanInstall.Font.Style := [fsBold];
  LblRbCleanInstall.Font.Size := 9;
  LblRbCleanInstall.Caption := '🧹 Clean Installation';
  LblRbCleanInstall.Cursor := crHandPoint;
  LblRbCleanInstall.OnClick := @OnCleanInstallClick;

  LblCleanDesc := TLabel.Create(ExistingInstallPage);
  LblCleanDesc.Parent := ExistingInstallPage.Surface;
  LblCleanDesc.AutoSize := False;
  LblCleanDesc.WordWrap := True;
  LblCleanDesc.ShowAccelChar := False;
  LblCleanDesc.Left := ScaleX(32);
  LblCleanDesc.Top := ScaleY(162);
  LblCleanDesc.Width := ScaleX(380);
  LblCleanDesc.Height := ScaleY(38);
  LblCleanDesc.Caption :=
    'Completely unregisters and cleans out the previous installation before installing a fresh, pristine copy of URU.';

  // C. CREATE MODE SELECTION PAGE (Defaults vs Advanced)
  ModePage := CreateCustomPage(ExistingInstallPage.ID, 'Installation Mode', 'Choose how you would like to install URU - Universal aRchiving Utility');

  RbDefaults := TNewRadioButton.Create(ModePage);
  RbDefaults.Parent := ModePage.Surface;
  RbDefaults.Left := ScaleX(8);
  RbDefaults.Top := ScaleY(14);
  RbDefaults.Width := ScaleX(20);
  RbDefaults.Height := ScaleY(20);
  RbDefaults.Caption := '';
  RbDefaults.Checked := True;

  LblRbDefaults := TLabel.Create(ModePage);
  LblRbDefaults.Parent := ModePage.Surface;
  LblRbDefaults.AutoSize := False;
  LblRbDefaults.ShowAccelChar := False;
  LblRbDefaults.Left := ScaleX(32);
  LblRbDefaults.Top := ScaleY(16);
  LblRbDefaults.Width := ScaleX(380);
  LblRbDefaults.Height := ScaleY(18);
  LblRbDefaults.Font.Style := [fsBold];
  LblRbDefaults.Font.Size := 10;
  LblRbDefaults.Caption := 'Default Settings (Recommended)';
  LblRbDefaults.Cursor := crHandPoint;
  LblRbDefaults.OnClick := @OnDefaultsClick;

  LblDefaultsDesc := TLabel.Create(ModePage);
  LblDefaultsDesc.Parent := ModePage.Surface;
  LblDefaultsDesc.AutoSize := False;
  LblDefaultsDesc.WordWrap := True;
  LblDefaultsDesc.ShowAccelChar := False;
  LblDefaultsDesc.Left := ScaleX(32);
  LblDefaultsDesc.Top := ScaleY(38);
  LblDefaultsDesc.Width := ScaleX(380);
  LblDefaultsDesc.Height := ScaleY(48);
  LblDefaultsDesc.Caption :=
    'Fast, recommended setup with complete Windows integration. Installs Desktop GUI, CLI in PATH, Explorer context menus, and archive file associations (.zur, .zip, .tar).';

  RbAdvanced := TNewRadioButton.Create(ModePage);
  RbAdvanced.Parent := ModePage.Surface;
  RbAdvanced.Left := ScaleX(8);
  RbAdvanced.Top := ScaleY(96);
  RbAdvanced.Width := ScaleX(20);
  RbAdvanced.Height := ScaleY(20);
  RbAdvanced.Caption := '';

  LblRbAdvanced := TLabel.Create(ModePage);
  LblRbAdvanced.Parent := ModePage.Surface;
  LblRbAdvanced.AutoSize := False;
  LblRbAdvanced.ShowAccelChar := False;
  LblRbAdvanced.Left := ScaleX(32);
  LblRbAdvanced.Top := ScaleY(98);
  LblRbAdvanced.Width := ScaleX(380);
  LblRbAdvanced.Height := ScaleY(18);
  LblRbAdvanced.Font.Style := [fsBold];
  LblRbAdvanced.Font.Size := 10;
  LblRbAdvanced.Caption := 'Advanced Installation';
  LblRbAdvanced.Cursor := crHandPoint;
  LblRbAdvanced.OnClick := @OnAdvancedClick;

  LblAdvancedDesc := TLabel.Create(ModePage);
  LblAdvancedDesc.Parent := ModePage.Surface;
  LblAdvancedDesc.AutoSize := False;
  LblAdvancedDesc.WordWrap := True;
  LblAdvancedDesc.ShowAccelChar := False;
  LblAdvancedDesc.Left := ScaleX(32);
  LblAdvancedDesc.Top := ScaleY(120);
  LblAdvancedDesc.Width := ScaleX(380);
  LblAdvancedDesc.Height := ScaleY(48);
  LblAdvancedDesc.Caption :=
    'Full granular control: Choose between System Installation and Portable Installation, select target folder, shortcuts, and integrations.';

  // D. CREATE ADVANCED TYPE PAGE (System vs Portable)
  AdvTypePage := CreateCustomPage(ModePage.ID, 'Advanced Setup Type', 'Select the target deployment architecture');

  RbAdvStandard := TNewRadioButton.Create(AdvTypePage);
  RbAdvStandard.Parent := AdvTypePage.Surface;
  RbAdvStandard.Left := ScaleX(8);
  RbAdvStandard.Top := ScaleY(14);
  RbAdvStandard.Width := ScaleX(20);
  RbAdvStandard.Height := ScaleY(20);
  RbAdvStandard.Caption := '';
  RbAdvStandard.Checked := True;

  LblRbAdvStandard := TLabel.Create(AdvTypePage);
  LblRbAdvStandard.Parent := AdvTypePage.Surface;
  LblRbAdvStandard.AutoSize := False;
  LblRbAdvStandard.ShowAccelChar := False;
  LblRbAdvStandard.Left := ScaleX(32);
  LblRbAdvStandard.Top := ScaleY(16);
  LblRbAdvStandard.Width := ScaleX(380);
  LblRbAdvStandard.Height := ScaleY(18);
  LblRbAdvStandard.Font.Style := [fsBold];
  LblRbAdvStandard.Font.Size := 10;
  LblRbAdvStandard.Caption := 'System Installation';
  LblRbAdvStandard.Cursor := crHandPoint;
  LblRbAdvStandard.OnClick := @OnAdvStandardClick;

  LblAdvStandardDesc := TLabel.Create(AdvTypePage);
  LblAdvStandardDesc.Parent := AdvTypePage.Surface;
  LblAdvStandardDesc.AutoSize := False;
  LblAdvStandardDesc.WordWrap := True;
  LblAdvStandardDesc.ShowAccelChar := False;
  LblAdvStandardDesc.Left := ScaleX(32);
  LblAdvStandardDesc.Top := ScaleY(38);
  LblAdvStandardDesc.Width := ScaleX(380);
  LblAdvStandardDesc.Height := ScaleY(48);
  LblAdvStandardDesc.Caption :=
    'Installs into your system directory, registers an uninstaller in Windows Apps & Features, and enables Explorer right-click integration and shortcuts.';

  RbAdvPortable := TNewRadioButton.Create(AdvTypePage);
  RbAdvPortable.Parent := AdvTypePage.Surface;
  RbAdvPortable.Left := ScaleX(8);
  RbAdvPortable.Top := ScaleY(96);
  RbAdvPortable.Width := ScaleX(20);
  RbAdvPortable.Height := ScaleY(20);
  RbAdvPortable.Caption := '';

  LblRbAdvPortable := TLabel.Create(AdvTypePage);
  LblRbAdvPortable.Parent := AdvTypePage.Surface;
  LblRbAdvPortable.AutoSize := False;
  LblRbAdvPortable.ShowAccelChar := False;
  LblRbAdvPortable.Left := ScaleX(32);
  LblRbAdvPortable.Top := ScaleY(98);
  LblRbAdvPortable.Width := ScaleX(380);
  LblRbAdvPortable.Height := ScaleY(18);
  LblRbAdvPortable.Font.Style := [fsBold];
  LblRbAdvPortable.Font.Size := 10;
  LblRbAdvPortable.Caption := 'Portable Installation';
  LblRbAdvPortable.Cursor := crHandPoint;
  LblRbAdvPortable.OnClick := @OnAdvPortableClick;

  LblAdvPortableDesc := TLabel.Create(AdvTypePage);
  LblAdvPortableDesc.Parent := AdvTypePage.Surface;
  LblAdvPortableDesc.AutoSize := False;
  LblAdvPortableDesc.WordWrap := True;
  LblAdvPortableDesc.ShowAccelChar := False;
  LblAdvPortableDesc.Left := ScaleX(32);
  LblAdvPortableDesc.Top := ScaleY(120);
  LblAdvPortableDesc.Width := ScaleX(380);
  LblAdvPortableDesc.Height := ScaleY(48);
  LblAdvPortableDesc.Caption :=
    'Extracts a clean, self-contained portable folder (ideal for USB flash drives or external SSDs). Skips all registry modifications, shortcuts, and shell extensions.';

  // E. CREATE CUSTOM WELCOME HEADINGS, THEME TOGGLE & FEATURE SHOWCASE
  WizardForm.WelcomeLabel1.Visible := False;
  WizardForm.WelcomeLabel2.Visible := False;

  CustomWelcomeTitle := TLabel.Create(WizardForm.WelcomePage);
  CustomWelcomeTitle.Parent := WizardForm.WelcomePage;
  CustomWelcomeTitle.AutoSize := False;
  CustomWelcomeTitle.WordWrap := True;
  CustomWelcomeTitle.ShowAccelChar := False;
  CustomWelcomeTitle.Left := ScaleX(176);
  CustomWelcomeTitle.Top := ScaleY(12);
  CustomWelcomeTitle.Width := ScaleX(300);
  CustomWelcomeTitle.Height := ScaleY(26);
  CustomWelcomeTitle.Font.Size := 12;
  CustomWelcomeTitle.Font.Style := [fsBold];
  CustomWelcomeTitle.Caption := 'Welcome to the URU Setup Wizard';

  CustomWelcomeDesc := TLabel.Create(WizardForm.WelcomePage);
  CustomWelcomeDesc.Parent := WizardForm.WelcomePage;
  CustomWelcomeDesc.AutoSize := False;
  CustomWelcomeDesc.WordWrap := True;
  CustomWelcomeDesc.ShowAccelChar := False;
  CustomWelcomeDesc.Left := ScaleX(176);
  CustomWelcomeDesc.Top := ScaleY(42);
  CustomWelcomeDesc.Width := ScaleX(300);
  CustomWelcomeDesc.Height := ScaleY(44);
  CustomWelcomeDesc.Caption :=
    'This will install URU - Universal aRchiving Utility {#AppVersion} on your computer.' + #13#10 +
    'Click Next to continue, or Cancel to exit Setup.';

  // Theme Selector Card on Welcome Page
  PnlThemeSelector := TPanel.Create(WizardForm.WelcomePage);
  PnlThemeSelector.Parent := WizardForm.WelcomePage;
  PnlThemeSelector.Left := ScaleX(176);
  PnlThemeSelector.Top := ScaleY(90);
  PnlThemeSelector.Width := ScaleX(300);
  PnlThemeSelector.Height := ScaleY(28);
  PnlThemeSelector.BevelKind := bkFlat;
  PnlThemeSelector.BevelOuter := bvNone;
  PnlThemeSelector.ParentBackground := False;

  LblThemeHeader := TLabel.Create(PnlThemeSelector);
  LblThemeHeader.Parent := PnlThemeSelector;
  LblThemeHeader.AutoSize := False;
  LblThemeHeader.ShowAccelChar := False;
  LblThemeHeader.Left := ScaleX(8);
  LblThemeHeader.Top := ScaleY(6);
  LblThemeHeader.Width := ScaleX(85);
  LblThemeHeader.Height := ScaleY(16);
  LblThemeHeader.Font.Style := [fsBold];
  LblThemeHeader.Font.Size := 8;
  LblThemeHeader.Caption := 'Setup Theme:';

  RbThemeDark := TNewRadioButton.Create(PnlThemeSelector);
  RbThemeDark.Parent := PnlThemeSelector;
  RbThemeDark.Left := ScaleX(96);
  RbThemeDark.Top := ScaleY(6);
  RbThemeDark.Width := ScaleX(16);
  RbThemeDark.Height := ScaleY(16);
  RbThemeDark.Caption := '';
  RbThemeDark.Checked := CurrentThemeIsDark;
  RbThemeDark.OnClick := @OnThemeRadioClick;

  LblRbThemeDark := TLabel.Create(PnlThemeSelector);
  LblRbThemeDark.Parent := PnlThemeSelector;
  LblRbThemeDark.AutoSize := False;
  LblRbThemeDark.ShowAccelChar := False;
  LblRbThemeDark.Left := ScaleX(116);
  LblRbThemeDark.Top := ScaleY(6);
  LblRbThemeDark.Width := ScaleX(65);
  LblRbThemeDark.Height := ScaleY(16);
  LblRbThemeDark.Font.Size := 8;
  LblRbThemeDark.Caption := '🌙 Dark';
  LblRbThemeDark.Cursor := crHandPoint;
  LblRbThemeDark.OnClick := @OnThemeDarkLblClick;

  RbThemeLight := TNewRadioButton.Create(PnlThemeSelector);
  RbThemeLight.Parent := PnlThemeSelector;
  RbThemeLight.Left := ScaleX(185);
  RbThemeLight.Top := ScaleY(6);
  RbThemeLight.Width := ScaleX(16);
  RbThemeLight.Height := ScaleY(16);
  RbThemeLight.Caption := '';
  RbThemeLight.Checked := not CurrentThemeIsDark;
  RbThemeLight.OnClick := @OnThemeRadioClick;

  LblRbThemeLight := TLabel.Create(PnlThemeSelector);
  LblRbThemeLight.Parent := PnlThemeSelector;
  LblRbThemeLight.AutoSize := False;
  LblRbThemeLight.ShowAccelChar := False;
  LblRbThemeLight.Left := ScaleX(205);
  LblRbThemeLight.Top := ScaleY(6);
  LblRbThemeLight.Width := ScaleX(65);
  LblRbThemeLight.Height := ScaleY(16);
  LblRbThemeLight.Font.Size := 8;
  LblRbThemeLight.Caption := '☀️ Light';
  LblRbThemeLight.Cursor := crHandPoint;
  LblRbThemeLight.OnClick := @OnThemeLightLblClick;

  // Feature Showcase Billboard Card
  BbPanel := TPanel.Create(WizardForm.WelcomePage);
  BbPanel.Parent := WizardForm.WelcomePage;
  BbPanel.Left := ScaleX(176);
  BbPanel.Top := ScaleY(124);
  BbPanel.Width := ScaleX(300);
  BbPanel.Height := ScaleY(166);
  BbPanel.BevelKind := bkFlat;
  BbPanel.BevelOuter := bvNone;
  BbPanel.ParentBackground := False;

  BbTitleLabel := TLabel.Create(BbPanel);
  BbTitleLabel.Parent := BbPanel;
  BbTitleLabel.AutoSize := False;
  BbTitleLabel.ShowAccelChar := False;
  BbTitleLabel.Left := ScaleX(12);
  BbTitleLabel.Top := ScaleY(8);
  BbTitleLabel.Width := ScaleX(195);
  BbTitleLabel.Height := ScaleY(18);
  BbTitleLabel.Font.Style := [fsBold];
  BbTitleLabel.Font.Size := 9;

  BbCounterLabel := TLabel.Create(BbPanel);
  BbCounterLabel.Parent := BbPanel;
  BbCounterLabel.AutoSize := False;
  BbCounterLabel.ShowAccelChar := False;
  BbCounterLabel.Left := ScaleX(215);
  BbCounterLabel.Top := ScaleY(8);
  BbCounterLabel.Width := ScaleX(75);
  BbCounterLabel.Height := ScaleY(16);
  BbCounterLabel.Alignment := taRightJustify;
  BbCounterLabel.Font.Size := 8;
  BbCounterLabel.Font.Style := [fsBold];

  BbDescLabel := TLabel.Create(BbPanel);
  BbDescLabel.Parent := BbPanel;
  BbDescLabel.AutoSize := False;
  BbDescLabel.WordWrap := True;
  BbDescLabel.ShowAccelChar := False;
  BbDescLabel.Left := ScaleX(12);
  BbDescLabel.Top := ScaleY(30);
  BbDescLabel.Width := ScaleX(276);
  BbDescLabel.Height := ScaleY(84);
  BbDescLabel.Font.Size := 9;

  BbPrevBtn := TNewButton.Create(BbPanel);
  BbPrevBtn.Parent := BbPanel;
  BbPrevBtn.Left := ScaleX(12);
  BbPrevBtn.Top := ScaleY(124);
  BbPrevBtn.Width := ScaleX(76);
  BbPrevBtn.Height := ScaleY(28);
  BbPrevBtn.Caption := '◀ Prev';
  BbPrevBtn.OnClick := @OnPrevSlideClick;

  BbNextBtn := TNewButton.Create(BbPanel);
  BbNextBtn.Parent := BbPanel;
  BbNextBtn.Left := ScaleX(96);
  BbNextBtn.Top := ScaleY(124);
  BbNextBtn.Width := ScaleX(76);
  BbNextBtn.Height := ScaleY(28);
  BbNextBtn.Caption := 'Next ▶';
  BbNextBtn.OnClick := @OnNextSlideClick;

  CurrentSlideIndex := 0;
  UpdateBillboardSlide(0);

  // F. CREATE CUSTOM FINISHED HEADINGS & SPONSOR CALLOUT CARD
  WizardForm.FinishedHeadingLabel.Visible := False;
  WizardForm.FinishedLabel.Visible := False;

  CustomFinishedTitle := TLabel.Create(WizardForm.FinishedPage);
  CustomFinishedTitle.Parent := WizardForm.FinishedPage;
  CustomFinishedTitle.AutoSize := False;
  CustomFinishedTitle.WordWrap := True;
  CustomFinishedTitle.ShowAccelChar := False;
  CustomFinishedTitle.Left := ScaleX(176);
  CustomFinishedTitle.Top := ScaleY(12);
  CustomFinishedTitle.Width := ScaleX(300);
  CustomFinishedTitle.Height := ScaleY(46);
  CustomFinishedTitle.Font.Size := 12;
  CustomFinishedTitle.Font.Style := [fsBold];
  CustomFinishedTitle.Caption := 'Completing the URU Setup Wizard';

  CustomFinishedDesc := TLabel.Create(WizardForm.FinishedPage);
  CustomFinishedDesc.Parent := WizardForm.FinishedPage;
  CustomFinishedDesc.AutoSize := False;
  CustomFinishedDesc.WordWrap := True;
  CustomFinishedDesc.ShowAccelChar := False;
  CustomFinishedDesc.Left := ScaleX(176);
  CustomFinishedDesc.Top := ScaleY(62);
  CustomFinishedDesc.Width := ScaleX(300);
  CustomFinishedDesc.Height := ScaleY(36);
  CustomFinishedDesc.Caption :=
    'Setup has completed installing URU on your computer.' + #13#10 +
    'Click Finish to complete installation.';

  FinishedSponsorPanel := TPanel.Create(WizardForm.FinishedPage);
  FinishedSponsorPanel.Parent := WizardForm.FinishedPage;
  FinishedSponsorPanel.ParentBackground := False;
  FinishedSponsorPanel.BevelKind := bkFlat;
  FinishedSponsorPanel.BevelOuter := bvNone;
  FinishedSponsorPanel.Left := ScaleX(176);
  FinishedSponsorPanel.Top := ScaleY(104);
  FinishedSponsorPanel.Width := ScaleX(300);
  FinishedSponsorPanel.Height := ScaleY(138);

  SponsorTitle := TLabel.Create(FinishedSponsorPanel);
  SponsorTitle.Parent := FinishedSponsorPanel;
  SponsorTitle.AutoSize := False;
  SponsorTitle.ShowAccelChar := False;
  SponsorTitle.Left := ScaleX(12);
  SponsorTitle.Top := ScaleY(8);
  SponsorTitle.Width := ScaleX(276);
  SponsorTitle.Height := ScaleY(18);
  SponsorTitle.Font.Style := [fsBold];
  SponsorTitle.Font.Size := 9;
  SponsorTitle.Caption := 'Universal aRchiving Utility (URU) Development';

  SponsorLabel := TLabel.Create(FinishedSponsorPanel);
  SponsorLabel.Parent := FinishedSponsorPanel;
  SponsorLabel.AutoSize := False;
  SponsorLabel.WordWrap := True;
  SponsorLabel.ShowAccelChar := False;
  SponsorLabel.Left := ScaleX(12);
  SponsorLabel.Top := ScaleY(28);
  SponsorLabel.Width := ScaleX(276);
  SponsorLabel.Height := ScaleY(60);
  SponsorLabel.Font.Size := 8;
  SponsorLabel.Caption :=
    'URU is proudly developed as free, open-source software by Project Architect Saleesh. ' +
    'Support continuous algorithmic research, hardware SIMD optimizations, and maintenance.';

  BtnSponsorDonate := TNewButton.Create(FinishedSponsorPanel);
  BtnSponsorDonate.Parent := FinishedSponsorPanel;
  BtnSponsorDonate.Left := ScaleX(12);
  BtnSponsorDonate.Top := ScaleY(96);
  BtnSponsorDonate.Width := FinishedSponsorPanel.Width - ScaleX(24);
  BtnSponsorDonate.Height := ScaleY(32);
  BtnSponsorDonate.Caption := '💚  Sponsor & Support Development (GitHub)';
  BtnSponsorDonate.OnClick := @OnSponsorButtonClick;

  if WizardForm.RunList <> nil then
  begin
    WizardForm.RunList.Left := FinishedSponsorPanel.Left;
    WizardForm.RunList.Top := FinishedSponsorPanel.Top + FinishedSponsorPanel.Height + ScaleY(8);
    WizardForm.RunList.Width := FinishedSponsorPanel.Width;
    WizardForm.RunList.Height := ScaleY(36);
  end;

  // High-contrast label for "Don't create a Start Menu folder" checkbox
  if WizardForm.NoIconsCheck <> nil then
  begin
    LblNoIconsCheck := TLabel.Create(WizardForm);
    LblNoIconsCheck.Parent := WizardForm.NoIconsCheck.Parent;
    LblNoIconsCheck.Left := WizardForm.NoIconsCheck.Left + ScaleX(20);
    LblNoIconsCheck.Top := WizardForm.NoIconsCheck.Top + ScaleY(1);
    LblNoIconsCheck.AutoSize := True;
    LblNoIconsCheck.Caption := WizardForm.NoIconsCheck.Caption;
    LblNoIconsCheck.Cursor := crHandPoint;
    LblNoIconsCheck.OnClick := @OnNoIconsCheckLabelClick;

    WizardForm.NoIconsCheck.Caption := '';
    WizardForm.NoIconsCheck.Width := ScaleX(18);
    WizardForm.NoIconsCheck.StyleElements := [];
    WizardForm.NoIconsCheck.ParentBackground := False;
  end;

  // Prepare DPI-matched Dark / Light Header Logo assets before initial theme pass
  if WizardForm.WizardSmallBitmapImage <> nil then
  begin
    g_DarkSmallBmpPath := ExpandConstant('{tmp}\wizard_small_dark.bmp');
    WizardForm.WizardSmallBitmapImage.Bitmap.SaveToFile(g_DarkSmallBmpPath);

    if WizardForm.WizardSmallBitmapImage.Bitmap.Width > 0 then
      SmallLogoW := WizardForm.WizardSmallBitmapImage.Bitmap.Width
    else
      SmallLogoW := WizardForm.WizardSmallBitmapImage.Width;

    if SmallLogoW <= 68 then
      g_LightSmallBmpPath := 'wizard_small_light.bmp'
    else if SmallLogoW <= 96 then
      g_LightSmallBmpPath := 'wizard_small_light_150.bmp'
    else if SmallLogoW <= 124 then
      g_LightSmallBmpPath := 'wizard_small_light_200.bmp'
    else if SmallLogoW <= 151 then
      g_LightSmallBmpPath := 'wizard_small_light_250.bmp'
    else
      g_LightSmallBmpPath := 'wizard_small_light_300.bmp';

    ExtractTemporaryFile(g_LightSmallBmpPath);
    g_LightSmallBmpPath := ExpandConstant('{tmp}\') + g_LightSmallBmpPath;
  end;

  // Sizing and positioning setup
  ResizeWelcomeElements;

  // Apply complete theme styling to all controls
  ApplyModernTheme;
end;

procedure CurPageChanged(CurPageID: Integer);
var
  TargetWidth: Integer;
begin
  ApplyModernTheme;

  if (CurPageID = wpInfoBefore) and (WizardForm.InfoBeforeMemo <> nil) then
  begin
    WizardForm.InfoBeforeMemo.StyleElements := [];
    if CurrentThemeIsDark then
    begin
      WizardForm.InfoBeforeMemo.Color := DARK_INPUT_BG;
      WizardForm.InfoBeforeMemo.Font.Color := DARK_TEXT_PRIMARY;
      SendMessageInt(WizardForm.InfoBeforeMemo.Handle, EM_SETBKGNDCOLOR, 0, DARK_INPUT_BG);
    end
    else
    begin
      WizardForm.InfoBeforeMemo.Color := LIGHT_INPUT_BG;
      WizardForm.InfoBeforeMemo.Font.Color := LIGHT_TEXT_PRIMARY;
      SendMessageInt(WizardForm.InfoBeforeMemo.Handle, EM_SETBKGNDCOLOR, 0, LIGHT_INPUT_BG);
    end;
    if g_RichEditInitialized then
      WizardForm.InfoBeforeMemo.RTFText := PlainTextToThemedRtf(g_InfoBeforeOrigText, CurrentThemeIsDark);
  end;

  if WizardForm.PageNameLabel <> nil then
  begin
    WizardForm.PageNameLabel.StyleElements := [];
    if CurrentThemeIsDark then
      WizardForm.PageNameLabel.Font.Color := DARK_TEXT_PRIMARY
    else
      WizardForm.PageNameLabel.Font.Color := LIGHT_TEXT_PRIMARY;
    WizardForm.PageNameLabel.Font.Style := [fsBold];
  end;

  if WizardForm.PageDescriptionLabel <> nil then
  begin
    WizardForm.PageDescriptionLabel.StyleElements := [];
    if CurrentThemeIsDark then
      WizardForm.PageDescriptionLabel.Font.Color := DARK_TEXT_SECONDARY
    else
      WizardForm.PageDescriptionLabel.Font.Color := LIGHT_TEXT_SECONDARY;
  end;

  if CurPageID = wpFinished then
  begin
    WizardForm.FinishedHeadingLabel.Visible := False;
    WizardForm.FinishedLabel.Visible := False;
    ResizeFinishedElements;
  end
  else if CurPageID = wpWelcome then
  begin
    WizardForm.WelcomeLabel1.Visible := False;
    WizardForm.WelcomeLabel2.Visible := False;
    ResizeWelcomeElements;
  end
  else if (ExistingInstallPage <> nil) and (CurPageID = ExistingInstallPage.ID) then
  begin
    TargetWidth := ExistingInstallPage.Surface.Width - ScaleX(48);
    if TargetWidth < ScaleX(400) then TargetWidth := ScaleX(410);

    if PnlExistingInfo <> nil then PnlExistingInfo.Width := TargetWidth + ScaleX(32);
    if LblExistingInfo <> nil then LblExistingInfo.Width := TargetWidth + ScaleX(8);
    if LblRbUpgrade <> nil then LblRbUpgrade.Width := TargetWidth;
    if LblUpgradeDesc <> nil then
    begin
      LblUpgradeDesc.Width := TargetWidth;
      LblUpgradeDesc.Height := ScaleY(44);
    end;
    if LblRbCleanInstall <> nil then LblRbCleanInstall.Width := TargetWidth;
    if LblCleanDesc <> nil then
    begin
      LblCleanDesc.Width := TargetWidth;
      LblCleanDesc.Height := ScaleY(44);
    end;
  end
  else if (ModePage <> nil) and (CurPageID = ModePage.ID) then
  begin
    TargetWidth := ModePage.Surface.Width - ScaleX(48);
    if TargetWidth < ScaleX(400) then TargetWidth := ScaleX(410);

    if LblRbDefaults <> nil then LblRbDefaults.Width := TargetWidth;
    if LblDefaultsDesc <> nil then
    begin
      LblDefaultsDesc.Width := TargetWidth;
      LblDefaultsDesc.Height := ScaleY(52);
    end;
    if LblRbAdvanced <> nil then LblRbAdvanced.Width := TargetWidth;
    if LblAdvancedDesc <> nil then
    begin
      LblAdvancedDesc.Width := TargetWidth;
      LblAdvancedDesc.Height := ScaleY(52);
    end;
  end
  else if (AdvTypePage <> nil) and (CurPageID = AdvTypePage.ID) then
  begin
    TargetWidth := AdvTypePage.Surface.Width - ScaleX(48);
    if TargetWidth < ScaleX(400) then TargetWidth := ScaleX(410);

    if LblRbAdvStandard <> nil then LblRbAdvStandard.Width := TargetWidth;
    if LblAdvStandardDesc <> nil then
    begin
      LblAdvStandardDesc.Width := TargetWidth;
      LblAdvStandardDesc.Height := ScaleY(52);
    end;
    if LblRbAdvPortable <> nil then LblRbAdvPortable.Width := TargetWidth;
    if LblAdvPortableDesc <> nil then
    begin
      LblAdvPortableDesc.Width := TargetWidth;
      LblAdvPortableDesc.Height := ScaleY(52);
    end;
  end
  else if CurPageID = wpSelectProgramGroup then
  begin
    if WizardForm.NoIconsCheck <> nil then
    begin
      if LblNoIconsCheck = nil then
      begin
        LblNoIconsCheck := TLabel.Create(WizardForm);
        LblNoIconsCheck.Parent := WizardForm.NoIconsCheck.Parent;
        LblNoIconsCheck.Cursor := crHandPoint;
        LblNoIconsCheck.OnClick := @OnNoIconsCheckLabelClick;
      end;
      LblNoIconsCheck.Left := WizardForm.NoIconsCheck.Left + ScaleX(20);
      LblNoIconsCheck.Top := WizardForm.NoIconsCheck.Top + ScaleY(1);
      LblNoIconsCheck.AutoSize := True;
      if (WizardForm.NoIconsCheck.Caption <> '') and (WizardForm.NoIconsCheck.Caption <> ' ') then
        LblNoIconsCheck.Caption := WizardForm.NoIconsCheck.Caption
      else if LblNoIconsCheck.Caption = '' then
        LblNoIconsCheck.Caption := 'Don''t create a Start Menu folder';

      WizardForm.NoIconsCheck.Caption := ' ';
      WizardForm.NoIconsCheck.Width := ScaleX(20);
      WizardForm.NoIconsCheck.StyleElements := [];
      WizardForm.NoIconsCheck.ParentBackground := False;

      LblNoIconsCheck.StyleElements := [];
      if CurrentThemeIsDark then
      begin
        WizardForm.NoIconsCheck.Color := DARK_PAGE_BG;
        WizardForm.NoIconsCheck.Font.Color := DARK_TEXT_PRIMARY;
        LblNoIconsCheck.Font.Color := DARK_TEXT_PRIMARY;
      end
      else
      begin
        WizardForm.NoIconsCheck.Color := LIGHT_PAGE_BG;
        WizardForm.NoIconsCheck.Font.Color := LIGHT_TEXT_PRIMARY;
        LblNoIconsCheck.Font.Color := LIGHT_TEXT_PRIMARY;
      end;
      LblNoIconsCheck.Visible := True;
      LblNoIconsCheck.BringToFront;
    end;
  end
  else if CurPageID = wpFinished then
  begin
    // USER PROTECTION PROTOCOL:
    // If Inno Setup flagged a restart as necessary, Inno Setup defaults to selecting YesRadio
    // ("Yes, restart the computer now"). This causes unexpected reboots when users click Finish!
    // We override this so NoRadio ("No, I will restart the computer later") is pre-selected.
    if (WizardForm.NoRadio <> nil) and WizardForm.NoRadio.Visible then
    begin
      WizardForm.NoRadio.Checked := True;
      WizardForm.YesRadio.Checked := False;
    end;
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

  if CurPageID = wpFinished then
  begin
    // If the user explicitly checked "Yes, restart the computer now" and clicked Finish:
    // Ask for explicit confirmation with an option to restart manually later!
    if (WizardForm.YesRadio <> nil) and WizardForm.YesRadio.Visible and WizardForm.YesRadio.Checked then
    begin
      if SuppressibleMsgBox(
           'Setup is ready to restart your computer to finalize updating locked files.' + #13#10 + #13#10 +
           'Are you sure you want to restart right now?' + #13#10 +
           'Please ensure all your work and documents in other applications are saved before proceeding.' + #13#10 + #13#10 +
           '• Click "Yes" to restart your computer immediately.' + #13#10 +
           '• Click "No" to cancel and restart manually later at your convenience.',
           mbConfirmation, MB_YESNO, IDNO) <> IDYES then
      begin
        // User chose No (or dialog was suppressed): switch to NoRadio so the system DOES NOT restart!
        WizardForm.NoRadio.Checked := True;
        WizardForm.YesRadio.Checked := False;
        MsgBox('System restart deferred.' + #13#10 + #13#10 +
               'You can continue using your computer normally. Please restart your system manually whenever convenient to complete the update.',
               mbInformation, MB_OK);
        Result := True; // Complete setup safely without rebooting
        Exit;
      end;
    end;
  end;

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
// PROCESS & DLL UNLOCKING ENGINE (REBOOT PREVENTION)
// ==============================================================================
procedure RestartWindowsExplorer;
var
  ResultCode: Integer;
begin
  try
    // 1. Notify Windows Shell of file association & extension changes
    SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, 0, 0);

    // 2. Restart Explorer ONLY if it is not currently running (avoids opening duplicate File Explorer windows)
    Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
         '-NoProfile -ExecutionPolicy Bypass -Command "if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process (Join-Path $env:windir ''explorer.exe'') }"',
         '', SW_HIDE, ewNoWait, ResultCode);
  except
  end;
end;

procedure RunShellFinalizeAsync(ReloadExplorer, RunSparsePkg: Boolean; const SparseScript: String);
var
  PsCmd: String;
  EscapedScript: String;
  ResultCode: Integer;
begin
  try
    SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, 0, 0);
    PsCmd := '$ProgressPreference=''SilentlyContinue''; Start-Sleep -Milliseconds 300; ';
    if ReloadExplorer then
      PsCmd := PsCmd + 'Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 1200; ';
    if RunSparsePkg and (SparseScript <> '') and FileExists(SparseScript) then
    begin
      EscapedScript := SparseScript;
      StringChangeEx(EscapedScript, '''', '''''', True);
      PsCmd := PsCmd + 'try { & ''' + EscapedScript + ''' -Silent } catch {}; ';
    end;
    if ReloadExplorer then
      PsCmd := PsCmd + 'if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process (Join-Path $env:windir ''explorer.exe'') }';
    Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
         '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -Command "' + PsCmd + '"',
         '', SW_HIDE, ewNoWait, ResultCode);
  except
  end;
end;

procedure ForceReloadWindowsExplorer;
begin
  RunShellFinalizeAsync(True, False, '');
end;

procedure TerminateUruProcesses;
var
  ResultCode: Integer;
begin
  try
    Exec('taskkill.exe', '/f /im UruApp.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    Exec('taskkill.exe', '/f /im uru.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    Exec('taskkill.exe', '/f /im uru-sfx.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    Sleep(250); // Allow kernel to release process handles
  except
  end;
end;

function ReleaseAndVacateDll(const DllPath: string): Boolean;
var
  ResultCode: Integer;
  OldTempPath: string;
  ParentDir: string;
  FindRec: TFindRec;
begin
  Result := True;
  if (DllPath = '') or (not FileExists(DllPath)) then Exit;

  // 1. Unregister COM in-process server so Explorer doesn't invoke it
  Exec('regsvr32.exe', '/u /s "' + DllPath + '"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);

  ParentDir := ExtractFilePath(DllPath);
  if ParentDir <> '' then
  begin
    // 2. Clean up any leftover .old files from previous updates/uninstalls
    if FindFirst(ParentDir + 'UruShellExt*.old*', FindRec) then
    begin
      try
        repeat
          DeleteFile(ParentDir + FindRec.Name);
        until not FindNext(FindRec);
      finally
        FindClose(FindRec);
      end;
    end;
  end;

  // 3. Attempt direct deletion (succeeds immediately if no host process holds an open handle)
  if DeleteFile(DllPath) then
  begin
    Result := True;
    Exit;
  end;

  // 4. File is locked: rename DllPath to a unique temporary filename.
  // In Windows NT filesystem (NTFS/ReFS), open DLLs can be safely renamed within the same volume.
  OldTempPath := DllPath + '.old_' + IntToStr(GetTickCount);
  DeleteFile(OldTempPath);

  if RenameFile(DllPath, OldTempPath) or MoveFileEx(DllPath, OldTempPath, MOVEFILE_REPLACE_EXISTING) then
  begin
    // Rename succeeded! The path DllPath is now completely free and vacant for immediate writing!
    // Mark Explorer restart required so Explorer unloads the old in-memory DLL after install finishes.
    g_ExplorerRestartNeeded := True;
    // Register OldTempPath for silent kernel cleanup on future reboot (does not force or request reboot now):
    MoveFileExNull(OldTempPath, 0, MOVEFILE_DELAY_UNTIL_REBOOT);
    Result := True;
    Exit;
  end;

  // 5. If rename failed, gracefully terminate explorer to release the in-memory handle, then retry
  g_ExplorerRestartNeeded := True;
  Exec('taskkill.exe', '/f /im explorer.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Sleep(400); // Allow OS to release open file handles

  if DeleteFile(DllPath) or RenameFile(DllPath, OldTempPath) or MoveFileEx(DllPath, OldTempPath, MOVEFILE_REPLACE_EXISTING) then
  begin
    Result := True;
    if FileExists(OldTempPath) then
      MoveFileExNull(OldTempPath, 0, MOVEFILE_DELAY_UNTIL_REBOOT);
  end
  else
  begin
    // Could not unlock even after terminating explorer
    Result := False;
    g_SetupRequiresRestart := True;
    g_UninstallRequiresRestart := True;
  end;

  // 6. Immediately bring Explorer back
  RestartWindowsExplorer;
end;

// ==============================================================================
// PREPARE TO INSTALL: EARLY FILE UNLOCKING & SYSTEM REBOOT PREVENTATIVE VACATION
// ==============================================================================
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  TargetAppDir: string;
begin
  Result := '';
  NeedsRestart := False;

  // 1. Terminate running URU processes so they don't hold file locks
  TerminateUruProcesses;

  // 2. Identify target installation directory
  TargetAppDir := WizardDirValue;
  if TargetAppDir = '' then
    TargetAppDir := ExpandConstant('{app}');

  // 3. Unlock and vacate any in-use DLLs in target app directory
  if (TargetAppDir <> '') and DirExists(TargetAppDir) then
    ReleaseAndVacateDll(TargetAppDir + '\UruShellExt.dll');

  // 4. Unlock and vacate existing installation if located elsewhere
  if (ExistingInstallPath <> '') and (ExistingInstallPath <> TargetAppDir) and DirExists(ExistingInstallPath) then
    ReleaseAndVacateDll(ExistingInstallPath + '\UruShellExt.dll');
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
  EasterEnabled: Boolean;
begin
  if CurStep = ssInstall then
  begin
    // Reset billboard slideshow timer
    LastSlideTick := GetTickCount;
    CurrentSlideIndex := 0;
    UpdateBillboardSlide(0);

    // Double-ensure all processes are terminated and in-use DLLs vacated
    TerminateUruProcesses;

    if FileExists(ExpandConstant('{app}\UruShellExt.dll')) then
    begin
      ReleaseAndVacateDll(ExpandConstant('{app}\UruShellExt.dll'));
    end;
    if (ExistingInstallPath <> '') and FileExists(ExistingInstallPath + '\UruShellExt.dll') then
    begin
      ReleaseAndVacateDll(ExistingInstallPath + '\UruShellExt.dll');
    end;

    // CLEAN INSTALLATION HANDLING: Remove previous installation before extracting new files
    if ExistingInstallFound and (RbCleanInstall <> nil) and RbCleanInstall.Checked then
    begin
      WizardForm.StatusLabel.Caption := 'Removing previous installation...';

      // 1. Run previous uninstaller silently with explicit NORESTART
      if (ExistingUninstallExe <> '') and FileExists(ExistingUninstallExe) then
      begin
        Exec(ExistingUninstallExe, '/SILENT /NORESTART /SUPPRESSMSGBOXES', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      end;

      // 2. Unregister and vacate previous COM shell server if still present
      if FileExists(ExistingInstallPath + '\UruShellExt.dll') then
      begin
        ReleaseAndVacateDll(ExistingInstallPath + '\UruShellExt.dll');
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
      EasterEnabled := not WizardIsTaskSelected('disable_easter_eggs');
      SettingsJson :=
        '{' + #13#10 +
        '  "CheckForUpdatesMonthly": true,' + #13#10 +
        '  "EnableEasterEggs": ' + BoolToJson(EasterEnabled) + ',' + #13#10 +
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
      EasterEnabled := not WizardIsTaskSelected('disable_easter_eggs');
      SettingsJson :=
        '{' + #13#10 +
        '  "CheckForUpdatesMonthly": ' + BoolToJson(UpdatesEnabled) + ',' + #13#10 +
        '  "EnableEasterEggs": ' + BoolToJson(EasterEnabled) + ',' + #13#10 +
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
      WizardForm.StatusLabel.Caption := 'Integrating Windows Explorer shell extension...';
      // Purge any legacy or static shell\URU keys that create duplicate iconless entries in Explorer
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\*\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\Directory\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\Folder\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\Drive\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\Directory\Background\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\AllFilesystemObjects\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_LOCAL_MACHINE, 'Software\Classes\*\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_LOCAL_MACHINE, 'Software\Classes\Directory\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_LOCAL_MACHINE, 'Software\Classes\Folder\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_LOCAL_MACHINE, 'Software\Classes\Drive\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_LOCAL_MACHINE, 'Software\Classes\Directory\Background\shell\URU');
      RegDeleteKeyIncludingSubkeys(HKEY_LOCAL_MACHINE, 'Software\Classes\AllFilesystemObjects\shell\URU');

      // Register App Paths so Explorer and shell extension always resolve UruApp.exe and uru.exe
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\App Paths\UruApp.exe', '', AppExe);
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\App Paths\UruApp.exe', 'Path', AppDir);
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\App Paths\uru.exe', '', CliExe);
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\App Paths\uru.exe', 'Path', AppDir);

      if FileExists(ShellExtDll) then
      begin
        Exec('regsvr32.exe', '/s "' + ShellExtDll + '"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      end;

      // Register "Open folder in URU" context menu verb for folders and backgrounds
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Classes\Directory\shell\OpenInUru', '', 'Open folder in URU');
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Classes\Directory\shell\OpenInUru', 'Icon', AppIcon);
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Classes\Directory\shell\OpenInUru\command', '', '"' + AppExe + '" "%1"');

      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Classes\Directory\Background\shell\OpenInUru', '', 'Open folder in URU');
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Classes\Directory\Background\shell\OpenInUru', 'Icon', AppIcon);
      RegWriteStringValue(HKEY_CURRENT_USER, 'Software\Classes\Directory\Background\shell\OpenInUru\command', '', '"' + AppExe + '" "%V"');
    end;

    // 3. Add to User PATH
    WizardForm.StatusLabel.Caption := 'Configuring CLI PATH and file associations...';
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

    // 5. Easter Eggs & Playful Personality Configuration
    if not EasterEnabled then
    begin
      if FileExists(CliExe) then
      begin
        Exec(CliExe, 'config --disable-easter-eggs', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      end;
    end;

    // 6. Finalize Shell Notification, Non-Blocking Sparse Package Registration & Explorer Refresh
    WizardForm.StatusLabel.Caption := 'Finalizing installation...';
    if IsDefaultsMode or WizardIsTaskSelected('shellext') then
      RunShellFinalizeAsync(g_ExplorerRestartNeeded or ExistingInstallFound or IsDefaultsMode or WizardIsTaskSelected('shellext'), FileExists(AppDir + '\register_sparse_package.ps1'), AppDir + '\register_sparse_package.ps1')
    else if g_ExplorerRestartNeeded then
      ForceReloadWindowsExplorer
    else
      RestartWindowsExplorer;
  end;
end;

function NeedRestart(): Boolean;
begin
  // SAFETY: Never reboot the computer in silent mode!
  if WizardSilent then
  begin
    Result := False;
    Exit;
  end;

  Result := g_SetupRequiresRestart;
end;

function UninstallNeedRestart(): Boolean;
begin
  Result := False; // Default: No restart required

  // SAFETY: Never reboot the computer in silent mode!
  if UninstallSilent then
    Exit;

  if g_UninstallRequiresRestart then
  begin
    if SuppressibleMsgBox(
         'URU has been uninstalled, but some locked files could not be removed immediately.' + #13#10 + #13#10 +
         'Would you like to restart your computer right now to complete the cleanup?' + #13#10 + #13#10 +
         '• Click "Yes" to restart your computer immediately.' + #13#10 + #13#10 +
         '• Click "No" to complete uninstallation and restart manually later at your convenience.',
         mbConfirmation, MB_YESNO, IDNO) = IDYES then
    begin
      Result := True;
    end
    else
    begin
      MsgBox('System restart deferred.' + #13#10 + #13#10 +
             'Remaining temporary files will be automatically removed the next time you restart your computer manually.',
             mbInformation, MB_OK);
      Result := False;
    end;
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
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Directory\shell\OpenInUru');
  RegDeleteKeyIncludingSubkeys(RootKey, 'Software\Classes\Directory\Background\shell\OpenInUru');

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
    TerminateUruProcesses;

    // 2. Unregister COM In-Process Server and safely vacate/delete locked DLL without machine reboot
    ReleaseAndVacateDll(ShellExtDll);

    // Unregister Windows 11 Sparse Package
    Exec('powershell.exe', '-NoProfile -ExecutionPolicy Bypass -Command "Get-AppxPackage -Name ''URU.Archiving.Suite'' -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);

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

    // Refresh Windows Explorer cleanly to immediately clear all context menus without machine reboot
    RestartWindowsExplorer;
  end;
end;
