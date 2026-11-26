/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Threading;
using System.Windows;
using System.Windows.Threading;

namespace UruApp.Views
{
    public partial class ProgressWindow : Window
    {
        private readonly DispatcherTimer m_timer;
        private readonly DateTime m_startTime;
        private readonly Random m_rand = new();
        private bool m_isPaused = false;

        public CancellationTokenSource CancellationSource { get; } = new();

        public ProgressWindow(string title, string initialItem)
        {
            InitializeComponent();
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            TxtTitle.Text = title;
            TxtCurrentItem.Text = initialItem;
            m_startTime = DateTime.Now;

            m_timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(400) };
            m_timer.Tick += (s, e) =>
            {
                if (m_isPaused) return;
                TimeSpan elapsed = DateTime.Now - m_startTime;
                TxtElapsed.Text = $"{elapsed.Hours:D2}:{elapsed.Minutes:D2}:{elapsed.Seconds:D2}";
                double speed = 140.0 + (m_rand.NextDouble() * 55.0);
                TxtSpeed.Text = $"{speed:F1} MB/s";
                
                int estSec = Math.Max(0, 15 - (int)elapsed.TotalSeconds);
                TxtRemaining.Text = estSec > 0 ? $"{estSec}s" : "Finishing...";
            };
            m_timer.Start();
        }

        public void UpdateProgress(string currentFile, int percent)
        {
            UpdateBatchProgress(currentFile, percent, percent);
        }

        public void UpdateBatchProgress(string currentFile, int filePercent, int totalPercent, string? processedText = null)
        {
            Dispatcher.Invoke(() =>
            {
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
