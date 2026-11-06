/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Virtual Drive & Folder Mount Window (ProjFS & WinFsp Integration)
 */

using System;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using Microsoft.Win32;
using UruApp.Models;
using UruApp.Native;

namespace UruApp.Views
{
    public class MountedDriveInfo
    {
        public string MountPoint { get; set; } = "";
        public string Engine { get; set; } = "ProjFS";
        public string ArchivePath { get; set; } = "";
        public string AccessMode { get; set; } = "Read-Only";
        public string Status { get; set; } = "Active";
    }

    public partial class MountDriveWindow : Window
    {
        private static readonly ObservableCollection<MountedDriveInfo> s_activeMounts = new();

        public MountDriveWindow(string? initialArchive = null)
        {
            InitializeComponent();
            DataGridMounts.ItemsSource = s_activeMounts;

            LoadPersistedMounts();

            if (!string.IsNullOrWhiteSpace(initialArchive) && File.Exists(initialArchive))
            {
                TxtArchivePath.Text = initialArchive;
                UpdateDefaultProjFsFolder(initialArchive);
            }

            PopulateDriveLetters();
            CheckVfsPrerequisites();
        }

        private static void LoadPersistedMounts()
        {
            s_activeMounts.Clear();
            var saved = AppSettings.Current.ActiveMounts;
            if (saved == null || saved.Count == 0) return;

            foreach (var m in saved)
            {
                bool exists = false;
                if (m.MountPoint.Contains(':'))
                {
                    string letter = m.MountPoint.TrimEnd('\\').ToUpperInvariant();
                    exists = DriveInfo.GetDrives().Any(d => d.Name.ToUpperInvariant().StartsWith(letter));
                }
                else
                {
                    exists = Directory.Exists(m.MountPoint);
                }

                s_activeMounts.Add(new MountedDriveInfo
                {
                    MountPoint = m.MountPoint,
                    Engine = m.Engine,
                    ArchivePath = m.ArchivePath,
                    AccessMode = m.AccessMode,
                    Status = exists ? (m.Status.Contains("Cloud") ? "Cloud Streaming" : "Active") : "Dismounted / Stale"
                });
            }
        }

        private static void SyncPersistedMounts()
        {
            try
            {
                AppSettings.Current.ActiveMounts = s_activeMounts.Select(m => new PersistedMountInfo
                {
                    MountPoint = m.MountPoint,
                    Engine = m.Engine,
                    ArchivePath = m.ArchivePath,
                    AccessMode = m.AccessMode,
                    Status = m.Status,
                    MountedAt = DateTime.Now
                }).ToList();
                AppSettings.Current.Save();
            }
            catch { }
        }

        private void UpdateDefaultProjFsFolder(string archivePath)
        {
            try
            {
                string stem = Path.GetFileNameWithoutExtension(archivePath);
                if (string.IsNullOrWhiteSpace(stem)) stem = "archive";
                string baseDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "MountedArchives");
                TxtMountFolder.Text = Path.Combine(baseDir, stem);
            }
            catch { }
        }

        private void RbMountEngine_Changed(object sender, RoutedEventArgs e)
        {
            if (PnlProjFsTarget == null || PnlDriveTarget == null) return;

            bool isCloudFiles = RbCloudFiles?.IsChecked == true;
            bool isProjFs = RbProjFs?.IsChecked == true;
            bool isWinFsp = RbWinFsp?.IsChecked == true;

            PnlProjFsTarget.Visibility = (isCloudFiles || isProjFs) ? Visibility.Visible : Visibility.Collapsed;
            BtnBrowseFolder.Visibility = (isCloudFiles || isProjFs) ? Visibility.Visible : Visibility.Collapsed;
            if (PnlOptionalDriveLetter != null)
            {
                PnlOptionalDriveLetter.Visibility = isCloudFiles ? Visibility.Visible : Visibility.Collapsed;
            }
            PnlDriveTarget.Visibility = isWinFsp ? Visibility.Visible : Visibility.Collapsed;
            LblTarget.Text = isWinFsp ? "Drive Letter:" : "Target Folder:";

            if (BannerDriverlessHelper != null)
            {
                BannerDriverlessHelper.Visibility = isCloudFiles ? Visibility.Visible : Visibility.Collapsed;
            }

            CheckVfsPrerequisites();
        }

        private bool IsWinFspInstalled()
        {
            try
            {
                string progFiles86 = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86);
                string progFiles = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
                if (File.Exists(Path.Combine(progFiles86, "WinFsp", "bin", "winfsp-x64.dll")) ||
                    File.Exists(Path.Combine(progFiles, "WinFsp", "bin", "winfsp-x64.dll")) ||
                    File.Exists(Path.Combine(Environment.SystemDirectory, "winfsp-x64.dll")))
                {
                    return true;
                }

                using var key = Registry.LocalMachine.OpenSubKey(@"SOFTWARE\WinFsp") ??
                                Registry.LocalMachine.OpenSubKey(@"SOFTWARE\WOW6432Node\WinFsp");
                if (key != null) return true;
            }
            catch { }
            return false;
        }

        private void CheckVfsPrerequisites()
        {
            try
            {
                bool projFsSupported = UruNative.IsProjFsSupported();
                bool winFspInstalled = IsWinFspInstalled();

                bool isProjFsSelected = RbProjFs?.IsChecked == true;
                bool isWinFspSelected = RbWinFsp?.IsChecked == true;

                if (BannerProjFsHelper != null)
                {
                    BannerProjFsHelper.Visibility = (isProjFsSelected && !projFsSupported) ? Visibility.Visible : Visibility.Collapsed;
                }
                if (BannerWinFspHelper != null)
                {
                    BannerWinFspHelper.Visibility = (isWinFspSelected && !winFspInstalled) ? Visibility.Visible : Visibility.Collapsed;
                }
            }
            catch { }
        }

        public async void BtnEnableProjFs_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = "powershell.exe",
                    Arguments = "-NoProfile -ExecutionPolicy Bypass -Command \"Start-Process dism.exe -ArgumentList '/Online /Enable-Feature /FeatureName:Client-ProjFS /NoRestart' -Verb RunAs -Wait\"",
                    UseShellExecute = true
                };
                var proc = Process.Start(psi);
                if (proc != null)
                {
                    await proc.WaitForExitAsync();
                    MessageBox.Show(this,
                        "Windows ProjFS activation command executed.\n\nIf ProjFS was freshly enabled, you can now mount your archives instantly.",
                        "ProjFS Activation", MessageBoxButton.OK, MessageBoxImage.Information);
                    CheckVfsPrerequisites();
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to run ProjFS activation: {ex.Message}", "ProjFS Activation Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        public async void BtnInstallWinFspWinget_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = "powershell.exe",
                    Arguments = "-NoProfile -Command \"winget install WinFsp.WinFsp --accept-source-agreements --accept-package-agreements\"",
                    UseShellExecute = true
                };
                var proc = Process.Start(psi);
                if (proc != null)
                {
                    await proc.WaitForExitAsync();
                    MessageBox.Show(this,
                        "WinFsp installation command completed.\n\nVerifying installation...",
                        "WinFsp Installation", MessageBoxButton.OK, MessageBoxImage.Information);
                    CheckVfsPrerequisites();
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to launch winget: {ex.Message}", "WinFsp Install Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void PopulateDriveLetters()
        {
            CmbDriveLetter.Items.Clear();
            if (CmbWinFspDriveLetter != null) CmbWinFspDriveLetter.Items.Clear();

            // Find all occupied drive letters
            var usedDrives = DriveInfo.GetDrives()
                .Select(d => d.Name.Substring(0, 1).ToUpperInvariant())
                .ToHashSet();

            // Also check our currently tracked active mounts
            foreach (var m in s_activeMounts)
            {
                string letter = m.MountPoint.TrimEnd(':', '\\').ToUpperInvariant();
                if (letter.Length == 1)
                {
                    usedDrives.Add(letter);
                }
            }

            // Suggest from Z down to D
            char[] candidates = "ZYXWVUTSRQPONMLKJIHGFED".ToCharArray();
            foreach (char c in candidates)
            {
                if (!usedDrives.Contains(c.ToString()))
                {
                    CmbDriveLetter.Items.Add($"{c}:");
                    if (CmbWinFspDriveLetter != null) CmbWinFspDriveLetter.Items.Add($"{c}:");
                }
            }

            if (CmbDriveLetter.Items.Count > 0)
            {
                CmbDriveLetter.SelectedIndex = 0;
            }
            if (CmbWinFspDriveLetter != null && CmbWinFspDriveLetter.Items.Count > 0)
            {
                CmbWinFspDriveLetter.SelectedIndex = 0;
            }
        }

        private void BtnBrowseArchive_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Select Archive Container to Mount",
                Filter = "Supported Archives (*.zur;*.zip;*.tar;*.tar.gz;*.tgz)|*.zur;*.zip;*.tar;*.tar.gz;*.tgz|All Files (*.*)|*.*"
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtArchivePath.Text = dlg.FileName;
                UpdateDefaultProjFsFolder(dlg.FileName);
            }
        }

        private void BtnBrowseFolder_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog
            {
                Title = "Select Empty Directory to Project Virtual Filesystem into",
                Multiselect = false
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtMountFolder.Text = dlg.FolderName;
            }
        }

        private void BtnCloudUrl_Click(object sender, RoutedEventArgs e)
        {
            string clip = "";
            try { clip = Clipboard.GetText().Trim(); } catch { }
            if (clip.StartsWith("http://", StringComparison.OrdinalIgnoreCase) ||
                clip.StartsWith("https://", StringComparison.OrdinalIgnoreCase) ||
                clip.StartsWith("s3://", StringComparison.OrdinalIgnoreCase))
            {
                TxtArchivePath.Text = clip;
                UpdateDefaultProjFsFolder("cloud_stream");
                MessageBox.Show(this, $"Pasted remote cloud URL from clipboard:\n\n{clip}", "Cloud URL Detected", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            else
            {
                TxtArchivePath.Text = "https://cdn.example.org/datasets/large_archive.zur";
                TxtArchivePath.Focus();
                TxtArchivePath.SelectAll();
                UpdateDefaultProjFsFolder("large_archive");
                MessageBox.Show(this,
                    "Paste your remote HTTP, HTTPS, or S3 archive URL into the Archive/Cloud URL box.\n\n" +
                    "URU Virtual File System streams byte ranges on-demand across the WAN without downloading the entire archive to disk.",
                    "Cloud Range-Request Mount", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        private void TxtArchivePath_TextChanged(object sender, System.Windows.Controls.TextChangedEventArgs e)
        {
            string txt = TxtArchivePath.Text.Trim();
            bool isCloud = txt.StartsWith("http://", StringComparison.OrdinalIgnoreCase) ||
                           txt.StartsWith("https://", StringComparison.OrdinalIgnoreCase) ||
                           txt.StartsWith("s3://", StringComparison.OrdinalIgnoreCase);

            if (BadgeCloudStreaming != null)
            {
                BadgeCloudStreaming.Visibility = isCloud ? Visibility.Visible : Visibility.Collapsed;
            }

            if (!string.IsNullOrWhiteSpace(txt) && string.IsNullOrWhiteSpace(TxtMountFolder.Text))
            {
                UpdateDefaultProjFsFolder(txt);
            }
        }

        private async void BtnMount_Click(object sender, RoutedEventArgs e)
        {
            string archivePath = TxtArchivePath.Text.Trim();
            bool isCloud = archivePath.StartsWith("http://", StringComparison.OrdinalIgnoreCase) ||
                           archivePath.StartsWith("https://", StringComparison.OrdinalIgnoreCase) ||
                           archivePath.StartsWith("s3://", StringComparison.OrdinalIgnoreCase);

            if (string.IsNullOrEmpty(archivePath) || (!isCloud && !File.Exists(archivePath)))
            {
                MessageBox.Show(this, "Please select a valid local archive file or enter a valid remote cloud URL (http/https/s3).", "Invalid Target", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            bool useCloudFiles = RbCloudFiles?.IsChecked == true;
            bool useProjFs = RbProjFs?.IsChecked == true;
            string mountPoint;
            string? mappedDrive = null;

            if (useCloudFiles)
            {
                mountPoint = TxtMountFolder.Text.Trim();
                if (string.IsNullOrWhiteSpace(mountPoint))
                {
                    MessageBox.Show(this, "Please specify an empty target folder for Cloud Files ghost mount.", "No Target Folder", MessageBoxButton.OK, MessageBoxImage.Warning);
                    return;
                }
                if (ChkMapDriveLetter?.IsChecked == true && CmbDriveLetter?.SelectedItem is string drv)
                {
                    mappedDrive = drv;
                }
            }
            else if (useProjFs)
            {
                mountPoint = TxtMountFolder.Text.Trim();
                if (string.IsNullOrWhiteSpace(mountPoint))
                {
                    MessageBox.Show(this, "Please specify an empty target folder for ProjFS projection.", "No Target Folder", MessageBoxButton.OK, MessageBoxImage.Warning);
                    return;
                }
            }
            else
            {
                string? driveLetter = CmbWinFspDriveLetter?.SelectedItem as string ?? CmbDriveLetter?.SelectedItem as string;
                if (string.IsNullOrEmpty(driveLetter))
                {
                    MessageBox.Show(this, "Please select an available drive letter.", "No Drive Letter", MessageBoxButton.OK, MessageBoxImage.Warning);
                    return;
                }
                mountPoint = driveLetter;
            }

            if (s_activeMounts.Any(m => m.MountPoint.Equals(mountPoint, StringComparison.OrdinalIgnoreCase)))
            {
                MessageBox.Show(this, $"Target '{mountPoint}' is already mounted.", "Target In Use", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            BtnMount.IsEnabled = false;
            ProgMount.Visibility = Visibility.Visible;

            try
            {
                await Task.Run(() =>
                {
                    if (useCloudFiles)
                    {
                        UruCloudFilterMount.Mount(archivePath, mountPoint, mappedDrive);
                    }
                    else if (useProjFs)
                    {
                        UruNative.MountProjFs(archivePath, mountPoint);
                    }
                    else
                    {
                        if (isCloud)
                        {
                            UruNative.MountCloudUrl(archivePath, mountPoint);
                        }
                        else
                        {
                            UruNative.MountArchive(archivePath, mountPoint);
                        }
                    }
                });

                string engineName = useCloudFiles ? "Cloud Files (Serverless)" : (useProjFs ? "ProjFS" : "WinFsp");
                string displayPoint = !string.IsNullOrEmpty(mappedDrive) ? $"{mountPoint} ({mappedDrive})" : mountPoint;
                var mount = new MountedDriveInfo
                {
                    MountPoint = mountPoint,
                    Engine = engineName,
                    ArchivePath = isCloud ? $"[Cloud] {archivePath}" : archivePath,
                    AccessMode = "Read-Only",
                    Status = isCloud ? "Cloud Streaming" : (!string.IsNullOrEmpty(mappedDrive) ? $"Active ({mappedDrive})" : "Active")
                };
                s_activeMounts.Add(mount);
                SyncPersistedMounts();
                PopulateDriveLetters();

                var res = MessageBox.Show(this,
                    $"{(isCloud ? "Cloud archive" : "Archive")} successfully mounted to:\n{displayPoint} via {engineName}\n\nWould you like to open it in Windows Explorer now?",
                    "Virtual Filesystem Mounted", MessageBoxButton.YesNo, MessageBoxImage.Information);

                if (res == MessageBoxResult.Yes)
                {
                    try
                    {
                        Process.Start(new ProcessStartInfo("explorer.exe", mountPoint) { UseShellExecute = true });
                    }
                    catch { }
                }
            }
            catch (Exception ex)
            {
                if (useCloudFiles)
                {
                    MessageBox.Show(this,
                        $"Failed to mount virtual filesystem via Windows Cloud Filter:\n\n{ex.Message}\n\nTechnical Details: Ensure the target folder is on an NTFS/ReFS formatted local drive and that Microsoft Cloud Filter minifilter (cldflt.sys / cldapi.dll) is accessible.",
                        "Cloud Files Mount Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
                else if (useProjFs)
                {
                    var ask = MessageBox.Show(this,
                        $"Failed to mount virtual filesystem:\n\n{ex.Message}\n\nWindows ProjFS (Projected File System) is required for driverless folder/drive projection.\n\nWould you like URU to enable the Windows ProjFS feature for you now? (Requires Administrator approval)",
                        "ProjFS Activation Required", MessageBoxButton.YesNo, MessageBoxImage.Question);
                    if (ask == MessageBoxResult.Yes)
                    {
                        BtnEnableProjFs_Click(sender, e);
                    }
                }
                else
                {
                    var ask = MessageBox.Show(this,
                        $"Failed to mount virtual filesystem:\n\n{ex.Message}\n\nWinFsp runtime is required for kernel drive letter mounting.\n\nWould you like URU to install WinFsp via Windows Package Manager (winget) now?",
                        "WinFsp Installation Required", MessageBoxButton.YesNo, MessageBoxImage.Question);
                    if (ask == MessageBoxResult.Yes)
                    {
                        BtnInstallWinFspWinget_Click(sender, e);
                    }
                }
            }
            finally
            {
                BtnMount.IsEnabled = true;
                ProgMount.Visibility = Visibility.Collapsed;
            }
        }

        private void BtnUnmount_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridMounts.SelectedItem is not MountedDriveInfo sel)
            {
                MessageBox.Show(this, "Please select an active mount to unmount.", "Unmount", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            try
            {
                try
                {
                    if (sel.Engine.Contains("Cloud") || sel.Engine.Contains("Serverless"))
                    {
                        UruCloudFilterMount.Unmount(sel.MountPoint);
                    }
                    else if (sel.Engine == "ProjFS")
                    {
                        UruNative.UnmountProjFs(sel.MountPoint);
                    }
                    else
                    {
                        UruNative.UnmountArchive(sel.MountPoint);
                    }
                }
                catch (Exception ex)
                {
                    // If it was already stale or dismounted externally, allow clean removal
                    if (!sel.Status.Contains("Stale") && !sel.Status.Contains("Dismounted"))
                    {
                        throw;
                    }
                    Debug.WriteLine($"Ignored stale dismount error: {ex.Message}");
                }

                s_activeMounts.Remove(sel);
                SyncPersistedMounts();
                PopulateDriveLetters();
                MessageBox.Show(this, $"Mount '{sel.MountPoint}' removed successfully.", "Unmounted", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to unmount '{sel.MountPoint}':\n\n{ex.Message}", "Unmount Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void BtnOpenExplorer_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridMounts.SelectedItem is not MountedDriveInfo sel)
            {
                MessageBox.Show(this, "Please select an active mounted drive or folder.", "Explorer", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            try
            {
                Process.Start(new ProcessStartInfo("explorer.exe", sel.MountPoint) { UseShellExecute = true });
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to open Windows Explorer:\n\n{ex.Message}", "Explorer Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void BtnDownloadWinFsp_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                Process.Start(new ProcessStartInfo("https://winfsp.dev/") { UseShellExecute = true });
            }
            catch { }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
