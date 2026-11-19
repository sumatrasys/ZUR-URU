/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU In-App Offline Plugin Development Kit (PDK) & Architecture Guide
 */

using System;
using System.Diagnostics;
using System.IO;
using System.Windows;
using System.Windows.Media;
using UruApp.Models;

namespace UruApp.Views
{
    public partial class PluginGuideWindow : Window
    {
        public PluginGuideWindow(int initialTabIndex = 0)
        {
            InitializeComponent();
            if (initialTabIndex >= 0 && initialTabIndex < TabMain.Items.Count)
            {
                TabMain.SelectedIndex = initialTabIndex;
            }
            Loaded += (s, e) =>
            {
                ThemeManager.ApplyTitleBarColor(this,
                    ((SolidColorBrush)FindResource("BgSidebarBrush")).Color,
                    ((SolidColorBrush)FindResource("TextPrimaryBrush")).Color,
                    ThemeManager.CurrentTheme != AppTheme.TitaniumSilver);
            };
        }

        private void BtnOpenPdkFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string baseDir = AppDomain.CurrentDomain.BaseDirectory;
                string? root = PluginManager.FindWorkspaceRoot();
                string pdkPath = Path.Combine(baseDir, "pdk");
                if (!Directory.Exists(pdkPath) && !string.IsNullOrEmpty(root))
                {
                    pdkPath = Path.Combine(root, "pdk");
                }

                if (Directory.Exists(pdkPath))
                {
                    Process.Start(new ProcessStartInfo("explorer.exe", pdkPath) { UseShellExecute = true });
                }
                else
                {
                    MessageBox.Show(this, $"PDK directory not found at: {pdkPath}", "PDK Offline Directory", MessageBoxButton.OK, MessageBoxImage.Information);
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Could not open PDK folder: {ex.Message}", "Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void BtnOpenGuideMd_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string baseDir = AppDomain.CurrentDomain.BaseDirectory;
                string? root = PluginManager.FindWorkspaceRoot();
                string guidePath = Path.Combine(baseDir, "docs", "PLUGIN_DEVELOPMENT_GUIDE.md");
                if (!File.Exists(guidePath) && !string.IsNullOrEmpty(root))
                {
                    guidePath = Path.Combine(root, "docs", "PLUGIN_DEVELOPMENT_GUIDE.md");
                }

                if (File.Exists(guidePath))
                {
                    Process.Start(new ProcessStartInfo("notepad.exe", guidePath) { UseShellExecute = true });
                }
                else
                {
                    MessageBox.Show(this, $"Developer Guide document not found at: {guidePath}", "Document Offline", MessageBoxButton.OK, MessageBoxImage.Information);
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Could not open document: {ex.Message}", "Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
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
                try
                {
                    Process.Start(new ProcessStartInfo
                    {
                        FileName = "https://github.com/sponsors/saleesh4u",
                        UseShellExecute = true
                    });
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this,
                        $"Support the open-source developments of URU:\nhttps://github.com/sponsors/saleesh4u\n\nCould not open browser: {ex.Message}",
                        "Support URU", MessageBoxButton.OK, MessageBoxImage.Information);
                }
            }
        }
    }
}
