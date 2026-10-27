/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Virtual Drive Mount Window (WinFsp Integration)
 */

using System;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using Microsoft.Win32;
using UruApp.Native;

namespace UruApp.Views
{
    public class MountedDriveInfo
    {
        public string DriveLetter { get; set; } = "";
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

            if (!string.IsNullOrWhiteSpace(initialArchive) && File.Exists(initialArchive))
            {
                TxtArchivePath.Text = initialArchive;
            }

            PopulateDriveLetters();
        }

        private void PopulateDriveLetters()
        {
            CmbDriveLetter.Items.Clear();

            // Find all occupied drive letters
            var usedDrives = DriveInfo.GetDrives()
                .Select(d => d.Name.Substring(0, 1).ToUpperInvariant())
                .ToHashSet();

            // Also check our currently tracked active mounts
            foreach (var m in s_activeMounts)
            {
                string letter = m.DriveLetter.TrimEnd(':', '\\').ToUpperInvariant();
                usedDrives.Add(letter);
            }

            // Suggest from Z down to D
            char[] candidates = "ZYXWVUTSRQPONMLKJIHGFED".ToCharArray();
            foreach (char c in candidates)
            {
                if (!usedDrives.Contains(c.ToString()))
                {
                    CmbDriveLetter.Items.Add($"{c}:");
                }
            }

            if (CmbDriveLetter.Items.Count > 0)
            {
                CmbDriveLetter.SelectedIndex = 0;
            }
        }

        private void BtnBrowseArchive_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Select Archive Container to Mount as Virtual Drive",
                Filter = "Supported Archives (*.zur;*.zip;*.tar;*.tar.gz;*.tgz)|*.zur;*.zip;*.tar;*.tar.gz;*.tgz|All Files (*.*)|*.*"
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtArchivePath.Text = dlg.FileName;
            }
        }

        private async void BtnMount_Click(object sender, RoutedEventArgs e)
        {
            string archivePath = TxtArchivePath.Text.Trim();
            if (string.IsNullOrEmpty(archivePath) || !File.Exists(archivePath))
            {
                MessageBox.Show(this, "Please select a valid archive file to mount.", "Invalid Archive", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            string? driveLetter = CmbDriveLetter.SelectedItem as string;
            if (string.IsNullOrEmpty(driveLetter))
            {
                MessageBox.Show(this, "Please select an available drive letter.", "No Drive Letter", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            if (s_activeMounts.Any(m => m.DriveLetter.Equals(driveLetter, StringComparison.OrdinalIgnoreCase)))
            {
                MessageBox.Show(this, $"Drive letter {driveLetter} is already mounted.", "Drive In Use", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            BtnMount.IsEnabled = false;
            ProgMount.Visibility = Visibility.Visible;

            try
            {
                await Task.Run(() => UruNative.MountArchive(archivePath, driveLetter));

                var mount = new MountedDriveInfo
                {
                    DriveLetter = driveLetter,
                    ArchivePath = archivePath,
                    AccessMode = ChkReadOnly.IsChecked == true ? "Read-Only" : "Read-Write",
                    Status = "Active"
                };
                s_activeMounts.Add(mount);
                PopulateDriveLetters();

                var res = MessageBox.Show(this,
                    $"Archive successfully mounted to {driveLetter}!\n\nWould you like to open it in Windows Explorer now?",
                    "Virtual Drive Mounted", MessageBoxButton.YesNo, MessageBoxImage.Information);

                if (res == MessageBoxResult.Yes)
                {
                    try
                    {
                        Process.Start(new ProcessStartInfo("explorer.exe", driveLetter + "\\") { UseShellExecute = true });
                    }
                    catch { }
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this,
                    $"Failed to mount archive as virtual drive:\n\n{ex.Message}\n\nNote: WinFsp kernel runtime must be installed on Windows to enable user-mode virtual drives.",
                    "Virtual Drive Mount Error", MessageBoxButton.OK, MessageBoxImage.Error);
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
                MessageBox.Show(this, "Please select an active mounted drive to unmount.", "Unmount", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            try
            {
                UruNative.UnmountArchive(sel.DriveLetter);
                s_activeMounts.Remove(sel);
                PopulateDriveLetters();
                MessageBox.Show(this, $"Virtual drive {sel.DriveLetter} has been unmounted successfully.", "Unmounted", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to unmount drive {sel.DriveLetter}:\n\n{ex.Message}", "Unmount Error", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private void BtnOpenExplorer_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridMounts.SelectedItem is not MountedDriveInfo sel)
            {
                if (s_activeMounts.Count > 0)
                {
                    sel = s_activeMounts[0];
                }
                else
                {
                    return;
                }
            }

            try
            {
                Process.Start(new ProcessStartInfo("explorer.exe", sel.DriveLetter + "\\") { UseShellExecute = true });
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Cannot open Explorer: {ex.Message}", "Explorer Error", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private void BtnDownloadWinFsp_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                Process.Start(new ProcessStartInfo("https://winfsp.dev/rel/") { UseShellExecute = true });
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Please visit https://winfsp.dev/rel/ to download WinFsp runtime.\n{ex.Message}", "WinFsp Download", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
