/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Windows;
using UruApp.Models;

namespace UruApp.Views
{
    public partial class CompressionGuideWindow : Window
    {
        public CompressionGuideWindow(int initialTabIndex = 0)
        {
            InitializeComponent();
            if (initialTabIndex >= 0 && initialTabIndex < TabMain.Items.Count)
            {
                TabMain.SelectedIndex = initialTabIndex;
            }
            Loaded += (s, e) =>
            {
                ThemeManager.ApplyTitleBarColor(this,
                    ((System.Windows.Media.SolidColorBrush)FindResource("BgSidebarBrush")).Color,
                    ((System.Windows.Media.SolidColorBrush)FindResource("TextPrimaryBrush")).Color,
                    ThemeManager.CurrentTheme != AppTheme.TitaniumSilver);
            };
        }

        private void BtnClose_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }
    }
}
