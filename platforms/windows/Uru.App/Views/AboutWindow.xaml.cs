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
            try
            {
                System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo
                {
                    FileName = "https://github.com/sponsors/saleesh4u",
                    UseShellExecute = true
                });
            }
            catch (System.Exception ex)
            {
                MessageBox.Show(this,
                    $"Support the open-source developments of URU:\nhttps://github.com/sponsors/saleesh4u\n\nCould not open browser: {ex.Message}",
                    "Support URU", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }
    }
}
