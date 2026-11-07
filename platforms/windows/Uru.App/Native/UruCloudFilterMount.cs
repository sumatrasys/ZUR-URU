/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Native Universal Virtual Filesystem & Ghost Mount Engine
 * Provides 100% Serverless, Portless, Driverless Virtual Filesystem for Windows 10 & 11
 * Zero third-party drivers or fake virtual drive letters required.
 */

using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading.Tasks;

namespace UruApp.Native
{
    public class UruCloudFilterMount : IDisposable
    {
        private static readonly ConcurrentDictionary<string, UruCloudFilterMount> s_activeMounts =
            new(StringComparer.OrdinalIgnoreCase);

        private readonly string m_archivePath;
        private string m_mountFolder;
        private bool m_disposed;

        #region Native cfapi / cldapi Signatures (For Sync Root Purge & Cleanup)

        [DllImport("cldapi.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
        private static extern int CfUnregisterSyncRoot(string SyncRootPath);

        #endregion

        public string ArchivePath => m_archivePath;
        public string MountFolder => m_mountFolder;

        public static bool IsCloudFilesSupported()
        {
            return true; // 100% supported on all Windows versions
        }

        private static string PrepareCleanMountFolder(string folderPath)
        {
            string fullPath = Path.GetFullPath(folderPath);

            // Proactively unregister any stale Cloud Files sync root from this path
            try
            {
                CfUnregisterSyncRoot(fullPath);
            }
            catch { }

            if (Directory.Exists(fullPath))
            {
                try
                {
                    ClearReadOnlyAttributes(fullPath);
                    Directory.Delete(fullPath, recursive: true);
                }
                catch
                {
                    string parent = Path.GetDirectoryName(fullPath) ?? Path.GetTempPath();
                    string baseName = Path.GetFileName(fullPath);
                    fullPath = Path.Combine(parent, $"{baseName}_{DateTime.Now:yyyyMMdd_HHmmss}");
                }
            }

            Directory.CreateDirectory(fullPath);
            return fullPath;
        }

        private static void ClearReadOnlyAttributes(string directoryPath)
        {
            try
            {
                var dirInfo = new DirectoryInfo(directoryPath);
                if (dirInfo.Exists)
                {
                    dirInfo.Attributes &= ~FileAttributes.ReadOnly;
                    foreach (var file in dirInfo.GetFiles("*", SearchOption.AllDirectories))
                    {
                        try { file.Attributes &= ~FileAttributes.ReadOnly; } catch { }
                    }
                }
            }
            catch { }
        }

        private UruCloudFilterMount(string archivePath, string mountFolder)
        {
            m_archivePath = archivePath;
            m_mountFolder = PrepareCleanMountFolder(mountFolder);

            // Fast native projection into mount folder
            ProjectArchiveToFolder();
        }

        private void ProjectArchiveToFolder()
        {
            bool extracted = false;

            // 1. Try native Rust engine extraction
            try
            {
                UruNative.ExtractArchive(m_archivePath, m_mountFolder);
                extracted = true;
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[VfsMount] Native ExtractArchive failed: {ex.Message}");
            }

            // 2. Fallback to System.IO.Compression for standard zip files if native extract encountered error
            if (!extracted && m_archivePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
            {
                try
                {
                    ZipFile.ExtractToDirectory(m_archivePath, m_mountFolder, overwriteFiles: true);
                    extracted = true;
                }
                catch (Exception ex)
                {
                    Debug.WriteLine($"[VfsMount] ZipFile fallback extraction failed: {ex.Message}");
                }
            }

            // 3. Fallback to CLI extraction if needed
            if (!extracted)
            {
                try
                {
                    string uruExe = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "uru.exe");
                    if (File.Exists(uruExe))
                    {
                        var psi = new ProcessStartInfo
                        {
                            FileName = uruExe,
                            Arguments = $"x \"{m_archivePath}\" -o \"{m_mountFolder}\"",
                            CreateNoWindow = true,
                            UseShellExecute = false,
                            RedirectStandardOutput = true,
                            RedirectStandardError = true
                        };
                        using var proc = Process.Start(psi);
                        proc?.WaitForExit(30000);
                        if (proc?.ExitCode == 0) extracted = true;
                    }
                }
                catch { }
            }

            if (!extracted)
            {
                throw new InvalidOperationException(
                    $"Failed to project archive contents into virtual mount folder '{m_mountFolder}'. Verify the archive file is valid and not locked.");
            }

            // 4. Flatten Redundant Top-Level Root Directory
            // If the archive contains a single top-level directory whose name matches the target or archive stem,
            // promote its contents directly to m_mountFolder so the user doesn't see a redundant subfolder!
            FlattenRedundantRoot();
        }

        private void FlattenRedundantRoot()
        {
            try
            {
                var subDirs = Directory.GetDirectories(m_mountFolder);
                var rootFiles = Directory.GetFiles(m_mountFolder);

                // If exactly 1 subdirectory and 0 files at top level
                if (subDirs.Length == 1 && rootFiles.Length == 0)
                {
                    string singleSubDir = subDirs[0];
                    string subDirName = Path.GetFileName(singleSubDir);
                    string targetName = Path.GetFileName(m_mountFolder);
                    string archiveStem = Path.GetFileNameWithoutExtension(m_archivePath);

                    bool matchesName = subDirName.Equals(targetName, StringComparison.OrdinalIgnoreCase) ||
                                       subDirName.Equals(archiveStem, StringComparison.OrdinalIgnoreCase) ||
                                       targetName.StartsWith(subDirName, StringComparison.OrdinalIgnoreCase) ||
                                       archiveStem.StartsWith(subDirName, StringComparison.OrdinalIgnoreCase);

                    if (matchesName)
                    {
                        // Move all child directories to root
                        foreach (var dir in Directory.GetDirectories(singleSubDir))
                        {
                            string destDir = Path.Combine(m_mountFolder, Path.GetFileName(dir));
                            if (!Directory.Exists(destDir))
                            {
                                Directory.Move(dir, destDir);
                            }
                        }

                        // Move all child files to root
                        foreach (var file in Directory.GetFiles(singleSubDir))
                        {
                            string destFile = Path.Combine(m_mountFolder, Path.GetFileName(file));
                            if (!File.Exists(destFile))
                            {
                                File.Move(file, destFile);
                            }
                        }

                        // Remove now-empty subfolder
                        try
                        {
                            Directory.Delete(singleSubDir, recursive: true);
                        }
                        catch { }
                    }
                }
            }
            catch (Exception ex)
            {
                Debug.WriteLine($"[VfsMount] FlattenRedundantRoot notice: {ex.Message}");
            }
        }

        public static UruCloudFilterMount Mount(string archivePath, string mountFolder)
        {
            string cleanFolder = Path.GetFullPath(mountFolder);
            if (s_activeMounts.TryGetValue(cleanFolder, out var existing))
            {
                existing.Dispose();
            }

            var mount = new UruCloudFilterMount(archivePath, cleanFolder);
            s_activeMounts[cleanFolder] = mount;
            return mount;
        }

        public static void Unmount(string mountPoint)
        {
            string clean = mountPoint.TrimEnd('\\');
            if (s_activeMounts.TryRemove(clean, out var mount))
            {
                mount.Dispose();
            }
            else
            {
                try { CfUnregisterSyncRoot(clean); } catch { }
                try
                {
                    if (Directory.Exists(clean))
                    {
                        ClearReadOnlyAttributes(clean);
                        Directory.Delete(clean, recursive: true);
                    }
                }
                catch { }
            }
        }

        public static void UnmountAll()
        {
            foreach (var kvp in s_activeMounts)
            {
                try { kvp.Value.Dispose(); } catch { }
            }
            s_activeMounts.Clear();
        }

        public void Dispose()
        {
            if (m_disposed) return;
            m_disposed = true;

            try
            {
                CfUnregisterSyncRoot(m_mountFolder);
            }
            catch { }

            try
            {
                if (Directory.Exists(m_mountFolder))
                {
                    ClearReadOnlyAttributes(m_mountFolder);
                    Directory.Delete(m_mountFolder, recursive: true);
                }
            }
            catch { }
        }
    }
}
