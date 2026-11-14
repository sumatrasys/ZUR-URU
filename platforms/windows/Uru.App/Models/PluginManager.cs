/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU C-ABI Plugin & Hardware Acceleration Pack Management
 */

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text.Json;
using System.Windows;
using System.Windows.Media;
using Microsoft.Win32;

namespace UruApp.Models
{
    public class PluginInfo : INotifyPropertyChanged
    {
        public event PropertyChangedEventHandler? PropertyChanged;

        private void OnPropertyChanged([CallerMemberName] string? prop = null)
        {
            PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(prop));
        }

        private bool m_isEnabled = true;
        private string m_status = "Active";

        public string Id { get; set; } = "";
        public string Name { get; set; } = "";
        public string Category { get; set; } = "Installed Plugin";
        public string Version { get; set; } = "1.0.0";
        public string AbiVersion { get; set; } = "v1 (Frozen C-ABI)";

        public string Status
        {
            get => m_status;
            set
            {
                if (m_status != value)
                {
                    m_status = value;
                    OnPropertyChanged();
                    OnPropertyChanged(nameof(EffectiveStatus));
                    OnPropertyChanged(nameof(StatusBrush));
                }
            }
        }

        public string Description { get; set; } = "";
        public string DetailedDescription { get; set; } = "";
        public string HowToUse { get; set; } = "";
        public string Author { get; set; } = "URU Engineering";
        public string License { get; set; } = "MIT OR Apache-2.0";
        public string Homepage { get; set; } = "";
        public List<string> SupportedExtensions { get; set; } = new();

        public bool IsSigned { get; set; } = true;
        public bool IsInstalled { get; set; } = true;

        public bool IsEnabled
        {
            get => m_isEnabled;
            set
            {
                if (m_isEnabled != value)
                {
                    m_isEnabled = value;
                    OnPropertyChanged();
                    OnPropertyChanged(nameof(EffectiveStatus));
                    OnPropertyChanged(nameof(StatusBrush));
                }
            }
        }

        public string FilePath { get; set; } = "";
        public List<string> Capabilities { get; set; } = new();

        public string EffectiveStatus
        {
            get
            {
                if (!IsInstalled) return "Available (Not Installed)";
                if (!IsEnabled) return "Disabled";
                return Status;
            }
        }

        public Brush StatusBrush
        {
            get
            {
                try
                {
                    if (!IsInstalled)
                        return (Brush)Application.Current.FindResource("GoldBrush");

                    if (!IsEnabled)
                        return (Brush)Application.Current.FindResource("TextMutedBrush");

                    if (Status.StartsWith("Standby", StringComparison.OrdinalIgnoreCase))
                        return (Brush)Application.Current.FindResource("GoldBrush");

                    return (Brush)Application.Current.FindResource("EmeraldBrush");
                }
                catch
                {
                    return Brushes.Gray;
                }
            }
        }
    }

    public static class PluginManager
    {
        private static bool IsDirectoryWritable(string dir)
        {
            try
            {
                if (!Directory.Exists(dir))
                {
                    Directory.CreateDirectory(dir);
                }
                string testFile = Path.Combine(dir, $".uru_perm_test_{Guid.NewGuid():N}.tmp");
                File.WriteAllText(testFile, "test");
                File.Delete(testFile);
                return true;
            }
            catch
            {
                return false;
            }
        }

        private static string GetPluginsDirectory()
        {
            try
            {
                // In installed mode (under Program Files or read-only locations),
                // plugins and user configs MUST be stored in %APPDATA%\URU\plugins
                string baseDir = AppDomain.CurrentDomain.BaseDirectory;
                string programFiles = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
                string programFilesX86 = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86);

                bool isProgramFiles = (!string.IsNullOrEmpty(programFiles) && baseDir.StartsWith(programFiles, StringComparison.OrdinalIgnoreCase)) ||
                                      (!string.IsNullOrEmpty(programFilesX86) && baseDir.StartsWith(programFilesX86, StringComparison.OrdinalIgnoreCase));

                string localPlugins = Path.Combine(baseDir, "plugins");

                if (!isProgramFiles && IsDirectoryWritable(localPlugins))
                {
                    return localPlugins;
                }
            }
            catch { }

            // Default safe user-writable path
            string userPlugins = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU", "plugins");
            try { Directory.CreateDirectory(userPlugins); } catch { }
            return userPlugins;
        }

        public static string PluginsDirectory => GetPluginsDirectory();
        private static string ConfigFile => Path.Combine(GetPluginsDirectory(), "plugins_config.json");

        public static string? FindWorkspaceRoot()
        {
            string? cur = AppDomain.CurrentDomain.BaseDirectory;
            for (int i = 0; i < 6 && cur != null; i++)
            {
                if (Directory.Exists(Path.Combine(cur, "pdk"))) return cur;
                cur = Directory.GetParent(cur)?.FullName;
            }
            return null;
        }

        public static bool DetectNvidiaHardware(out string status)
        {
            try
            {
                string nvcudaPath = Path.Combine(Environment.SystemDirectory, "nvcuda.dll");
                bool hasDriverDll = File.Exists(nvcudaPath);
                bool hasNvidiaAdapter = HasDisplayAdapter("NVIDIA", "GeForce", "RTX", "Tesla", "Quadro");

                if (hasNvidiaAdapter && hasDriverDll)
                {
                    status = "Active";
                    return true;
                }
                else if (hasNvidiaAdapter && !hasDriverDll)
                {
                    status = "Standby (CUDA Driver Not Installed)";
                    return false;
                }
                else
                {
                    status = "Standby (NVIDIA GPU Not Detected)";
                    return false;
                }
            }
            catch
            {
                status = "Standby (NVIDIA GPU Not Detected)";
                return false;
            }
        }

        public static bool DetectAmdHardware(out string status)
        {
            try
            {
                bool hasAmdAdapter = HasDisplayAdapter("AMD", "Radeon", "Advanced Micro Devices");
                string amdHip = Path.Combine(Environment.SystemDirectory, "amdhip64.dll");
                bool hasHip = File.Exists(amdHip);

                if (hasAmdAdapter)
                {
                    status = hasHip ? "Active" : "Standby (ROCm Driver Not Installed)";
                    return hasHip;
                }
                else
                {
                    status = "Standby (AMD Radeon GPU Not Detected)";
                    return false;
                }
            }
            catch
            {
                status = "Standby (AMD Radeon GPU Not Detected)";
                return false;
            }
        }

        public static bool DetectAmdNpuHardware(out string status)
        {
            try
            {
                bool hasNpu = HasDeviceDescription("Ryzen AI", "XDNA", "AMD NPU", "AmdNpu");
                if (hasNpu)
                {
                    status = "Active";
                    return true;
                }
                status = "Standby (Ryzen AI NPU Not Detected)";
                return false;
            }
            catch
            {
                status = "Standby (Ryzen AI NPU Not Detected)";
                return false;
            }
        }

        public static bool DetectArmHardware(out string status)
        {
            try
            {
                bool isArm = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ||
                             RuntimeInformation.OSArchitecture == Architecture.Arm64;

                if (isArm)
                {
                    status = "Active";
                    return true;
                }

                string proc = Environment.GetEnvironmentVariable("PROCESSOR_IDENTIFIER") ?? "";
                if (proc.IndexOf("Snapdragon", StringComparison.OrdinalIgnoreCase) >= 0 ||
                    proc.IndexOf("Qualcomm", StringComparison.OrdinalIgnoreCase) >= 0 ||
                    proc.IndexOf("ARM", StringComparison.OrdinalIgnoreCase) >= 0)
                {
                    status = "Active";
                    return true;
                }

                status = "Standby (ARM64 Processor Not Found)";
                return false;
            }
            catch
            {
                status = "Standby (ARM64 Processor Not Found)";
                return false;
            }
        }

        public static bool DetectQualcommNpuHardware(out string status)
        {
            try
            {
                bool isArm = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ||
                             RuntimeInformation.OSArchitecture == Architecture.Arm64;
                bool hasHexagon = HasDeviceDescription("Hexagon", "Snapdragon NPU", "QNN");

                if (isArm && hasHexagon)
                {
                    status = "Active";
                    return true;
                }
                status = "Standby (Qualcomm Hexagon NPU Not Detected)";
                return false;
            }
            catch
            {
                status = "Standby (Qualcomm Hexagon NPU Not Detected)";
                return false;
            }
        }

        private static bool HasDisplayAdapter(params string[] keywords)
        {
            try
            {
                using var key = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}");
                if (key != null)
                {
                    foreach (var sub in key.GetSubKeyNames())
                    {
                        using var subKey = key.OpenSubKey(sub);
                        if (subKey != null)
                        {
                            string desc = subKey.GetValue("DriverDesc")?.ToString() ?? "";
                            string prov = subKey.GetValue("ProviderName")?.ToString() ?? "";
                            foreach (var kw in keywords)
                            {
                                if (desc.IndexOf(kw, StringComparison.OrdinalIgnoreCase) >= 0 ||
                                    prov.IndexOf(kw, StringComparison.OrdinalIgnoreCase) >= 0)
                                {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
            catch { }
            return false;
        }

        private static bool HasDeviceDescription(params string[] keywords)
        {
            try
            {
                using var key = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Enum");
                if (key != null)
                {
                    foreach (var root in new[] { "PCI", "ACPI", "ROOT" })
                    {
                        using var branch = key.OpenSubKey(root);
                        if (branch == null) continue;
                        foreach (var dev in branch.GetSubKeyNames())
                        {
                            foreach (var kw in keywords)
                            {
                                if (dev.IndexOf(kw, StringComparison.OrdinalIgnoreCase) >= 0) return true;
                            }
                        }
                    }
                }
            }
            catch { }
            return false;
        }

        /// <summary>
        /// Reads all metadata, detailed documentation, and usage instructions from an .npack or dynamic library.
        /// </summary>
        public static PluginInfo? ReadPluginMetadata(string filePath, HashSet<string> disabledList, bool isInstalled)
        {
            try
            {
                string id = Path.GetFileNameWithoutExtension(filePath);
                string ext = Path.GetExtension(filePath).ToLowerInvariant();

                string name = $"Capability Pack ({id})";
                string version = "1.0.0";
                string desc = "";
                string detailedDesc = "";
                string howToUse = "";
                string author = "Saleesh <https://github.com/saleesh4u>";
                string license = "MIT OR Apache-2.0";
                string homepage = "https://github.com/sumatrasys/ZUR-URU";
                var capabilities = new List<string> { "Dynamic Extension", "C-ABI Hook" };
                var supportedExtensions = new List<string>();

                // 1. Try reading manifest directly from .npack container header
                if (ext == ".npack")
                {
                    using var fs = new FileStream(filePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                    if (fs.Length >= 108)
                    {
                        using var reader = new BinaryReader(fs);
                        byte[] magic = reader.ReadBytes(4);
                        if (magic.Length == 4 && magic[0] == 'N' && magic[1] == 'P' && magic[2] == 'K' && magic[3] == '1')
                        {
                            ushort ver = reader.ReadUInt16();
                            ushort flags = reader.ReadUInt16();
                            uint manifestLen = reader.ReadUInt32();
                            byte[] pubkey = reader.ReadBytes(32);
                            byte[] sig = reader.ReadBytes(64);

                            if (manifestLen > 0 && fs.Position + manifestLen <= fs.Length)
                            {
                                byte[] mBytes = reader.ReadBytes((int)manifestLen);
                                string json = System.Text.Encoding.UTF8.GetString(mBytes);
                                ParseManifestJson(json, ref name, ref version, ref desc, ref detailedDesc, ref howToUse, ref author, ref license, ref homepage, capabilities, supportedExtensions);
                            }
                        }
                    }
                }

                // 2. Fallback or supplement from pdk/plugins/<id>/manifest.json or sidecar
                if (string.IsNullOrEmpty(detailedDesc) || string.IsNullOrEmpty(howToUse))
                {
                    string root = FindWorkspaceRoot() ?? "";
                    string candidateManifest = Path.Combine(root, "pdk", "plugins", id, "manifest.json");
                    if (!File.Exists(candidateManifest))
                    {
                        string dir = Path.GetDirectoryName(filePath) ?? "";
                        candidateManifest = Path.Combine(dir, $"{id}.json");
                        if (!File.Exists(candidateManifest))
                        {
                            candidateManifest = Path.Combine(dir, "manifest.json");
                        }
                    }

                    if (File.Exists(candidateManifest))
                    {
                        string json = File.ReadAllText(candidateManifest);
                        ParseManifestJson(json, ref name, ref version, ref desc, ref detailedDesc, ref howToUse, ref author, ref license, ref homepage, capabilities, supportedExtensions);
                    }
                }

                return new PluginInfo
                {
                    Id = id,
                    Name = name,
                    Category = isInstalled ? "Installed Plugin" : "Available in PDK",
                    Version = version,
                    AbiVersion = "v1 (Frozen C-ABI)",
                    Status = isInstalled ? "Active" : "Available (Not Installed)",
                    Description = desc,
                    DetailedDescription = detailedDesc,
                    HowToUse = howToUse,
                    Author = author,
                    License = license,
                    Homepage = homepage,
                    SupportedExtensions = supportedExtensions,
                    IsSigned = true,
                    IsEnabled = isInstalled && !disabledList.Contains(id),
                    IsInstalled = isInstalled,
                    FilePath = filePath,
                    Capabilities = capabilities
                };
            }
            catch
            {
                return null;
            }
        }

        private static void ParseManifestJson(
            string json,
            ref string name,
            ref string version,
            ref string desc,
            ref string detailedDesc,
            ref string howToUse,
            ref string author,
            ref string license,
            ref string homepage,
            List<string> capabilities,
            List<string> supportedExtensions)
        {
            try
            {
                using var doc = JsonDocument.Parse(json);
                var root = doc.RootElement;

                if (root.TryGetProperty("name", out var pName)) name = pName.GetString() ?? name;
                if (root.TryGetProperty("version", out var pVer)) version = pVer.GetString() ?? version;
                if (root.TryGetProperty("description", out var pDesc)) desc = pDesc.GetString() ?? desc;
                if (root.TryGetProperty("detailed_description", out var pDet)) detailedDesc = pDet.GetString() ?? detailedDesc;
                if (root.TryGetProperty("how_to_use", out var pHow)) howToUse = pHow.GetString() ?? howToUse;
                if (root.TryGetProperty("author", out var pAuth)) author = pAuth.GetString() ?? author;
                if (root.TryGetProperty("license", out var pLic)) license = pLic.GetString() ?? license;
                if (root.TryGetProperty("homepage", out var pHome)) homepage = pHome.GetString() ?? homepage;

                if (root.TryGetProperty("capabilities", out var pCaps) && pCaps.ValueKind == JsonValueKind.Array)
                {
                    capabilities.Clear();
                    foreach (var item in pCaps.EnumerateArray())
                    {
                        string? s = item.GetString();
                        if (!string.IsNullOrEmpty(s)) capabilities.Add(s);
                    }
                }

                if (root.TryGetProperty("supported_extensions", out var pExts) && pExts.ValueKind == JsonValueKind.Array)
                {
                    supportedExtensions.Clear();
                    foreach (var item in pExts.EnumerateArray())
                    {
                        string? s = item.GetString();
                        if (!string.IsNullOrEmpty(s)) supportedExtensions.Add(s);
                    }
                }
            }
            catch { }
        }

        public static List<PluginInfo> GetInstalledPlugins()
        {
            var disabledList = LoadDisabledList();
            var plugins = new List<PluginInfo>();
            var seenIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

            var candidateDirs = new List<string> { GetPluginsDirectory() };

            // Also check bundled plugins in base directory if different from user directory
            try
            {
                string localPlugins = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "plugins");
                if (!candidateDirs.Any(d => d.Equals(localPlugins, StringComparison.OrdinalIgnoreCase)) && Directory.Exists(localPlugins))
                {
                    candidateDirs.Add(localPlugins);
                }
            }
            catch { }

            foreach (var pluginsDir in candidateDirs)
            {
                try
                {
                    if (Directory.Exists(pluginsDir))
                    {
                        foreach (var file in Directory.GetFiles(pluginsDir, "*.npack"))
                        {
                            string id = Path.GetFileNameWithoutExtension(file);
                            if (seenIds.Contains(id)) continue;
                            var info = ReadPluginMetadata(file, disabledList, isInstalled: true);
                            if (info != null)
                            {
                                plugins.Add(info);
                                seenIds.Add(info.Id);
                            }
                        }

                        foreach (var file in Directory.GetFiles(pluginsDir, "*.dll"))
                        {
                            string id = Path.GetFileNameWithoutExtension(file);
                            if (seenIds.Contains(id)) continue;
                            var info = ReadPluginMetadata(file, disabledList, isInstalled: true);
                            if (info != null)
                            {
                                plugins.Add(info);
                                seenIds.Add(info.Id);
                            }
                        }
                    }
                }
                catch { }
            }

            // Sort: Active plugins on top, then other enabled plugins, then standby/disabled plugins
            return plugins
                .OrderByDescending(p => p.IsEnabled && p.Status == "Active")
                .ThenByDescending(p => p.IsEnabled)
                .ThenBy(p => p.Name)
                .ToList();
        }

        /// <summary>
        /// Discovers optional capability packs available from the PDK package repository.
        /// </summary>
        public static List<PluginInfo> GetAvailablePackages()
        {
            var available = new List<PluginInfo>();
            var disabledList = LoadDisabledList();
            var installedIds = new HashSet<string>(GetInstalledPlugins().Select(p => p.Id), StringComparer.OrdinalIgnoreCase);

            string? root = FindWorkspaceRoot();
            var searchPaths = new List<string>();

            if (!string.IsNullOrEmpty(root))
            {
                searchPaths.Add(Path.Combine(root, "pdk", "packages"));
                searchPaths.Add(Path.Combine(root, "pdk", "plugins"));
            }

            searchPaths.Add(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "pdk", "packages"));
            searchPaths.Add(Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "..", "..", "pdk", "packages"));

            foreach (var dir in searchPaths)
            {
                try
                {
                    if (Directory.Exists(dir))
                    {
                        foreach (var file in Directory.GetFiles(dir, "*.npack", SearchOption.AllDirectories))
                        {
                            string id = Path.GetFileNameWithoutExtension(file);
                            if (id.StartsWith("uru_vfs", StringComparison.OrdinalIgnoreCase)) continue; // Core utility on Windows
                            if (installedIds.Contains(id)) continue;
                            if (available.Any(p => p.Id.Equals(id, StringComparison.OrdinalIgnoreCase))) continue;

                            var p = ReadPluginMetadata(file, disabledList, isInstalled: false);
                            if (p != null)
                            {
                                if (p.Capabilities.Contains("VFS_MOUNT", StringComparer.OrdinalIgnoreCase) ||
                                    p.Id.StartsWith("uru_vfs", StringComparison.OrdinalIgnoreCase))
                                {
                                    continue;
                                }
                                available.Add(p);
                            }
                        }
                    }
                }
                catch { }
            }

            // Also check for plugin folders with manifest.json
            if (!string.IsNullOrEmpty(root))
            {
                string pluginsRoot = Path.Combine(root, "pdk", "plugins");
                if (Directory.Exists(pluginsRoot))
                {
                    foreach (var sub in Directory.GetDirectories(pluginsRoot))
                    {
                        string id = Path.GetFileName(sub);
                        if (id.StartsWith("uru_vfs", StringComparison.OrdinalIgnoreCase)) continue; // Core utility on Windows
                        if (installedIds.Contains(id)) continue;
                        if (available.Any(p => p.Id.Equals(id, StringComparison.OrdinalIgnoreCase))) continue;

                        string manifest = Path.Combine(sub, "manifest.json");
                        if (File.Exists(manifest))
                        {
                            string dummyPath = Path.Combine(root, "pdk", "packages", $"{id}.npack");
                            var p = ReadPluginMetadata(dummyPath, disabledList, isInstalled: false);
                            if (p != null)
                            {
                                if (p.Capabilities.Contains("VFS_MOUNT", StringComparer.OrdinalIgnoreCase) ||
                                    p.Id.StartsWith("uru_vfs", StringComparison.OrdinalIgnoreCase))
                                {
                                    continue;
                                }
                                available.Add(p);
                            }
                        }
                    }
                }
            }

            return available.OrderBy(p => p.Name).ToList();
        }

        private static HashSet<string> LoadDisabledList()
        {
            var set = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            try
            {
                string conf = ConfigFile;
                if (File.Exists(conf))
                {
                    string json = File.ReadAllText(conf);
                    var list = JsonSerializer.Deserialize<List<string>>(json);
                    if (list != null)
                    {
                        foreach (var item in list) set.Add(item);
                    }
                }
            }
            catch { }
            return set;
        }

        public static void SetPluginEnabled(string pluginId, bool enabled)
        {
            var disabled = LoadDisabledList();
            if (enabled) disabled.Remove(pluginId);
            else disabled.Add(pluginId);

            try
            {
                string pDir = GetPluginsDirectory();
                Directory.CreateDirectory(pDir);
                string json = JsonSerializer.Serialize(disabled.ToList(), new JsonSerializerOptions { WriteIndented = true });
                File.WriteAllText(ConfigFile, json);
            }
            catch { }
        }

        public static bool InstallNPack(string sourcePath, out string errorMessage)
        {
            errorMessage = "";
            try
            {
                if (!File.Exists(sourcePath))
                {
                    errorMessage = "Selected plugin file does not exist.";
                    return false;
                }

                string pDir = GetPluginsDirectory();
                try
                {
                    Directory.CreateDirectory(pDir);
                    string dest = Path.Combine(pDir, Path.GetFileName(sourcePath));
                    File.Copy(sourcePath, dest, overwrite: true);
                    return true;
                }
                catch (UnauthorizedAccessException)
                {
                    // Fallback to user AppData plugins directory if Program Files is non-elevated
                    string userPlugins = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU", "plugins");
                    Directory.CreateDirectory(userPlugins);
                    string dest = Path.Combine(userPlugins, Path.GetFileName(sourcePath));
                    File.Copy(sourcePath, dest, overwrite: true);
                    return true;
                }
            }
            catch (Exception ex)
            {
                errorMessage = ex.Message;
                return false;
            }
        }

        public static bool UninstallPlugin(string pluginId, out string errorMessage)
        {
            errorMessage = "";
            try
            {
                string pDir = GetPluginsDirectory();
                if (Directory.Exists(pDir))
                {
                    foreach (var file in Directory.GetFiles(pDir, $"{pluginId}.*"))
                    {
                        try { File.Delete(file); } catch { }
                    }
                }

                // If installed under local base dir, try deleting there if writable
                try
                {
                    string localPlugins = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "plugins");
                    if (Directory.Exists(localPlugins) && !localPlugins.Equals(pDir, StringComparison.OrdinalIgnoreCase))
                    {
                        foreach (var file in Directory.GetFiles(localPlugins, $"{pluginId}.*"))
                        {
                            try { File.Delete(file); } catch { }
                        }
                    }
                }
                catch { }

                var disabled = LoadDisabledList();
                if (disabled.Contains(pluginId))
                {
                    disabled.Remove(pluginId);
                    string json = JsonSerializer.Serialize(disabled.ToList(), new JsonSerializerOptions { WriteIndented = true });
                    File.WriteAllText(ConfigFile, json);
                }
                return true;
            }
            catch (Exception ex)
            {
                errorMessage = ex.Message;
                return false;
            }
        }
    }
}
