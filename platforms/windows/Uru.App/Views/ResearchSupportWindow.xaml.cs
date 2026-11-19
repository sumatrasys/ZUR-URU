/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Organization: Sumatra Singularity, Keralam, India (https://github.com/sumatrasys)
 */

using System;
using System.Diagnostics;
using System.Windows;

namespace UruApp.Views
{
    public partial class ResearchSupportWindow : Window
    {
        public ResearchSupportWindow()
        {
            InitializeComponent();

            Loaded += (s, e) =>
            {
                try
                {
                    // Ensure window stays within visible work area and above taskbar
                    var workArea = SystemParameters.WorkArea;
                    double maxAllowedHeight = workArea.Height - 30;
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

        private void BtnGitHubSponsors_Click(object sender, RoutedEventArgs e)
        {
            OpenUrl("https://github.com/sponsors/saleesh4u");
        }

        private void BtnRepo_Click(object sender, RoutedEventArgs e)
        {
            OpenUrl("https://github.com/sumatrasys/ZUR-URU");
        }

        private void BtnPapers_Click(object sender, RoutedEventArgs e)
        {
            OpenUrl("https://github.com/sumatrasys/ZUR-URU/blob/main/docs/RESEARCH_AND_DEVELOPMENT.md");
        }

        private void BtnContactResearch_Click(object sender, RoutedEventArgs e)
        {
            OpenUrl("https://github.com/sumatrasys");
        }

        private void BtnGitHubIssues_Click(object sender, RoutedEventArgs e)
        {
            OpenUrl("https://github.com/sumatrasys/ZUR-URU/issues");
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
                MessageBox.Show(this, $"Unable to launch external browser:\n{ex.Message}", "Browser Launch", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }
    }
}
