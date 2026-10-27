/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Threading.Tasks;
using System.Windows;
using Microsoft.Win32;
using UruApp.Native;

namespace UruApp.Views
{
    public partial class ForensicCarveWindow : Window
    {
        public ForensicCarveWindow(string? damagedArchive = null)
        {
            InitializeComponent();

            if (!string.IsNullOrWhiteSpace(damagedArchive) && File.Exists(damagedArchive))
            {
                TxtArchivePath.Text = damagedArchive;
                string dir = Path.GetDirectoryName(damagedArchive) ?? Environment.GetFolderPath(Environment.SpecialFolder.Desktop);
                string name = Path.GetFileNameWithoutExtension(damagedArchive);
                TxtDestPath.Text = Path.Combine(dir, $"{name}_salvaged");
            }
        }

        private void BtnBrowseArchive_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Select Corrupt or Damaged Archive",
                Filter = "All Supported Files (*.*)|*.*|ZUR Archive (*.zur)|*.zur|Zip Archive (*.zip)|*.zip|Tar Archive (*.tar;*.tar.gz)|*.tar;*.tar.gz|7-Zip Archive (*.7z)|*.7z"
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtArchivePath.Text = dlg.FileName;
                if (string.IsNullOrWhiteSpace(TxtDestPath.Text))
                {
                    string dir = Path.GetDirectoryName(dlg.FileName) ?? Environment.GetFolderPath(Environment.SpecialFolder.Desktop);
                    string name = Path.GetFileNameWithoutExtension(dlg.FileName);
                    TxtDestPath.Text = Path.Combine(dir, $"{name}_salvaged");
                }
            }
        }

        private void BtnBrowseDest_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog
            {
                Title = "Select Salvage Destination Folder",
                InitialDirectory = Directory.Exists(TxtDestPath.Text) ? TxtDestPath.Text : Environment.GetFolderPath(Environment.SpecialFolder.Desktop)
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtDestPath.Text = dlg.FolderName;
            }
        }

        private async void BtnStartCarve_Click(object sender, RoutedEventArgs e)
        {
            string archivePath = TxtArchivePath.Text.Trim();
            string destPath = TxtDestPath.Text.Trim();

            if (string.IsNullOrWhiteSpace(archivePath) || !File.Exists(archivePath))
            {
                MessageBox.Show(this, "Please select a valid damaged file or archive to salvage.", "Input Required", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            if (string.IsNullOrWhiteSpace(destPath))
            {
                MessageBox.Show(this, "Please specify an output folder to store salvaged files.", "Input Required", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            BtnStartCarve.IsEnabled = false;
            ProgressScan.IsIndeterminate = true;
            TxtStatus.Text = "Scanning raw sectors with PRONOM binary signature registry...";
            TxtSummary.Text = "";
            BtnOpenDest.IsEnabled = false;

            try
            {
                Directory.CreateDirectory(destPath);
                List<CarvedFileDto> results = await Task.Run(() => UruNative.ForensicCarve(archivePath, destPath));

                ProgressScan.IsIndeterminate = false;
                ProgressScan.Value = 100;
                GridCarved.ItemsSource = results;

                if (results.Count > 0)
                {
                    TxtStatus.Text = $"Salvage operation completed successfully. Extracted {results.Count} files.";
                    TxtSummary.Text = $"{results.Count} file(s) recovered";
                    BtnOpenDest.IsEnabled = true;
                }
                else
                {
                    TxtStatus.Text = "Scan completed. No known PRONOM format signatures were identified in the byte stream.";
                    TxtSummary.Text = "0 files found";
                }
            }
            catch (Exception ex)
            {
                ProgressScan.IsIndeterminate = false;
                ProgressScan.Value = 0;
                TxtStatus.Text = "Error encountered during salvage operation.";
                MessageBox.Show(this, $"Forensic carve operation failed:\n{ex.Message}", "Salvage Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
            finally
            {
                BtnStartCarve.IsEnabled = true;
            }
        }

        private void BtnOpenDest_Click(object sender, RoutedEventArgs e)
        {
            string dest = TxtDestPath.Text.Trim();
            if (Directory.Exists(dest))
            {
                try
                {
                    Process.Start(new ProcessStartInfo
                    {
                        FileName = dest,
                        UseShellExecute = true
                    });
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Could not open folder: {ex.Message}", "Open Folder", MessageBoxButton.OK, MessageBoxImage.Warning);
                }
            }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
