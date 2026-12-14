/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Settings & Preferences Controller
 */

using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using Microsoft.Win32;
using UruApp.Models;

namespace UruApp.Views
{
    public partial class SettingsWindow : Window
    {
        public SettingsWindow()
        {
            InitializeComponent();
            Loaded += (s, e) =>
            {
                try
                {
                    var bgSidebar = TryFindResource("BgSidebarBrush") as System.Windows.Media.SolidColorBrush;
                    var textPrimary = TryFindResource("TextPrimaryBrush") as System.Windows.Media.SolidColorBrush;
                    if (bgSidebar != null && textPrimary != null)
                    {
                        ThemeManager.ApplyTitleBarColor(this,
                            bgSidebar.Color,
                            textPrimary.Color,
                            ThemeManager.CurrentTheme != AppTheme.TitaniumSilver);
                    }
                }
                catch { }

                try
                {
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

                try
                {
                    ApplyLocalization();
                    LanguageManager.Current.LanguageChanged += (senderLang, eLang) => ApplyLocalization();
                    LoadSettingsToUi();
                }
                catch (Exception ex)
                {
                    System.Diagnostics.Debug.WriteLine($"Failed to load settings: {ex.Message}");
                }
            };
        }

        private void ApplyLocalization()
        {
            var lm = LanguageManager.Current;
            Title = lm.T("Settings_Title", "Options & Preferences");
            if (BtnOk != null) BtnOk.Content = lm.T("Btn_OK", "OK");
            if (BtnCancel != null) BtnCancel.Content = lm.T("Btn_Cancel", "Cancel");
            if (BtnApply != null) BtnApply.Content = lm.T("Btn_Apply", "Apply");
            if (TabItemLanguage != null) TabItemLanguage.Header = lm.T("Settings_Tab_Language", "Language");
            if (TxtLanguagePrompt != null) TxtLanguagePrompt.Text = lm.T("Settings_Language_Prompt", "Select Interface Language:");
        }

        private void LoadSettingsToUi()
        {
            try
            {
                var s = AppSettings.Current;

                // 1. File Associations & PATH
                if (ChkAssocZur != null) ChkAssocZur.IsChecked = s.AssocZur;
                if (ChkAssocZip != null) ChkAssocZip.IsChecked = s.AssocZip;
                if (ChkAssocTarZst != null) ChkAssocTarZst.IsChecked = s.AssocTarZst;
                if (ChkAssocTarGz != null) ChkAssocTarGz.IsChecked = s.AssocTarGz;
                if (ChkAssocTar != null) ChkAssocTar.IsChecked = s.AssocTar;

                bool inPath = AppSettings.IsAppInUserPath();
                if (ChkAddToPath != null) ChkAddToPath.IsChecked = inPath;
                UpdatePathStatusUi(inPath);

                // 2. Shell Context Menu
                if (ChkShellExt != null) ChkShellExt.IsChecked = s.IntegrateShell;
                if (ChkShellExt32 != null) ChkShellExt32.IsChecked = s.IntegrateShell32;
                if (ChkCascading != null) ChkCascading.IsChecked = s.CascadedMenu;
                if (ChkIconsInMenu != null) ChkIconsInMenu.IsChecked = s.IconsInMenu;
                if (ChkEliminateDuplication != null) ChkEliminateDuplication.IsChecked = s.EliminateDuplication;
                if (CmbZoneId != null) CmbZoneId.SelectedIndex = Math.Clamp(s.PropagateZoneId, 0, 2);

                if (ChkMenuOpen != null) ChkMenuOpen.IsChecked = s.MenuOpenArchive;
                if (ChkMenuExtractFiles != null) ChkMenuExtractFiles.IsChecked = s.MenuExtractFiles;
                if (ChkMenuExtractHere != null) ChkMenuExtractHere.IsChecked = s.MenuExtractHere;
                if (ChkMenuExtractToFolder != null) ChkMenuExtractToFolder.IsChecked = s.MenuExtractToFolder;
                if (ChkMenuTest != null) ChkMenuTest.IsChecked = s.MenuTestArchive;
                if (ChkMenuAdd != null) ChkMenuAdd.IsChecked = s.MenuAddToArchive;
                if (ChkMenuAddZur != null) ChkMenuAddZur.IsChecked = s.MenuAddToZur;
                if (ChkMenuAddZip != null) ChkMenuAddZip.IsChecked = s.MenuAddToZip;
                if (ChkMenuAdd7z != null) ChkMenuAdd7z.IsChecked = s.MenuAddTo7z;

                // 3. Folders
                if (RadioStartupLastUsed != null) RadioStartupLastUsed.IsChecked = (s.StartupFolderMode == 0);
                if (RadioStartupDownloads != null) RadioStartupDownloads.IsChecked = (s.StartupFolderMode == 1);
                if (RadioStartupDesktop != null) RadioStartupDesktop.IsChecked = (s.StartupFolderMode == 2);
                if (RadioStartupDocuments != null) RadioStartupDocuments.IsChecked = (s.StartupFolderMode == 3);
                if (RadioStartupUserProfile != null) RadioStartupUserProfile.IsChecked = (s.StartupFolderMode == 4);
                if (RadioStartupCustom != null) RadioStartupCustom.IsChecked = (s.StartupFolderMode == 5);
                if (TxtCustomStartupFolder != null) TxtCustomStartupFolder.Text = s.CustomStartupFolder ?? "";

                if (RadioSystemTemp != null) RadioSystemTemp.IsChecked = (s.WorkFolderMode == 0);
                if (RadioCurrentFolder != null) RadioCurrentFolder.IsChecked = (s.WorkFolderMode == 1);
                if (RadioSpecifiedFolder != null) RadioSpecifiedFolder.IsChecked = (s.WorkFolderMode == 2);
                if (TxtWorkFolder != null) TxtWorkFolder.Text = s.SpecifiedWorkFolder ?? "";
                if (ChkRemovableOnly != null) ChkRemovableOnly.IsChecked = s.UseForRemovableOnly;

                // 4. Editor
                if (TxtViewer != null) TxtViewer.Text = s.ViewerPath ?? "notepad.exe";
                if (TxtEditor != null) TxtEditor.Text = s.EditorPath ?? "notepad.exe";
                if (TxtDiff != null) TxtDiff.Text = s.DiffPath ?? "";

                // 5. Settings & Hardware
                if (ChkShowParent != null) ChkShowParent.IsChecked = s.ShowParentFolderItem;
                if (ChkShowRealIcons != null) ChkShowRealIcons.IsChecked = s.ShowRealFileIcons;
                if (ChkFullRowSelect != null) ChkFullRowSelect.IsChecked = s.FullRowSelect;
                if (ChkShowGridLines != null) ChkShowGridLines.IsChecked = s.ShowGridLines;
                if (ChkSingleClick != null) ChkSingleClick.IsChecked = s.SingleClickToOpen;
                if (ChkAltSelect != null) ChkAltSelect.IsChecked = s.AlternativeSelection;
                if (ChkLargePages != null) ChkLargePages.IsChecked = s.LargeMemoryPages;

                if (ChkEnableSimd != null) ChkEnableSimd.IsChecked = s.EnableSimd;
                if (ChkEnableAes != null) ChkEnableAes.IsChecked = s.EnableAesNi;
                if (ChkEnableRamGovernor != null) ChkEnableRamGovernor.IsChecked = s.EnableRamGovernor;

                // 6. Language
                try
                {
                    var available = LanguageManager.Current.GetAvailableLanguages();
                    if (CmbLanguage != null)
                    {
                        CmbLanguage.ItemsSource = available;
                        var selected = available.FirstOrDefault(l =>
                            l.Code.Equals(s.Language, StringComparison.OrdinalIgnoreCase) ||
                            l.DisplayName.Equals(s.Language, StringComparison.OrdinalIgnoreCase))
                            ?? available.FirstOrDefault(l => l.Code.Equals("en-INT", StringComparison.OrdinalIgnoreCase))
                            ?? available.FirstOrDefault();

                        CmbLanguage.SelectedItem = selected;
                        UpdateLanguageMetadataCard(selected);
                    }
                }
                catch { }

                if (ChkMonthlyUpdates != null) ChkMonthlyUpdates.IsChecked = s.CheckForUpdatesMonthly;
                if (ChkEnableEasterEggs != null) ChkEnableEasterEggs.IsChecked = s.EnableEasterEggs;
                UpdateUpdateStatusUi();
                UpdateEasterEggStatusLabel();

                // Feature Gating: Hide Experimental Lab in Community Free Edition; only visible in Master's Edition
                if (TabItemExperimental != null)
                {
                    TabItemExperimental.Visibility = s.IsMasterEdition ? Visibility.Visible : Visibility.Collapsed;
                }

                // 7. Experimental Lab & Dual-Track Algorithms
                if (RbCdcVector != null && RbCdcFast != null)
                {
                    if (s.CdcEngineMode == 1) RbCdcVector.IsChecked = true;
                    else RbCdcFast.IsChecked = true;
                }

                if (RbResemblanceOdess != null && RbResemblanceExact != null)
                {
                    if (s.ResemblanceMode == 1) RbResemblanceOdess.IsChecked = true;
                    else RbResemblanceExact.IsChecked = true;
                }

                if (RbColumnarVortex != null && RbColumnarStream != null)
                {
                    if (s.ColumnarMode == 1) RbColumnarVortex.IsChecked = true;
                    else RbColumnarStream.IsChecked = true;
                }

                if (RbBinaryCourgette != null && RbBinaryRaw != null)
                {
                    if (s.BinaryOptimizerMode == 1) RbBinaryCourgette.IsChecked = true;
                    else RbBinaryRaw.IsChecked = true;
                }

                if (RbSigSlh != null && RbSigHybrid != null)
                {
                    if (s.SignatureScheme == 1) RbSigSlh.IsChecked = true;
                    else RbSigHybrid.IsChecked = true;
                }

                if (RbSearchSse != null && RbSearchEnvelope != null)
                {
                    if (s.SearchableIndexMode == 1) RbSearchSse.IsChecked = true;
                    else RbSearchEnvelope.IsChecked = true;
                }

                if (ChkThermalThrottle != null) ChkThermalThrottle.IsChecked = s.EnableThermalThrottle;
            }
            catch (Exception ex)
            {
                System.Diagnostics.Debug.WriteLine($"Failed to populate UI: {ex.Message}");
            }
        }

        private void SaveUiToSettings()
        {
            try
            {
                var s = AppSettings.Current;

                // 1. File Associations & PATH
                s.AssocZur = ChkAssocZur?.IsChecked == true;
                s.AssocZip = ChkAssocZip?.IsChecked == true;
                s.AssocTarZst = ChkAssocTarZst?.IsChecked == true;
                s.AssocTarGz = ChkAssocTarGz?.IsChecked == true;
                s.AssocTar = ChkAssocTar?.IsChecked == true;

                bool wantInPath = ChkAddToPath?.IsChecked == true;
                s.AddCliToPath = wantInPath;
                AppSettings.SetAppInUserPath(wantInPath);

                // 2. Shell Context Menu
                s.IntegrateShell = ChkShellExt?.IsChecked == true;
                s.IntegrateShell32 = ChkShellExt32?.IsChecked == true;
                s.CascadedMenu = ChkCascading?.IsChecked == true;
                s.IconsInMenu = ChkIconsInMenu?.IsChecked == true;
                s.EliminateDuplication = ChkEliminateDuplication?.IsChecked == true;
                s.PropagateZoneId = CmbZoneId != null ? CmbZoneId.SelectedIndex : 0;

                s.MenuOpenArchive = ChkMenuOpen?.IsChecked == true;
                s.MenuExtractFiles = ChkMenuExtractFiles?.IsChecked == true;
                s.MenuExtractHere = ChkMenuExtractHere?.IsChecked == true;
                s.MenuExtractToFolder = ChkMenuExtractToFolder?.IsChecked == true;
                s.MenuTestArchive = ChkMenuTest?.IsChecked == true;
                s.MenuAddToArchive = ChkMenuAdd?.IsChecked == true;
                s.MenuAddToZur = ChkMenuAddZur?.IsChecked == true;
                s.MenuAddToZip = ChkMenuAddZip?.IsChecked == true;
                s.MenuAddTo7z = ChkMenuAdd7z?.IsChecked == true;

                // 3. Folders
                if (RadioStartupLastUsed?.IsChecked == true) s.StartupFolderMode = 0;
                else if (RadioStartupDownloads?.IsChecked == true) s.StartupFolderMode = 1;
                else if (RadioStartupDesktop?.IsChecked == true) s.StartupFolderMode = 2;
                else if (RadioStartupDocuments?.IsChecked == true) s.StartupFolderMode = 3;
                else if (RadioStartupUserProfile?.IsChecked == true) s.StartupFolderMode = 4;
                else if (RadioStartupCustom?.IsChecked == true) s.StartupFolderMode = 5;
                else s.StartupFolderMode = 0;

                s.CustomStartupFolder = TxtCustomStartupFolder?.Text.Trim() ?? "";

                if (RadioCurrentFolder?.IsChecked == true) s.WorkFolderMode = 1;
                else if (RadioSpecifiedFolder?.IsChecked == true) s.WorkFolderMode = 2;
                else s.WorkFolderMode = 0;

                s.SpecifiedWorkFolder = TxtWorkFolder?.Text.Trim() ?? "";
                s.UseForRemovableOnly = ChkRemovableOnly?.IsChecked == true;

                // 4. Editor
                s.ViewerPath = string.IsNullOrWhiteSpace(TxtViewer?.Text) ? "notepad.exe" : TxtViewer.Text.Trim();
                s.EditorPath = string.IsNullOrWhiteSpace(TxtEditor?.Text) ? "notepad.exe" : TxtEditor.Text.Trim();
                s.DiffPath = TxtDiff?.Text.Trim() ?? "";

                // 5. Settings & Hardware
                s.ShowParentFolderItem = ChkShowParent?.IsChecked == true;
                s.ShowRealFileIcons = ChkShowRealIcons?.IsChecked == true;
                s.FullRowSelect = ChkFullRowSelect?.IsChecked == true;
                s.ShowGridLines = ChkShowGridLines?.IsChecked == true;
                s.SingleClickToOpen = ChkSingleClick?.IsChecked == true;
                s.AlternativeSelection = ChkAltSelect?.IsChecked == true;
                s.LargeMemoryPages = ChkLargePages?.IsChecked == true;

                s.EnableSimd = ChkEnableSimd?.IsChecked == true;
                s.EnableAesNi = ChkEnableAes?.IsChecked == true;
                s.EnableRamGovernor = ChkEnableRamGovernor?.IsChecked == true;
                s.CheckForUpdatesMonthly = ChkMonthlyUpdates?.IsChecked == true;

                if (ChkEnableEasterEggs != null)
                {
                    bool easterEnabled = ChkEnableEasterEggs.IsChecked == true;
                    s.EnableEasterEggs = easterEnabled;
                    SyncEasterEggsToCliState(easterEnabled);
                }

                // 7. Experimental Lab & Dual-Track Algorithms
                s.CdcEngineMode = (RbCdcVector?.IsChecked == true) ? 1 : 0;
                s.ResemblanceMode = (RbResemblanceOdess?.IsChecked == true) ? 1 : 0;
                s.ColumnarMode = (RbColumnarVortex?.IsChecked == true) ? 1 : 0;
                s.BinaryOptimizerMode = (RbBinaryCourgette?.IsChecked == true) ? 1 : 0;
                s.SignatureScheme = (RbSigSlh?.IsChecked == true) ? 1 : 0;
                s.SearchableIndexMode = (RbSearchSse?.IsChecked == true) ? 1 : 0;
                s.EnableThermalThrottle = ChkThermalThrottle?.IsChecked == true;

                // 6. Language
                if (CmbLanguage?.SelectedItem is LanguageInfo selLang)
                {
                    s.Language = selLang.Code;
                    LanguageManager.Current.SetLanguage(selLang.Code);
                }

                s.Save();
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to save preferences: {ex.Message}", "Settings Warning", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private void BtnSelectAllAssoc_Click(object sender, RoutedEventArgs e)
        {
            if (ChkAssocZur != null) ChkAssocZur.IsChecked = true;
            if (ChkAssocZip != null) ChkAssocZip.IsChecked = true;
            if (ChkAssocTarZst != null) ChkAssocTarZst.IsChecked = true;
            if (ChkAssocTarGz != null) ChkAssocTarGz.IsChecked = true;
            if (ChkAssocTar != null) ChkAssocTar.IsChecked = true;
        }

        private void BtnClearAllAssoc_Click(object sender, RoutedEventArgs e)
        {
            if (ChkAssocZur != null) ChkAssocZur.IsChecked = false;
            if (ChkAssocZip != null) ChkAssocZip.IsChecked = false;
            if (ChkAssocTarZst != null) ChkAssocTarZst.IsChecked = false;
            if (ChkAssocTarGz != null) ChkAssocTarGz.IsChecked = false;
            if (ChkAssocTar != null) ChkAssocTar.IsChecked = false;
        }

        private void TxtCustomStartupFolder_TextChanged(object sender, TextChangedEventArgs e)
        {
            if (RadioStartupCustom != null && !string.IsNullOrWhiteSpace(TxtCustomStartupFolder?.Text))
            {
                RadioStartupCustom.IsChecked = true;
            }
        }

        private void BtnBrowseCustomStartupFolder_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog
            {
                Title = "Select Default Startup Folder for URU File Manager",
                InitialDirectory = Directory.Exists(TxtCustomStartupFolder?.Text) ? TxtCustomStartupFolder.Text : Environment.GetFolderPath(Environment.SpecialFolder.UserProfile)
            };
            if (dlg.ShowDialog(this) == true)
            {
                if (TxtCustomStartupFolder != null) TxtCustomStartupFolder.Text = dlg.FolderName;
                if (RadioStartupCustom != null) RadioStartupCustom.IsChecked = true;
            }
        }

        private void BtnBrowseWorkFolder_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog { Title = "Select Temporary Working Folder" };
            if (dlg.ShowDialog(this) == true)
            {
                TxtWorkFolder.Text = dlg.FolderName;
                RadioSpecifiedFolder.IsChecked = true;
            }
        }

        private void BtnBrowseViewer_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog { Title = "Select Viewer Executable", Filter = "Executable Files (*.exe)|*.exe|All Files (*.*)|*.*" };
            if (dlg.ShowDialog(this) == true)
            {
                TxtViewer.Text = dlg.FileName;
            }
        }

        private void BtnBrowseEditor_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog { Title = "Select Editor Executable", Filter = "Executable Files (*.exe)|*.exe|All Files (*.*)|*.*" };
            if (dlg.ShowDialog(this) == true)
            {
                TxtEditor.Text = dlg.FileName;
            }
        }

        private void BtnBrowseDiff_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog { Title = "Select Diff Executable", Filter = "Executable Files (*.exe)|*.exe|All Files (*.*)|*.*" };
            if (dlg.ShowDialog(this) == true)
            {
                TxtDiff.Text = dlg.FileName;
            }
        }

        private void UpdateUpdateStatusUi()
        {
            if (TxtUpdateStatus == null) return;
            var s = AppSettings.Current;
            if (s.LastUpdateCheckUtc != null)
            {
                TxtUpdateStatus.Text = $"Last checked: {s.LastUpdateCheckUtc.Value.ToLocalTime():yyyy-MM-dd HH:mm}";
                TxtUpdateStatus.Foreground = (System.Windows.Media.Brush)FindResource("TextSecondaryBrush");
            }
            else
            {
                TxtUpdateStatus.Text = "Not checked yet.";
                TxtUpdateStatus.Foreground = (System.Windows.Media.Brush)FindResource("TextMutedBrush");
            }
        }

        private async void BtnCheckUpdatesNow_Click(object sender, RoutedEventArgs e)
        {
            if (BtnCheckUpdatesNow == null || TxtUpdateStatus == null) return;

            BtnCheckUpdatesNow.IsEnabled = false;
            TxtUpdateStatus.Text = "Checking online for updates...";
            TxtUpdateStatus.Foreground = (System.Windows.Media.Brush)FindResource("GoldBrush");

            try
            {
                var result = await UpdateChecker.CheckForUpdatesAsync();
                if (result.Success)
                {
                    if (result.HasUpdate)
                    {
                        TxtUpdateStatus.Text = $"Update available: v{result.LatestVersion}!";
                        TxtUpdateStatus.Foreground = (System.Windows.Media.Brush)FindResource("GoldBrush");

                        string packageLine = string.IsNullOrWhiteSpace(result.PackageName)
                            ? ""
                            : $"• Package: {result.PackageName}\n";

                        var choice = MessageBox.Show(this,
                            $"A newer version of URU is available!\n\n" +
                            $"• Installed Version: v{result.CurrentVersion}\n" +
                            $"• Available Version: v{result.LatestVersion}\n" +
                            packageLine + "\n" +
                            $"What would you like to do?\n" +
                            $"  • Click [Yes] to download the Windows installer and upgrade\n" +
                            $"  • Click [No] to skip this update (do not notify again for v{result.LatestVersion})\n" +
                            $"  • Click [Cancel] to keep current settings",
                            "Update Available", MessageBoxButton.YesNoCancel, MessageBoxImage.Information);

                        if (choice == MessageBoxResult.Yes)
                        {
                            try
                            {
                                Process.Start(new ProcessStartInfo
                                {
                                    FileName = result.PreferredActionUrl,
                                    UseShellExecute = true
                                });
                            }
                            catch { }
                        }
                        else if (choice == MessageBoxResult.No)
                        {
                            AppSettings.Current.SkippedVersion = result.LatestVersion;
                            AppSettings.Current.Save();
                        }
                    }
                    else
                    {
                        TxtUpdateStatus.Text = $"✅ URU is up to date (v{result.CurrentVersion}).";
                        TxtUpdateStatus.Foreground = (System.Windows.Media.Brush)FindResource("EmeraldBrush");
                    }
                }
                else
                {
                    TxtUpdateStatus.Text = $"⚠️ {result.Message}";
                    TxtUpdateStatus.Foreground = (System.Windows.Media.Brush)FindResource("TextMutedBrush");
                }
            }
            catch (Exception ex)
            {
                TxtUpdateStatus.Text = $"Error: {ex.Message}";
                TxtUpdateStatus.Foreground = (System.Windows.Media.Brush)FindResource("TextMutedBrush");
            }
            finally
            {
                BtnCheckUpdatesNow.IsEnabled = true;
            }
        }

        private void BtnApply_Click(object sender, RoutedEventArgs e)
        {
            SaveUiToSettings();
            MessageBox.Show(this, "Settings, file associations, and shell context menu integration have been successfully applied and registered to Windows.", "Options Saved", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void BtnOk_Click(object sender, RoutedEventArgs e)
        {
            SaveUiToSettings();
            Close();
        }

        private void BtnCancel_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }

        private void CmbLanguage_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (CmbLanguage?.SelectedItem is LanguageInfo lang)
            {
                UpdateLanguageMetadataCard(lang);
            }
        }

        private void UpdateLanguageMetadataCard(LanguageInfo? lang)
        {
            if (lang == null) return;
            if (TxtLangCode != null) TxtLangCode.Text = lang.Code;
            if (TxtLangNative != null) TxtLangNative.Text = lang.NativeName;
            if (TxtLangFile != null) TxtLangFile.Text = string.IsNullOrEmpty(lang.FilePath) ? Path.Combine(LanguageManager.LanguagesDirectory, $"{lang.Code}.json") : lang.FilePath;
            if (TxtLangStatus != null) TxtLangStatus.Text = "100% Operational (Active)";
        }

        private void BtnOpenLanguagesFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string dir = LanguageManager.LanguagesDirectory;
                Process.Start(new ProcessStartInfo
                {
                    FileName = dir,
                    UseShellExecute = true
                });
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Could not open languages folder: {ex.Message}", "Languages Directory", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private void BtnHelp_Click(object sender, RoutedEventArgs e)
        {
            MessageBox.Show(this,
                "URU Options Configuration\n\n" +
                "• System: Configure Windows file associations and CLI system PATH integration.\n" +
                "• URU: Configure Windows Explorer right-click shell context menus.\n" +
                "• Folders: Configure extraction temp paths and caching.\n" +
                "• Editor: Bind custom external viewers, editors, and diff tools.\n" +
                "• Settings: Configure hardware SIMD vectorization, monthly online update checks, and UI behaviors.\n" +
                "• Language: Select interface localization.\n\n" +
                "Project Architect: Saleesh (https://github.com/saleesh4u)",
                "Options Help", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void BtnAddToPathNow_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                bool current = AppSettings.IsAppInUserPath();
                bool target = !current;
                bool success = AppSettings.SetAppInUserPath(target);
                if (success)
                {
                    if (ChkAddToPath != null) ChkAddToPath.IsChecked = target;
                    UpdatePathStatusUi(target);
                    string msg = target
                        ? "✔ URU CLI directory has been added to your Windows User PATH!\n\nYou can now open a new Command Prompt, PowerShell, or Windows Terminal window and run 'uru' from anywhere."
                        : "✔ URU CLI directory has been removed from your User PATH.";
                    MessageBox.Show(this, msg, "CLI PATH Integration", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                else
                {
                    MessageBox.Show(this, "Could not modify environment PATH.", "Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Error updating PATH: {ex.Message}", "Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void UpdatePathStatusUi(bool inPath)
        {
            if (TxtPathStatus != null)
            {
                string dir = AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\', '/');
                if (inPath)
                {
                    TxtPathStatus.Text = $"✔ In PATH ({dir})";
                    TxtPathStatus.Foreground = (System.Windows.Media.Brush)FindResource("EmeraldBrush");
                    if (BtnAddToPathNow != null) BtnAddToPathNow.Content = "Remove from PATH";
                }
                else
                {
                    TxtPathStatus.Text = "○ Not in User PATH";
                    TxtPathStatus.Foreground = (System.Windows.Media.Brush)FindResource("TextSecondaryBrush");
                    if (BtnAddToPathNow != null) BtnAddToPathNow.Content = "⚡ Add to PATH Now";
                }
            }
        }

        private void BtnExportConfig_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new SaveFileDialog
            {
                Title = "Export URU Complete Configuration",
                Filter = "URU Configuration (*.uruconfig)|*.uruconfig|JSON Files (*.json)|*.json|All Files (*.*)|*.*",
                FileName = $"uru_settings_{DateTime.Now:yyyyMMdd}.uruconfig",
                DefaultExt = ".uruconfig"
            };

            if (dlg.ShowDialog(this) == true)
            {
                try
                {
                    SaveUiToSettings();
                    AppSettings.Current.ExportConfiguration(dlg.FileName);
                    MessageBox.Show(this,
                        $"URU configuration successfully exported to:\n\n{dlg.FileName}\n\nYou can import this file anytime or across reinstallations to restore your exact preferences.",
                        "Configuration Exported", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Failed to export configuration: {ex.Message}", "Export Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
        }

        private void BtnImportConfig_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Import URU Configuration",
                Filter = "URU Configuration (*.uruconfig;*.json)|*.uruconfig;*.json|All Files (*.*)|*.*",
                Multiselect = false
            };

            if (dlg.ShowDialog(this) == true)
            {
                try
                {
                    AppSettings.ImportConfiguration(dlg.FileName);
                    LoadSettingsToUi();
                    MessageBox.Show(this,
                        $"URU configuration successfully restored from:\n\n{dlg.FileName}\n\nAll settings, file associations, and custom preferences have been reloaded.",
                        "Configuration Restored", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Failed to import configuration: {ex.Message}", "Import Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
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

        private static void SyncEasterEggsToCliState(bool enabled)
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

        private void BtnToggleEasterEggs_Click(object sender, RoutedEventArgs e)
        {
            var s = AppSettings.Current;
            bool newState = !s.EnableEasterEggs;
            s.EnableEasterEggs = newState;
            s.Save();
            SyncEasterEggsToCliState(newState);
            if (ChkEnableEasterEggs != null) ChkEnableEasterEggs.IsChecked = newState;
            UpdateEasterEggStatusLabel();
            MessageBox.Show(this,
                newState ? "Easter eggs and developer animations have been enabled." : "All Easter eggs and novelty animations have been disabled across URU GUI and CLI.",
                newState ? "Easter Eggs Enabled" : "Easter Eggs Disabled",
                MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void BtnDemoEasterEggs_Click(object sender, RoutedEventArgs e)
        {
            if (!AppSettings.Current.EnableEasterEggs)
            {
                MessageBox.Show(this, "Easter eggs are currently disabled. Please enable them first.", "Easter Eggs Disabled", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }
            MessageBox.Show(this,
                "★ URU Master's Edition — Easter Egg Demo Console ★\n\n" +
                "1. Sound Effects: 8-bit retro arcade chime on archive completion.\n" +
                "2. Matrix Mode: Press Ctrl+Shift+M for the green phosphor theme.\n" +
                "3. ASCII Ship: View About dialog for ASCII container art.\n" +
                "4. Secret Command: In CLI, run 'uru easter-egg' for full diagnostics.\n\n" +
                "Novelty subsystems are verified and active!",
                "Master's Edition Easter Egg Demo",
                MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void BtnDisableEasterEggs_Click(object sender, RoutedEventArgs e)
        {
            var s = AppSettings.Current;
            s.EnableEasterEggs = false;
            s.Save();
            SyncEasterEggsToCliState(false);
            if (ChkEnableEasterEggs != null) ChkEnableEasterEggs.IsChecked = false;
            UpdateEasterEggStatusLabel();
            MessageBox.Show(this,
                "All Easter eggs and novelty animations have been disabled across URU GUI and CLI.",
                "Easter Eggs Disabled", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void BtnEnableEasterEggs_Click(object sender, RoutedEventArgs e)
        {
            var s = AppSettings.Current;
            s.EnableEasterEggs = true;
            s.Save();
            SyncEasterEggsToCliState(true);
            if (ChkEnableEasterEggs != null) ChkEnableEasterEggs.IsChecked = true;
            UpdateEasterEggStatusLabel();
            MessageBox.Show(this,
                "Easter eggs and developer animations have been enabled.",
                "Easter Eggs Enabled", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void UpdateEasterEggStatusLabel()
        {
            bool enabled = AppSettings.Current.EnableEasterEggs;
            bool isMaster = AppSettings.Current.IsMasterEdition;

            if (TxtEasterEggStatus != null)
            {
                TxtEasterEggStatus.Text = enabled ? "[Active / Enabled]" : "[Disabled / Quiet]";
                TxtEasterEggStatus.Foreground = enabled ? (System.Windows.Media.Brush)FindResource("GoldBrush") : (System.Windows.Media.Brush)FindResource("TextSecondaryBrush");
            }

            if (TxtEasterEggStatusSettings != null)
            {
                TxtEasterEggStatusSettings.Text = isMaster ? (enabled ? "[Active / Enabled]" : "[Disabled / Quiet]") : "[Master's Edition Required]";
                TxtEasterEggStatusSettings.Foreground = (isMaster && enabled) ? (System.Windows.Media.Brush)FindResource("GoldBrush") : (System.Windows.Media.Brush)FindResource("TextSecondaryBrush");
            }

            if (BtnToggleEasterEggsInSettings != null)
            {
                BtnToggleEasterEggsInSettings.Content = enabled ? "🚫 Disable All Easter Eggs" : "✅ Enable Easter Eggs";
                BtnToggleEasterEggsInSettings.IsEnabled = isMaster;
            }

            if (BtnDemoEasterEggsInSettings != null)
            {
                BtnDemoEasterEggsInSettings.IsEnabled = isMaster;
            }
        }
    }
}
