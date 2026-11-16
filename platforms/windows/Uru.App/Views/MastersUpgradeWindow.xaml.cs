/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Collections.Generic;
using System.IO;
using System.Windows;
using UruApp.Models;

namespace UruApp.Views
{
    public partial class MastersUpgradeWindow : Window
    {
        public bool UpgradedSuccessfully { get; private set; } = false;

        public MastersUpgradeWindow()
        {
            InitializeComponent();
            if (!string.IsNullOrEmpty(AppSettings.Current.MasterEditionPledgeSigner))
            {
                TxtSignerName.Text = AppSettings.Current.MasterEditionPledgeSigner;
            }
            else
            {
                TxtSignerName.Text = Environment.UserName;
            }
        }

        private void BtnProceedToGuild_Click(object sender, RoutedEventArgs e)
        {
            // Requirement 3: Only when the user clicks 'yes' / proceed does the Guild screen appear
            GridDeveloperNotice.Visibility = Visibility.Collapsed;
            GridMaestriGuild.Visibility = Visibility.Visible;
            Title = "The Guild of the Uru Maestri — Master's Edition Elevation";
        }

        private void BtnBackToNotice_Click(object sender, RoutedEventArgs e)
        {
            GridMaestriGuild.Visibility = Visibility.Collapsed;
            GridDeveloperNotice.Visibility = Visibility.Visible;
            Title = "URU Master's Edition — Developer Edition Activation";
        }

        private void BtnDecline_Click(object sender, RoutedEventArgs e)
        {
            DialogResult = false;
            Close();
        }

        private void BtnCancel_Click(object sender, RoutedEventArgs e)
        {
            DialogResult = false;
            Close();
        }

        private void BtnDisableEasterEggs_Click(object sender, RoutedEventArgs e)
        {
            var s = AppSettings.Current;
            s.EnableEasterEggs = false;
            s.Save();
            SyncEasterEggsToCli(false);
            MessageBox.Show(this,
                "All Easter eggs and novelty animations have been disabled across URU GUI and CLI.",
                "Easter Eggs Disabled", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void BtnAcceptUpgrade_Click(object sender, RoutedEventArgs e)
        {
            if (ChkAcceptOath.IsChecked != true)
            {
                MessageBox.Show(
                    "You must check the covenant box to acknowledge your pledge to fold the three ceremonial paper boats.",
                    "The Guild of the Uru Maestri",
                    MessageBoxButton.OK,
                    MessageBoxImage.Warning
                );
                return;
            }

            string signer = TxtSignerName.Text.Trim();
            if (string.IsNullOrEmpty(signer))
            {
                signer = "Uru Master Mariner";
            }

            var settings = AppSettings.Current;
            settings.IsMasterEdition = true;
            settings.MasterEditionPledgeSigner = signer;
            settings.Save();

            // Write local master seal file in AppData
            try
            {
                string dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU");
                Directory.CreateDirectory(dir);
                string sealPath = Path.Combine(dir, "master.seal");
                string sealText = $"URU MASTER'S EDITION SEAL\nSigner: {signer}\nStatus: SEAWORTHY\nGuild: THE GUILD OF THE URU MAESTRI\nPledged: {DateTime.UtcNow:O}\n";
                File.WriteAllText(sealPath, sealText);
            }
            catch { }

            UpgradedSuccessfully = true;

            MessageBox.Show(
                $"Congratulations, Maestro {signer}!\n\n" +
                "Your software edition has been elevated to URU [★ Master's Edition ★].\n\n" +
                "May your paper fleet sail true and your archives remain forever immune to bit-rot.",
                "Elevation Confirmed — The Guild of the Uru Maestri",
                MessageBoxButton.OK,
                MessageBoxImage.Information
            );

            DialogResult = true;
            Close();
        }

        private static void SyncEasterEggsToCli(bool enabled)
        {
            try
            {
                string homeDir = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
                string uruDir = Path.Combine(homeDir, ".uru");
                Directory.CreateDirectory(uruDir);
                string statePath = Path.Combine(uruDir, "state.json");

                var dict = new Dictionary<string, object>();
                if (File.Exists(statePath))
                {
                    try
                    {
                        string existingJson = File.ReadAllText(statePath);
                        var existing = System.Text.Json.JsonSerializer.Deserialize<Dictionary<string, object>>(existingJson);
                        if (existing != null) dict = existing;
                    }
                    catch { }
                }
                dict["easter_eggs_enabled"] = enabled;
                string newJson = System.Text.Json.JsonSerializer.Serialize(dict, new System.Text.Json.JsonSerializerOptions { WriteIndented = true });
                File.WriteAllText(statePath, newJson);
            }
            catch { }
        }
    }
}
