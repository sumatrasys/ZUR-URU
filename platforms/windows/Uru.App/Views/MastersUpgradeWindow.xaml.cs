/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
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

        private void BtnCancel_Click(object sender, RoutedEventArgs e)
        {
            DialogResult = false;
            Close();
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
    }
}

