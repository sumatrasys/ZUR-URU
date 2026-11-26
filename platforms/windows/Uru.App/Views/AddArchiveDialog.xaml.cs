/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using Microsoft.Win32;

namespace UruApp.Views
{
    public partial class AddArchiveDialog : Window
    {
        public string ArchivePath => TxtArchivePath.Text.Trim();
        public string Format { get; private set; } = "zur";
        public int Level => (int)SliderLevel.Value;
        public string? MemoryCeiling { get; private set; }
        public string? Password => string.IsNullOrEmpty(TxtPassword.Password) ? null : TxtPassword.Password;
        public string? SignKeyPath => string.IsNullOrWhiteSpace(TxtSignKeyPath.Text) ? null : TxtSignKeyPath.Text.Trim();
        public bool DeleteAfterArchiving => ChkDeleteAfter.IsChecked == true;
        public bool TestArchivedFiles => ChkTestArchived.IsChecked == true;
        public bool CreateSfx => ChkCreateSfx.IsChecked == true;
        public bool PostQuantum => ChkPostQuantum.IsChecked == true;
        public bool EnableCruftScanner => ChkEnableCruftPruning.IsChecked == true;

        public ObservableCollection<string> FinalInputPaths { get; } = new();

        public AddArchiveDialog(string defaultTargetName, string defaultFolder, List<string>? initialItems = null)
        {
            InitializeComponent();
            ListInputItems.ItemsSource = FinalInputPaths;

            if (initialItems != null)
            {
                foreach (var item in initialItems)
                {
                    if (!FinalInputPaths.Contains(item)) FinalInputPaths.Add(item);
                }
            }
            UpdateItemSummary();

            if (FinalInputPaths.Count == 1)
            {
                string first = FinalInputPaths[0];
                string baseDir = Directory.Exists(first) ? Path.GetDirectoryName(first.TrimEnd('\\', '/')) ?? defaultFolder : Path.GetDirectoryName(first) ?? defaultFolder;
                defaultFolder = baseDir;
                defaultTargetName = UruApp.Models.SelectionProfile.GetItemArchiveBaseName(first) + ".zur";
            }
            else if (FinalInputPaths.Count > 1)
            {
                string first = FinalInputPaths[0];
                string baseDir = Path.GetDirectoryName(first.TrimEnd('\\', '/')) ?? defaultFolder;
                defaultFolder = baseDir;
                defaultTargetName = UruApp.Models.SelectionProfile.GetParentFolderArchiveBaseName(FinalInputPaths, defaultFolder) + ".zur";
            }

            TxtArchivePath.Text = Path.Combine(defaultFolder, defaultTargetName);
        }

        private void BtnAddFolder_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog { Title = "Select Folder to Add to Archive" };
            if (dlg.ShowDialog(this) == true && !FinalInputPaths.Contains(dlg.FolderName))
            {
                FinalInputPaths.Add(dlg.FolderName);
                UpdateItemSummary();
                UpdateDefaultArchivePathIfEmpty();
            }
        }

        private void BtnAddFiles_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog { Title = "Select Files to Add to Archive", Multiselect = true };
            if (dlg.ShowDialog(this) == true)
            {
                foreach (var file in dlg.FileNames)
                {
                    if (!FinalInputPaths.Contains(file)) FinalInputPaths.Add(file);
                }
                UpdateItemSummary();
                UpdateDefaultArchivePathIfEmpty();
            }
        }

        private void BtnRemoveItem_Click(object sender, RoutedEventArgs e)
        {
            var sel = ListInputItems.SelectedItems.Cast<string>().ToList();
            foreach (var item in sel) FinalInputPaths.Remove(item);
            UpdateItemSummary();
        }

        private void UpdateItemSummary()
        {
            int folders = FinalInputPaths.Count(Directory.Exists);
            int files = FinalInputPaths.Count(File.Exists);
            TxtItemSummary.Text = $"{FinalInputPaths.Count} items selected ({folders} folder(s), {files} file(s))";
        }

        private void UpdateDefaultArchivePathIfEmpty()
        {
            if (string.IsNullOrWhiteSpace(TxtArchivePath.Text) || TxtArchivePath.Text.EndsWith("Archive.zur", StringComparison.OrdinalIgnoreCase))
            {
                if (FinalInputPaths.Count > 0)
                {
                    string first = FinalInputPaths[0];
                    string baseDir = Directory.Exists(first) ? Path.GetDirectoryName(first.TrimEnd('\\', '/')) ?? @"C:\" : Path.GetDirectoryName(first) ?? @"C:\";
                    string name = Path.GetFileNameWithoutExtension(first.TrimEnd('\\', '/')) + "." + Format;
                    TxtArchivePath.Text = Path.Combine(baseDir, name);
                }
            }
        }

        private void BtnBrowseTarget_Click(object sender, RoutedEventArgs e)
        {
            SaveFileDialog dlg = new()
            {
                Filter = "ZUR Container (*.zur)|*.zur|7-Zip Archive (*.7z)|*.7z|Zip Archive (*.zip)|*.zip|Zstandard Tar (*.tar.zst)|*.tar.zst|Gzip Tar (*.tar.gz)|*.tar.gz|All Files (*.*)|*.*",
                FileName = Path.GetFileName(TxtArchivePath.Text)
            };
            if (dlg.ShowDialog(this) == true)
            {
                TxtArchivePath.Text = dlg.FileName;
                UpdateFormatFromExtension(dlg.FileName);
            }
        }

        private void UpdateFormatFromExtension(string path)
        {
            string lower = path.ToLowerInvariant();
            if (lower.EndsWith(".7z")) Radio7z.IsChecked = true;
            else if (lower.EndsWith(".zip")) RadioZip.IsChecked = true;
            else if (lower.EndsWith(".tar.zst") || lower.EndsWith(".tzst")) RadioTarZst.IsChecked = true;
            else if (lower.EndsWith(".tar.gz") || lower.EndsWith(".tgz")) RadioTarGz.IsChecked = true;
            else RadioZur.IsChecked = true;
        }

        private void Format_Checked(object sender, RoutedEventArgs e)
        {
            if (RadioZur?.IsChecked == true) Format = "zur";
            else if (Radio7z?.IsChecked == true) Format = "7z";
            else if (RadioZip?.IsChecked == true) Format = "zip";
            else if (RadioTarZst?.IsChecked == true) Format = "tar.zst";
            else if (RadioTarGz?.IsChecked == true) Format = "tar.gz";

            // Update file extension if needed
            string current = TxtArchivePath?.Text ?? "";
            if (!string.IsNullOrEmpty(current))
            {
                string dir = Path.GetDirectoryName(current) ?? @"C:\";
                string baseName = Path.GetFileNameWithoutExtension(current);
                if (baseName.EndsWith(".tar", StringComparison.OrdinalIgnoreCase))
                {
                    baseName = Path.GetFileNameWithoutExtension(baseName);
                }
                if (TxtArchivePath != null)
                {
                    TxtArchivePath.Text = Path.Combine(dir, $"{baseName}.{Format}");
                }
            }
        }

        private void SliderLevel_ValueChanged(object sender, RoutedPropertyChangedEventArgs<double> e)
        {
            if (TxtLevelLabel == null) return;
            int lvl = (int)SliderLevel.Value;
            string desc = lvl switch
            {
                0 => "Level 0 (Store Only)",
                1 => "Level 1 (Fastest)",
                3 => "Level 3 (Balanced Default)",
                6 => "Level 6 (Normal)",
                12 => "Level 12 (Maximum)",
                19 => "Level 19 (Ultra High)",
                22 => "Level 22 (Extreme Insane)",
                _ => $"Level {lvl}"
            };
            TxtLevelLabel.Text = desc;
        }

        private void CmbProfile_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (SliderLevel == null) return;
            switch (CmbProfile.SelectedIndex)
            {
                case 0: SliderLevel.Value = 3; break;
                case 1: SliderLevel.Value = 19; break;
                case 2: SliderLevel.Value = 1; break;
                case 3: SliderLevel.Value = 3; break;
                case 4: SliderLevel.Value = 9; break;
            }
        }

        private void BtnBrowseSignKey_Click(object sender, RoutedEventArgs e)
        {
            OpenFileDialog dlg = new()
            {
                Filter = "Ed25519 Private Key (*.key;*.pem)|*.key;*.pem|All Files (*.*)|*.*",
                Title = "Select Signing Private Key"
            };
            if (dlg.ShowDialog(this) == true)
            {
                TxtSignKeyPath.Text = dlg.FileName;
            }
        }

        private void BtnOk_Click(object sender, RoutedEventArgs e)
        {
            if (string.IsNullOrWhiteSpace(TxtArchivePath.Text))
            {
                MessageBox.Show(this, "Please enter a destination archive path.", "Validation Error", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            if (FinalInputPaths.Count == 0)
            {
                MessageBox.Show(this, "Please add at least one file or folder to compress.", "Nothing to Archive", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            if (!string.IsNullOrEmpty(TxtPassword.Password) && TxtPassword.Password != TxtPasswordConfirm.Password)
            {
                MessageBox.Show(this, "Passwords do not match. Please re-enter your encryption password.", "Password Mismatch", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            MemoryCeiling = CmbMemoryGovernor.SelectedIndex switch
            {
                1 => "512MB",
                2 => "1GB",
                3 => "2GB",
                4 => "4GB",
                5 => "8GB",
                _ => null
            };

            DialogResult = true;
            Close();
        }

        private void BtnCancel_Click(object sender, RoutedEventArgs e)
        {
            DialogResult = false;
            Close();
        }

        private void BtnHelp_Click(object sender, RoutedEventArgs e)
        {
            MessageBox.Show(this, 
                "URU Next-Gen Container (.zur) features Content-Defined Deduplication, Blake3 Merkle-tree verification, and Reed-Solomon Erasure Coding.\n\n" +
                "Level 1: Fast streaming compression\n" +
                "Level 3: Optimal speed-to-ratio tradeoff\n" +
                "Level 19+: Ultra-dense archival storage\n\n" +
                "Project Architect: Saleesh (https://github.com/saleesh4u)",
                "URU Archiving Help", MessageBoxButton.OK, MessageBoxImage.Information);
        }
    }
}
