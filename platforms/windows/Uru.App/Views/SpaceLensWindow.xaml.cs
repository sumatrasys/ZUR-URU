/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * URU SpaceLens - TreeSize Archive Space Consumption & Optimization Workbench
 */

using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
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
    public class SpaceLensEntryDto
    {
        public string Name { get; set; } = "";
        public string Extension { get; set; } = "";
        public ulong RawSize { get; set; }
        public ulong PackedSize { get; set; }
        public double Ratio { get; set; }
        public double PercentageOfArchive { get; set; }
        public string StatusText { get; set; } = "";
        public SolidColorBrush StatusBgBrush { get; set; } = Brushes.Transparent;
        public SolidColorBrush StatusFgBrush { get; set; } = Brushes.White;
        public SolidColorBrush StatusBorderBrush { get; set; } = Brushes.Transparent;

        public string DisplayRawSize => ArchiveItem.FormatBytes(RawSize);
        public string DisplayPackedSize => ArchiveItem.FormatBytes(PackedSize);
        public string DisplayRatio => $"{Ratio:F1}%";
        public string PercentageString => $"{PercentageOfArchive:F1}%";
    }

    public partial class SpaceLensWindow : Window
    {
        private readonly string m_archivePath;
        private readonly List<ArchiveEntryDto> m_rawEntries;
        private readonly ObservableCollection<SpaceLensEntryDto> m_entries = new();

        public SpaceLensWindow(string archivePath, List<ArchiveEntryDto>? entries = null)
        {
            InitializeComponent();
            m_archivePath = archivePath;
            m_rawEntries = entries ?? (File.Exists(archivePath) ? UruNative.ListArchive(archivePath) : new List<ArchiveEntryDto>());
            DataGridSpaceEntries.ItemsSource = m_entries;
            Loaded += (s, e) => AnalyzeArchiveSpace();
        }

        private void AnalyzeArchiveSpace()
        {
            m_entries.Clear();
            if (m_rawEntries.Count == 0)
            {
                TxtTotalEntries.Text = "0 items";
                return;
            }

            ulong totalRaw = 0;
            ulong totalPacked = 0;
            ulong codeBytes = 0;
            ulong mediaBytes = 0;
            ulong binBytes = 0;
            ulong highCompBytes = 0;

            var codeExts = new HashSet<string>(StringComparer.OrdinalIgnoreCase) { ".cs", ".rs", ".cpp", ".c", ".h", ".py", ".json", ".xml", ".txt", ".md", ".html", ".css", ".js", ".ts", ".yaml", ".toml" };
            var mediaExts = new HashSet<string>(StringComparer.OrdinalIgnoreCase) { ".mp4", ".mkv", ".avi", ".mp3", ".wav", ".jpg", ".jpeg", ".png", ".webp", ".zip", ".gz", ".7z", ".rar", ".iso" };
            var binExts = new HashSet<string>(StringComparer.OrdinalIgnoreCase) { ".exe", ".dll", ".so", ".bin", ".pdb", ".lib", ".obj", ".wasm" };

            foreach (var e in m_rawEntries.Where(x => !x.IsDir))
            {
                ulong pSize = e.CompressedSize ?? e.UncompressedSize;
                totalRaw += e.UncompressedSize;
                totalPacked += pSize;

                string ext = Path.GetExtension(e.Name);
                if (codeExts.Contains(ext)) codeBytes += e.UncompressedSize;
                else if (mediaExts.Contains(ext)) mediaBytes += e.UncompressedSize;
                else if (binExts.Contains(ext)) binBytes += e.UncompressedSize;
                else highCompBytes += e.UncompressedSize;
            }

            TxtTotalEntries.Text = $"{m_rawEntries.Count} items";
            TxtUncompressedSize.Text = ArchiveItem.FormatBytes(totalRaw);
            TxtPackedSize.Text = ArchiveItem.FormatBytes(totalPacked);

            double overallSavings = totalRaw > 0 ? (1.0 - (double)totalPacked / totalRaw) * 100.0 : 0.0;
            TxtEfficiency.Text = $"{overallSavings:F1}% saved";

            // Visual Proportion Bar
            double safeTotal = Math.Max(1, totalRaw);
            BarColCode.Width = new GridLength(Math.Max(0.05, (double)codeBytes / safeTotal), GridUnitType.Star);
            BarColHigh.Width = new GridLength(Math.Max(0.05, (double)highCompBytes / safeTotal), GridUnitType.Star);
            BarColBin.Width = new GridLength(Math.Max(0.05, (double)binBytes / safeTotal), GridUnitType.Star);
            BarColMedia.Width = new GridLength(Math.Max(0.05, (double)mediaBytes / safeTotal), GridUnitType.Star);

            // Populate Entries (Sorted by largest space consumption)
            var sorted = m_rawEntries.Where(x => !x.IsDir).OrderByDescending(x => x.CompressedSize ?? x.UncompressedSize).ToList();
            foreach (var entry in sorted)
            {
                ulong pSize = entry.CompressedSize ?? entry.UncompressedSize;
                double ratio = entry.UncompressedSize > 0 ? (double)pSize / entry.UncompressedSize * 100.0 : 100.0;
                double pct = totalPacked > 0 ? (double)pSize / totalPacked * 100.0 : 0.0;

                string statusText;
                SolidColorBrush bg;
                SolidColorBrush fg;
                SolidColorBrush border;

                if (ratio > 95.0 || mediaExts.Contains(Path.GetExtension(entry.Name)))
                {
                    statusText = "🟥 INEFFICIENT (BLOTE)";
                    bg = new SolidColorBrush(Color.FromRgb(0x3D, 0x12, 0x1B));
                    fg = new SolidColorBrush(Color.FromRgb(0xFD, 0xA4, 0xAF));
                    border = new SolidColorBrush(Color.FromRgb(0xE1, 0x1D, 0x48));
                }
                else if (ratio < 40.0)
                {
                    statusText = "🟩 HIGH EFFICIENCY";
                    bg = new SolidColorBrush(Color.FromRgb(0x13, 0x2E, 0x22));
                    fg = new SolidColorBrush(Color.FromRgb(0xA7, 0xF3, 0xD0));
                    border = new SolidColorBrush(Color.FromRgb(0x10, 0xB9, 0x81));
                }
                else
                {
                    statusText = "🟨 BALANCED";
                    bg = new SolidColorBrush(Color.FromRgb(0x33, 0x28, 0x12));
                    fg = new SolidColorBrush(Color.FromRgb(0xFD, 0xE6, 0x8A));
                    border = new SolidColorBrush(Color.FromRgb(0xF5, 0x9E, 0x0B));
                }

                m_entries.Add(new SpaceLensEntryDto
                {
                    Name = entry.Name,
                    Extension = Path.GetExtension(entry.Name).ToUpperInvariant(),
                    RawSize = entry.UncompressedSize,
                    PackedSize = pSize,
                    Ratio = ratio,
                    PercentageOfArchive = pct,
                    StatusText = statusText,
                    StatusBgBrush = bg,
                    StatusFgBrush = fg,
                    StatusBorderBrush = border
                });
            }
        }

        private void BtnHighlightInefficient_Click(object sender, RoutedEventArgs e)
        {
            DataGridSpaceEntries.SelectedItems.Clear();
            foreach (var item in m_entries.Where(x => x.Ratio > 90.0))
            {
                DataGridSpaceEntries.SelectedItems.Add(item);
            }
            if (DataGridSpaceEntries.SelectedItems.Count > 0)
            {
                DataGridSpaceEntries.ScrollIntoView(DataGridSpaceEntries.SelectedItems[0]!);
            }
        }

        private void BtnSurgicalTrim_Click(object sender, RoutedEventArgs e)
        {
            var selected = DataGridSpaceEntries.SelectedItems.Cast<SpaceLensEntryDto>().ToList();
            if (selected.Count == 0)
            {
                MessageBox.Show(this, "Please select one or more space-wasting files in the table to trim and remove.", "Surgical Trim", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            var saveDlg = new SaveFileDialog
            {
                Title = "Save Compacted & Trimmed Archive",
                Filter = "ZUR Merkle Container (*.zur)|*.zur|ZIP Archive (*.zip)|*.zip|All Files (*.*)|*.*",
                FileName = Path.GetFileNameWithoutExtension(m_archivePath) + "_trimmed.zur"
            };

            if (saveDlg.ShowDialog(this) == true)
            {
                string targetPath = saveDlg.FileName;
                var omitNames = new HashSet<string>(selected.Select(x => x.Name), StringComparer.OrdinalIgnoreCase);

                var progress = new ProgressWindow("Compacting Archive", "Performing zero-copy chunk relocation and pruning trimmed files...") { Owner = this };
                progress.Show();

                Task.Run(() =>
                {
                    try
                    {
                        string staging = Path.Combine(Path.GetTempPath(), "URU", "Trim_" + Guid.NewGuid().ToString("N"));
                        UruNative.ExtractArchive(m_archivePath, staging, null);

                        foreach (var name in omitNames)
                        {
                            string full = Path.Combine(staging, name.Replace('/', Path.DirectorySeparatorChar));
                            if (File.Exists(full)) File.Delete(full);
                        }

                        UruNative.CreateArchive(targetPath, new string[] { staging }, "zstd", 6);
                        try { Directory.Delete(staging, true); } catch { }

                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            MessageBox.Show(this,
                                $"Surgical trim complete!\n\nTrimmed {omitNames.Count} bloated files.\nSaved compact archive to:\n{targetPath}",
                                "Archive Trimmed & Compacted", MessageBoxButton.OK, MessageBoxImage.Information);
                            Close();
                        });
                    }
                    catch (Exception ex)
                    {
                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            MessageBox.Show(this, $"Compaction failed: {ex.Message}", "Trim Error", MessageBoxButton.OK, MessageBoxImage.Error);
                        });
                    }
                });
            }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e) => Close();
    }
}
