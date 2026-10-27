/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Modern In-Place Rename Dialog
 */

using System;
using System.IO;
using System.Windows;
using System.Windows.Input;
using UruApp.Models;

namespace UruApp.Views
{
    public partial class RenameDialog : Window
    {
        public string NewName { get; private set; } = string.Empty;

        public RenameDialog(string currentName)
        {
            InitializeComponent();
            TxtNewName.Text = currentName;

            Loaded += (s, e) =>
            {
                ThemeManager.ApplyTitleBarColor(this,
                    ((System.Windows.Media.SolidColorBrush)FindResource("BgSidebarBrush")).Color,
                    ((System.Windows.Media.SolidColorBrush)FindResource("TextPrimaryBrush")).Color,
                    ThemeManager.CurrentTheme != AppTheme.TitaniumSilver);

                TxtNewName.Focus();

                // Select filename without extension by default for convenience
                int extIndex = currentName.LastIndexOf('.');
                if (extIndex > 0)
                {
                    TxtNewName.Select(0, extIndex);
                }
                else
                {
                    TxtNewName.SelectAll();
                }
            };
        }

        private void BtnOk_Click(object sender, RoutedEventArgs e)
        {
            ConfirmRename();
        }

        private void BtnCancel_Click(object sender, RoutedEventArgs e)
        {
            DialogResult = false;
            Close();
        }

        private void TxtNewName_KeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Enter)
            {
                ConfirmRename();
            }
            else if (e.Key == Key.Escape)
            {
                DialogResult = false;
                Close();
            }
        }

        private void ConfirmRename()
        {
            string trimmed = TxtNewName.Text.Trim();
            if (string.IsNullOrWhiteSpace(trimmed))
            {
                MessageBox.Show(this, "The item name cannot be empty.", "Invalid Name", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            char[] invalidChars = Path.GetInvalidFileNameChars();
            if (trimmed.IndexOfAny(invalidChars) >= 0)
            {
                MessageBox.Show(this, "The item name contains invalid characters: \\ / : * ? \" < > |", "Invalid Name", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            NewName = trimmed;
            DialogResult = true;
            Close();
        }
    }
}
