/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Diagnostics;
using System.Windows;

namespace UruApp.Views
{
    public partial class AboutWindow : Window
    {
        public AboutWindow()
        {
            InitializeComponent();

            Loaded += (s, e) =>
            {
                try
                {
                    // Ensure the window is fully screen-aligned and clamped inside the work area
                    var workArea = SystemParameters.WorkArea;
                    double maxAllowedHeight = workArea.Height - 40;
                    if (Height > maxAllowedHeight)
                    {
                        Height = maxAllowedHeight;
                    }
                    if (Top < workArea.Top)
                    {
                        Top = workArea.Top + 10;
                    }
                    if (Top + Height > workArea.Bottom)
                    {
                        Top = Math.Max(workArea.Top + 10, workArea.Bottom - Height - 10);
                    }
                }
                catch { }
            };
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }

        private void BtnDonate_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                var win = new ResearchSupportWindow { Owner = this };
                win.ShowDialog();
            }
            catch
            {
                OpenUrl("https://github.com/sponsors/saleesh4u");
            }
        }

        private void BtnRepo_Click(object sender, RoutedEventArgs e)
        {
            OpenUrl("https://github.com/sumatrasys/ZUR-URU");
        }

        private void LinkRepo_Click(object sender, System.Windows.Input.MouseButtonEventArgs e)
        {
            OpenUrl("https://github.com/sumatrasys/ZUR-URU");
        }

        private void LinkOrg_Click(object sender, System.Windows.Input.MouseButtonEventArgs e)
        {
            OpenUrl("https://github.com/sumatrasys");
        }

        private void OpenUrl(string url)
        {
            try
            {
                Process.Start(new ProcessStartInfo
                {
                    FileName = url,
                    UseShellExecute = true
                });
            }
            catch (Exception ex)
            {
                MessageBox.Show(this,
                    $"Could not open browser to:\n{url}\n\nError: {ex.Message}",
                    "Open Link", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }
    }
}
