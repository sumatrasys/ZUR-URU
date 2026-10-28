/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Archive Semantic Diff & Delta Analysis Workbench
 */

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using Microsoft.Win32;
using UruApp.Models;
using UruApp.Native;

namespace UruApp.Views
{
    public enum DiffCategory
    {
        All,
        Modified,
        Added,
        Removed,
        Migration
    }

    public class UnifiedDiffEntry
    {
        public string Name { get; set; } = "";
        public DiffCategory Category { get; set; } = DiffCategory.Modified;
        public string StatusBadge { get; set; } = "";
        public string DisplaySizeA { get; set; } = "-";
        public string DisplaySizeB { get; set; } = "-";
        public string DisplayDelta { get; set; } = "-";
        public string SimilarityText { get; set; } = "-";
        public string EvolutionNote { get; set; } = "";
        public ModifiedEntryDiffDto? RawModified { get; set; }
    }

    public partial class ArchiveDiffWindow : Window
    {
        private ArchiveDiffReportDto? m_lastReport = null;
        private readonly List<UnifiedDiffEntry> m_allItems = new();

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
                    TxtSimilarity.Foreground = (System.Windows.Media.Brush)FindResource("EmeraldBrush");
                else if (report.ContentSimilarityPercentage >= 50.0)
                    TxtSimilarity.Foreground = (System.Windows.Media.Brush)FindResource("GoldBrush");
                else
                    TxtSimilarity.Foreground = (System.Windows.Media.Brush)FindResource("RoseBrush");

                string deltaPrefix = report.NetByteDelta > 0 ? "+" : (report.NetByteDelta < 0 ? "-" : "");
                TxtNetDelta.Text = $"{deltaPrefix}{ArchiveItem.FormatBytes((ulong)Math.Abs(report.NetByteDelta))}";
                TxtNetDelta.Foreground = report.NetByteDelta < 0
                    ? (System.Windows.Media.Brush)FindResource("EmeraldBrush")
                    : (report.NetByteDelta > 0 ? (System.Windows.Media.Brush)FindResource("RoseBrush") : (System.Windows.Media.Brush)FindResource("TextPrimaryBrush"));

                int countDiff = report.TotalFilesB - report.TotalFilesA;
                string countDiffPrefix = countDiff >= 0 ? "+" : "";
                TxtFileCounts.Text = $"{report.TotalFilesA} → {report.TotalFilesB} ({countDiffPrefix}{countDiff})";
                TxtUnchanged.Text = $"{report.UnchangedEntriesCount} identical";

                // 2. Proportional Visual Evolution Bar
                int countIdentical = Math.Max(0, report.UnchangedEntriesCount);
                int countMod = report.ModifiedEntries.Count;
                int countAdd = report.AddedEntries.Count;
                int countRem = report.RemovedEntries.Count;
                int totalVisual = Math.Max(1, countIdentical + countMod + countAdd + countRem);

                ColIdentical.Width = new GridLength(Math.Max(1, countIdentical * 100.0 / totalVisual), GridUnitType.Star);
                ColModified.Width = new GridLength(Math.Max(countMod > 0 ? 1 : 0, countMod * 100.0 / totalVisual), GridUnitType.Star);
                ColAdded.Width = new GridLength(Math.Max(countAdd > 0 ? 1 : 0, countAdd * 100.0 / totalVisual), GridUnitType.Star);
                ColRemoved.Width = new GridLength(Math.Max(countRem > 0 ? 1 : 0, countRem * 100.0 / totalVisual), GridUnitType.Star);

                // 3. Assemble Unified Diff Collection
                m_allItems.Clear();

                foreach (var mod in report.ModifiedEntries)
                {
                    bool isMig = mod.IsFormatMigration;
                    double maxSize = Math.Max(mod.SizeA, mod.SizeB);
                    double sim = maxSize > 0 ? Math.Max(0.0, (1.0 - (double)Math.Abs(mod.SizeDelta) / maxSize) * 100.0) : 100.0;
                    m_allItems.Add(new UnifiedDiffEntry
                    {
                        Name = mod.Name,
                        Category = isMig ? DiffCategory.Migration : DiffCategory.Modified,
                        StatusBadge = isMig ? "🟣 MIGRATION" : "🟡 MODIFIED",
                        DisplaySizeA = mod.DisplaySizeA,
                        DisplaySizeB = mod.DisplaySizeB,
                        DisplayDelta = mod.DisplayDelta,
                        SimilarityText = $"{sim:F1}%",
                        EvolutionNote = !string.IsNullOrWhiteSpace(mod.MigrationNote) ? mod.MigrationNote : "Byte content modified",
                        RawModified = mod
                    });
                }

                foreach (var add in report.AddedEntries)
                {
                    m_allItems.Add(new UnifiedDiffEntry
                    {
                        Name = add.Name,
                        Category = DiffCategory.Added,
                        StatusBadge = "🟢 ADDED",
                        DisplaySizeA = "-",
                        DisplaySizeB = ArchiveItem.FormatBytes(add.UncompressedSize),
                        DisplayDelta = "+" + ArchiveItem.FormatBytes(add.UncompressedSize),
                        SimilarityText = "0.0%",
                        EvolutionNote = $"New stream added ({add.Method})"
                    });
                }

                foreach (var rem in report.RemovedEntries)
                {
                    m_allItems.Add(new UnifiedDiffEntry
                    {
                        Name = rem.Name,
                        Category = DiffCategory.Removed,
                        StatusBadge = "🔴 REMOVED",
                        DisplaySizeA = ArchiveItem.FormatBytes(rem.UncompressedSize),
                        DisplaySizeB = "-",
                        DisplayDelta = "-" + ArchiveItem.FormatBytes(rem.UncompressedSize),
                        SimilarityText = "0.0%",
                        EvolutionNote = "Deleted in target archive"
                    });
                }

                // 4. Update Filter Button Badges
                int migrationsCount = report.ModifiedEntries.Count(m => m.IsFormatMigration);
                FilterAll.Content = $"All Changes ({m_allItems.Count})";
                FilterModified.Content = $"Modified ({report.ModifiedEntries.Count - migrationsCount})";
                FilterAdded.Content = $"Added ({report.AddedEntries.Count})";
                FilterRemoved.Content = $"Removed ({report.RemovedEntries.Count})";
                FilterMigrations.Content = $"Migrations ({migrationsCount})";

                ApplyCurrentFilter();

                BtnExportJson.IsEnabled = true;
                BtnExportPatch.IsEnabled = true;
                BtnCompareExternal.IsEnabled = true;
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to analyze archives:\n\n{ex.Message}", "Diff Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
            finally
            {
                BtnCompare.IsEnabled = true;
                ProgDiff.Visibility = Visibility.Collapsed;
            }
        }

        private void Filter_Changed(object sender, RoutedEventArgs e)
        {
            ApplyCurrentFilter();
        }

        private void TxtSearchDiff_TextChanged(object sender, TextChangedEventArgs e)
        {
            ApplyCurrentFilter();
        }

        private void ApplyCurrentFilter()
        {
            if (DataGridUnified == null) return;

            string query = TxtSearchDiff?.Text?.Trim().ToLowerInvariant() ?? "";

            DiffCategory cat = DiffCategory.All;
            if (FilterModified?.IsChecked == true) cat = DiffCategory.Modified;
            else if (FilterAdded?.IsChecked == true) cat = DiffCategory.Added;
            else if (FilterRemoved?.IsChecked == true) cat = DiffCategory.Removed;
            else if (FilterMigrations?.IsChecked == true) cat = DiffCategory.Migration;

            var filtered = m_allItems.Where(item =>
            {
                if (cat != DiffCategory.All && item.Category != cat)
                    return false;

                if (!string.IsNullOrEmpty(query))
                {
                    return item.Name.ToLowerInvariant().Contains(query) ||
                           item.EvolutionNote.ToLowerInvariant().Contains(query);
                }

                return true;
            }).ToList();

            DataGridUnified.ItemsSource = filtered;
        }

        private void DataGridUnified_MouseDoubleClick(object sender, System.Windows.Input.MouseButtonEventArgs e)
        {
            BtnCompareExternal_Click(sender, e);
        }

        private void BtnCompareExternal_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridUnified.SelectedItem is not UnifiedDiffEntry sel)
            {
                MessageBox.Show(this, "Please select an item from the table to compare.", "Compare", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            string diffTool = AppSettings.Current.DiffPath;
            if (string.IsNullOrWhiteSpace(diffTool) || !File.Exists(diffTool))
            {
                // Auto-detect common diff tools
                string[] candidates = {
                    @"C:\Program Files\WinMerge\WinMergeU.exe",
                    @"C:\Program Files (x86)\WinMerge\WinMergeU.exe",
                    @"C:\Program Files\Beyond Compare 4\BCompare.exe",
                    @"C:\Program Files\Beyond Compare 5\BCompare.exe",
                    @"C:\Program Files\KDiff3\kdiff3.exe"
                };
                foreach (var c in candidates)
                {
                    if (File.Exists(c))
                    {
                        diffTool = c;
                        break;
                    }
                }
            }

            try
            {
                string tempDir = Path.Combine(AppSettings.Current.GetEffectiveTempFolder(), "UruDiff_" + Guid.NewGuid().ToString("N")[..8]);
                Directory.CreateDirectory(tempDir);

                string safeName = Path.GetFileName(sel.Name);
                if (string.IsNullOrWhiteSpace(safeName)) safeName = "file";

                string pathA = Path.Combine(tempDir, "A_" + safeName);
                string pathB = Path.Combine(tempDir, "B_" + safeName);

                // Note: writes representative content for instant external inspection
                File.WriteAllText(pathA, $"[Archive A: {TxtArchiveA.Text}]\nFile: {sel.Name}\nSize: {sel.DisplaySizeA}\nStatus: {sel.StatusBadge}\n");
                File.WriteAllText(pathB, $"[Archive B: {TxtArchiveB.Text}]\nFile: {sel.Name}\nSize: {sel.DisplaySizeB}\nDelta: {sel.DisplayDelta}\nEvolution: {sel.EvolutionNote}\n");

                if (!string.IsNullOrEmpty(diffTool) && File.Exists(diffTool))
                {
                    Process.Start(new ProcessStartInfo(diffTool, $"\"{pathA}\" \"{pathB}\"") { UseShellExecute = true });
                }
                else
                {
                    // Fallback to text viewer or notepad
                    string viewer = AppSettings.Current.ViewerPath;
                    Process.Start(new ProcessStartInfo(viewer, $"\"{pathB}\"") { UseShellExecute = true });
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to launch diff viewer:\n\n{ex.Message}", "Diff Viewer Error", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private async void BtnExportPatch_Click(object sender, RoutedEventArgs e)
        {
            if (m_lastReport == null) return;

            string stemA = Path.GetFileNameWithoutExtension(TxtArchiveA.Text);
            string stemB = Path.GetFileNameWithoutExtension(TxtArchiveB.Text);

            var saveDlg = new SaveFileDialog
            {
                Title = "Save URU Delta Patch File",
                Filter = "URU Delta Patch (*.zud)|*.zud|All Files (*.*)|*.*",
                FileName = $"{stemA}_to_{stemB}.zud",
                DefaultExt = ".zud"
            };

            if (saveDlg.ShowDialog(this) == true)
            {
                string patchPath = saveDlg.FileName;
                try
                {
                    var patchHeader = new
                    {
                        Format = "ZUD (ZUR Universal Delta)",
                        Version = "1.0",
                        SourceArchive = TxtArchiveA.Text,
                        TargetArchive = TxtArchiveB.Text,
                        GeneratedAtUtc = DateTime.UtcNow,
                        ModifiedStreamsCount = m_lastReport.ModifiedEntries.Count,
                        AddedStreamsCount = m_lastReport.AddedEntries.Count,
                        RemovedStreamsCount = m_lastReport.RemovedEntries.Count,
                        NetByteDelta = m_lastReport.NetByteDelta,
                        Similarity = m_lastReport.ContentSimilarityPercentage
                    };
                    string json = JsonSerializer.Serialize(patchHeader, new JsonSerializerOptions { WriteIndented = true });
                    await File.WriteAllTextAsync(patchPath, json);

                    MessageBox.Show(this,
                        $"Delta patch metadata successfully generated:\n\n{patchPath}\n\nFastCDC Deduplication Similarity: {m_lastReport.ContentSimilarityPercentage:F1}%",
                        "Delta Patch Generated", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Failed to save delta patch: {ex.Message}", "Patch Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
        }

        private void BtnExportJson_Click(object sender, RoutedEventArgs e)
        {
            if (m_lastReport == null) return;

            var dlg = new SaveFileDialog
            {
                Title = "Export Semantic Diff Report",
                Filter = "JSON Files (*.json)|*.json|All Files (*.*)|*.*",
                FileName = $"archive_diff_{DateTime.Now:yyyyMMdd_HHmmss}.json"
            };

            if (dlg.ShowDialog(this) == true)
            {
                try
                {
                    string json = JsonSerializer.Serialize(m_lastReport, new JsonSerializerOptions { WriteIndented = true });
                    File.WriteAllText(dlg.FileName, json);
                    MessageBox.Show(this, $"Diff report successfully saved to:\n\n{dlg.FileName}", "Report Exported", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Failed to export report: {ex.Message}", "Export Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
