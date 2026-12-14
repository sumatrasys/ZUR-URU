/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.IO;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Threading;

namespace UruApp.Views
{
    public partial class ProgressWindow : Window
    {
        private readonly DispatcherTimer m_timer;
        private readonly DateTime m_startTime;
        private bool m_isPaused = false;
        private bool m_hasExternalTelemetry = false;

        public CancellationTokenSource CancellationSource { get; } = new();

        public ProgressWindow(string title, string initialItem)
        {
            InitializeComponent();
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            TxtTitle.Text = title;
            TxtCurrentItem.Text = initialItem;
            TxtProcessed.Text = "0.0 MB";
            TxtSpeed.Text = "Preparing...";
            TxtRatio.Text = "—";
            TxtRemaining.Text = "Calculating...";
            TxtSimdMode.Text = "URU Native Engine";
            m_startTime = DateTime.Now;

            m_timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(250) };
            m_timer.Tick += (s, e) =>
            {
                if (m_isPaused) return;
                TimeSpan elapsed = DateTime.Now - m_startTime;
                TxtElapsed.Text = $"{elapsed.Hours:D2}:{elapsed.Minutes:D2}:{elapsed.Seconds:D2}";
                if (!m_hasExternalTelemetry)
                {
                    TxtRemaining.Text = "Working...";
                }
            };
            m_timer.Start();
        }

        public static string DetectEngineLabel(string archivePath)
        {
            string lower = (archivePath ?? "").ToLowerInvariant();
            if (lower.EndsWith(".7z")) return "7z LZMA / BCJ2";
            if (lower.EndsWith(".zip")) return "Multi-Thread ZIP";
            if (lower.EndsWith(".rar")) return "RAR5 Native";
            if (lower.EndsWith(".tar.zst") || lower.EndsWith(".tzst")) return "TAR + Zstd";
            if (lower.EndsWith(".tar.gz") || lower.EndsWith(".tgz")) return "TAR + Libdeflate";
            if (lower.EndsWith(".tar")) return "POSIX TAR";
            return "AVX-512 FastCDC";
        }

        public void SetEngineLabel(string engineLabel)
        {
            try
            {
                if (Dispatcher.HasShutdownStarted) return;
                Dispatcher.Invoke(() =>
                {
                    TxtSimdMode.Text = engineLabel;
                });
            }
            catch { }
        }

        public void UpdateProgress(string currentFile, int percent)
        {
            UpdateBatchProgress(currentFile, percent, percent);
        }

        public void UpdateBatchProgress(string currentFile, int filePercent, int totalPercent, string? processedText = null)
        {
            try
            {
                if (Dispatcher.HasShutdownStarted) return;
                Dispatcher.Invoke(() =>
                {
                    m_hasExternalTelemetry = true;
                    TxtCurrentItem.Text = currentFile;
                    int clampedFile = Math.Clamp(filePercent, 0, 100);
                    int clampedTotal = Math.Clamp(totalPercent, 0, 100);
                    ProgressFile.IsIndeterminate = false;
                    ProgressFile.Value = clampedFile;
                    ProgressTotal.IsIndeterminate = false;
                    ProgressTotal.Value = clampedTotal;
                    TxtTotalPercent.Text = $"{clampedTotal}%";
                    if (!string.IsNullOrEmpty(processedText))
                    {
                        TxtProcessed.Text = processedText;
                    }
                });
            }
            catch { }
        }

        public void UpdateLiveMetrics(
            string currentItem,
            int? percent,
            long processedBytes,
            long totalExpectedBytes,
            long compressedBytes,
            double elapsedSeconds,
            string? engineLabel = null)
        {
            try
            {
                if (Dispatcher.HasShutdownStarted) return;
                Dispatcher.Invoke(() =>
                {
                m_hasExternalTelemetry = true;
                TxtCurrentItem.Text = currentItem;
                if (!string.IsNullOrEmpty(engineLabel))
                {
                    TxtSimdMode.Text = engineLabel;
                }

                double processedMb = processedBytes / (1024.0 * 1024.0);
                if (totalExpectedBytes > 0)
                {
                    double totalMb = totalExpectedBytes / (1024.0 * 1024.0);
                    TxtProcessed.Text = $"{processedMb:F1} / {totalMb:F1} MB";
                }
                else
                {
                    TxtProcessed.Text = $"{processedMb:F1} MB";
                }

                if (compressedBytes > 0 && totalExpectedBytes > 0)
                {
                    double ratioPct = (compressedBytes * 100.0) / totalExpectedBytes;
                    TxtRatio.Text = $"{ratioPct:F1}%";
                }

                if (elapsedSeconds > 0.2 && processedBytes > 0)
                {
                    double mbPerSec = processedMb / elapsedSeconds;
                    TxtSpeed.Text = $"{mbPerSec:F1} MB/s";

                    if (totalExpectedBytes > processedBytes && mbPerSec > 0.05)
                    {
                        double remBytesMb = (totalExpectedBytes - processedBytes) / (1024.0 * 1024.0);
                        int remSec = (int)Math.Ceiling(remBytesMb / mbPerSec);
                        TxtRemaining.Text = remSec >= 60
                            ? $"{remSec / 60}m {remSec % 60:D2}s"
                            : $"{Math.Max(1, remSec)}s";
                    }
                    else if (totalExpectedBytes > 0 && processedBytes >= totalExpectedBytes)
                    {
                        TxtRemaining.Text = "Finalizing...";
                    }
                    else
                    {
                        TxtRemaining.Text = "Estimating...";
                    }
                }
                else
                {
                    TxtSpeed.Text = "Decoding stream...";
                    TxtRemaining.Text = "Decompressing...";
                }

                if (percent.HasValue)
                {
                    int p = Math.Clamp(percent.Value, 0, 100);
                    ProgressFile.IsIndeterminate = false;
                    ProgressFile.Value = p;
                    ProgressTotal.IsIndeterminate = false;
                    ProgressTotal.Value = p;
                    TxtTotalPercent.Text = $"{p}%";
                }
                else
                {
                    ProgressFile.IsIndeterminate = true;
                    ProgressTotal.IsIndeterminate = true;
                    TxtTotalPercent.Text = "Decoding...";
                }
                });
            }
            catch { }
        }

        /// <summary>
        /// Monitors an extraction task running in the background and updates live disk-write telemetry.
        /// </summary>
        public static async Task MonitorExtractionTaskAsync(
            ProgressWindow progress,
            Task extractTask,
            string archivePath,
            string destDir,
            CancellationToken ct)
        {
            string fileName = Path.GetFileName(archivePath);
            string engineLabel = DetectEngineLabel(archivePath);
            progress.SetEngineLabel(engineLabel);

            long compressedSize = 0;
            try
            {
                if (File.Exists(archivePath))
                {
                    compressedSize = new FileInfo(archivePath).Length;
                }
            }
            catch { }

            long expectedTotalBytes = 0;
            try
            {
                var entries = await Task.Run(() => UruApp.Native.UruNative.ListArchive(archivePath), ct);
                foreach (var e in entries)
                {
                    if (!e.IsDir) expectedTotalBytes += (long)e.UncompressedSize;
                }
            }
            catch { }

            long baselineBytes = MeasureDirectoryBytes(destDir);
            var start = DateTime.UtcNow;

            while (!extractTask.IsCompleted)
            {
                if (ct.IsCancellationRequested) break;

                long currentBytes = MeasureDirectoryBytes(destDir);
                long deltaBytes = Math.Max(0, currentBytes - baselineBytes);
                double elapsedSec = (DateTime.UtcNow - start).TotalSeconds;

                int? pct = null;
                if (expectedTotalBytes > 0)
                {
                    pct = deltaBytes > 0
                        ? Math.Clamp((int)((deltaBytes * 99.0) / expectedTotalBytes), 1, 99)
                        : (int?)null;
                }

                progress.UpdateLiveMetrics(
                    $"Unpacking {fileName}...",
                    pct,
                    deltaBytes,
                    expectedTotalBytes,
                    compressedSize,
                    elapsedSec,
                    engineLabel);

                await Task.Delay(150);
            }

            if (!ct.IsCancellationRequested && extractTask.IsCompletedSuccessfully)
            {
                double totalElapsed = Math.Max(0.05, (DateTime.UtcNow - start).TotalSeconds);
                long finalBytes = expectedTotalBytes > 0
                    ? expectedTotalBytes
                    : Math.Max(0, MeasureDirectoryBytes(destDir) - baselineBytes);
                progress.UpdateLiveMetrics(
                    "Extraction completed successfully!",
                    100,
                    finalBytes,
                    expectedTotalBytes > 0 ? expectedTotalBytes : finalBytes,
                    compressedSize,
                    totalElapsed,
                    engineLabel);
            }
        }

        public static long MeasureDirectoryBytes(string dir)
        {
            try
            {
                if (!Directory.Exists(dir)) return 0;
                long total = 0;
                var opts = new EnumerationOptions
                {
                    RecurseSubdirectories = true,
                    IgnoreInaccessible = true
                };
                foreach (var fi in new DirectoryInfo(dir).EnumerateFiles("*", opts))
                {
                    total += fi.Length;
                }
                return total;
            }
            catch
            {
                return 0;
            }
        }

        private void BtnBackground_Click(object sender, RoutedEventArgs e)
        {
            WindowState = WindowState.Minimized;
        }

        private void BtnPause_Click(object sender, RoutedEventArgs e)
        {
            m_isPaused = !m_isPaused;
            BtnPause.Content = m_isPaused ? "Resume" : "Pause";
        }

        private void BtnCancel_Click(object sender, RoutedEventArgs e)
        {
            CancellationSource.Cancel();
            m_timer.Stop();
            Close();
        }

        protected override void OnClosed(EventArgs e)
        {
            m_timer.Stop();
            base.OnClosed(e);
        }
    }
}
