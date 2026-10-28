/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU User Manual, Systems Architecture & Technical Reference Guide
 */

using System.Windows;
using System.Windows.Input;
using UruApp.Models;

namespace UruApp.Views
{
    public partial class HelpManualWindow : Window
    {
        public HelpManualWindow()
        {
            InitializeComponent();
            Loaded += (s, e) =>
            {
                ThemeManager.ApplyTitleBarColor(this,
                    ((System.Windows.Media.SolidColorBrush)FindResource("BgSidebarBrush")).Color,
                    ((System.Windows.Media.SolidColorBrush)FindResource("TextPrimaryBrush")).Color,
                    ThemeManager.CurrentTheme != AppTheme.TitaniumSilver);
            };

            KeyDown += (s, e) =>
            {
                if (e.Key == Key.Escape)
                {
                    Close();
                }
            };
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
