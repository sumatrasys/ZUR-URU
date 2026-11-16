/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System.Windows;

namespace UruApp.Views
{
    public partial class AboutWindow : Window
    {
        public AboutWindow()
        {
            InitializeComponent();
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }

        private void BtnDonate_Click(object sender, RoutedEventArgs e)
        {
            OpenUrl("https://github.com/sponsors/saleesh4u");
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
                System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo
                {
                    FileName = url,
                    UseShellExecute = true
                });
            }
            catch (System.Exception ex)
            {
                MessageBox.Show(this,
                    $"Could not open browser to:\n{url}\n\nError: {ex.Message}",
                    "Open Link", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }
    }
}
