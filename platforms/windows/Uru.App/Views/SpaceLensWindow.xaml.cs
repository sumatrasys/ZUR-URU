/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * URU SpaceLens - TreeSize Archive Space Consumption & Storage Optimizer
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

        private static readonly HashSet<string> s_codeExts = new(StringComparer.OrdinalIgnoreCase)
        {
            ".cs", ".rs", ".cpp", ".c", ".h", ".hpp", ".cc", ".cxx",
            ".py", ".json", ".xml", ".txt", ".md", ".html", ".htm", ".css",
            ".js", ".ts", ".jsx", ".tsx", ".yaml", ".yml", ".toml", ".ini",
            ".cfg", ".conf", ".sql", ".csv", ".tsv", ".sh", ".bat", ".ps1",
            ".log", ".svg", ".tex"
        };

        private static readonly HashSet<string> s_mediaPrecompExts = new(StringComparer.OrdinalIgnoreCase)
        {
            // Compressed office documents
            ".docx", ".xlsx", ".pptx", ".odt", ".ods", ".odp", ".pdf", ".epub",
            // Video / Audio containers
            ".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm",
            ".mp3", ".wav", ".flac", ".aac", ".ogg", ".m4a", ".wma",
            // Compressed raster images
            ".jpg", ".jpeg", ".png", ".webp", ".gif", ".ico", ".tiff",
            // Archives & disk images
            ".zip", ".gz", ".tgz", ".bz2", ".xz", ".7z", ".rar", ".zst", ".tar.gz", ".tar.zst", ".iso", ".dmg", ".apk", ".jar"
        };

        private static readonly HashSet<string> s_binExts = new(StringComparer.OrdinalIgnoreCase)
        {
            ".exe", ".dll", ".so", ".dylib", ".bin", ".pdb", ".lib", ".a", ".obj", ".o", ".wasm", ".class", ".sys", ".node"
        };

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
            var fileEntries = m_rawEntries.Where(x => !x.IsDir).ToList();
            if (fileEntries.Count == 0)
            {
                TxtTotalEntries.Text = "0 items";
                TxtUncompressedSize.Text = "0 B";
                TxtPackedSize.Text = "0 B";
                TxtEfficiency.Text = "0.0% saved";
                return;
            }

            ulong totalRaw = 0;
            ulong codeBytes = 0;
            ulong mediaBytes = 0;
            ulong binBytes = 0;
            ulong highCompBytes = 0;

            foreach (var e in fileEntries)
            {
                totalRaw += e.UncompressedSize;
                string ext = Path.GetExtension(e.Name);
                if (s_codeExts.Contains(ext)) codeBytes += e.UncompressedSize;
                else if (s_mediaPrecompExts.Contains(ext)) mediaBytes += e.UncompressedSize;
                else if (s_binExts.Contains(ext)) binBytes += e.UncompressedSize;
                else highCompBytes += e.UncompressedSize;
            }

            // Real physical container footprint on disk
            long containerDiskBytes = 0;
            if (File.Exists(m_archivePath))
            {
                try { containerDiskBytes = new FileInfo(m_archivePath).Length; } catch { }
            }
            if (containerDiskBytes <= 0)
            {
                containerDiskBytes = (long)totalRaw;
            }

            TxtTotalEntries.Text = $"{fileEntries.Count} items";
            TxtUncompressedSize.Text = ArchiveItem.FormatBytes(totalRaw);
            TxtPackedSize.Text = ArchiveItem.FormatBytes((ulong)containerDiskBytes);

            double overallSavings = totalRaw > 0 ? Math.Max(0.0, (1.0 - (double)containerDiskBytes / totalRaw) * 100.0) : 0.0;
            TxtEfficiency.Text = $"{overallSavings:F1}% saved";

            // Visual Proportion Bar
            double safeTotal = Math.Max(1, totalRaw);
            BarColCode.Width = new GridLength(Math.Max(0.02, (double)codeBytes / safeTotal), GridUnitType.Star);
            BarColHigh.Width = new GridLength(Math.Max(0.02, (double)highCompBytes / safeTotal), GridUnitType.Star);
            BarColBin.Width = new GridLength(Math.Max(0.02, (double)binBytes / safeTotal), GridUnitType.Star);
            BarColMedia.Width = new GridLength(Math.Max(0.02, (double)mediaBytes / safeTotal), GridUnitType.Star);

            // Compute Per-Entry Packed Size:
            // Check if archive provides real per-entry compressed sizes (e.g. ZIP with Deflate sizes)
            bool hasExplicitCompressedSizes = fileEntries.Any(x => x.CompressedSize.HasValue && x.CompressedSize.Value > 0 && x.CompressedSize.Value < x.UncompressedSize);

            // If solid container (ZUR, TAR.ZST, 7Z solid), compute proportional packed contribution using entropy baselines
            double sumWeighted = 0;
            if (!hasExplicitCompressedSizes && totalRaw > 0)
            {
                foreach (var e in fileEntries)
                {
                    double w = GetCompressibilityWeight(e.Name);
                    sumWeighted += (double)e.UncompressedSize * w;
                }
            }

            double scaleFactor = (sumWeighted > 0 && containerDiskBytes > 0) ? (double)containerDiskBytes / sumWeighted : 1.0;

            var dtoList = new List<SpaceLensEntryDto>(fileEntries.Count);
            foreach (var entry in fileEntries)
            {
                ulong pSize;
                if (hasExplicitCompressedSizes && entry.CompressedSize.HasValue && entry.CompressedSize.Value > 0)
                {
                    pSize = entry.CompressedSize.Value;
                }
                else if (totalRaw > 0 && containerDiskBytes > 0)
                {
                    double w = GetCompressibilityWeight(entry.Name);
                    double estimated = Math.Round(entry.UncompressedSize * w * scaleFactor);
                    pSize = (ulong)Math.Clamp(estimated, 1.0, (double)Math.Max(1, entry.UncompressedSize));
                }
                else
                {
                    pSize = entry.UncompressedSize;
                }

                double ratio = entry.UncompressedSize > 0 ? (double)pSize / entry.UncompressedSize * 100.0 : 100.0;
                double pct = containerDiskBytes > 0 ? (double)pSize / (ulong)containerDiskBytes * 100.0 : 0.0;

                string ext = Path.GetExtension(entry.Name);
                bool isPrecomp = s_mediaPrecompExts.Contains(ext);

                string statusText;
                SolidColorBrush bg;
                SolidColorBrush fg;
                SolidColorBrush border;

                if (isPrecomp)
                {
                    if (ratio >= 88.0)
                    {
                        statusText = "🟧 PRE-COMPRESSED";
                        bg = new SolidColorBrush(Color.FromRgb(0x38, 0x20, 0x13));
                        fg = new SolidColorBrush(Color.FromRgb(0xFD, 0xBA, 0x74));
                        border = new SolidColorBrush(Color.FromRgb(0xEA, 0x58, 0x0C));
                    }
                    else
                    {
                        statusText = "🟨 DEDUPLICATED";
                        bg = new SolidColorBrush(Color.FromRgb(0x1E, 0x29, 0x3B));
                        fg = new SolidColorBrush(Color.FromRgb(0x93, 0xC5, 0xFD));
                        border = new SolidColorBrush(Color.FromRgb(0x3B, 0x82, 0xF6));
                    }
                }
                else if (ratio > 90.0)
                {
                    statusText = "🟥 UNCOMPRESSED / BLOAT";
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

                dtoList.Add(new SpaceLensEntryDto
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

            // Sort by largest physical packed footprint
            foreach (var item in dtoList.OrderByDescending(x => x.PackedSize))
            {
                m_entries.Add(item);
            }
        }

        private static double GetCompressibilityWeight(string path)
        {
            string ext = Path.GetExtension(path);
            if (s_codeExts.Contains(ext)) return 0.22;
            if (s_binExts.Contains(ext)) return 0.45;
            if (s_mediaPrecompExts.Contains(ext)) return 0.95;
            return 0.55;
        }

        private void BtnHighlightInefficient_Click(object sender, RoutedEventArgs e)
        {
            DataGridSpaceEntries.SelectedItems.Clear();
            var bloatItems = m_entries.Where(x => x.StatusText.Contains("BLOAT") || x.StatusText.Contains("UNCOMPRESSED")).ToList();
            if (bloatItems.Count == 0)
            {
                MessageBox.Show(this,
                    "No uncompressed or bloated files detected in this container.\n\nAll entries are efficiently compressed or deduplicated.",
                    "SpaceLens Optimizer", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            foreach (var item in bloatItems)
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
                MessageBox.Show(this, "Please select one or more specific files in the table to trim and remove from the archive.", "Surgical Trim", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            if (selected.Count >= m_entries.Count)
            {
                MessageBox.Show(this,
                    "Cannot trim all entries from the archive. An archive must contain at least one file.\n\nPlease select only the specific files you wish to remove.",
                    "Surgical Trim", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            ulong totalTrimBytes = 0;
            foreach (var s in selected) totalTrimBytes += s.RawSize;

            var confirm = MessageBox.Show(this,
                $"Are you sure you want to trim and remove {selected.Count} selected file(s) ({ArchiveItem.FormatBytes(totalTrimBytes)}) from the archive?\n\nA new compacted archive will be created. The original archive will remain untouched.",
                "Confirm Surgical Trim", MessageBoxButton.YesNo, MessageBoxImage.Question);

            if (confirm != MessageBoxResult.Yes) return;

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

                var progress = new ProgressWindow("Compacting Archive", "Extracting, pruning trimmed files, and re-encoding container...") { Owner = this };
                progress.Show();

                Task.Run(() =>
                {
                    string staging = Path.Combine(Path.GetTempPath(), "URU", "Trim_" + Guid.NewGuid().ToString("N"));
                    try
                    {
                        Directory.CreateDirectory(staging);
                        UruNative.ExtractArchive(m_archivePath, staging, null);

                        int deletedCount = 0;
                        foreach (var name in omitNames)
                        {
                            string full = Path.Combine(staging, name.Replace('/', Path.DirectorySeparatorChar));
                            if (File.Exists(full))
                            {
                                File.Delete(full);
                                deletedCount++;
                            }
                        }

                        // Recursively prune empty directories left behind
                        CleanEmptyDirectories(staging);

                        var remainingFiles = Directory.GetFiles(staging, "*", SearchOption.AllDirectories);
                        if (remainingFiles.Length == 0)
                        {
                            throw new InvalidOperationException("No files remain in the staging directory after trimming.");
                        }

                        var topEntries = Directory.GetFileSystemEntries(staging);
                        if (topEntries.Length == 0)
                        {
                            throw new InvalidOperationException("Staging directory is empty.");
                        }

                        string ext = Path.GetExtension(targetPath).ToLowerInvariant();
                        string codec = ext == ".zip" ? "zip" : (ext == ".7z" ? "7z" : "zur");

                        UruNative.CreateArchive(targetPath, topEntries, codec, 6);

                        if (!File.Exists(targetPath) || new FileInfo(targetPath).Length < 100)
                        {
                            throw new IOException("The repacked archive could not be generated or is empty.");
                        }

                        long newSize = new FileInfo(targetPath).Length;
                        long oldSize = File.Exists(m_archivePath) ? new FileInfo(m_archivePath).Length : 0;
                        long savedBytes = oldSize > newSize ? oldSize - newSize : 0;

                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            MessageBox.Show(this,
                                $"Surgical trim complete!\n\nTrimmed: {deletedCount} file(s)\nNew Container Footprint: {ArchiveItem.FormatBytes((ulong)newSize)}\nSpace Recovered: {ArchiveItem.FormatBytes((ulong)savedBytes)}\n\nSaved compact archive to:\n{targetPath}",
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
                    finally
                    {
                        try
                        {
                            if (Directory.Exists(staging))
                            {
                                Directory.Delete(staging, true);
                            }
                        }
                        catch { }
                    }
                });
            }
        }

        private static void CleanEmptyDirectories(string startLocation)
        {
            if (!Directory.Exists(startLocation)) return;
            foreach (var directory in Directory.GetDirectories(startLocation))
            {
                CleanEmptyDirectories(directory);
                if (Directory.GetFiles(directory).Length == 0 && Directory.GetDirectories(directory).Length == 0)
                {
                    try { Directory.Delete(directory, false); } catch { }
                }
            }
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e) => Close();
    }
}
