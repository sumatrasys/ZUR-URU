/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU AppSettings & Real Windows Registry / Shell Configuration
 */

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text.Json;
using Microsoft.Win32;

namespace UruApp.Models
{
    public class AppSettings
    {
        [DllImport("shell32.dll", CharSet = CharSet.Auto, SetLastError = true)]
        private static extern void SHChangeNotify(int wEventId, int uFlags, IntPtr dwItem1, IntPtr dwItem2);

        private const int SHCNE_ASSOCCHANGED = 0x08000000;
        private const int SHCNF_IDLIST = 0x0000;

        private static AppSettings? s_instance;
        public static AppSettings Current => s_instance ??= Load();

        // 1. File Associations (Only genuinely supported archive formats)
        public bool AssocZur { get; set; } = true;
        public bool AssocZip { get; set; } = true;
        public bool AssocTarZst { get; set; } = true;
        public bool AssocTarGz { get; set; } = true;
        public bool AssocTar { get; set; } = true;

        // 1b. CLI System PATH Integration
        public bool AddCliToPath { get; set; } = true;

        [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)]
        private static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);

        private const uint WM_SETTINGCHANGE = 0x001A;
        private const uint HWND_BROADCAST = 0xFFFF;
        private const uint SMTO_ABORTIFHUNG = 0x0002;

        public static bool IsAppInUserPath()
        {
            try
            {
                string dir = AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\', '/');
                string? userPath = Environment.GetEnvironmentVariable("PATH", EnvironmentVariableTarget.User);
                if (string.IsNullOrEmpty(userPath)) return false;

                string[] parts = userPath.Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
                foreach (var p in parts)
                {
                    if (string.Equals(p.TrimEnd('\\', '/'), dir, StringComparison.OrdinalIgnoreCase))
                    {
                        return true;
                    }
                }
            }
            catch { }
            return false;
        }

        public static bool SetAppInUserPath(bool enable)
        {
            try
            {
                string dir = AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\', '/');
                string? userPath = Environment.GetEnvironmentVariable("PATH", EnvironmentVariableTarget.User) ?? "";
                var parts = new List<string>(userPath.Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries));

                bool alreadyIn = false;
                for (int i = parts.Count - 1; i >= 0; i--)
                {
                    if (string.Equals(parts[i].TrimEnd('\\', '/'), dir, StringComparison.OrdinalIgnoreCase))
                    {
                        if (!enable) parts.RemoveAt(i);
                        else alreadyIn = true;
                    }
                }

                if (enable && !alreadyIn)
                {
                    parts.Add(dir);
                }

                string newPath = string.Join(";", parts);
                Environment.SetEnvironmentVariable("PATH", newPath, EnvironmentVariableTarget.User);

                try
                {
                    SendMessageTimeout((IntPtr)HWND_BROADCAST, WM_SETTINGCHANGE, UIntPtr.Zero, "Environment", SMTO_ABORTIFHUNG, 1000, out _);
                }
                catch { }

                return true;
            }
            catch
            {
                return false;
            }
        }

        // 2. Shell Context Menu Integration
        public bool IntegrateShell { get; set; } = true;
        public bool IntegrateShell32 { get; set; } = true;
        public bool CascadedMenu { get; set; } = true;
        public bool IconsInMenu { get; set; } = true;
        public bool EliminateDuplication { get; set; } = true;
        public int PropagateZoneId { get; set; } = 0; // 0=No, 1=Office, 2=Always
        public bool MenuOpenArchive { get; set; } = true;
        public bool MenuExtractFiles { get; set; } = true;
        public bool MenuExtractHere { get; set; } = true;
        public bool MenuExtractToFolder { get; set; } = true;
        public bool MenuTestArchive { get; set; } = true;
        public bool MenuAddToArchive { get; set; } = true;
        public bool MenuAddToZur { get; set; } = true;
        public bool MenuAddToZip { get; set; } = true;
        public bool MenuAddTo7z { get; set; } = true;

        // 3. Folders
        public int StartupFolderMode { get; set; } = 0; // 0=LastUsed, 1=Downloads, 2=Desktop, 3=Documents, 4=UserProfile, 5=Custom
        public string CustomStartupFolder { get; set; } = "";
        public string LastUsedFolder { get; set; } = "";
        public int WorkFolderMode { get; set; } = 0; // 0=SystemTemp, 1=CurrentFolder, 2=Specified
        public string SpecifiedWorkFolder { get; set; } = "";
        public bool UseForRemovableOnly { get; set; } = false;

        // 4. Editor
        public string ViewerPath { get; set; } = "notepad.exe";
        public string EditorPath { get; set; } = "notepad.exe";
        public string DiffPath { get; set; } = "";

        // 5. Settings & Hardware
        public bool ShowParentFolderItem { get; set; } = true;
        public bool ShowRealFileIcons { get; set; } = true;
        public bool FullRowSelect { get; set; } = true;
        public bool ShowGridLines { get; set; } = true;
        public bool SingleClickToOpen { get; set; } = false;
        public bool AlternativeSelection { get; set; } = false;
        public bool LargeMemoryPages { get; set; } = false;
        public bool EnableSimd { get; set; } = true;
        public bool EnableAesNi { get; set; } = true;
        public bool EnableRamGovernor { get; set; } = true;
        public string Language { get; set; } = "English (International)";

        // 6. Update Notification Settings
        public bool CheckForUpdatesMonthly { get; set; } = true;
        public DateTime? LastUpdateCheckUtc { get; set; } = null;
        public string SkippedVersion { get; set; } = "";

        // 7. Explorer Customizable Columns Visibility
        public bool ShowColFormat { get; set; } = true;
        public bool ShowColStatus { get; set; } = true;
        public bool ShowColPackedSize { get; set; } = true;
        public bool ShowColUnpackedSize { get; set; } = true;
        public bool ShowColRatio { get; set; } = true;
        public bool ShowColModified { get; set; } = true;
        public bool ShowColMethod { get; set; } = true;
        public bool ShowColCrc { get; set; } = true;

        // 8. Dual-Track Ultrafuturistic Engine & Experimental Algorithm Lab
        // 0 = Proven Default, 1 = Experimental
        public int CdcEngineMode { get; set; } = 0; // 0=FastCDC (Proven Default), 1=VectorCDC (Experimental AVX-512)
        public int ResemblanceMode { get; set; } = 0; // 0=Exact Match Only (Proven Default), 1=Odess Resemblance Delta (Experimental)
        public int ColumnarMode { get; set; } = 0; // 0=Standard Stream (Proven Default), 1=Vortex Columnar FSST+ALP (Experimental)
        public int BinaryOptimizerMode { get; set; } = 0; // 0=Raw Passthrough (Proven Default), 1=Courgette/Zucchini Instruction Diff (Experimental)
        public int SignatureScheme { get; set; } = 0; // 0=Hybrid Ed25519+ML-DSA-87 (Proven Default), 1=SLH-DSA 50-Yr Stateless (Experimental)
        public int SearchableIndexMode { get; set; } = 0; // 0=Total Envelope (Proven Default), 1=Blind Index SSE (Experimental)
        public bool EnableThermalThrottle { get; set; } = true; // Automatically step down compression on battery / thermal load

        // 9. Active Ghost Virtual Mounts Persistence
        public List<PersistedMountInfo> ActiveMounts { get; set; } = new();

        // 10. Edition & System State
        public bool IsMasterEdition { get; set; } = false;
        public string MasterEditionPledgeSigner { get; set; } = "";
        public DateTime FirstInstalledUtc { get; set; } = DateTime.UtcNow;
        public bool EnableEasterEggs { get; set; } = true;
        public bool MatrixUnlocked { get; set; } = false;
        public bool MatrixThemeActive { get; set; } = false;
        public bool MatrixSequencePlayed { get; set; } = false;

        private static string GetConfigPath()
        {
            string appDataDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU");
            string appDataPath = Path.Combine(appDataDir, "settings.json");

            // 1. If user configuration exists in AppData, always prioritize it
            if (File.Exists(appDataPath))
            {
                return appDataPath;
            }

            // 2. Test if running in portable mode (application folder is writable)
            try
            {
                string appDir = AppDomain.CurrentDomain.BaseDirectory;
                string probe = Path.Combine(appDir, ".probe_settings_write");
                File.WriteAllText(probe, "1");
                File.Delete(probe);

                // Truly writable appDir (portable zip mode)
                return Path.Combine(appDir, "settings.json");
            }
            catch
            {
                // Installed under Program Files or read-only directory -> ALWAYS use %APPDATA%\URU\settings.json
                try { Directory.CreateDirectory(appDataDir); } catch { }
                return appDataPath;
            }
        }

        public static AppSettings Load()
        {
            // 1. Check %APPDATA%\URU\settings.json (User settings take top precedence)
            try
            {
                string appDataPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU", "settings.json");
                if (File.Exists(appDataPath))
                {
                    string json = File.ReadAllText(appDataPath);
                    var s = JsonSerializer.Deserialize<AppSettings>(json);
                    if (s != null) return s;
                }
            }
            catch { }

            // 2. Check local settings.json (for portable mode)
            try
            {
                string localPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "settings.json");
                if (File.Exists(localPath))
                {
                    string json = File.ReadAllText(localPath);
                    var s = JsonSerializer.Deserialize<AppSettings>(json);
                    if (s != null) return s;
                }
            }
            catch { }

            return new AppSettings();
        }

        public void Save()
        {
            string path = GetConfigPath();
            try
            {
                string? parent = Path.GetDirectoryName(path);
                if (!string.IsNullOrEmpty(parent)) Directory.CreateDirectory(parent);
                string json = JsonSerializer.Serialize(this, new JsonSerializerOptions { WriteIndented = true });
                File.WriteAllText(path, json);
            }
            catch
            {
                // Fallback to %APPDATA%\URU\settings.json if writing to local failed
                try
                {
                    string appDataDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU");
                    Directory.CreateDirectory(appDataDir);
                    string fallbackPath = Path.Combine(appDataDir, "settings.json");
                    string json = JsonSerializer.Serialize(this, new JsonSerializerOptions { WriteIndented = true });
                    File.WriteAllText(fallbackPath, json);
                }
                catch { }
            }

            ApplyWindowsRegistry();
            SyncEasterEggsToCli(EnableEasterEggs);
        }

        public static void SyncEasterEggsToCli(bool enabled)
        {
            try
            {
                string homeDir = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
                string uruDir = Path.Combine(homeDir, ".uru");
                Directory.CreateDirectory(uruDir);
                string statePath = Path.Combine(uruDir, "state.json");

                var dict = new Dictionary<string, object>();
                if (File.Exists(statePath))
                {
                    try
                    {
                        string existingJson = File.ReadAllText(statePath);
                        var existing = JsonSerializer.Deserialize<Dictionary<string, object>>(existingJson);
                        if (existing != null) dict = existing;
                    }
                    catch { }
                }
                dict["easter_eggs_enabled"] = enabled;
                string newJson = JsonSerializer.Serialize(dict, new JsonSerializerOptions { WriteIndented = true });
                File.WriteAllText(statePath, newJson);
            }
            catch { }
        }

        public string GetEffectiveTempFolder(string? currentWorkingDir = null)
        {
            if (WorkFolderMode == 1 && !string.IsNullOrEmpty(currentWorkingDir) && Directory.Exists(currentWorkingDir))
            {
                return currentWorkingDir;
            }
            if (WorkFolderMode == 2 && !string.IsNullOrEmpty(SpecifiedWorkFolder) && Directory.Exists(SpecifiedWorkFolder))
            {
                return SpecifiedWorkFolder;
            }
            return Path.GetTempPath();
        }

        public void ApplyWindowsRegistry()
        {
            string exePath = Process.GetCurrentProcess().MainModule?.FileName ?? @"C:\URU\UruApp.exe";

            try
            {
                // 1. File Associations (Only genuinely supported archive formats)
                var map = new Dictionary<string, bool>
                {
                    { ".zur", AssocZur },
                    { ".zip", AssocZip },
                    { ".tar.zst", AssocTarZst },
                    { ".tar.gz", AssocTarGz },
                    { ".tar", AssocTar },
                    { ".tgz", AssocTarGz },
                    { ".tzst", AssocTarZst }
                };

                using (var classes = Registry.CurrentUser.OpenSubKey(@"Software\Classes", true))
                {
                    if (classes != null)
                    {
                        foreach (var kvp in map)
                        {
                            string ext = kvp.Key;
                            string progId = $"URU{ext.Replace(".", "")}";

                            if (kvp.Value)
                            {
                                using var extKey = classes.CreateSubKey(ext);
                                extKey?.SetValue("", progId);

                                using var progKey = classes.CreateSubKey(progId);
                                progKey?.SetValue("", $"URU {ext.ToUpperInvariant().TrimStart('.')} Archive");

                                using var iconKey = progKey?.CreateSubKey("DefaultIcon");
                                string iconTarget = $"\"{exePath}\",0";
                                if (ext.Equals(".zur", StringComparison.OrdinalIgnoreCase))
                                {
                                    string appDir = Path.GetDirectoryName(exePath) ?? AppDomain.CurrentDomain.BaseDirectory;
                                    string zurIconPath = Path.Combine(appDir, "zur.ico");
                                    if (File.Exists(zurIconPath))
                                    {
                                        iconTarget = $"\"{zurIconPath}\",0";
                                    }
                                }
                                iconKey?.SetValue("", iconTarget);

                                using var cmdKey = progKey?.CreateSubKey(@"shell\open\command");
                                cmdKey?.SetValue("", $"\"{exePath}\" \"%1\"");
                            }
                            else
                            {
                                try
                                {
                                    using var extKey = classes.OpenSubKey(ext, true);
                                    if (extKey?.GetValue("")?.ToString() == progId)
                                    {
                                        classes.DeleteSubKeyTree(ext, false);
                                    }
                                    classes.DeleteSubKeyTree(progId, false);
                                }
                                catch { }
                            }
                        }
                    }
                }

                // 2. Shell Context Menu Integration
                ApplyShellMenu(exePath);

                // 3. CLI PATH Integration
                if (AddCliToPath)
                {
                    SetAppInUserPath(true);
                }

                // 4. Notify Windows Explorer
                SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, IntPtr.Zero, IntPtr.Zero);
            }
            catch { }
        }

        private void ApplyShellMenu(string exePath)
        {
            string appDir = Path.GetDirectoryName(exePath) ?? @"C:\URU";
            string shellDll = Path.Combine(appDir, "UruShellExt.dll");

            string[] targets = {
                @"Software\Classes\*\shell\URU",
                @"Software\Classes\Directory\shell\URU",
                @"Software\Classes\Folder\shell\URU",
                @"Software\Classes\Drive\shell\URU",
                @"Software\Classes\Directory\Background\shell\URU",
                @"Software\Classes\AllFilesystemObjects\shell\URU"
            };

            // 1. Purge legacy static subcommands (cmd1..cmd6) and static SubCommands keys
            foreach (var t in targets)
            {
                try { Registry.CurrentUser.DeleteSubKeyTree($@"{t}\shell", false); } catch { }
                try
                {
                    using var k = Registry.CurrentUser.OpenSubKey(t, true);
                    k?.DeleteValue("SubCommands", false);
                }
                catch { }
            }

            // Explicitly purge AllFilesystemObjects handlers so .lnk shortcuts and taskbar jump lists are never intercepted
            try { Registry.CurrentUser.DeleteSubKeyTree(@"Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\UruShellExt", false); } catch { }
            try { Registry.CurrentUser.DeleteSubKeyTree(@"Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\URU", false); } catch { }

            if (!IntegrateShell)
            {
                // Unregister COM In-Process Shell Extension
                if (File.Exists(shellDll))
                {
                    try
                    {
                        using var proc = Process.Start(new ProcessStartInfo
                        {
                            FileName = "regsvr32.exe",
                            Arguments = $"/u /s \"{shellDll}\"",
                            UseShellExecute = false,
                            CreateNoWindow = true
                        });
                        proc?.WaitForExit(3000);
                    }
                    catch { }
                }

                foreach (var t in targets)
                {
                    try { Registry.CurrentUser.DeleteSubKeyTree(t, false); } catch { }
                }

                string[] shellexTargets = {
                    @"Software\Classes\*\shellex\ContextMenuHandlers\UruShellExt",
                    @"Software\Classes\Directory\shellex\ContextMenuHandlers\UruShellExt",
                    @"Software\Classes\Folder\shellex\ContextMenuHandlers\UruShellExt",
                    @"Software\Classes\Drive\shellex\ContextMenuHandlers\UruShellExt",
                    @"Software\Classes\Directory\Background\shellex\ContextMenuHandlers\UruShellExt",
                    @"Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\UruShellExt",
                    @"Software\Classes\*\shellex\ContextMenuHandlers\URU",
                    @"Software\Classes\Directory\shellex\ContextMenuHandlers\URU",
                    @"Software\Classes\Folder\shellex\ContextMenuHandlers\URU",
                    @"Software\Classes\Drive\shellex\ContextMenuHandlers\URU",
                    @"Software\Classes\Directory\Background\shellex\ContextMenuHandlers\URU",
                    @"Software\Classes\AllFilesystemObjects\shellex\ContextMenuHandlers\URU"
                };
                foreach (var st in shellexTargets)
                {
                    try { Registry.CurrentUser.DeleteSubKeyTree(st, false); } catch { }
                }

                string[] clsidKeys = {
                    @"Software\Classes\CLSID\{C57E88F0-24B6-4E87-9B3B-094DE70C15F6}",
                    @"Software\Classes\CLSID\{7F38A8D5-3E71-4B96-A69A-7355B8CF826E}"
                };
                foreach (var ck in clsidKeys)
                {
                    try { Registry.CurrentUser.DeleteSubKeyTree(ck, false); } catch { }
                }
                return;
            }

            // 2. Register dynamic COM In-Process Shell Extension
            if (File.Exists(shellDll))
            {
                try
                {
                    using var proc = Process.Start(new ProcessStartInfo
                    {
                        FileName = "regsvr32.exe",
                        Arguments = $"/s \"{shellDll}\"",
                        UseShellExecute = false,
                        CreateNoWindow = true
                    });
                    proc?.WaitForExit(3000);
                }
                catch { }
            }

            // 3. Register "Open folder in URU"
            try
            {
                using var dirKey = Registry.CurrentUser.CreateSubKey(@"Software\Classes\Directory\shell\OpenInUru");
                dirKey?.SetValue("", "Open folder in URU");
                dirKey?.SetValue("Icon", $"\"{exePath}\"");
                using var cmdKey = dirKey?.CreateSubKey("command");
                cmdKey?.SetValue("", $"\"{exePath}\" \"%1\"");

                using var bgKey = Registry.CurrentUser.CreateSubKey(@"Software\Classes\Directory\Background\shell\OpenInUru");
                bgKey?.SetValue("", "Open folder in URU");
                bgKey?.SetValue("Icon", $"\"{exePath}\"");
                using var bgCmdKey = bgKey?.CreateSubKey("command");
                bgCmdKey?.SetValue("", $"\"{exePath}\" \"%V\"");
            }
            catch { }
        }

        public void ExportConfiguration(string targetFilePath)
        {
            var options = new JsonSerializerOptions { WriteIndented = true };
            string json = JsonSerializer.Serialize(this, options);
            File.WriteAllText(targetFilePath, json);
        }

        public static AppSettings ImportConfiguration(string sourceFilePath)
        {
            string json = File.ReadAllText(sourceFilePath);
            var settings = JsonSerializer.Deserialize<AppSettings>(json);
            if (settings == null)
            {
                throw new InvalidOperationException("Failed to parse URU configuration file: invalid or corrupted JSON structure.");
            }
            s_instance = settings;
            settings.Save();
            return settings;
        }
    }

    public class PersistedMountInfo
    {
        public string MountPoint { get; set; } = "";
        public string Engine { get; set; } = "Windows Cloud Files";
        public string ArchivePath { get; set; } = "";
        public string AccessMode { get; set; } = "Read-Only";
        public string Status { get; set; } = "Active";
        public DateTime MountedAt { get; set; } = DateTime.Now;
    }
}
