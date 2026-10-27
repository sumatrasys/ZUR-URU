/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Archive Semantic Diff & Delta Analysis Window
 */

using System;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Threading.Tasks;
using System.Windows;
using Microsoft.Win32;
using UruApp.Models;
using UruApp.Native;

namespace UruApp.Views
{
    public partial class ArchiveDiffWindow : Window
    {
        private ArchiveDiffReportDto? m_lastReport = null;

        public ArchiveDiffWindow(string? baselineArchive = null)
        {
            InitializeComponent();

            if (!string.IsNullOrWhiteSpace(baselineArchive) && File.Exists(baselineArchive))
            {
                TxtArchiveA.Text = baselineArchive;
            }
        }

        private void BtnBrowseA_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Select Baseline Archive (A)",
                Filter = "Supported Archives (*.zur;*.zip;*.tar;*.tar.gz;*.tgz)|*.zur;*.zip;*.tar;*.tar.gz;*.tgz|All Files (*.*)|*.*"
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtArchiveA.Text = dlg.FileName;
            }
        }

        private void BtnBrowseB_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Select Target Archive (B)",
                Filter = "Supported Archives (*.zur;*.zip;*.tar;*.tar.gz;*.tgz)|*.zur;*.zip;*.tar;*.tar.gz;*.tgz|All Files (*.*)|*.*"
            };

            if (dlg.ShowDialog(this) == true)
            {
                TxtArchiveB.Text = dlg.FileName;
            }
        }

        private async void BtnCompare_Click(object sender, RoutedEventArgs e)
        {
            string pathA = TxtArchiveA.Text.Trim();
            string pathB = TxtArchiveB.Text.Trim();

            if (string.IsNullOrEmpty(pathA) || !File.Exists(pathA))
            {
                MessageBox.Show(this, "Please select a valid baseline archive (A).", "Baseline Archive Missing", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            if (string.IsNullOrEmpty(pathB) || !File.Exists(pathB))
            {
                MessageBox.Show(this, "Please select a valid target archive (B).", "Target Archive Missing", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            BtnCompare.IsEnabled = false;
            ProgDiff.Visibility = Visibility.Visible;

            try
            {
                var report = await Task.Run(() => UruNative.SemanticDiff(pathA, pathB));
                m_lastReport = report;

                // 1. Metric Badges
                TxtSimilarity.Text = $"{report.ContentSimilarityPercentage:F1}%";
                if (report.ContentSimilarityPercentage >= 80.0)
                {
                    TxtSimilarity.Foreground = (System.Windows.Media.Brush)FindResource("EmeraldBrush");
                }
                else if (report.ContentSimilarityPercentage >= 50.0)
                {
                    TxtSimilarity.Foreground = (System.Windows.Media.Brush)FindResource("GoldBrush");
                }
                else
                {
                    TxtSimilarity.Foreground = (System.Windows.Media.Brush)FindResource("RoseBrush");
                }

                string deltaPrefix = report.NetByteDelta > 0 ? "+" : (report.NetByteDelta < 0 ? "-" : "");
                TxtNetDelta.Text = $"{deltaPrefix}{ArchiveItem.FormatBytes((ulong)Math.Abs(report.NetByteDelta))}";
                if (report.NetByteDelta < 0)
                {
                    TxtNetDelta.Foreground = (System.Windows.Media.Brush)FindResource("EmeraldBrush");
                }
                else if (report.NetByteDelta > 0)
                {
                    TxtNetDelta.Foreground = (System.Windows.Media.Brush)FindResource("RoseBrush");
                }
                else
                {
                    TxtNetDelta.Foreground = (System.Windows.Media.Brush)FindResource("TextPrimaryBrush");
                }

                int countDiff = report.TotalFilesB - report.TotalFilesA;
                string countDiffPrefix = countDiff >= 0 ? "+" : "";
                TxtFileCounts.Text = $"{report.TotalFilesA} → {report.TotalFilesB} ({countDiffPrefix}{countDiff})";
                TxtUnchanged.Text = $"{report.UnchangedEntriesCount} identical";

                // 2. DataGrids
                DataGridModified.ItemsSource = report.ModifiedEntries;
                DataGridAdded.ItemsSource = report.AddedEntries.Select(entry => new ArchiveItem
                {
                    Name = entry.Name,
                    Size = entry.UncompressedSize,
                    PackedSize = entry.CompressedSize,
                    Method = entry.Method
                }).ToList();

                DataGridRemoved.ItemsSource = report.RemovedEntries.Select(entry => new ArchiveItem
                {
                    Name = entry.Name,
                    Size = entry.UncompressedSize,
                    Method = entry.Method
                }).ToList();

                var migrations = report.ModifiedEntries.Where(m => m.IsFormatMigration).ToList();
                DataGridMigrations.ItemsSource = migrations;

                // 3. Tab Headers
                TabModified.Header = $"Modified Files ({report.ModifiedEntries.Count})";
                TabAdded.Header = $"Added Files ({report.AddedEntries.Count})";
                TabRemoved.Header = $"Removed Files ({report.RemovedEntries.Count})";
                TabMigrations.Header = $"Format Migrations ({migrations.Count})";

                BtnExportJson.IsEnabled = true;
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Archive semantic diff comparison failed:\n\n{ex.Message}", "Diff Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
            finally
            {
                BtnCompare.IsEnabled = true;
                ProgDiff.Visibility = Visibility.Collapsed;
            }
        }

        private void BtnExportJson_Click(object sender, RoutedEventArgs e)
        {
            if (m_lastReport == null) return;

            var dlg = new SaveFileDialog
            {
                Title = "Export Archive Semantic Diff Report",
                Filter = "JSON Report (*.json)|*.json|All Files (*.*)|*.*",
                FileName = $"uru_diff_{DateTime.Now:yyyyMMdd_HHmmss}.json"
            };

            if (dlg.ShowDialog(this) == true)
            {
                try
                {
                    string json = JsonSerializer.Serialize(m_lastReport, new JsonSerializerOptions { WriteIndented = true });
                    File.WriteAllText(dlg.FileName, json);
                    MessageBox.Show(this, $"Diff report successfully exported to:\n{dlg.FileName}", "Diff Report Exported", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Failed to export JSON report:\n{ex.Message}", "Export Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
