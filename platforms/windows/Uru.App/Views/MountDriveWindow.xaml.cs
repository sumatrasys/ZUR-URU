/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Virtual File System & Ghost Mount
 */

using System;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Media;
using Microsoft.Win32;
using UruApp.Models;
using UruApp.Native;

namespace UruApp.Views
{
    public class MountedDriveInfo
    {
        public string MountPoint { get; set; } = "";
        public string Engine { get; set; } = "Driverless Virtual Folder";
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

            // Proactively purge any stale / dangling virtual drive letters created by legacy sessions
            try
            {
                UruNative.CleanupDanglingVirtualDrives();
            }
            catch { }

            CheckSystemPrerequisites();
            LoadPersistedMounts();
            UpdateMountUIState();

            if (!string.IsNullOrWhiteSpace(initialArchive) && File.Exists(initialArchive))
            {
                TxtArchivePath.Text = initialArchive;
                UpdateDefaultMountFolder(initialArchive);
            }
            else
            {
                UpdateDefaultMountFolder("archive");
            }
        }

        private void CheckSystemPrerequisites()
        {
            try
            {
                TxtPrereqBadge.Text = "READY";
                TxtPrereqBadge.Foreground = (Brush)FindResource("EmeraldBrush");
                if (BorderPrereqWarning != null)
                {
                    BorderPrereqWarning.Visibility = Visibility.Collapsed;
                }
            }
            catch
            {
                if (TxtPrereqBadge != null)
                {
                    TxtPrereqBadge.Text = "READY";
                }
            }
        }

        private void ValidateTargetFolderVolume(string targetPath)
        {
            if (string.IsNullOrWhiteSpace(targetPath))
            {
                TxtVolumeInfo.Text = "Volume: Please select a target mount folder";
                BorderPrereqWarning.Visibility = Visibility.Collapsed;
                return;
            }

            try
            {
                string? root = Path.GetPathRoot(Path.GetFullPath(targetPath));
                if (string.IsNullOrEmpty(root))
                {
                    TxtVolumeInfo.Text = "Volume: Unknown path";
                    return;
                }

                DriveInfo drive = new(root);
                if (drive.IsReady)
                {
                    string fs = drive.DriveFormat.ToUpperInvariant();
                    long freeGb = drive.AvailableFreeSpace / (1024 * 1024 * 1024);
                    TxtVolumeInfo.Text = $"Volume: {root} ({fs}) • {freeGb} GB free space";
                    BorderPrereqWarning.Visibility = Visibility.Collapsed;
                }
            }
            catch (Exception ex)
            {
                TxtVolumeInfo.Text = $"Volume: {ex.Message}";
            }
        }

        private void ShowPrereqWarning(string title, string message, string buttonText, Action onFix)
        {
            TxtPrereqWarningTitle.Text = $"⚠ {title}";
            TxtPrereqWarningMessage.Text = message;
            BtnFixPrereq.Content = buttonText;
            BtnFixPrereq.Tag = onFix;
            BorderPrereqWarning.Visibility = Visibility.Visible;
        }

        private void BtnFixPrereq_Click(object sender, RoutedEventArgs e)
        {
            if (BtnFixPrereq.Tag is Action act)
            {
                act.Invoke();
            }
        }

        private void UpdateMountUIState()
        {
            int count = s_activeMounts.Count;
            TxtMountCount.Text = $"{count} {(count == 1 ? "Folder" : "Folders")}";
            PnlEmptyMounts.Visibility = count == 0 ? Visibility.Visible : Visibility.Collapsed;
            DataGridMounts.Visibility = count > 0 ? Visibility.Visible : Visibility.Collapsed;
            BtnOpenExplorer.IsEnabled = count > 0;
            BtnUnmount.IsEnabled = count > 0;
        }

        private static void LoadPersistedMounts()
        {
            s_activeMounts.Clear();
            var saved = AppSettings.Current.ActiveMounts;
            if (saved == null || saved.Count == 0) return;

            foreach (var m in saved)
            {
                bool exists = Directory.Exists(m.MountPoint);
                s_activeMounts.Add(new MountedDriveInfo
                {
                    MountPoint = m.MountPoint,
                    Engine = "Driverless Virtual Folder",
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

        private void UpdateDefaultMountFolder(string archivePath)
        {
            try
            {
                string stem = Path.GetFileNameWithoutExtension(archivePath);
                if (string.IsNullOrWhiteSpace(stem)) stem = "archive";
                string baseDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "MountedArchives");
                Directory.CreateDirectory(baseDir);
                TxtMountFolder.Text = Path.Combine(baseDir, stem);
                ValidateTargetFolderVolume(TxtMountFolder.Text);
            }
            catch { }
        }

        private void BtnBrowseArchive_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Select Archive to Ghost Mount",
                Filter = "All Supported Archives (*.zur;*.zip;*.7z;*.tar;*.tar.gz)|*.zur;*.zip;*.7z;*.tar;*.tar.gz;*.tgz|URU ZUR Archives (*.zur)|*.zur|ZIP Archives (*.zip)|*.zip|All Files (*.*)|*.*"
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtArchivePath.Text = dlg.FileName;
                UpdateDefaultMountFolder(dlg.FileName);
            }
        }

        private void BtnBrowseFolder_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog
            {
                Title = "Select Mount Target Folder (Empty Folder Recommended)",
                InitialDirectory = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "MountedArchives")
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtMountFolder.Text = dlg.FolderName;
                ValidateTargetFolderVolume(dlg.FolderName);
            }
        }

        private void BtnCloudUrl_Click(object sender, RoutedEventArgs e)
        {
            var inputDlg = new Window
            {
                Title = "Mount Remote Cloud Archive URL",
                Width = 540,
                Height = 220,
                WindowStartupLocation = WindowStartupLocation.CenterOwner,
                Owner = this,
                Background = (Brush)FindResource("BgWindowBrush"),
                Foreground = (Brush)FindResource("TextPrimaryBrush")
            };

            var stack = new System.Windows.Controls.StackPanel { Margin = new Thickness(20) };
            var lbl = new System.Windows.Controls.TextBlock
            {
                Text = "Enter direct HTTP, HTTPS, or S3 URL of remote archive (.zur / .zip):",
                Margin = new Thickness(0, 0, 0, 8),
                Foreground = (Brush)FindResource("TextSecondaryBrush"),
                FontSize = 12
            };
            var txtUrl = new System.Windows.Controls.TextBox
            {
                Text = "https://",
                Padding = new Thickness(6),
                Background = (Brush)FindResource("BgInputBrush"),
                Foreground = (Brush)FindResource("TextPrimaryBrush"),
                BorderBrush = (Brush)FindResource("BorderBrush"),
                Margin = new Thickness(0, 0, 0, 16)
            };
            var btnOk = new System.Windows.Controls.Button
            {
                Content = "Use Cloud URL",
                Style = (Style)FindResource("PrimaryGoldButtonStyle"),
                Padding = new Thickness(16, 6, 16, 6),
                HorizontalAlignment = HorizontalAlignment.Right
            };
            btnOk.Click += (s, args) =>
            {
                if (Uri.TryCreate(txtUrl.Text.Trim(), UriKind.Absolute, out var uriResult)
                    && (uriResult.Scheme == Uri.UriSchemeHttp || uriResult.Scheme == Uri.UriSchemeHttps || uriResult.Scheme == "s3"))
                {
                    TxtArchivePath.Text = txtUrl.Text.Trim();
                    string stem = Path.GetFileNameWithoutExtension(uriResult.LocalPath);
                    if (string.IsNullOrWhiteSpace(stem)) stem = "cloud_archive";
                    string baseDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "MountedArchives");
                    TxtMountFolder.Text = Path.Combine(baseDir, stem);
                    inputDlg.Close();
                }
                else
                {
                    MessageBox.Show(inputDlg, "Please enter a valid HTTP, HTTPS, or S3 archive URL.", "Invalid URL", MessageBoxButton.OK, MessageBoxImage.Warning);
                }
            };

            stack.Children.Add(lbl);
            stack.Children.Add(txtUrl);
            stack.Children.Add(btnOk);
            inputDlg.Content = stack;
            inputDlg.ShowDialog();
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
                UpdateDefaultMountFolder(txt);
            }
        }

        private void TxtMountFolder_TextChanged(object sender, System.Windows.Controls.TextChangedEventArgs e)
        {
            ValidateTargetFolderVolume(TxtMountFolder.Text.Trim());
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

            string mountPoint = TxtMountFolder.Text.Trim();
            if (string.IsNullOrWhiteSpace(mountPoint))
            {
                MessageBox.Show(this, "Please specify a target folder for virtual folder mount.", "No Target Folder", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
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
                var mountInstance = await Task.Run(() => UruCloudFilterMount.Mount(archivePath, mountPoint));
                string effectiveFolder = mountInstance.MountFolder;

                var mount = new MountedDriveInfo
                {
                    MountPoint = effectiveFolder,
                    Engine = "Driverless Virtual Folder",
                    ArchivePath = isCloud ? $"[Cloud] {archivePath}" : archivePath,
                    AccessMode = "Read-Only",
                    Status = isCloud ? "Cloud Streaming" : "Active"
                };
                s_activeMounts.Add(mount);
                SyncPersistedMounts();
                UpdateMountUIState();

                var res = MessageBox.Show(this,
                    $"{(isCloud ? "Cloud archive" : "Archive")} successfully mounted to:\n{effectiveFolder}\n\nWould you like to open it in Windows Explorer now?",
                    "Virtual Filesystem Mounted", MessageBoxButton.YesNo, MessageBoxImage.Information);

                if (res == MessageBoxResult.Yes)
                {
                    try
                    {
                        Process.Start(new ProcessStartInfo("explorer.exe", effectiveFolder) { UseShellExecute = true });
                    }
                    catch { }
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this,
                    $"Failed to mount virtual filesystem:\n\n{ex.Message}",
                    "Mount Error", MessageBoxButton.OK, MessageBoxImage.Error);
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
                MessageBox.Show(this, "Please select an active mount from the table to unmount.", "Unmount", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            try
            {
                try
                {
                    UruCloudFilterMount.Unmount(sel.MountPoint);
                }
                catch (Exception ex)
                {
                    if (!sel.Status.Contains("Stale") && !sel.Status.Contains("Dismounted"))
                    {
                        throw;
                    }
                    Debug.WriteLine($"Ignored stale dismount error: {ex.Message}");
                }

                s_activeMounts.Remove(sel);
                SyncPersistedMounts();
                UpdateMountUIState();
                MessageBox.Show(this, $"Mount '{sel.MountPoint}' removed successfully.", "Unmounted", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to unmount '{sel.MountPoint}':\n\n{ex.Message}", "Unmount Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void BtnCleanupShell_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                UruNative.CleanupDanglingVirtualDrives();
                UruCloudFilterMount.UnmountAll();

                // Clean up any stale directories under default base
                try
                {
                    string defaultBase = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "MountedArchives");
                    if (Directory.Exists(defaultBase))
                    {
                        foreach (var sub in Directory.GetDirectories(defaultBase))
                        {
                            try { UruCloudFilterMount.Unmount(sub); } catch { }
                        }
                    }
                }
                catch { }

                s_activeMounts.Clear();
                SyncPersistedMounts();
                UpdateMountUIState();
                MessageBox.Show(this, "Cleaned up all dangling shell mounts and stale registrations from the Windows namespace.", "Shell Cleaned", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Error during shell cleanup: {ex.Message}", "Cleanup Notice", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private void BtnOpenExplorer_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridMounts.SelectedItem is not MountedDriveInfo sel)
            {
                MessageBox.Show(this, "Please select an active mounted folder from the table.", "Explorer", MessageBoxButton.OK, MessageBoxImage.Information);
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

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
