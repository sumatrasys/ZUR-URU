/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using Microsoft.Win32;

namespace UruApp.Views
{
    public partial class ExtractDialog : Window
    {
        private readonly string m_archivePath;
        private readonly string m_archiveBaseName;

        public string DestinationPath => TxtDestination.Text.Trim();
        public string FinalExtractionPath
        {
            get
            {
                string baseDir = string.IsNullOrWhiteSpace(TxtDestination.Text) ? (Path.GetDirectoryName(m_archivePath) ?? @"C:\") : TxtDestination.Text.Trim();
                if (RadioSubfolder?.IsChecked == true)
                {
                    return Path.Combine(baseDir, m_archiveBaseName);
                }
                return baseDir;
            }
        }

        public string? MemoryCeiling => null;
        public string? Password => string.IsNullOrEmpty(TxtPassword.Password) ? null : TxtPassword.Password;
        public bool OpenExplorerAfter => ChkOpenExplorer.IsChecked == true;
        public bool DeleteArchiveAfter => ChkDeleteArchive.IsChecked == true;

        public ExtractDialog(string archivePath)
        {
            InitializeComponent();
            m_archivePath = archivePath;

            string baseName = Path.GetFileNameWithoutExtension(archivePath);
            if (baseName.EndsWith(".tar", StringComparison.OrdinalIgnoreCase))
            {
                baseName = Path.GetFileNameWithoutExtension(baseName);
            }
            m_archiveBaseName = baseName;

            TxtSourceArchiveName.Text = $"Archive: {Path.GetFileName(archivePath)}";
            TxtSourceArchivePath.Text = $"Location: {archivePath}";

            string defaultDir = Path.GetDirectoryName(archivePath) ?? Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
            TxtDestination.Text = defaultDir;
            UpdateLivePreview();
        }

        private void UpdateLivePreview()
        {
            if (TxtLivePreview == null) return;
            try
            {
                TxtLivePreview.Text = FinalExtractionPath;
            }
            catch
            {
                TxtLivePreview.Text = TxtDestination.Text;
            }
        }

        private void TxtDestination_TextChanged(object sender, TextChangedEventArgs e)
        {
            UpdateLivePreview();
        }

        private void Structure_Checked(object sender, RoutedEventArgs e)
        {
            UpdateLivePreview();
        }

        private void BtnBrowseDest_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog
            {
                Title = "Select Destination Extraction Folder",
                InitialDirectory = Directory.Exists(TxtDestination.Text) ? TxtDestination.Text : (Path.GetDirectoryName(m_archivePath) ?? @"C:\")
            };
            if (dlg.ShowDialog(this) == true)
            {
                TxtDestination.Text = dlg.FolderName;
            }
        }

        private void BtnQuickCurrent_Click(object sender, RoutedEventArgs e)
        {
            TxtDestination.Text = Path.GetDirectoryName(m_archivePath) ?? @"C:\";
        }

        private void BtnQuickDownloads_Click(object sender, RoutedEventArgs e)
        {
            string p = MainWindow.GetDownloadsFolder();
            if (Directory.Exists(p)) TxtDestination.Text = p;
        }

        private void BtnQuickDesktop_Click(object sender, RoutedEventArgs e)
        {
            string p = Environment.GetFolderPath(Environment.SpecialFolder.Desktop);
            if (Directory.Exists(p)) TxtDestination.Text = p;
        }

        private void BtnQuickDocuments_Click(object sender, RoutedEventArgs e)
        {
            string p = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
            if (Directory.Exists(p)) TxtDestination.Text = p;
        }

        private void BtnOk_Click(object sender, RoutedEventArgs e)
        {
            if (string.IsNullOrWhiteSpace(TxtDestination.Text))
            {
                MessageBox.Show(this, "Please specify a destination extraction folder.", "Validation Error", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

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
                "URU Safe Extraction Engine automatically verifies Merkle tree hashes and sanitizes directory traversal attacks.\n\n" +
                "Project Architect: Saleesh (https://github.com/saleesh4u)",
                "Extraction Help", MessageBoxButton.OK, MessageBoxImage.Information);
        }
    }
}
