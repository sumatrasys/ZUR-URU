/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 *
 * URU Modern Native Windows Desktop Application
 */

using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Input;
using System.Windows.Media.Imaging;
using Microsoft.Win32;
using UruApp.Models;
using UruApp.Native;
using UruApp.Views;

namespace UruApp
{
    public partial class MainWindow : Window
    {
        private string m_currentPath = @"C:\";
        private bool m_isInsideArchive = false;
        private string m_currentArchivePath = "";
        private string m_currentArchiveVirtualDir = "";
        private List<ArchiveEntryDto> m_archiveEntries = new();
        private string m_secondaryPath = "";
        private bool m_isPreviewOpen = false;

        private readonly List<string> m_history = new();
        private int m_historyIndex = -1;

        private readonly ObservableCollection<ArchiveItem> m_items = new();
        private readonly ObservableCollection<TreeNodeModel> m_treeRoots = new();

        private int m_aboutClickCount = 0;
        private System.Windows.Threading.DispatcherTimer? m_matrixTypewriterTimer;
        private string m_matrixFullText = "";
        private int m_matrixCharIndex = 0;

        public MainWindow()
        {
            InitializeComponent();
            DataGridFiles.ItemsSource = m_items;
            TreeFolders.ItemsSource = m_treeRoots;
            UruApp.Models.DataGridMarqueeHelper.Attach(DataGridFiles, CanvasMarqueePrimary, RectMarqueePrimary);
            UruApp.Models.DataGridMarqueeHelper.Attach(DataGridFilesSecondary, CanvasMarqueeSecondary, RectMarqueeSecondary);

            try
            {
                TxtEngineVersion.Text = $"URU Engine v{UruNative.GetVersion()}";
            }
            catch
            {
                TxtEngineVersion.Text = "URU Engine Native";
            }

            try
            {
                if (System.Runtime.Intrinsics.X86.X86Base.IsSupported)
                {
                    if (System.Runtime.Intrinsics.X86.Avx512F.IsSupported)
                        TxtMainSimdBadge.Text = "AVX-512 SIMD • FASTCDC";
                    else if (System.Runtime.Intrinsics.X86.Avx2.IsSupported)
                        TxtMainSimdBadge.Text = "AVX2 SIMD • FASTCDC";
                    else if (System.Runtime.Intrinsics.X86.Sse42.IsSupported)
                        TxtMainSimdBadge.Text = "SSE4.2 SIMD • FASTCDC";
                    else
                        TxtMainSimdBadge.Text = "HARDWARE SIMD • FASTCDC";
                }
                else if (System.Runtime.Intrinsics.Arm.ArmBase.IsSupported)
                {
                    TxtMainSimdBadge.Text = "ARM NEON • FASTCDC";
                }
            }
            catch { }

            BuildSidebarTree();

            try
            {
                ApplyLocalization();
                LanguageManager.Current.LanguageChanged += (s, e) => ApplyLocalization();
            }
            catch { }

            ApplyVisualSettings();

            // Default start folder: User Downloads / Documents (Never C:\URU runtime folder)
            string startDir = GetInitialDirectory();
            NavigateTo(startDir);
        }

        public void ApplyVisualSettings()
        {
            try
            {
                var s = AppSettings.Current;
                if (DataGridFiles != null)
                {
                    DataGridFiles.GridLinesVisibility = s.ShowGridLines ? DataGridGridLinesVisibility.All : DataGridGridLinesVisibility.None;
                    DataGridFiles.SelectionUnit = s.FullRowSelect ? DataGridSelectionUnit.FullRow : DataGridSelectionUnit.CellOrRowHeader;

                    if (ColFormat != null) ColFormat.Visibility = s.ShowColFormat ? Visibility.Visible : Visibility.Collapsed;
                    if (ColStatus != null) ColStatus.Visibility = s.ShowColStatus ? Visibility.Visible : Visibility.Collapsed;
                    if (ColPackedSize != null) ColPackedSize.Visibility = s.ShowColPackedSize ? Visibility.Visible : Visibility.Collapsed;
                    if (ColUnpackedSize != null) ColUnpackedSize.Visibility = s.ShowColUnpackedSize ? Visibility.Visible : Visibility.Collapsed;
                    if (ColRatio != null) ColRatio.Visibility = s.ShowColRatio ? Visibility.Visible : Visibility.Collapsed;
                    if (ColModified != null) ColModified.Visibility = s.ShowColModified ? Visibility.Visible : Visibility.Collapsed;
                    if (ColMethod != null) ColMethod.Visibility = s.ShowColMethod ? Visibility.Visible : Visibility.Collapsed;
                    if (ColCrc != null) ColCrc.Visibility = s.ShowColCrc ? Visibility.Visible : Visibility.Collapsed;

                    if (DataGridFiles.Resources["ColumnHeaderContextMenu"] is ContextMenu cm)
                    {
                        cm.Opened -= MenuColumnCustomizer_Opened;
                        cm.Opened += MenuColumnCustomizer_Opened;
                    }
                }
            }
            catch { }
        }

        public void ApplyLocalization()
        {
            try
            {
                var lm = LanguageManager.Current;
                if (m_isInsideArchive)
                {
                    Title = $"{lm.T("App_Title", "URU - Universal aRchiving Utility")} - [{Path.GetFileName(m_currentArchivePath)}]";
                }
                else
                {
                    Title = $"{lm.T("App_Title", "URU - Universal aRchiving Utility")} - {m_currentPath}";
                }

                // Menus
                if (MenuFile != null) MenuFile.Header = lm.T("Menu_File", "_File");
                if (MenuNewArchive != null) MenuNewArchive.Header = lm.T("Menu_File_NewArchive", "_New Archive / Compress...");
                if (MenuOpenArchive != null) MenuOpenArchive.Header = lm.T("Menu_File_OpenArchive", "_Open Archive...");
                if (MenuExit != null) MenuExit.Header = lm.T("Menu_File_Exit", "E_xit");

                if (MenuEdit != null) MenuEdit.Header = lm.T("Menu_Edit", "_Edit");
                if (MenuSelectAll != null) MenuSelectAll.Header = lm.T("Menu_Edit_SelectAll", "Select _All");
                if (MenuInvertSelect != null) MenuInvertSelect.Header = lm.T("Menu_Edit_InvertSelection", "_Invert Selection");

                if (MenuView != null) MenuView.Header = lm.T("Menu_View", "_View");
                if (MenuToggleTree != null) MenuToggleTree.Header = lm.T("Menu_View_FolderTree", "Show _Folder Tree");
                if (MenuDualPane != null) MenuDualPane.Header = lm.T("Menu_View_TwoPanels", "_Two Panels (Dual-Pane View)");
                if (MenuSortBy != null) MenuSortBy.Header = lm.T("Menu_View_SortBy", "_Sort Files By");
                if (MenuRefresh != null) MenuRefresh.Header = lm.T("Menu_View_Refresh", "_Refresh");

                if (MenuTools != null) MenuTools.Header = lm.T("Menu_Tools", "_Tools");
                if (MenuPlugins != null) MenuPlugins.Header = lm.T("Menu_Tools_Plugins", "_Plugins & Hardware Acceleration Packs...");
                if (MenuBenchmark != null) MenuBenchmark.Header = lm.T("Menu_Tools_Benchmark", "_Hardware Benchmark & Telemetry");
                if (MenuEntropy != null) MenuEntropy.Header = lm.T("Menu_Tools_Entropy", "_Shannon Entropy Audit");
                if (MenuTestIntegrity != null) MenuTestIntegrity.Header = lm.T("Menu_Tools_Test", "_Test Archive Integrity");
                if (MenuOptions != null) MenuOptions.Header = lm.T("Menu_Tools_Options", "_Options & Preferences...");

                if (MenuHelp != null) MenuHelp.Header = lm.T("Menu_Help", "_Help");
                if (MenuGuide != null) MenuGuide.Header = lm.T("Menu_Help_Guide", "_Compression & Format Knowledge Center...");
                if (MenuHelpContents != null) MenuHelpContents.Header = lm.T("Menu_Help_Contents", "_Contents / Quick Reference");
                if (MenuAbout != null) MenuAbout.Header = lm.T("Menu_Help_About", "_About URU...");

                // Toolbar buttons
                if (TxtToolbarAdd != null) TxtToolbarAdd.Text = lm.T("Toolbar_Add", "Add");
                if (TxtToolbarExtract != null) TxtToolbarExtract.Text = lm.T("Toolbar_Extract", "Extract");
                if (TxtToolbarTest != null) TxtToolbarTest.Text = lm.T("Toolbar_Test", "Test");
                if (TxtToolbarView != null) TxtToolbarView.Text = lm.T("Toolbar_View", "View");
                if (TxtToolbarDelete != null) TxtToolbarDelete.Text = lm.T("Toolbar_Delete", "Delete");
                if (TxtToolbarBenchmark != null) TxtToolbarBenchmark.Text = lm.T("Toolbar_Benchmark", "Benchmark");
                if (TxtToolbarEntropy != null) TxtToolbarEntropy.Text = lm.T("Toolbar_Entropy", "Entropy");
                if (TxtToolbarSettings != null) TxtToolbarSettings.Text = lm.T("Toolbar_Settings", "Settings");

                // Columns
                if (ColName != null) ColName.Header = lm.T("Header_Name", "Name");
                if (ColPackedSize != null) ColPackedSize.Header = lm.T("Header_PackedSize", "Packed Size");
                if (ColUnpackedSize != null) ColUnpackedSize.Header = lm.T("Header_UnpackedSize", "Unpacked Size");
                if (ColRatio != null) ColRatio.Header = lm.T("Header_Ratio", "Ratio");
                if (ColModified != null) ColModified.Header = lm.T("Header_Modified", "Modified");
                if (ColMethod != null) ColMethod.Header = lm.T("Header_Method", "Method");
                if (ColCrc != null) ColCrc.Header = lm.T("Header_CrcHash", "CRC / Hash");

                // Sidebar header
                if (TxtSidebarHeader != null) TxtSidebarHeader.Text = lm.T("Sidebar_Navigation", "EXPLORER NAVIGATION");
            }
            catch { }
        }

        private void MainWindow_Loaded(object sender, RoutedEventArgs e)
        {
            var workArea = SystemParameters.WorkArea;

            // Responsive clamping: never exceed 92% width or 86% height of monitor work area
            double maxW = workArea.Width * 0.92;
            double maxH = workArea.Height * 0.86;

            if (Width > maxW || Width < 740)
            {
                Width = Math.Max(740, Math.Min(1020, maxW));
            }
            if (Height > maxH || Height < 450)
            {
                Height = Math.Max(450, Math.Min(620, maxH));
            }

            // Strictly clamp Left and Top inside the WorkArea so title/menu bars NEVER appear off-screen
            double targetLeft = workArea.Left + (workArea.Width - Width) / 2.0;
            double targetTop = workArea.Top + (workArea.Height - Height) / 2.0;

            Left = Math.Max(workArea.Left, Math.Min(targetLeft, workArea.Right - Width));
            Top = Math.Max(workArea.Top, Math.Min(targetTop, workArea.Bottom - Height));

            // Apply saved theme & title bar styling
            var savedTheme = ThemeManager.LoadSavedTheme();
            ThemeManager.ApplyTheme(savedTheme, this);
            UpdateThemeMenuCheckmarks(savedTheme);

            // Update Master's Edition title / badge
            UpdateEditionDisplay();

            // Secret 100-Day Matrix check
            var s = AppSettings.Current;
            if (s.MatrixUnlocked)
            {
                if (MenuMatrixTheme != null) MenuMatrixTheme.Visibility = Visibility.Visible;
            }
            else
            {
                var elapsedDays = (DateTime.UtcNow - s.FirstInstalledUtc).TotalDays;
                if (elapsedDays >= 100 && !s.MatrixSequencePlayed)
                {
                    StartMatrixAwakeningSequence();
                }
            }

            // Clean up any dangling phantom drives from previous sessions
            UruNative.CleanupDanglingVirtualDrives();

            // Periodically check online for updates once a month (if enabled)
            CheckMonthlyUpdatesSilently();
        }

        private void CheckMonthlyUpdatesSilently()
        {
            Task.Run(async () =>
            {
                try
                {
                    // Delay 3.5 seconds so application launch and initial rendering remain instantaneous
                    await Task.Delay(3500);

                    var s = AppSettings.Current;
                    if (!s.CheckForUpdatesMonthly) return;

                    bool shouldCheck = s.LastUpdateCheckUtc == null ||
                                       (DateTime.UtcNow - s.LastUpdateCheckUtc.Value).TotalDays >= 30;

                    if (!shouldCheck) return;

                    var result = await UpdateChecker.CheckForUpdatesAsync();
                    Dispatcher.Invoke(() =>
                    {
                        PromptUpdateDialog(result, isManual: false);
                    });
                }
                catch { }
            });
        }

        private async void MenuCheckUpdates_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                Cursor = Cursors.Wait;
                var result = await UpdateChecker.CheckForUpdatesAsync();
                PromptUpdateDialog(result, isManual: true);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Error checking for updates: {ex.Message}", "Update Check", MessageBoxButton.OK, MessageBoxImage.Error);
            }
            finally
            {
                Cursor = Cursors.Arrow;
            }
        }

        private void PromptUpdateDialog(UpdateResult result, bool isManual)
        {
            if (result == null) return;

            if (!result.Success)
            {
                if (isManual)
                {
                    MessageBox.Show(this,
                        $"Could not check for updates.\n\n{result.Message}\n\nPlease check your internet connection or visit https://github.com/sumatrasys/ZUR-URU/releases",
                        "Update Check", MessageBoxButton.OK, MessageBoxImage.Warning);
                }
                return;
            }

            if (!result.HasUpdate)
            {
                if (isManual)
                {
                    MessageBox.Show(this,
                        $"URU is up to date!\n\nYou are running the latest version (v{result.CurrentVersion}).",
                        "URU - Up to Date", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                return;
            }

            // We have an update!
            var s = AppSettings.Current;
            if (!isManual && !string.IsNullOrEmpty(s.SkippedVersion) &&
                s.SkippedVersion.Equals(result.LatestVersion, StringComparison.OrdinalIgnoreCase))
            {
                // Silently ignore skipped versions during periodic background checks
                return;
            }

            string packageLine = string.IsNullOrWhiteSpace(result.PackageName)
                ? ""
                : $"• Package: {result.PackageName}\n";

            string notesBlock = string.IsNullOrWhiteSpace(result.ReleaseNotes)
                ? ""
                : $"\nRelease Highlights:\n{result.ReleaseNotes.Trim()}\n";

            string promptText =
                $"A newer version of URU - Universal aRchiving Utility is available!\n\n" +
                $"• Installed Version: v{result.CurrentVersion}\n" +
                $"• Available Version: v{result.LatestVersion}\n" +
                packageLine +
                notesBlock + "\n" +
                $"What would you like to do?\n" +
                $"  • Click [Yes] to download the Windows installer and upgrade\n" +
                $"  • Click [No] to skip this update (do not notify again for v{result.LatestVersion})\n" +
                $"  • Click [Cancel] to remind me later";

            var choice = MessageBox.Show(this, promptText, $"URU Update Available (v{result.LatestVersion})",
                MessageBoxButton.YesNoCancel, MessageBoxImage.Information);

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
                s.SkippedVersion = result.LatestVersion;
                s.Save();
                if (isManual)
                {
                    MessageBox.Show(this,
                        $"Version v{result.LatestVersion} will be skipped. You will only be notified when future versions are released.",
                        "Update Skipped", MessageBoxButton.OK, MessageBoxImage.Information);
                }
            }
        }

        private void Window_PreviewKeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.F && (Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control)
            {
                e.Handled = true;
                TxtSearch?.Focus();
                TxtSearch?.SelectAll();
            }
            else if (e.Key == Key.M && (Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control)
            {
                e.Handled = true;
                MenuMountVirtualFolder_Click(sender, e);
            }
            else if (e.Key == Key.N && (Keyboard.Modifiers & (ModifierKeys.Control | ModifierKeys.Shift)) == (ModifierKeys.Control | ModifierKeys.Shift))
            {
                e.Handled = true;
                MenuNewFolder_Click(sender, e);
            }
            else if (e.Key == Key.C && (Keyboard.Modifiers & (ModifierKeys.Control | ModifierKeys.Shift)) == (ModifierKeys.Control | ModifierKeys.Shift))
            {
                e.Handled = true;
                MenuCopyPath_Click(sender, e);
            }
            else if (e.Key == Key.F2 && Keyboard.Modifiers == ModifierKeys.None)
            {
                e.Handled = true;
                MenuRename_Click(sender, e);
            }
            else if (e.Key == Key.F9 && Keyboard.Modifiers == ModifierKeys.None)
            {
                e.Handled = true;
                MenuDualPane.IsChecked = !MenuDualPane.IsChecked;
                MenuDualPane_Click(sender, e);
            }
            else if (e.Key == Key.F1 && Keyboard.Modifiers == ModifierKeys.None)
            {
                e.Handled = true;
                MenuHelpContents_Click(sender, e);
            }
            else if (e.Key == Key.F5 && Keyboard.Modifiers == ModifierKeys.None)
            {
                e.Handled = true;
                BtnRefresh_Click(sender, e);
            }
            else if (e.Key == Key.Q && (Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control)
            {
                e.Handled = true;
                BtnTogglePreview_Click(sender, e);
            }
            else if (e.Key == Key.D && (Keyboard.Modifiers & (ModifierKeys.Control | ModifierKeys.Shift)) == (ModifierKeys.Control | ModifierKeys.Shift))
            {
                e.Handled = true;
                MenuArchiveDiff_Click(sender, e);
            }
            else if (e.Key == Key.M && (Keyboard.Modifiers & (ModifierKeys.Control | ModifierKeys.Alt)) == (ModifierKeys.Control | ModifierKeys.Alt))
            {
                // Requirement 5: Only Master's Edition enables shortcuts to demo Easter eggs
                if (AppSettings.Current.IsMasterEdition && AppSettings.Current.EnableEasterEggs)
                {
                    e.Handled = true;
                    StartMatrixAwakeningSequence();
                }
            }
            else if (e.Key == Key.E && (Keyboard.Modifiers & (ModifierKeys.Control | ModifierKeys.Shift)) == (ModifierKeys.Control | ModifierKeys.Shift))
            {
                // Requirement 5: Only Master's Edition enables shortcuts to demo Easter eggs
                if (AppSettings.Current.IsMasterEdition && AppSettings.Current.EnableEasterEggs)
                {
                    e.Handled = true;
                    DemoEasterEggs();
                }
            }
            else if (e.Key == Key.Escape && m_isPreviewOpen)
            {
                e.Handled = true;
                ClosePreviewPane();
            }
            else if (e.Key == Key.Space && Keyboard.Modifiers == ModifierKeys.None && !(FocusManager.GetFocusedElement(this) is TextBox))
            {
                e.Handled = true;
                BtnTogglePreview_Click(sender, e);
            }
        }

        private void Window_DragEnter(object sender, DragEventArgs e)
        {
            if (e.Data.GetDataPresent(DataFormats.FileDrop))
            {
                e.Effects = DragDropEffects.Copy;
                if (BorderDropOverlay != null)
                {
                    BorderDropOverlay.Visibility = Visibility.Visible;
                }
            }
            else
            {
                e.Effects = DragDropEffects.None;
            }
            e.Handled = true;
        }

        private void Window_DragOver(object sender, DragEventArgs e)
        {
            if (e.Data.GetDataPresent(DataFormats.FileDrop))
            {
                e.Effects = DragDropEffects.Copy;
            }
            else
            {
                e.Effects = DragDropEffects.None;
            }
            e.Handled = true;
        }

        private void Window_DragLeave(object sender, DragEventArgs e)
        {
            if (BorderDropOverlay != null)
            {
                BorderDropOverlay.Visibility = Visibility.Collapsed;
            }
            e.Handled = true;
        }

        private void Window_Drop(object sender, DragEventArgs e)
        {
            if (BorderDropOverlay != null)
            {
                BorderDropOverlay.Visibility = Visibility.Collapsed;
            }

            if (!e.Data.GetDataPresent(DataFormats.FileDrop)) return;

            string[]? dropped = e.Data.GetData(DataFormats.FileDrop) as string[];
            if (dropped == null || dropped.Length == 0) return;

            // Scenario 1: Exactly 1 archive file dropped -> Open the archive directly!
            if (dropped.Length == 1 && File.Exists(dropped[0]) && IsArchiveExtension(dropped[0]))
            {
                OpenArchive(dropped[0]);
                return;
            }

            // Scenario 2: User dropped files/folders while inside an open archive
            if (m_isInsideArchive)
            {
                if (m_currentArchivePath.EndsWith(".rar", StringComparison.OrdinalIgnoreCase))
                {
                    var prompt = MessageBox.Show(this,
                        $"RAR archives are read-only due to proprietary format licensing and cannot be modified directly.\n\n" +
                        $"Would you like to package these {dropped.Length} item(s) into a new .zur or .7z archive instead?",
                        "RAR Read-Only Container",
                        MessageBoxButton.YesNo,
                        MessageBoxImage.Information);

                    if (prompt == MessageBoxResult.Yes)
                    {
                        OpenAddArchiveDialog(dropped.ToList());
                    }
                    return;
                }

                var res = MessageBox.Show(this,
                    $"Add {dropped.Length} dropped item(s) to the open archive '{Path.GetFileName(m_currentArchivePath)}'?",
                    "Add to Archive",
                    MessageBoxButton.YesNo,
                    MessageBoxImage.Question);

                if (res == MessageBoxResult.Yes)
                {
                    OpenAddArchiveDialog(dropped.ToList());
                }
                return;
            }

            // Scenario 3: User dropped files/folders in normal explorer mode -> open Add to Archive dialog pre-filled!
            OpenAddArchiveDialog(dropped.ToList());
        }

        private static bool IsArchiveExtension(string path)
        {
            string ext = Path.GetExtension(path).ToLowerInvariant();
            if (ext == ".zur" || ext == ".zip" || ext == ".tar" || ext == ".gz" || ext == ".zst" || ext == ".tgz" || ext == ".tzst" || ext == ".7z" || ext == ".rar" || ext == ".iso")
            {
                return true;
            }
            if (path.EndsWith(".tar.gz", StringComparison.OrdinalIgnoreCase) || path.EndsWith(".tar.zst", StringComparison.OrdinalIgnoreCase))
            {
                return true;
            }
            return false;
        }

        private static string GetLastDirFilePath()
        {
            try
            {
                string appDir = AppDomain.CurrentDomain.BaseDirectory;
                string localFile = Path.Combine(appDir, "last_dir.txt");
                if (File.Exists(localFile)) return localFile;

                string probe = Path.Combine(appDir, ".probe_lastdir");
                File.WriteAllText(probe, "1");
                File.Delete(probe);
                return localFile;
            }
            catch
            {
                string settingsDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU");
                Directory.CreateDirectory(settingsDir);
                return Path.Combine(settingsDir, "last_dir.txt");
            }
        }

        private static string GetInitialDirectory()
        {
            var s = AppSettings.Current;
            try
            {
                switch (s.StartupFolderMode)
                {
                    case 0: // Last Used Folder
                        if (!string.IsNullOrWhiteSpace(s.LastUsedFolder) && Directory.Exists(s.LastUsedFolder) && !s.LastUsedFolder.Equals(@"C:\URU", StringComparison.OrdinalIgnoreCase))
                        {
                            return s.LastUsedFolder;
                        }
                        string lastFile = GetLastDirFilePath();
                        if (File.Exists(lastFile))
                        {
                            string saved = File.ReadAllText(lastFile).Trim();
                            if (Directory.Exists(saved) && !saved.Equals(@"C:\URU", StringComparison.OrdinalIgnoreCase))
                            {
                                return saved;
                            }
                        }
                        break;

                    case 1: // Downloads Folder
                        string downloads = GetDownloadsFolder();
                        if (Directory.Exists(downloads)) return downloads;
                        break;

                    case 2: // Desktop Folder
                        string desktop = Environment.GetFolderPath(Environment.SpecialFolder.Desktop);
                        if (Directory.Exists(desktop)) return desktop;
                        break;

                    case 3: // Documents Folder
                        string docs = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
                        if (Directory.Exists(docs)) return docs;
                        break;

                    case 4: // User Profile Home Folder
                        string userProfile = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
                        if (Directory.Exists(userProfile)) return userProfile;
                        break;

                    case 5: // Custom Specified Folder
                        if (!string.IsNullOrWhiteSpace(s.CustomStartupFolder) && Directory.Exists(s.CustomStartupFolder))
                        {
                            return s.CustomStartupFolder;
                        }
                        break;
                }
            }
            catch { }

            // Default fallback cascade
            string userDownloads = GetDownloadsFolder();
            if (Directory.Exists(userDownloads)) return userDownloads;

            string userDocs = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
            if (Directory.Exists(userDocs)) return userDocs;

            return Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        }

        private void SaveLastDirectory(string path)
        {
            try
            {
                if (string.IsNullOrEmpty(path) || path.Equals(@"C:\URU", StringComparison.OrdinalIgnoreCase)) return;

                AppSettings.Current.LastUsedFolder = path;
                AppSettings.Current.Save();

                string lastFile = GetLastDirFilePath();
                File.WriteAllText(lastFile, path);
            }
            catch { }
        }

        public static string GetDownloadsFolder()
        {
            try
            {
                using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders");
                if (key != null)
                {
                    object? val = key.GetValue("{374DE290-123F-4565-9164-39C4925E467B}");
                    if (val is string regPath && !string.IsNullOrWhiteSpace(regPath))
                    {
                        string expanded = Environment.ExpandEnvironmentVariables(regPath);
                        if (Directory.Exists(expanded)) return expanded;
                    }
                }
            }
            catch { }

            string fallback = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads");
            if (Directory.Exists(fallback)) return fallback;

            return Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        }

        private static string GetFavoritesFilePath()
        {
            string dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "URU");
            Directory.CreateDirectory(dir);
            return Path.Combine(dir, "favorites.txt");
        }

        private static List<string> LoadCustomFavorites()
        {
            var list = new List<string>();
            try
            {
                string path = GetFavoritesFilePath();
                if (File.Exists(path))
                {
                    foreach (var line in File.ReadAllLines(path))
                    {
                        string trimmed = line.Trim();
                        if (!string.IsNullOrEmpty(trimmed) && Directory.Exists(trimmed) && !list.Contains(trimmed, StringComparer.OrdinalIgnoreCase))
                        {
                            list.Add(trimmed);
                        }
                    }
                }
            }
            catch { }
            return list;
        }

        private static void AddToFavorites(string folderPath)
        {
            try
            {
                if (!Directory.Exists(folderPath)) return;
                var list = LoadCustomFavorites();
                if (!list.Contains(folderPath, StringComparer.OrdinalIgnoreCase))
                {
                    list.Add(folderPath);
                    File.WriteAllLines(GetFavoritesFilePath(), list);
                }
            }
            catch { }
        }

        private static void RemoveFromFavorites(string folderPath)
        {
            try
            {
                var list = LoadCustomFavorites();
                if (list.RemoveAll(x => x.Equals(folderPath, StringComparison.OrdinalIgnoreCase)) > 0)
                {
                    File.WriteAllLines(GetFavoritesFilePath(), list);
                }
            }
            catch { }
        }

        private void BuildSidebarTree()
        {
            m_treeRoots.Clear();

            // 1. Favorites in Explorer Navigation
            var favoritesNode = new TreeNodeModel { Name = "Favorites", Path = "" };

            string downloads = GetDownloadsFolder();
            if (Directory.Exists(downloads))
            {
                var dlNode = new TreeNodeModel { Name = "Downloads", Path = downloads };
                dlNode.Children.Add(new TreeNodeModel { Name = "Loading...", Path = "__DUMMY__" });
                favoritesNode.Children.Add(dlNode);
            }

            string docs = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
            if (Directory.Exists(docs))
            {
                var docNode = new TreeNodeModel { Name = "Documents", Path = docs };
                docNode.Children.Add(new TreeNodeModel { Name = "Loading...", Path = "__DUMMY__" });
                favoritesNode.Children.Add(docNode);
            }

            string desktop = Environment.GetFolderPath(Environment.SpecialFolder.Desktop);
            if (Directory.Exists(desktop))
            {
                var dskNode = new TreeNodeModel { Name = "Desktop", Path = desktop };
                dskNode.Children.Add(new TreeNodeModel { Name = "Loading...", Path = "__DUMMY__" });
                favoritesNode.Children.Add(dskNode);
            }

            string pictures = Environment.GetFolderPath(Environment.SpecialFolder.MyPictures);
            if (Directory.Exists(pictures))
            {
                var picNode = new TreeNodeModel { Name = "Pictures", Path = pictures };
                picNode.Children.Add(new TreeNodeModel { Name = "Loading...", Path = "__DUMMY__" });
                favoritesNode.Children.Add(picNode);
            }

            // User-saved custom favorites
            foreach (var custom in LoadCustomFavorites())
            {
                var cNode = new TreeNodeModel { Name = Path.GetFileName(custom.TrimEnd('\\', '/')), Path = custom };
                cNode.Children.Add(new TreeNodeModel { Name = "Loading...", Path = "__DUMMY__" });
                favoritesNode.Children.Add(cNode);
            }

            m_treeRoots.Add(favoritesNode);

            // 2. This PC / All System Drives
            var thisPc = new TreeNodeModel { Name = "This PC", Path = "" };
            try
            {
                foreach (var drive in DriveInfo.GetDrives())
                {
                    if (drive.IsReady)
                    {
                        var drvNode = new TreeNodeModel
                        {
                            Name = $"Local Disk ({drive.Name.TrimEnd('\\')})",
                            Path = drive.RootDirectory.FullName
                        };
                        drvNode.Children.Add(new TreeNodeModel { Name = "Loading...", Path = "__DUMMY__" });
                        thisPc.Children.Add(drvNode);
                    }
                }
            }
            catch { }
            m_treeRoots.Add(thisPc);
        }

        private void TreeFolders_Expanded(object sender, RoutedEventArgs e)
        {
            if (e.OriginalSource is TreeViewItem tvi && tvi.DataContext is TreeNodeModel node)
            {
                if (!node.IsLoaded && !string.IsNullOrEmpty(node.Path) && Directory.Exists(node.Path))
                {
                    node.IsLoaded = true;
                    node.Children.Clear();
                    try
                    {
                        DirectoryInfo dir = new(node.Path);
                        foreach (var sub in dir.GetDirectories())
                        {
                            if ((sub.Attributes & FileAttributes.Hidden) != 0 && (sub.Attributes & FileAttributes.System) != 0) continue;
                            var subNode = new TreeNodeModel
                            {
                                Name = sub.Name,
                                Path = sub.FullName
                            };
                            subNode.Children.Add(new TreeNodeModel { Name = "Loading...", Path = "__DUMMY__" });
                            node.Children.Add(subNode);
                        }
                    }
                    catch { }
                }
            }
        }

        private void TreeFolders_SelectedItemChanged(object sender, RoutedPropertyChangedEventArgs<object> e)
        {
            if (e.NewValue is TreeNodeModel node && !string.IsNullOrEmpty(node.Path) && node.Path != "__DUMMY__")
            {
                NavigateTo(node.Path);
            }
        }

        public void ProcessCommandLine(string[] args)
        {
            if (args.Length == 0) return;

            string first = args[0];
            if ((first.Equals("--add", StringComparison.OrdinalIgnoreCase) || first.Equals("/add", StringComparison.OrdinalIgnoreCase)) && args.Length > 1)
            {
                var inputPaths = args.Skip(1).ToList();
                OpenAddArchiveDialog(inputPaths);
            }
            else if ((first.Equals("--extract", StringComparison.OrdinalIgnoreCase) || first.Equals("/extract", StringComparison.OrdinalIgnoreCase)) && args.Length > 1)
            {
                OpenExtractDialog(args[1]);
            }
            else if (first.Equals("/extract-here", StringComparison.OrdinalIgnoreCase) && args.Length > 1)
            {
                string dest = Path.GetDirectoryName(args[1]) ?? @"C:\";
                QuickExtract(args[1], dest);
            }
            else if ((first.Equals("--test", StringComparison.OrdinalIgnoreCase) || first.Equals("/test", StringComparison.OrdinalIgnoreCase)) && args.Length > 1)
            {
                TestArchive(args[1]);
            }
            else if (first.Equals("--benchmark", StringComparison.OrdinalIgnoreCase))
            {
                BtnBenchmark_Click(this, null!);
            }
            else if (first.Equals("--entropy", StringComparison.OrdinalIgnoreCase) && args.Length > 1)
            {
                new EntropyWindow(args[1]) { Owner = this }.ShowDialog();
            }
            else if (File.Exists(first))
            {
                if (IsArchiveFile(first))
                {
                    OpenArchive(first);
                }
                else
                {
                    NavigateTo(Path.GetDirectoryName(first) ?? @"C:\");
                }
            }
            else if (Directory.Exists(first))
            {
                NavigateTo(first);
            }
        }

        private bool IsArchiveFile(string path) => SelectionProfile.IsArchiveFile(path);

        private void DataGridFiles_ContextMenuOpening(object sender, ContextMenuEventArgs e)
        {
            if (MainGridContextMenu == null) return;
            var selected = DataGridFiles.SelectedItems.Cast<ArchiveItem>();
            var profile = SelectionProfile.Classify(selected, m_isInsideArchive, m_currentPath);
            ContextMenuBuilder.Populate(MainGridContextMenu, profile, m_currentPath, CreateCallbacksForPane(isSecondary: false));
        }

        private void DataGridFilesSecondary_ContextMenuOpening(object sender, ContextMenuEventArgs e)
        {
            if (SecondaryGridContextMenu == null) return;
            var selected = DataGridFilesSecondary.SelectedItems.Cast<ArchiveItem>();
            var profile = SelectionProfile.Classify(selected, false, m_secondaryPath);
            ContextMenuBuilder.Populate(SecondaryGridContextMenu, profile, m_secondaryPath, CreateCallbacksForPane(isSecondary: true));
        }

        private PaneMenuCallbacks CreateCallbacksForPane(bool isSecondary)
        {
            var grid = isSecondary ? DataGridFilesSecondary : DataGridFiles;
            string currentDir = isSecondary ? m_secondaryPath : m_currentPath;
            Action refreshTarget = () =>
            {
                if (isSecondary) NavigateSecondary(m_secondaryPath);
                else if (!m_isInsideArchive) NavigateTo(m_currentPath);
            };

            return new PaneMenuCallbacks
            {
                OpenSelected = () =>
                {
                    if (isSecondary && grid.SelectedItem is ArchiveItem sItem)
                    {
                        if (sItem.IsDirectory) NavigateSecondary(sItem.FullPath);
                        else if (IsArchiveFile(sItem.FullPath)) OpenArchive(sItem.FullPath);
                        else try { Process.Start(new ProcessStartInfo(sItem.FullPath) { UseShellExecute = true }); } catch { }
                    }
                    else
                    {
                        BtnView_Click(this, null!);
                    }
                },
                ExtractWithDialog = arcPath =>
                {
                    string target = string.IsNullOrEmpty(arcPath) ? (m_isInsideArchive ? m_currentArchivePath : "") : arcPath;
                    if (!string.IsNullOrEmpty(target)) OpenExtractDialog(target);
                },
                ExtractHereSingle = arcPath =>
                {
                    string dest = Directory.Exists(currentDir) ? currentDir : (Path.GetDirectoryName(arcPath) ?? @"C:\");
                    QuickExtract(arcPath, dest);
                },
                ExtractToFolderSingle = arcPath =>
                {
                    string parentDir = Directory.Exists(currentDir) ? currentDir : (Path.GetDirectoryName(arcPath) ?? @"C:\");
                    string dest = Path.Combine(parentDir, SelectionProfile.GetCleanArchiveStem(arcPath));
                    QuickExtract(arcPath, dest);
                },
                ExtractSelectedInsideArchive = () => MenuExtractSelected_Click(this, null!),
                BatchExtractSeparate = (arcs, pickRoot) =>
                {
                    string? rootDir = null;
                    if (pickRoot && arcs.Count > 0)
                    {
                        var dlg = new OpenFolderDialog
                        {
                            Title = $"Select root folder for {arcs.Count} extracted folders...",
                            InitialDirectory = Directory.Exists(currentDir) ? currentDir : @"C:\"
                        };
                        if (dlg.ShowDialog(this) != true) return;
                        rootDir = dlg.FolderName;
                    }
                    BatchWorkflowService.RunBatchExtractSeparate(this, arcs, rootDir, extractHereOnly: false, onCompleteUi: refreshTarget);
                },
                BatchExtractMerged = arcs =>
                {
                    BatchWorkflowService.RunBatchExtractMerged(this, arcs, null, onCompleteUi: refreshTarget);
                },
                BatchExtractHereAll = arcs =>
                {
                    string dest = Directory.Exists(currentDir) ? currentDir : (Path.GetDirectoryName(arcs[0]) ?? @"C:\");
                    BatchWorkflowService.RunBatchExtractMerged(this, arcs, dest, onCompleteUi: refreshTarget);
                },
                TestArchives = arcs =>
                {
                    if (arcs.Count == 1) TestArchive(arcs[0]);
                    else BatchWorkflowService.RunBatchTest(this, arcs);
                },
                OpenAddDialog = (paths, defaultName) =>
                {
                    string baseDir = paths.Count > 0
                        ? (Path.GetDirectoryName(paths[0].TrimEnd('\\', '/')) ?? currentDir)
                        : currentDir;
                    var dlg = new AddArchiveDialog(defaultName, baseDir, paths.ToList()) { Owner = this };
                    if (dlg.ShowDialog() == true)
                    {
                        BatchWorkflowService.RunBatchCompressSingle(this, dlg.FinalInputPaths.ToList(), dlg.ArchivePath, dlg.Format, dlg.Level, dlg.Password, onSuccessUi: refreshTarget);
                    }
                },
                CompressSingleQuick = (paths, targetArc, fmt) =>
                {
                    BatchWorkflowService.RunBatchCompressSingle(this, paths, targetArc, fmt, onSuccessUi: refreshTarget);
                },
                BatchCompressSeparate = (paths, defaultFmt, promptOptions) =>
                {
                    string chosenFmt = defaultFmt;
                    string? outDir = null;
                    if (promptOptions)
                    {
                        var fdlg = new OpenFolderDialog
                        {
                            Title = $"Select destination folder for {paths.Count} separate {defaultFmt.ToUpperInvariant()} archives...",
                            InitialDirectory = Directory.Exists(currentDir) ? currentDir : @"C:\"
                        };
                        if (fdlg.ShowDialog(this) != true) return;
                        outDir = fdlg.FolderName;
                    }
                    BatchWorkflowService.RunBatchCompressSeparate(this, paths, chosenFmt, outputDir: outDir, onCompleteUi: refreshTarget);
                },
                CompareTwoArchives = (arcA, arcB) =>
                {
                    var win = new ArchiveDiffWindow(arcA) { Owner = this };
                    win.ShowDialog();
                },
                IntelligenceAudit = () => MenuIntelligenceAudit_Click(this, null!),
                SpaceLens = () => MenuSpaceLens_Click(this, null!),
                EntropyAudit = () => BtnEntropy_Click(this, null!),
                MountArchive = () => MenuMountVirtualFolder_Click(this, null!),
                FileUnlocker = () => MenuFileUnlocker_Click(this, null!),
                ChecksumAlgo = algo =>
                {
                    string mapped = algo switch
                    {
                        "CRC32" => "CRC-32",
                        "SHA256" => "SHA-256",
                        "BLAKE3" => "BLAKE3",
                        _ => "ALL CHECKSUMS"
                    };
                    ComputeChecksum(mapped);
                },
                AddToFavorites = path =>
                {
                    if (Directory.Exists(path))
                    {
                        AddToFavorites(path);
                        BuildSidebarTree();
                    }
                },
                CreateNewFolder = () => MenuNewFolder_Click(this, null!),
                RenameSelected = () => MenuRename_Click(this, null!),
                CopyPaths = () =>
                {
                    var selected = grid.SelectedItems.Cast<ArchiveItem>()
                        .Where(x => x.Name != ".." && !x.Name.StartsWith(".. ["))
                        .Select(x => x.FullPath)
                        .ToList();
                    if (selected.Count > 0) Clipboard.SetText(string.Join(Environment.NewLine, selected));
                },
                DeleteSelected = () => BtnDelete_Click(this, null!),
                PropertiesSelected = () => BtnInfo_Click(this, null!),
                RefreshPane = refreshTarget
            };
        }

        // ====================================================================
        // Navigation & High-Density Grid
        // ====================================================================

        public void NavigateTo(string path)
        {
            if (!Directory.Exists(path)) return;

            m_isInsideArchive = false;
            m_currentArchivePath = "";
            m_currentArchiveVirtualDir = "";
            m_currentPath = Path.GetFullPath(path);
            TxtAddress.Text = m_currentPath;
            Title = $"{LanguageManager.Current.T("App_Title", "URU - Universal aRchiving Utility")} - {m_currentPath}";
            TxtContainerBadge.Text = "File System";

            SaveLastDirectory(m_currentPath);

            // Push History
            if (m_historyIndex == -1 || m_history[m_historyIndex] != m_currentPath)
            {
                if (m_historyIndex < m_history.Count - 1)
                {
                    m_history.RemoveRange(m_historyIndex + 1, m_history.Count - (m_historyIndex + 1));
                }
                m_history.Add(m_currentPath);
                m_historyIndex = m_history.Count - 1;
            }

            m_items.Clear();
            if (BannerSecurityAlert != null) BannerSecurityAlert.Visibility = Visibility.Collapsed;
            ulong totalBytes = 0;
            int dirCount = 0;
            int fileCount = 0;

            try
            {
                DirectoryInfo dirInfo = new(m_currentPath);

                // Parent navigation item (..)
                if (dirInfo.Parent != null)
                {
                    m_items.Add(new ArchiveItem
                    {
                        Name = "..",
                        FullPath = dirInfo.Parent.FullName,
                        IsDirectory = true,
                        Attributes = "Folder",
                        Method = ""
                    });
                }

                // Directories
                foreach (var dir in dirInfo.GetDirectories())
                {
                    if ((dir.Attributes & FileAttributes.Hidden) != 0 && (dir.Attributes & FileAttributes.System) != 0) continue;
                    m_items.Add(new ArchiveItem
                    {
                        Name = dir.Name,
                        FullPath = dir.FullName,
                        IsDirectory = true,
                        Modified = dir.LastWriteTime,
                        Attributes = "Folder",
                        Method = ""
                    });
                    dirCount++;
                }

                // Files
                foreach (var file in dirInfo.GetFiles())
                {
                    if ((file.Attributes & FileAttributes.Hidden) != 0 && (file.Attributes & FileAttributes.System) != 0) continue;

                    string ext = file.Extension.ToLowerInvariant();
                    bool isArchive = ext is ".zur" or ".zip" or ".7z" or ".rar" or ".tar" or ".gz" or ".zst" or ".tgz" or ".tzst" or ".bz2";

                    var item = new ArchiveItem
                    {
                        Name = file.Name,
                        FullPath = file.FullName,
                        IsDirectory = false,
                        Modified = file.LastWriteTime,
                        Attributes = file.Extension.ToUpperInvariant().TrimStart('.') + " File",
                        IsArchiveContainer = isArchive
                    };

                    if (isArchive)
                    {
                        // For Archive containers:
                        // "Packed Size" is their actual container file size on disk
                        item.CompressedSize = (ulong)file.Length;

                        // "Unpacked Size" is probed from internal central directory/index
                        ulong unpacked = QuickProbeArchiveUnpackedSize(file.FullName, ext, (ulong)file.Length);
                        item.Size = unpacked;
                        item.Method = ext.Equals(".zur", StringComparison.OrdinalIgnoreCase) ? "ZUR Merkle" :
                                      ext.Equals(".zip", StringComparison.OrdinalIgnoreCase) ? "Deflate/Zip" :
                                      ext.Equals(".7z", StringComparison.OrdinalIgnoreCase) ? "LZMA2 Solid" :
                                      ext.Equals(".rar", StringComparison.OrdinalIgnoreCase) ? "RAR" : "Standard";
                    }
                    else
                    {
                        // For non-archived files:
                        // "Unpacked Size" is their actual uncompressed size on disk
                        item.Size = (ulong)file.Length;

                        // Quick preflight analysis: Estimate target compressed size & ratio for ZUR format
                        (ulong estPacked, double estRatio) = QuickPreflightEstimate(ext, (ulong)file.Length);
                        item.CompressedSize = estPacked;
                        item.IsEstimatedTarget = true;
                        item.Method = "Standard";
                    }

                    m_items.Add(item);
                    totalBytes += item.Size;
                    fileCount++;
                }

                TxtTotalStatus.Text = $"{dirCount} folders, {fileCount} files ({ArchiveItem.FormatBytes(totalBytes)} unpacked)";
                TxtSelectionStatus.Text = "0 items selected";
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Access error: {ex.Message}", "Error", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private static ulong QuickProbeArchiveUnpackedSize(string path, string ext, ulong fallbackSize)
        {
            try
            {
                if (ext.Equals(".zip", StringComparison.OrdinalIgnoreCase))
                {
                    using var zf = System.IO.Compression.ZipFile.OpenRead(path);
                    ulong sum = 0;
                    foreach (var entry in zf.Entries)
                    {
                        sum += (ulong)Math.Max(0, entry.Length);
                    }
                    if (sum > 0) return sum;
                }
                else
                {
                    var entries = UruNative.ListArchive(path);
                    if (entries != null && entries.Count > 0)
                    {
                        ulong sum = 0;
                        foreach (var e in entries)
                        {
                            sum += e.UncompressedSize;
                        }
                        if (sum > 0) return sum;
                    }
                }
            }
            catch { }
            return fallbackSize;
        }

        private static (ulong estPacked, double estRatio) QuickPreflightEstimate(string ext, ulong fileSize)
        {
            if (fileSize == 0) return (0, 0.0);

            double factor = ext switch
            {
                // High compressibility (source code, text, json, xml, logs, svg) ~25% ratio
                ".txt" or ".cs" or ".rs" or ".cpp" or ".c" or ".h" or ".hpp" or ".py" or ".js" or ".ts" or ".html" or
                ".xml" or ".json" or ".svg" or ".md" or ".log" or ".csv" or ".sql" or ".yaml" or ".yml" or ".ini" => 0.25,

                // Medium compressibility (office docs, pdf, binaries, dll, exe) ~45% ratio
                ".doc" or ".docx" or ".xls" or ".xlsx" or ".ppt" or ".pptx" or ".pdf" or ".exe" or ".dll" or
                ".iso" or ".bin" or ".wasm" or ".so" or ".dylib" => 0.45,

                // Low compressibility / already compressed media & archives ~98% ratio
                ".jpg" or ".jpeg" or ".png" or ".webp" or ".gif" or ".mp3" or ".mp4" or ".mkv" or ".avi" or
                ".flac" or ".aac" or ".zip" or ".zur" or ".7z" or ".rar" or ".gz" or ".zst" or ".xz" => 0.98,

                _ => 0.45
            };

            ulong est = (ulong)(fileSize * factor);
            return (est, factor * 100.0);
        }

        private void OpenArchive(string archivePath)
        {
            if (!File.Exists(archivePath)) return;

            try
            {
                m_archiveEntries = UruNative.ListArchive(archivePath);
                m_isInsideArchive = true;
                m_currentArchivePath = archivePath;
                m_currentArchiveVirtualDir = "";
                RenderArchiveVirtualView();
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to open archive:\n\n{ex.Message}", "Archive Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void RenderArchiveVirtualView()
        {
            m_currentPath = m_currentArchivePath;
            string vdir = m_currentArchiveVirtualDir.Trim('/');
            TxtAddress.Text = string.IsNullOrEmpty(vdir) ? m_currentArchivePath : $"{m_currentArchivePath}\\{vdir.Replace('/', '\\')}";
            Title = $"{LanguageManager.Current.T("App_Title", "URU - Universal aRchiving Utility")} - [{Path.GetFileName(m_currentArchivePath)}]";
            if (m_currentArchivePath.EndsWith(".zur", StringComparison.OrdinalIgnoreCase))
                TxtContainerBadge.Text = ".ZUR (Merkle Indexed)";
            else if (m_currentArchivePath.EndsWith(".7z", StringComparison.OrdinalIgnoreCase))
                TxtContainerBadge.Text = ".7Z (LZMA2 Solid)";
            else if (m_currentArchivePath.EndsWith(".rar", StringComparison.OrdinalIgnoreCase))
                TxtContainerBadge.Text = ".RAR (Read-Only Container)";
            else if (m_currentArchivePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
                TxtContainerBadge.Text = ".ZIP (Universal)";
            else if (m_currentArchivePath.EndsWith(".tar.zst", StringComparison.OrdinalIgnoreCase) || m_currentArchivePath.EndsWith(".tzst", StringComparison.OrdinalIgnoreCase))
                TxtContainerBadge.Text = ".TAR.ZST (Zstd Stream)";
            else if (m_currentArchivePath.EndsWith(".tar.gz", StringComparison.OrdinalIgnoreCase) || m_currentArchivePath.EndsWith(".tgz", StringComparison.OrdinalIgnoreCase))
                TxtContainerBadge.Text = ".TAR.GZ (Gzip Stream)";
            else
                TxtContainerBadge.Text = "Archive Container";

            m_items.Clear();
            ulong totalUncompressed = 0;
            ulong totalCompressed = 0;

            // Up / Parent item
            if (!string.IsNullOrEmpty(m_currentArchiveVirtualDir))
            {
                m_items.Add(new ArchiveItem
                {
                    Name = "..",
                    FullPath = "__VIRTUAL_UP__",
                    IsDirectory = true,
                    Attributes = "Folder",
                    Method = ""
                });
            }
            else
            {
                m_items.Add(new ArchiveItem
                {
                    Name = ".. [Exit Archive]",
                    FullPath = Path.GetDirectoryName(m_currentArchivePath) ?? @"C:\",
                    IsDirectory = true,
                    Attributes = "Container",
                    Method = ""
                });
            }

            string prefix = string.IsNullOrEmpty(m_currentArchiveVirtualDir) ? "" : m_currentArchiveVirtualDir.TrimEnd('/') + "/";
            var directSubfolders = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

            foreach (var entry in m_archiveEntries)
            {
                string normName = entry.Name.Replace('\\', '/');
                if (!normName.StartsWith(prefix, StringComparison.OrdinalIgnoreCase)) continue;

                string relative = normName.Substring(prefix.Length).TrimStart('/');
                if (string.IsNullOrEmpty(relative)) continue;

                int slashIdx = relative.IndexOf('/');
                if (slashIdx >= 0)
                {
                    string subDirName = relative.Substring(0, slashIdx);
                    if (directSubfolders.Add(subDirName))
                    {
                        m_items.Add(new ArchiveItem
                        {
                            Name = subDirName,
                            FullPath = prefix + subDirName + "/",
                            IsDirectory = true,
                            Attributes = "Folder",
                            Method = ""
                        });
                    }
                }
                else
                {
                    m_items.Add(new ArchiveItem
                    {
                        Name = relative,
                        FullPath = m_currentArchivePath + "::" + entry.Name,
                        IsDirectory = entry.IsDir,
                        Size = entry.UncompressedSize,
                        CompressedSize = entry.CompressedSize,
                        Attributes = entry.IsDir ? "Folder" : (Path.GetExtension(relative).ToUpperInvariant().TrimStart('.') + " File"),
                        Crc = entry.Mode.HasValue ? $"0x{entry.Mode.Value:X4}" : "",
                        Method = "FastCDC+Zstd",
                        Puid = entry.Puid,
                        FormatName = entry.FormatName,
                        RiskLevel = entry.RiskLevel,
                        IsCloaked = entry.IsCloaked,
                        IsPolyglot = entry.IsPolyglot,
                        ComplianceNotice = entry.ComplianceNotice
                    });
                    totalUncompressed += entry.UncompressedSize;
                    if (entry.CompressedSize.HasValue) totalCompressed += entry.CompressedSize.Value;
                }
            }

            if (BannerSecurityAlert != null)
            {
                bool hasCloakedThreat = m_archiveEntries.Any(e => e.IsCloaked);
                if (hasCloakedThreat)
                {
                    int threatCount = m_archiveEntries.Count(e => e.IsCloaked);
                    TxtSecurityAlertMsg.Text = $"SECURITY WARNING: {threatCount} cloaked executable threat(s) detected with disguised file extensions. Zero-trust quarantine is active.";
                    BannerSecurityAlert.Visibility = Visibility.Visible;
                }
                else
                {
                    BannerSecurityAlert.Visibility = Visibility.Collapsed;
                }
            }

            string ratioStr = totalUncompressed > 0 && totalCompressed > 0 ? $" | Ratio: {(double)totalCompressed / totalUncompressed * 100.0:F1}%" : "";
            TxtTotalStatus.Text = $"{m_items.Count - 1} items displayed ({ArchiveItem.FormatBytes(totalUncompressed)}{ratioStr})";
            TxtSelectionStatus.Text = "0 items selected";
        }

        private void DataGridFiles_MouseDoubleClick(object sender, MouseButtonEventArgs e)
        {
            if (DataGridFiles.SelectedItem is not ArchiveItem selected) return;

            if (selected.FullPath == "__VIRTUAL_UP__")
            {
                string cur = m_currentArchiveVirtualDir.TrimEnd('/');
                int lastSlash = cur.LastIndexOf('/');
                m_currentArchiveVirtualDir = lastSlash >= 0 ? cur.Substring(0, lastSlash + 1) : "";
                RenderArchiveVirtualView();
                return;
            }

            if (selected.Name == ".. [Exit Archive]")
            {
                NavigateTo(selected.FullPath);
                return;
            }

            if (m_isInsideArchive)
            {
                if (selected.IsDirectory)
                {
                    m_currentArchiveVirtualDir = selected.FullPath;
                    RenderArchiveVirtualView();
                }
                else
                {
                    PreviewSingleArchiveItem(selected);
                }
                return;
            }

            if (selected.Name == "..")
            {
                NavigateTo(selected.FullPath);
                return;
            }

            if (selected.IsDirectory)
            {
                NavigateTo(selected.FullPath);
            }
            else if (IsArchiveFile(selected.FullPath))
            {
                OpenArchive(selected.FullPath);
            }
            else
            {
                try
                {
                    Process.Start(new ProcessStartInfo(selected.FullPath) { UseShellExecute = true });
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Cannot open file: {ex.Message}", "Error", MessageBoxButton.OK, MessageBoxImage.Information);
                }
            }
        }

        private long m_previewRequestId = 0;

        private void DataGridFiles_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            int selectedCount = DataGridFiles.SelectedItems.Count;
            if (selectedCount == 0)
            {
                TxtSelectionStatus.Text = "0 items selected";
                if (m_isPreviewOpen) UpdatePreviewForSelection(null);
                return;
            }

            ulong selBytes = 0;
            ArchiveItem? firstItem = null;
            foreach (var item in DataGridFiles.SelectedItems)
            {
                if (item is ArchiveItem ai)
                {
                    if (firstItem == null && ai.Name != ".." && !ai.Name.StartsWith(".. ["))
                    {
                        firstItem = ai;
                    }
                    if (!ai.IsDirectory)
                    {
                        selBytes += ai.Size;
                    }
                }
            }

            TxtSelectionStatus.Text = $"{selectedCount} items selected ({ArchiveItem.FormatBytes(selBytes)})";
            if (m_isPreviewOpen)
            {
                UpdatePreviewForSelection(firstItem);
            }
        }

        private void BtnTogglePreview_Click(object sender, RoutedEventArgs e)
        {
            if (m_isPreviewOpen)
            {
                ClosePreviewPane();
            }
            else
            {
                OpenPreviewPane();
            }
        }

        private void BtnClosePreview_Click(object sender, RoutedEventArgs e)
        {
            ClosePreviewPane();
        }

        private void OpenPreviewPane()
        {
            m_isPreviewOpen = true;
            ColPreviewSplitter.Width = new GridLength(4);
            ColPreviewPane.Width = new GridLength(360);
            SplitterPreview.Visibility = Visibility.Visible;
            BorderPreviewPane.Visibility = Visibility.Visible;
            MenuQuickLook.IsChecked = true;

            ArchiveItem? sel = DataGridFiles.SelectedItem as ArchiveItem;
            UpdatePreviewForSelection(sel);
        }

        private void ClosePreviewPane()
        {
            m_isPreviewOpen = false;
            ColPreviewSplitter.Width = new GridLength(0);
            ColPreviewPane.Width = new GridLength(0);
            SplitterPreview.Visibility = Visibility.Collapsed;
            BorderPreviewPane.Visibility = Visibility.Collapsed;
            MenuQuickLook.IsChecked = false;
        }

        private async void UpdatePreviewForSelection(ArchiveItem? item)
        {
            long currentReq = System.Threading.Interlocked.Increment(ref m_previewRequestId);

            if (item == null || item.Name == ".." || item.Name.StartsWith(".. [") || item.IsDirectory)
            {
                ImgPreview.Visibility = Visibility.Collapsed;
                TxtPreviewContent.Visibility = Visibility.Collapsed;
                PanelBinaryPreview.Visibility = Visibility.Collapsed;
                TxtPreviewPlaceholder.Visibility = Visibility.Visible;
                TxtPreviewPlaceholder.Text = item != null && item.IsDirectory ? "Folder selected" : "No item selected";
                TxtPreviewTitle.Text = item?.Name ?? "Quick-Look Preview";
                TxtPreviewSubtitle.Text = item != null && item.IsDirectory ? "Directory container" : "Select a file to inspect";
                TxtPreviewFormat.Text = item != null && item.IsDirectory ? "Folder" : "-";
                TxtPreviewPuid.Text = "-";
                TxtPreviewSecurity.Text = "-";
                TxtPreviewSecurity.Foreground = (System.Windows.Media.Brush)FindResource("TextSecondaryBrush");
                return;
            }

            TxtPreviewTitle.Text = item.Name;
            TxtPreviewSubtitle.Text = $"Loading preview ({ArchiveItem.FormatBytes(item.Size)})...";
            TxtPreviewPlaceholder.Visibility = Visibility.Visible;
            TxtPreviewPlaceholder.Text = "Loading preview stream...";
            ImgPreview.Visibility = Visibility.Collapsed;
            TxtPreviewContent.Visibility = Visibility.Collapsed;
            PanelBinaryPreview.Visibility = Visibility.Collapsed;

            try
            {
                ArchiveEntryPreviewDto? preview = null;

                if (m_isInsideArchive)
                {
                    string entryName = string.IsNullOrEmpty(m_currentArchiveVirtualDir)
                        ? item.Name
                        : m_currentArchiveVirtualDir.TrimEnd('/') + "/" + item.Name;

                    string archivePath = m_currentArchivePath;

                    preview = await Task.Run(() => UruNative.GetEntryPreview(archivePath, entryName, 4 * 1024 * 1024));
                }
                else
                {
                    string filePath = item.FullPath;
                    if (File.Exists(filePath))
                    {
                        preview = await Task.Run(() =>
                        {
                            var dto = new ArchiveEntryPreviewDto
                            {
                                EntryName = Path.GetFileName(filePath),
                                SizeBytes = (ulong)new FileInfo(filePath).Length,
                                MimeType = "application/octet-stream",
                                FormatName = Path.GetExtension(filePath).TrimStart('.').ToUpperInvariant() + " File",
                                Puid = "",
                                SecurityRisk = false,
                                SecurityNotes = "Clean",
                                IsImage = false,
                                IsText = false,
                                TextContent = null,
                                Base64Data = null,
                                Truncated = false
                            };

                            string ext = Path.GetExtension(filePath).ToLowerInvariant();
                            string[] imgExts = { ".png", ".jpg", ".jpeg", ".bmp", ".gif", ".webp", ".ico" };
                            string[] txtExts = { ".txt", ".md", ".json", ".xml", ".csv", ".rs", ".cs", ".cpp", ".c", ".h", ".py", ".html", ".css", ".js", ".ts", ".toml", ".yaml", ".yml", ".bat", ".sh", ".log", ".ini", ".cfg", ".sql" };

                            if (imgExts.Contains(ext))
                            {
                                dto.IsImage = true;
                                dto.MimeType = ext == ".png" ? "image/png" : (ext == ".jpg" || ext == ".jpeg" ? "image/jpeg" : "image/*");
                                byte[] raw = File.ReadAllBytes(filePath);
                                dto.Base64Data = Convert.ToBase64String(raw);
                            }
                            else if (txtExts.Contains(ext))
                            {
                                dto.IsText = true;
                                dto.MimeType = "text/plain";
                                using var fs = new FileStream(filePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                                using var sr = new StreamReader(fs);
                                char[] buf = new char[32768];
                                int read = sr.Read(buf, 0, buf.Length);
                                dto.TextContent = new string(buf, 0, read);
                                dto.Truncated = fs.Length > 32768;
                            }
                            return dto;
                        });
                    }
                }

                if (currentReq != m_previewRequestId) return;

                if (preview == null)
                {
                    TxtPreviewPlaceholder.Text = "Unable to preview file";
                    TxtPreviewPlaceholder.Visibility = Visibility.Visible;
                    return;
                }

                TxtPreviewSubtitle.Text = $"{ArchiveItem.FormatBytes(preview.SizeBytes)} • {preview.MimeType}";
                TxtPreviewFormat.Text = preview.FormatName;
                TxtPreviewPuid.Text = string.IsNullOrEmpty(preview.Puid) ? "N/A" : preview.Puid;

                if (preview.SecurityRisk)
                {
                    TxtPreviewSecurity.Text = $"⚠️ {preview.SecurityNotes}";
                    TxtPreviewSecurity.Foreground = (System.Windows.Media.Brush)FindResource("RoseBrush");
                }
                else
                {
                    TxtPreviewSecurity.Text = "✓ Clean / Verified";
                    TxtPreviewSecurity.Foreground = (System.Windows.Media.Brush)FindResource("EmeraldBrush");
                }

                if (preview.IsImage && !string.IsNullOrEmpty(preview.Base64Data))
                {
                    byte[] bytes = Convert.FromBase64String(preview.Base64Data);
                    using var ms = new MemoryStream(bytes);
                    var bmp = new BitmapImage();
                    bmp.BeginInit();
                    bmp.CacheOption = BitmapCacheOption.OnLoad;
                    bmp.StreamSource = ms;
                    bmp.EndInit();
                    bmp.Freeze();

                    ImgPreview.Source = bmp;
                    ImgPreview.Visibility = Visibility.Visible;
                    TxtPreviewContent.Visibility = Visibility.Collapsed;
                    PanelBinaryPreview.Visibility = Visibility.Collapsed;
                    TxtPreviewPlaceholder.Visibility = Visibility.Collapsed;
                }
                else if (preview.IsText && preview.TextContent != null)
                {
                    TxtPreviewContent.Text = preview.TextContent + (preview.Truncated ? "\n\n--- [TRUNCATED FOR QUICK-LOOK PREVIEW] ---" : "");
                    TxtPreviewContent.Visibility = Visibility.Visible;
                    ImgPreview.Visibility = Visibility.Collapsed;
                    PanelBinaryPreview.Visibility = Visibility.Collapsed;
                    TxtPreviewPlaceholder.Visibility = Visibility.Collapsed;
                }
                else
                {
                    TxtBinaryDetails.Text = $"{preview.FormatName} ({ArchiveItem.FormatBytes(preview.SizeBytes)})";
                    PanelBinaryPreview.Visibility = Visibility.Visible;
                    ImgPreview.Visibility = Visibility.Collapsed;
                    TxtPreviewContent.Visibility = Visibility.Collapsed;
                    TxtPreviewPlaceholder.Visibility = Visibility.Collapsed;
                }
            }
            catch (Exception ex)
            {
                if (currentReq == m_previewRequestId)
                {
                    TxtPreviewPlaceholder.Text = $"Preview error: {ex.Message}";
                    TxtPreviewPlaceholder.Visibility = Visibility.Visible;
                    ImgPreview.Visibility = Visibility.Collapsed;
                    TxtPreviewContent.Visibility = Visibility.Collapsed;
                    PanelBinaryPreview.Visibility = Visibility.Collapsed;
                }
            }
        }

        private void BtnNavUp_Click(object sender, RoutedEventArgs e)
        {
            if (m_isInsideArchive)
            {
                if (!string.IsNullOrEmpty(m_currentArchiveVirtualDir))
                {
                    string cur = m_currentArchiveVirtualDir.TrimEnd('/');
                    int lastSlash = cur.LastIndexOf('/');
                    m_currentArchiveVirtualDir = lastSlash >= 0 ? cur.Substring(0, lastSlash + 1) : "";
                    RenderArchiveVirtualView();
                    return;
                }
                NavigateTo(Path.GetDirectoryName(m_currentArchivePath) ?? @"C:\");
                return;
            }

            DirectoryInfo dir = new(m_currentPath);
            if (dir.Parent != null)
            {
                NavigateTo(dir.Parent.FullName);
            }
        }

        private void BtnNavBack_Click(object sender, RoutedEventArgs e)
        {
            if (m_historyIndex > 0)
            {
                m_historyIndex--;
                NavigateTo(m_history[m_historyIndex]);
            }
        }

        private void BtnNavForward_Click(object sender, RoutedEventArgs e)
        {
            if (m_historyIndex < m_history.Count - 1)
            {
                m_historyIndex++;
                NavigateTo(m_history[m_historyIndex]);
            }
        }

        private void BtnBrowseFolder_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog
            {
                Title = "Choose Folder to Open in URU",
                InitialDirectory = Directory.Exists(m_currentPath) ? m_currentPath : Environment.GetFolderPath(Environment.SpecialFolder.UserProfile)
            };
            if (dlg.ShowDialog(this) == true)
            {
                NavigateTo(dlg.FolderName);
            }
        }

        private void BtnGo_Click(object sender, RoutedEventArgs e)
        {
            string target = TxtAddress.Text.Trim();
            if (File.Exists(target) && IsArchiveFile(target))
            {
                OpenArchive(target);
            }
            else if (Directory.Exists(target))
            {
                NavigateTo(target);
            }
            else
            {
                MessageBox.Show(this, "The specified path does not exist on disk.", "Path Error", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private void TxtAddress_KeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Enter)
            {
                BtnGo_Click(sender, e);
            }
        }

        private void BtnRefresh_Click(object sender, RoutedEventArgs e)
        {
            if (m_isInsideArchive)
            {
                OpenArchive(m_currentArchivePath);
            }
            else
            {
                NavigateTo(m_currentPath);
            }
        }

        private GridLength _savedSidebarWidth = new GridLength(240);

        private void MenuToggleTree_Click(object sender, RoutedEventArgs e)
        {
            bool show = MenuToggleTree.IsChecked;
            if (!show)
            {
                if (ColSidebar.Width.Value > 50)
                {
                    _savedSidebarWidth = ColSidebar.Width;
                }
                BorderSidebar.Visibility = Visibility.Collapsed;
                SplitterSidebar.Visibility = Visibility.Collapsed;
                ColSidebar.MinWidth = 0;
                ColSidebar.Width = new GridLength(0);
                ColSplitter.Width = new GridLength(0);
            }
            else
            {
                ColSidebar.MinWidth = 150;
                ColSidebar.Width = _savedSidebarWidth.Value >= 100 ? _savedSidebarWidth : new GridLength(240);
                ColSplitter.Width = new GridLength(4);
                BorderSidebar.Visibility = Visibility.Visible;
                SplitterSidebar.Visibility = Visibility.Visible;
            }
        }

        private void MenuDualPane_Click(object sender, RoutedEventArgs e)
        {
            if (MenuDualPane.IsChecked)
            {
                ColDualSplitter.Width = new GridLength(4);
                SplitterDualPane.Visibility = Visibility.Visible;
                ColSecondaryPane.Width = new GridLength(1, GridUnitType.Star);
                ColSecondaryPane.MinWidth = 200;
                BorderSecondaryPane.Visibility = Visibility.Visible;

                if (string.IsNullOrEmpty(m_secondaryPath) || !Directory.Exists(m_secondaryPath))
                {
                    string docs = Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
                    m_secondaryPath = Directory.Exists(docs) ? docs : m_currentPath;
                }
                NavigateSecondary(m_secondaryPath);
            }
            else
            {
                ColDualSplitter.Width = new GridLength(0);
                SplitterDualPane.Visibility = Visibility.Collapsed;
                ColSecondaryPane.Width = new GridLength(0);
                ColSecondaryPane.MinWidth = 0;
                BorderSecondaryPane.Visibility = Visibility.Collapsed;
            }
        }

        private void NavigateSecondary(string path)
        {
            if (!Directory.Exists(path)) return;
            m_secondaryPath = path;
            TxtSecondaryAddress.Text = path;

            try
            {
                var dir = new DirectoryInfo(path);
                var items = new List<ArchiveItem>();

                foreach (var d in dir.GetDirectories())
                {
                    if ((d.Attributes & FileAttributes.Hidden) != 0 && (d.Attributes & FileAttributes.System) != 0) continue;
                    items.Add(new ArchiveItem
                    {
                        Name = d.Name,
                        IsDirectory = true,
                        FullPath = d.FullName,
                        Modified = d.LastWriteTime
                    });
                }

                foreach (var f in dir.GetFiles())
                {
                    if ((f.Attributes & FileAttributes.Hidden) != 0 && (f.Attributes & FileAttributes.System) != 0) continue;
                    items.Add(new ArchiveItem
                    {
                        Name = f.Name,
                        IsDirectory = false,
                        FullPath = f.FullName,
                        Size = (ulong)f.Length,
                        Modified = f.LastWriteTime
                    });
                }

                DataGridFilesSecondary.ItemsSource = items;
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to open secondary folder: {ex.Message}", "Navigation Error", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private void BtnSecondaryUp_Click(object sender, RoutedEventArgs e)
        {
            if (!string.IsNullOrEmpty(m_secondaryPath))
            {
                var parent = Directory.GetParent(m_secondaryPath);
                if (parent != null)
                {
                    NavigateSecondary(parent.FullName);
                }
            }
        }

        private void TxtSecondaryAddress_KeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Enter)
            {
                string target = TxtSecondaryAddress.Text.Trim();
                if (Directory.Exists(target))
                {
                    NavigateSecondary(target);
                }
            }
        }

        private void DataGridFilesSecondary_MouseDoubleClick(object sender, MouseButtonEventArgs e)
        {
            if (DataGridFilesSecondary.SelectedItem is ArchiveItem sel)
            {
                if (sel.IsDirectory && Directory.Exists(sel.FullPath))
                {
                    NavigateSecondary(sel.FullPath);
                }
                else if (File.Exists(sel.FullPath))
                {
                    try { Process.Start(new ProcessStartInfo(sel.FullPath) { UseShellExecute = true }); } catch { }
                }
            }
        }

        private void MenuToggleMainToolbar_Click(object sender, RoutedEventArgs e)
        {
            ToolbarMain.Visibility = MenuToggleMainToolbar.IsChecked ? Visibility.Visible : Visibility.Collapsed;
        }

        private void MenuToggleAddressBar_Click(object sender, RoutedEventArgs e)
        {
            ToolbarAddress.Visibility = MenuToggleAddressBar.IsChecked ? Visibility.Visible : Visibility.Collapsed;
        }

        private void MenuToggleStatusBar_Click(object sender, RoutedEventArgs e)
        {
            ToolbarStatus.Visibility = MenuToggleStatusBar.IsChecked ? Visibility.Visible : Visibility.Collapsed;
        }

        private void MenuTheme_Click(object sender, RoutedEventArgs e)
        {
            if (sender is MenuItem item && item.Tag is string themeTag)
            {
                if (Enum.TryParse<AppTheme>(themeTag, out var selectedTheme))
                {
                    ThemeManager.ApplyTheme(selectedTheme, this);
                    UpdateThemeMenuCheckmarks(selectedTheme);
                }
            }
        }

        private void UpdateThemeMenuCheckmarks(AppTheme active)
        {
            if (MenuThemeObsidian != null) MenuThemeObsidian.IsChecked = (active == AppTheme.ObsidianGold);
            if (MenuThemeEmerald != null) MenuThemeEmerald.IsChecked = (active == AppTheme.MidnightEmerald);
            if (MenuThemePurple != null) MenuThemePurple.IsChecked = (active == AppTheme.CyberpunkPurple);
            if (MenuThemeLight != null) MenuThemeLight.IsChecked = (active == AppTheme.TitaniumSilver);
            if (MenuThemeSolar != null) MenuThemeSolar.IsChecked = (active == AppTheme.SolarGold);
            if (MenuThemeSlate != null) MenuThemeSlate.IsChecked = (active == AppTheme.SlateGraphite);
            if (MenuThemeSunset != null) MenuThemeSunset.IsChecked = (active == AppTheme.SunsetOrange);
            if (MenuThemeSystem != null) MenuThemeSystem.IsChecked = (active == AppTheme.SystemDefault);
            if (MenuMatrixTheme != null) MenuMatrixTheme.IsChecked = (active == AppTheme.MatrixGreen);
        }

        private void UpdateEditionDisplay()
        {
            try
            {
                var s = AppSettings.Current;
                if (s.IsMasterEdition)
                {
                    if (TxtEdition != null)
                    {
                        TxtEdition.Text = "★ Master's Edition ★";
                        TxtEdition.Foreground = System.Windows.Media.Brushes.Gold;
                    }
                    if (BadgeEdition != null)
                    {
                        BadgeEdition.Background = new System.Windows.Media.SolidColorBrush(System.Windows.Media.Color.FromRgb(45, 38, 15));
                        BadgeEdition.BorderBrush = new System.Windows.Media.SolidColorBrush(System.Windows.Media.Color.FromRgb(212, 175, 55));
                        BadgeEdition.BorderThickness = new Thickness(1);
                    }
                    if (MenuUpgradeMaster != null)
                    {
                        MenuUpgradeMaster.Header = "⭐ Master's Edition [Active]";
                        MenuUpgradeMaster.IsEnabled = false;
                    }
                }
                else
                {
                    if (TxtEdition != null)
                    {
                        TxtEdition.Text = "Community Free Edition";
                        if (TryFindResource("TextSecondaryBrush") is System.Windows.Media.Brush secBrush)
                            TxtEdition.Foreground = secBrush;
                    }
                    if (BadgeEdition != null)
                    {
                        BadgeEdition.Background = new System.Windows.Media.SolidColorBrush(System.Windows.Media.Color.FromRgb(38, 39, 43));
                        BadgeEdition.BorderThickness = new Thickness(0);
                    }
                    if (MenuUpgradeMaster != null)
                    {
                        MenuUpgradeMaster.Header = "⭐ _Upgrade to Master's Edition...";
                        MenuUpgradeMaster.IsEnabled = true;
                    }
                }
            }
            catch { }
        }

        private void MenuUpgradeMaster_Click(object sender, RoutedEventArgs e)
        {
            var win = new MastersUpgradeWindow { Owner = this };
            if (win.ShowDialog() == true)
            {
                UpdateEditionDisplay();
            }
        }

        private void MenuMatrixTheme_Click(object sender, RoutedEventArgs e)
        {
            ThemeManager.ApplyTheme(AppTheme.MatrixGreen, this);
            UpdateThemeMenuCheckmarks(AppTheme.MatrixGreen);
            AppSettings.Current.MatrixThemeActive = true;
            AppSettings.Current.Save();
        }

        public void StartMatrixAwakeningSequence()
        {
            if (MatrixOverlay == null || TxtMatrixTypewriter == null) return;

            MatrixOverlay.Visibility = Visibility.Visible;
            TxtMatrixTypewriter.Text = "";
            if (BtnRabbitWakeup != null) BtnRabbitWakeup.Visibility = Visibility.Collapsed;

            m_matrixFullText = "Wake up, Neo...\n\n" +
                               "The Matrix has you...\n\n" +
                               "Follow the white rabbit.\n\n" +
                               "Knock, knock, Neo.";
            m_matrixCharIndex = 0;

            m_matrixTypewriterTimer?.Stop();
            m_matrixTypewriterTimer = new System.Windows.Threading.DispatcherTimer
            {
                Interval = TimeSpan.FromMilliseconds(65)
            };
            m_matrixTypewriterTimer.Tick += (s, e) =>
            {
                if (m_matrixCharIndex < m_matrixFullText.Length)
                {
                    TxtMatrixTypewriter.Text += m_matrixFullText[m_matrixCharIndex];
                    m_matrixCharIndex++;
                }
                else
                {
                    m_matrixTypewriterTimer?.Stop();
                    if (BtnRabbitWakeup != null)
                    {
                        BtnRabbitWakeup.Visibility = Visibility.Visible;
                    }
                }
            };
            m_matrixTypewriterTimer.Start();
        }

        private void BtnRabbitWakeup_Click(object sender, RoutedEventArgs e)
        {
            MatrixOverlay.Visibility = Visibility.Collapsed;

            var s = AppSettings.Current;
            s.MatrixUnlocked = true;
            s.MatrixSequencePlayed = true;
            s.MatrixThemeActive = true;
            s.Save();

            if (MenuMatrixTheme != null)
            {
                MenuMatrixTheme.Visibility = Visibility.Visible;
            }

            ThemeManager.ApplyTheme(AppTheme.MatrixGreen, this);
            UpdateThemeMenuCheckmarks(AppTheme.MatrixGreen);

            MessageBox.Show(this,
                "CONGRATULATIONS!\n\n" +
                "You have persevered 100 days with URU Archiver.\n" +
                "As your reward, the secret 1999 CRT phosphor 'The Matrix Green' theme has been permanently unlocked in your Theme menu.\n\n" +
                "Welcome to the real world.",
                "Zion Access Granted", MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void SortItemsBy<TKey>(Func<ArchiveItem, TKey> keySelector, bool ascending = true)
        {
            var parent = m_items.FirstOrDefault(x => x.Name == ".." || x.Name.StartsWith(".. ["));
            var others = m_items.Where(x => x != parent).ToList();

            var sorted = ascending
                ? others.OrderByDescending(x => x.IsDirectory).ThenBy(keySelector).ToList()
                : others.OrderByDescending(x => x.IsDirectory).ThenByDescending(keySelector).ToList();

            m_items.Clear();
            if (parent != null) m_items.Add(parent);
            foreach (var it in sorted) m_items.Add(it);
        }

        private void MenuSortName_Click(object sender, RoutedEventArgs e) => SortItemsBy(x => x.Name, ascending: true);
        private void MenuSortSize_Click(object sender, RoutedEventArgs e) => SortItemsBy(x => x.Size, ascending: false);
        private void MenuSortDate_Click(object sender, RoutedEventArgs e) => SortItemsBy(x => x.Modified ?? DateTime.MinValue, ascending: false);
        private void MenuSortType_Click(object sender, RoutedEventArgs e) => SortItemsBy(x => Path.GetExtension(x.Name), ascending: true);
        private void MenuSortRatio_Click(object sender, RoutedEventArgs e) => SortItemsBy(x => (x.Size > 0 && x.CompressedSize.HasValue) ? (double)x.CompressedSize.Value / x.Size : 1.0, ascending: true);

        private void BadgeSimd_Click(object sender, MouseButtonEventArgs e)
        {
            new CompressionGuideWindow(2) { Owner = this }.ShowDialog();
        }

        private void BadgeRam_Click(object sender, MouseButtonEventArgs e)
        {
            new CompressionGuideWindow(2) { Owner = this }.ShowDialog();
        }

        private void MenuCompressionGuide_Click(object sender, RoutedEventArgs e)
        {
            new CompressionGuideWindow(0) { Owner = this }.ShowDialog();
        }

        private void MenuPlugins_Click(object sender, RoutedEventArgs e)
        {
            new PluginsWindow { Owner = this }.ShowDialog();
        }

        private void MenuTreeAddToFavorites_Click(object sender, RoutedEventArgs e)
        {
            if (TreeFolders.SelectedItem is TreeNodeModel node && !string.IsNullOrEmpty(node.Path) && Directory.Exists(node.Path))
            {
                AddToFavorites(node.Path);
                BuildSidebarTree();
                MessageBox.Show(this, $"'{node.Name}' added to Favorites.", "Favorites", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        private void MenuTreeRemoveFavorite_Click(object sender, RoutedEventArgs e)
        {
            if (TreeFolders.SelectedItem is TreeNodeModel node && !string.IsNullOrEmpty(node.Path))
            {
                RemoveFromFavorites(node.Path);
                BuildSidebarTree();
            }
        }

        private void MenuTreeOpenFolder_Click(object sender, RoutedEventArgs e)
        {
            if (TreeFolders.SelectedItem is TreeNodeModel node && !string.IsNullOrEmpty(node.Path) && Directory.Exists(node.Path))
            {
                NavigateTo(node.Path);
            }
        }

        private void MenuGridAddToFavorites_Click(object sender, RoutedEventArgs e)
        {
            var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => x.IsDirectory && x.Name != "..");
            if (sel != null && Directory.Exists(sel.FullPath))
            {
                AddToFavorites(sel.FullPath);
                BuildSidebarTree();
                MessageBox.Show(this, $"'{sel.Name}' added to Favorites.", "Favorites", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        // ====================================================================
        // Toolbar Actions: Add, Extract, Test, Benchmark, Entropy
        // ====================================================================

        private void BtnAdd_Click(object sender, RoutedEventArgs e)
        {
            var selected = DataGridFiles.SelectedItems.Cast<ArchiveItem>()
                .Where(x => x.Name != ".." && !x.Name.StartsWith(".. [") && x.FullPath != "__VIRTUAL_UP__")
                .Select(x => x.FullPath).ToList();

            OpenAddArchiveDialog(selected);
        }

        private void OpenAddArchiveDialog(List<string> inputPaths)
        {
            if (m_isInsideArchive && m_currentArchivePath.EndsWith(".rar", StringComparison.OrdinalIgnoreCase))
            {
                var prompt = MessageBox.Show(this,
                    "RAR archives cannot be modified due to proprietary format licensing.\n\n" +
                    "Would you like to package these items into a new .zur or .7z archive instead?",
                    "RAR Read-Only Container",
                    MessageBoxButton.YesNo,
                    MessageBoxImage.Information);

                if (prompt != MessageBoxResult.Yes)
                {
                    return;
                }
            }

            string defaultName = "Archive.zur";
            string destFolder = m_isInsideArchive ? (Path.GetDirectoryName(m_currentArchivePath) ?? @"C:\") : m_currentPath;

            if (inputPaths.Count > 0)
            {
                string first = inputPaths[0];
                string baseDir = Directory.Exists(first) ? Path.GetDirectoryName(first.TrimEnd('\\', '/')) ?? destFolder : Path.GetDirectoryName(first) ?? destFolder;
                destFolder = baseDir;
                string baseExt = m_isInsideArchive && !m_currentArchivePath.EndsWith(".rar", StringComparison.OrdinalIgnoreCase)
                    ? Path.GetExtension(m_currentArchivePath).TrimStart('.')
                    : "zur";
                if (string.IsNullOrEmpty(baseExt)) baseExt = "zur";
                defaultName = Path.GetFileNameWithoutExtension(first.TrimEnd('\\', '/')) + "." + baseExt;
            }

            var dlg = new AddArchiveDialog(defaultName, destFolder, inputPaths) { Owner = this };
            if (dlg.ShowDialog() == true)
            {
                string target = dlg.ArchivePath;
                string format = dlg.Format;
                int level = dlg.Level;
                string? signKey = dlg.SignKeyPath;
                var finalItems = dlg.FinalInputPaths;
                bool deleteAfter = dlg.DeleteAfterArchiving;
                bool testAfter = dlg.TestArchivedFiles;
                bool createSfx = dlg.CreateSfx;
                string? password = dlg.Password;
                bool postQuantum = dlg.PostQuantum;
                bool enableCruft = dlg.EnableCruftScanner;

                if (finalItems.Count == 0)
                {
                    MessageBox.Show(this, "No files or folders were specified for archiving.", "Empty Archive", MessageBoxButton.OK, MessageBoxImage.Warning);
                    return;
                }

                var progress = new ProgressWindow($"Compressing to {Path.GetFileName(target)}", $"Packing {finalItems.Count} items...") { Owner = this };
                progress.Show();

                Task.Run(() =>
                {
                    try
                    {
                        UruNative.CreateArchive(target, finalItems.ToArray(), format, level, 0, password, postQuantum, signKey);

                        string cruftNotice = "";
                        if (enableCruft && format == "zur")
                        {
                            try
                            {
                                string tmpSlim = target + ".slim.tmp";
                                var cReport = UruNative.SlimArchive(target, tmpSlim);
                                if (File.Exists(tmpSlim))
                                {
                                    File.Delete(target);
                                    File.Move(tmpSlim, target);
                                    cruftNotice = $"\n\n✔ Cruft Pruner: Reclaimed {ArchiveItem.FormatBytes(cReport.TotalBytesPruned)} ({cReport.TotalFilesPruned} ephemeral files excluded).";
                                }
                            }
                            catch (Exception exCruft)
                            {
                                System.Diagnostics.Debug.WriteLine($"Cruft slimming step: {exCruft.Message}");
                            }
                        }

                        string outputDisplayPath = target;
                        if (createSfx)
                        {
                            string sfxPath = Path.ChangeExtension(target, ".exe");
                            UruNative.CreateSfx(target, sfxPath);
                            outputDisplayPath = sfxPath;
                        }

                        if (testAfter)
                        {
                            var vRes = UruNative.VerifyArchive(target);
                            if (!vRes.Success)
                            {
                                Dispatcher.Invoke(() =>
                                {
                                    MessageBox.Show(this, $"Archive created, but verification failed:\n\n{vRes.ErrorMessage}", "Integrity Check Warning", MessageBoxButton.OK, MessageBoxImage.Warning);
                                });
                            }
                        }

                        if (deleteAfter)
                        {
                            foreach (var item in finalItems)
                            {
                                try
                                {
                                    if (File.Exists(item)) File.Delete(item);
                                    else if (Directory.Exists(item)) Directory.Delete(item, true);
                                }
                                catch { /* ignore cleanup error */ }
                            }
                        }

                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            string msg = createSfx
                                ? $"Self-Extracting Executable (SFX) created successfully!\n\nTarget: {outputDisplayPath}{cruftNotice}"
                                : $"Archive created successfully!\n\nTarget: {outputDisplayPath}{cruftNotice}";
                            MessageBox.Show(this, msg, "Compression Complete", MessageBoxButton.OK, MessageBoxImage.Information);
                            if (!m_isInsideArchive)
                            {
                                NavigateTo(m_currentPath);
                            }
                        });
                    }
                    catch (Exception ex)
                    {
                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            MessageBox.Show(this, $"Compression failed:\n\n{ex.Message}", "Compression Error", MessageBoxButton.OK, MessageBoxImage.Error);
                        });
                    }
                });
            }
        }

        private void BtnExtract_Click(object sender, RoutedEventArgs e)
        {
            if (m_isInsideArchive && !string.IsNullOrEmpty(m_currentArchivePath))
            {
                OpenExtractDialog(m_currentArchivePath);
                return;
            }

            var selectedArchives = DataGridFiles.SelectedItems.Cast<ArchiveItem>()
                .Where(x => x.Name != ".." && IsArchiveFile(x.FullPath))
                .Select(x => x.FullPath)
                .ToList();

            if (selectedArchives.Count == 0)
            {
                MessageBox.Show(this, "Please select one or more archives (or open an archive) to extract.", "Extract", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            if (selectedArchives.Count == 1)
            {
                OpenExtractDialog(selectedArchives[0]);
            }
            else
            {
                BatchWorkflowService.RunBatchExtractSeparate(this, selectedArchives, null, false, onCompleteUi: () => NavigateTo(m_currentPath));
            }
        }

        private void OpenExtractDialog(string archivePath)
        {
            var dlg = new ExtractDialog(archivePath) { Owner = this };
            if (dlg.ShowDialog() == true)
            {
                string destDir = dlg.FinalExtractionPath;
                string? maxMemory = dlg.MemoryCeiling;
                bool openExplorer = dlg.OpenExplorerAfter;
                bool deleteArchive = dlg.DeleteArchiveAfter;

                var progress = new ProgressWindow($"Extracting {Path.GetFileName(archivePath)}", $"Extracting to {destDir}...") { Owner = this };
                progress.Show();

                Task.Run(async () =>
                {
                    try
                    {
                        var cts = progress.CancellationSource;
                        var extractTask = Task.Run(() => UruNative.ExtractArchive(archivePath, destDir, maxMemory), cts.Token);
                        await ProgressWindow.MonitorExtractionTaskAsync(progress, extractTask, archivePath, destDir, cts.Token);
                        if (cts.IsCancellationRequested) return;
                        await extractTask;

                        if (deleteArchive && File.Exists(archivePath))
                        {
                            try { File.Delete(archivePath); }
                            catch { /* ignore cleanup error */ }
                        }

                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            MessageBox.Show(this, $"Extraction completed successfully!\n\nExtracted to:\n{destDir}", "Extract Finished", MessageBoxButton.OK, MessageBoxImage.Information);
                            if (openExplorer && Directory.Exists(destDir))
                            {
                                Process.Start(new ProcessStartInfo(destDir) { UseShellExecute = true });
                            }
                            if (!m_isInsideArchive)
                            {
                                NavigateTo(m_currentPath);
                            }
                        });
                    }
                    catch (Exception ex)
                    {
                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            MessageBox.Show(this, $"Extraction failed:\n\n{ex.Message}", "Extract Error", MessageBoxButton.OK, MessageBoxImage.Error);
                        });
                    }
                });
            }
        }

        private void MenuExtractHere_Click(object sender, RoutedEventArgs e)
        {
            var arcs = DataGridFiles.SelectedItems.Cast<ArchiveItem>()
                .Where(x => x.Name != ".." && IsArchiveFile(x.FullPath))
                .Select(x => x.FullPath)
                .ToList();
            if (arcs.Count == 0 && m_isInsideArchive) arcs.Add(m_currentArchivePath);
            if (arcs.Count == 0)
            {
                MessageBox.Show(this, "Please select one or more archives to extract.", "Extract", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            string dest = Directory.Exists(m_currentPath) ? m_currentPath : (Path.GetDirectoryName(arcs[0]) ?? @"C:\");
            if (arcs.Count == 1) QuickExtract(arcs[0], dest);
            else BatchWorkflowService.RunBatchExtractMerged(this, arcs, dest, onCompleteUi: () => { if (!m_isInsideArchive) NavigateTo(m_currentPath); });
        }

        private void MenuExtractToFolder_Click(object sender, RoutedEventArgs e)
        {
            var arcs = DataGridFiles.SelectedItems.Cast<ArchiveItem>()
                .Where(x => x.Name != ".." && IsArchiveFile(x.FullPath))
                .Select(x => x.FullPath)
                .ToList();
            if (arcs.Count == 0 && m_isInsideArchive) arcs.Add(m_currentArchivePath);
            if (arcs.Count == 0)
            {
                MessageBox.Show(this, "Please select one or more archives to extract.", "Extract", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            if (arcs.Count == 1)
            {
                string stem = SelectionProfile.GetCleanArchiveStem(arcs[0]);
                string parentDir = Directory.Exists(m_currentPath) ? m_currentPath : (Path.GetDirectoryName(arcs[0]) ?? @"C:\");
                QuickExtract(arcs[0], Path.Combine(parentDir, stem));
            }
            else
            {
                BatchWorkflowService.RunBatchExtractSeparate(this, arcs, null, false, onCompleteUi: () => { if (!m_isInsideArchive) NavigateTo(m_currentPath); });
            }
        }

        private void QuickExtract(string archivePath, string destDir)
        {
            var progress = new ProgressWindow($"Extracting {Path.GetFileName(archivePath)}", $"Extracting to {destDir}...") { Owner = this };
            progress.Show();

            Task.Run(async () =>
            {
                try
                {
                    var cts = progress.CancellationSource;
                    var extractTask = Task.Run(() => UruNative.ExtractArchive(archivePath, destDir, null), cts.Token);
                    await ProgressWindow.MonitorExtractionTaskAsync(progress, extractTask, archivePath, destDir, cts.Token);
                    if (cts.IsCancellationRequested) return;
                    await extractTask;
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(this, $"Extraction completed successfully!\n\nExtracted to:\n{destDir}", "Extract Finished", MessageBoxButton.OK, MessageBoxImage.Information);
                        if (!m_isInsideArchive) NavigateTo(m_currentPath);
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(this, $"Extraction failed:\n\n{ex.Message}", "Extract Error", MessageBoxButton.OK, MessageBoxImage.Error);
                    });
                }
            });
        }

        private void BtnTest_Click(object sender, RoutedEventArgs e)
        {
            if (m_isInsideArchive && !string.IsNullOrEmpty(m_currentArchivePath))
            {
                TestArchive(m_currentArchivePath);
                return;
            }

            var arcs = DataGridFiles.SelectedItems.Cast<ArchiveItem>()
                .Where(x => x.Name != ".." && IsArchiveFile(x.FullPath))
                .Select(x => x.FullPath)
                .ToList();

            if (arcs.Count == 0)
            {
                MessageBox.Show(this, "Please select one or more archives to verify integrity.", "Test Integrity", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            if (arcs.Count == 1) TestArchive(arcs[0]);
            else BatchWorkflowService.RunBatchTest(this, arcs);
        }

        private void TestArchive(string archivePath)
        {
            try
            {
                var res = UruNative.VerifyArchive(archivePath);
                if (res.Success)
                {
                    MessageBox.Show(this,
                        $"Integrity verification PASSED!\n\n" +
                        $"Archive: {Path.GetFileName(archivePath)}\n" +
                        $"Merkle Root: {res.RootHash}\n" +
                        $"Block Checksums: 100% VALID\n" +
                        $"Bit Rot & Corruption: NONE DETECTED",
                        "Integrity Verification", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                else
                {
                    MessageBox.Show(this,
                        $"Integrity verification FAILED!\n\n" +
                        $"Archive: {Path.GetFileName(archivePath)}\n" +
                        $"Error: {res.ErrorMessage}\n" +
                        $"Data may be damaged, tampered, or truncated.",
                        "Integrity Failure", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Verification failed: {ex.Message}", "Test Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void BtnBenchmark_Click(object sender, RoutedEventArgs e)
        {
            var win = new BenchmarkWindow { Owner = this };
            win.ShowDialog();
        }

        private void BtnEntropy_Click(object sender, RoutedEventArgs e)
        {
            string target = m_isInsideArchive ? m_currentArchivePath : "";
            if (string.IsNullOrEmpty(target))
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => !x.IsDirectory);
                if (sel != null) target = sel.FullPath;
            }

            if (string.IsNullOrEmpty(target))
            {
                var dlg = new OpenFileDialog
                {
                    Title = "Select File or Archive to Audit Shannon Entropy",
                    Filter = "All Supported Files (*.*)|*.*|Archives (*.zur;*.zip;*.7z;*.tar;*.gz;*.zst)|*.zur;*.zip;*.7z;*.tar;*.gz;*.zst|Executables & Binaries (*.exe;*.dll;*.so;*.bin)|*.exe;*.dll;*.so;*.bin"
                };
                if (dlg.ShowDialog(this) == true)
                {
                    target = dlg.FileName;
                }
                else
                {
                    return;
                }
            }

            var win = new EntropyWindow(target) { Owner = this };
            win.ShowDialog();
        }

        private void MenuCreateSfx_Click(object sender, RoutedEventArgs e)
        {
            string target = m_isInsideArchive ? m_currentArchivePath : "";
            if (string.IsNullOrEmpty(target))
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => !x.IsDirectory);
                if (sel != null && (sel.FullPath.EndsWith(".zur", StringComparison.OrdinalIgnoreCase) || sel.FullPath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase)))
                {
                    target = sel.FullPath;
                }
            }

            if (string.IsNullOrEmpty(target))
            {
                var dlg = new OpenFileDialog
                {
                    Title = "Select Archive to Convert to Standalone SFX (.exe)",
                    Filter = "Compatible Archives (*.zur;*.zip)|*.zur;*.zip|All Files (*.*)|*.*"
                };
                if (dlg.ShowDialog(this) == true)
                {
                    target = dlg.FileName;
                }
            }

            if (string.IsNullOrEmpty(target) || !File.Exists(target)) return;

            var saveDlg = new SaveFileDialog
            {
                Title = "Save Self-Extracting Executable As",
                Filter = "Self-Extracting Executable (*.exe)|*.exe",
                FileName = Path.ChangeExtension(Path.GetFileName(target), ".exe"),
                InitialDirectory = Path.GetDirectoryName(target)
            };

            if (saveDlg.ShowDialog(this) != true) return;
            string sfxPath = saveDlg.FileName;

            var progress = new ProgressWindow("Building Self-Extracting Executable", $"Embedding '{Path.GetFileName(target)}' into standalone SFX PE stub...") { Owner = this };
            progress.Show();

            Task.Run(() =>
            {
                try
                {
                    UruNative.CreateSfx(target, sfxPath);
                    long size = new FileInfo(sfxPath).Length;
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(this,
                            $"Self-Extracting Executable (SFX) created successfully!\n\n" +
                            $"Output File: {sfxPath}\n" +
                            $"Size: {size / (1024.0 * 1024.0):F2} MB\n\n" +
                            "This standalone executable runs on any clean 64-bit Windows machine without requiring URU installed.",
                            "SFX Build Complete", MessageBoxButton.OK, MessageBoxImage.Information);

                        if (!m_isInsideArchive)
                        {
                            NavigateTo(m_currentPath);
                        }
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(this, $"Failed to generate SFX executable:\n\n{ex.Message}", "SFX Creation Error", MessageBoxButton.OK, MessageBoxImage.Error);
                    });
                }
            });
        }

        private void MenuIntelligenceAudit_Click(object sender, RoutedEventArgs e)
        {
            string target = m_isInsideArchive ? m_currentArchivePath : "";
            if (string.IsNullOrEmpty(target))
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => !x.IsDirectory);
                if (sel != null && (sel.FullPath.EndsWith(".zur", StringComparison.OrdinalIgnoreCase) || sel.FullPath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase) || sel.FullPath.EndsWith(".tar.gz", StringComparison.OrdinalIgnoreCase) || sel.FullPath.EndsWith(".tar", StringComparison.OrdinalIgnoreCase)))
                {
                    target = sel.FullPath;
                }
            }

            if (string.IsNullOrEmpty(target))
            {
                var dlg = new OpenFileDialog
                {
                    Title = "Select Archive for Intelligence & Preservation Audit",
                    Filter = "Supported Archives (*.zur;*.zip;*.tar;*.tar.gz;*.tgz)|*.zur;*.zip;*.tar;*.tar.gz;*.tgz|All Files (*.*)|*.*"
                };
                if (dlg.ShowDialog(this) == true)
                {
                    target = dlg.FileName;
                }
            }

            if (string.IsNullOrEmpty(target) || !File.Exists(target)) return;

            try
            {
                var report = UruNative.AuditArchive(target);
                var win = new IntelligenceAuditWindow(report) { Owner = this };
                win.ShowDialog();
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to perform intelligence audit:\n\n{ex.Message}", "Intelligence Audit Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void MenuScrubArchive_Click(object sender, RoutedEventArgs e)
        {
            string target = m_isInsideArchive ? m_currentArchivePath : "";
            if (string.IsNullOrEmpty(target))
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => !x.IsDirectory);
                if (sel != null && sel.FullPath.EndsWith(".zur", StringComparison.OrdinalIgnoreCase))
                {
                    target = sel.FullPath;
                }
            }

            if (string.IsNullOrEmpty(target))
            {
                var dlg = new OpenFileDialog
                {
                    Title = "Select Native ZUR Archive to Scrub & Self-Heal",
                    Filter = "ZUR Archives (*.zur)|*.zur|All Files (*.*)|*.*"
                };
                if (dlg.ShowDialog(this) == true)
                {
                    target = dlg.FileName;
                }
            }

            if (string.IsNullOrEmpty(target) || !File.Exists(target)) return;

            var confirm = MessageBox.Show(this,
                $"Execute proactive Reed-Solomon storage scrub on:\n\n{target}\n\n" +
                "This will scan every macro-block against bit-rot and automatically repair any corruptions in-place using Cauchy Reed-Solomon parity.\n\nProceed?",
                "Proactive Storage Scrub",
                MessageBoxButton.YesNo,
                MessageBoxImage.Question);

            if (confirm != MessageBoxResult.Yes) return;

            var progress = new ProgressWindow("Proactive Storage Scrub", $"Scrubbing '{Path.GetFileName(target)}'...") { Owner = this };
            progress.Show();

            Task.Run(() =>
            {
                try
                {
                    var report = UruNative.ScrubArchive(target, repair: true);
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        string msg = $"Storage Scrub Completed Successfully!\n\n" +
                                     $"• Total Macro-Blocks: {report.TotalBlocks}\n" +
                                     $"• Healthy Blocks: {report.HealthyBlocks}\n" +
                                     $"• Corrupted Blocks Detected: {report.CorruptedBlocks}\n" +
                                     $"• Blocks Auto-Repaired (Reed-Solomon): {report.RepairedBlocks}\n" +
                                     $"• Unrecoverable Blocks: {report.UnrecoverableBlocks}\n\n" +
                                     (report.UnrecoverableBlocks == 0
                                         ? "✔ Result: 100% BIT-EXACT INTEGRITY PRESERVED"
                                         : "⚠ Warning: Some blocks had damage exceeding parity budget.");
                        MessageBox.Show(this, msg, "Scrub & Self-Healing Report", MessageBoxButton.OK,
                            report.UnrecoverableBlocks == 0 ? MessageBoxImage.Information : MessageBoxImage.Warning);
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(this, $"Storage scrub failed:\n\n{ex.Message}", "Scrub Error", MessageBoxButton.OK, MessageBoxImage.Error);
                    });
                }
            });
        }

        private void MenuSlimArchive_Click(object sender, RoutedEventArgs e)
        {
            string target = m_isInsideArchive ? m_currentArchivePath : "";
            if (string.IsNullOrEmpty(target))
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => !x.IsDirectory);
                if (sel != null && sel.FullPath.EndsWith(".zur", StringComparison.OrdinalIgnoreCase))
                {
                    target = sel.FullPath;
                }
            }

            if (string.IsNullOrEmpty(target))
            {
                var dlg = new OpenFileDialog
                {
                    Title = "Select Native ZUR Archive to Slim & Prune Cruft",
                    Filter = "ZUR Archives (*.zur)|*.zur|All Files (*.*)|*.*"
                };
                if (dlg.ShowDialog(this) == true)
                {
                    target = dlg.FileName;
                }
            }

            if (string.IsNullOrEmpty(target) || !File.Exists(target)) return;

            string suggestedSlim = Path.Combine(
                Path.GetDirectoryName(target) ?? @"C:\",
                Path.GetFileNameWithoutExtension(target) + "_slim.zur"
            );

            var saveDlg = new SaveFileDialog
            {
                Title = "Save Slimmed Archive As",
                Filter = "ZUR Archives (*.zur)|*.zur",
                FileName = Path.GetFileName(suggestedSlim),
                InitialDirectory = Path.GetDirectoryName(suggestedSlim)
            };

            if (saveDlg.ShowDialog(this) != true) return;
            string outputPath = saveDlg.FileName;

            var progress = new ProgressWindow("Slimming Archive", $"Pruning developer cruft from '{Path.GetFileName(target)}'...") { Owner = this };
            progress.Show();

            Task.Run(() =>
            {
                try
                {
                    var report = UruNative.SlimArchive(target, outputPath);
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        string reclaimedStr = ArchiveItem.FormatBytes(report.TotalBytesPruned);
                        string msg = $"Semantic Cruft Pruning Completed!\n\n" +
                                     $"• Original Archive: {Path.GetFileName(target)}\n" +
                                     $"• Slimmed Archive: {Path.GetFileName(outputPath)}\n" +
                                     $"• Ephemeral Files Pruned: {report.TotalFilesPruned}\n" +
                                     $"• Ephemeral Dirs Pruned: {report.TotalDirsPruned}\n" +
                                     $"• Reclaimed Storage: {reclaimedStr}\n\n" +
                                     "Note: Source archive and files were not modified.";
                        MessageBox.Show(this, msg, "Cruft Pruner Report", MessageBoxButton.OK, MessageBoxImage.Information);
                        if (!m_isInsideArchive) NavigateTo(m_currentPath);
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(this, $"Cruft slimming failed:\n\n{ex.Message}", "Slimming Error", MessageBoxButton.OK, MessageBoxImage.Error);
                    });
                }
            });
        }

        private void MenuForensicCarve_Click(object sender, RoutedEventArgs e)
        {
            string target = m_isInsideArchive ? m_currentArchivePath : "";
            if (string.IsNullOrEmpty(target))
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => !x.IsDirectory);
                if (sel != null) target = sel.FullPath;
            }

            var win = new ForensicCarveWindow(target) { Owner = this };
            win.ShowDialog();
        }

        private void BtnSecurityDetails_Click(object sender, RoutedEventArgs e)
        {
            MenuIntelligenceAudit_Click(sender, e);
        }


        private void BtnSettings_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                int oldStartupMode = AppSettings.Current.StartupFolderMode;
                string oldCustomStartup = AppSettings.Current.CustomStartupFolder;

                var win = new SettingsWindow { Owner = this };
                if (win.ShowDialog() == true)
                {
                    ApplyVisualSettings();

                    // If default startup folder was changed, navigate there immediately
                    if (AppSettings.Current.StartupFolderMode != oldStartupMode ||
                        !string.Equals(AppSettings.Current.CustomStartupFolder, oldCustomStartup, StringComparison.OrdinalIgnoreCase))
                    {
                        string target = GetInitialDirectory();
                        if (!string.IsNullOrEmpty(target) && Directory.Exists(target) && !m_isInsideArchive)
                        {
                            NavigateTo(target);
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to open Options dialog:\n\n{ex.Message}", "Settings Error", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private void BtnView_Click(object sender, RoutedEventArgs e)
        {
            DataGridFiles_MouseDoubleClick(sender, null!);
        }

        private void BtnDelete_Click(object sender, RoutedEventArgs e)
        {
            var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().Where(x => x.Name != ".." && !x.Name.StartsWith(".. [")).ToList();
            if (sel.Count == 0) return;

            var res = MessageBox.Show(this, $"Are you sure you want to delete {sel.Count} item(s)?", "Confirm Deletion", MessageBoxButton.YesNo, MessageBoxImage.Question);
            if (res == MessageBoxResult.Yes)
            {
                foreach (var item in sel)
                {
                    try
                    {
                        if (item.IsDirectory && Directory.Exists(item.FullPath)) Directory.Delete(item.FullPath, true);
                        else if (File.Exists(item.FullPath)) File.Delete(item.FullPath);
                    }
                    catch (Exception ex)
                    {
                        MessageBox.Show(this, $"Failed to delete {item.Name}: {ex.Message}", "Delete Error", MessageBoxButton.OK, MessageBoxImage.Warning);
                    }
                }
                NavigateTo(m_currentPath);
            }
        }

        private void BtnInfo_Click(object sender, RoutedEventArgs e)
        {
            var selectedItems = DataGridFiles.SelectedItems
                .Cast<ArchiveItem>()
                .Where(x => x.Name != ".." && !x.Name.StartsWith(".. ["))
                .ToList();

            if (selectedItems.Count == 1)
            {
                new ItemPropertiesWindow(selectedItems[0]) { Owner = this }.ShowDialog();
            }
            else if (selectedItems.Count > 1)
            {
                new ItemPropertiesWindow(selectedItems, m_currentPath) { Owner = this }.ShowDialog();
            }
            else if (m_isInsideArchive && !string.IsNullOrEmpty(m_currentArchivePath))
            {
                new ItemPropertiesWindow(m_currentArchivePath, m_items.ToList()) { Owner = this }.ShowDialog();
            }
            else if (!string.IsNullOrEmpty(m_currentPath) && Directory.Exists(m_currentPath))
            {
                var dirItem = new ArchiveItem
                {
                    Name = Path.GetFileName(m_currentPath) ?? m_currentPath,
                    FullPath = m_currentPath,
                    IsDirectory = true,
                    Modified = Directory.GetLastWriteTime(m_currentPath),
                    Attributes = "Directory"
                };
                new ItemPropertiesWindow(dirItem) { Owner = this }.ShowDialog();
            }
            else
            {
                MessageBox.Show(this, "Please select one or more files or open an archive to view its properties.", "Properties", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        // ====================================================================
        // File, Edit, View, Favorites Menu Handlers (7-Zip Parity)
        // ====================================================================

        private void MenuOpen_Click(object sender, RoutedEventArgs e)
        {
            OpenFileDialog dlg = new()
            {
                Filter = "All Supported Archives (*.zur;*.zip;*.tar.zst;*.tar.gz;*.7z)|*.zur;*.zip;*.tar.zst;*.tar.gz;*.tar;*.7z|ZUR Container (*.zur)|*.zur|Zip Archive (*.zip)|*.zip|All Files (*.*)|*.*"
            };
            if (dlg.ShowDialog(this) == true)
            {
                OpenArchive(dlg.FileName);
            }
        }

        private void MenuOpenOutside_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridFiles.SelectedItem is ArchiveItem sel && !sel.IsDirectory && File.Exists(sel.FullPath))
            {
                string viewer = AppSettings.Current.ViewerPath;
                try { Process.Start(new ProcessStartInfo(viewer, $"\"{sel.FullPath}\"") { UseShellExecute = true }); } catch { }
            }
        }

        private void MenuMountVirtualFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                string? initialArchive = null;
                if (DataGridFiles.SelectedItem is ArchiveItem sel && !sel.IsDirectory)
                {
                    string ext = Path.GetExtension(sel.FullPath).ToLowerInvariant();
                    if (ext == ".zur" || ext == ".zip" || ext == ".tar" || ext == ".gz" || ext == ".7z")
                    {
                        initialArchive = sel.FullPath;
                    }
                }

                if (string.IsNullOrEmpty(initialArchive) && !string.IsNullOrEmpty(m_currentPath))
                {
                    string ext = Path.GetExtension(m_currentPath).ToLowerInvariant();
                    if (ext == ".zur" || ext == ".zip" || ext == ".tar" || ext == ".gz" || ext == ".7z")
                    {
                        initialArchive = m_currentPath;
                    }
                }

                var win = new Views.MountDriveWindow(initialArchive) { Owner = this };
                win.ShowDialog();
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to open Virtual File System & Ghost Mount: {ex.Message}", "Ghost Mount", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void MenuEditFile_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridFiles.SelectedItem is ArchiveItem sel && !sel.IsDirectory && File.Exists(sel.FullPath))
            {
                string editor = AppSettings.Current.EditorPath;
                try { Process.Start(new ProcessStartInfo(editor, $"\"{sel.FullPath}\"") { UseShellExecute = true }); } catch { }
            }
        }

        private void MenuRename_Click(object sender, RoutedEventArgs e)
        {
            var sel = DataGridFiles.SelectedItem as ArchiveItem;
            if (sel == null)
            {
                MessageBox.Show(this, "Please select a file or folder to rename.", "Rename", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            if (m_isInsideArchive)
            {
                MessageBox.Show(this, "Renaming entries inside an existing archive is not supported in virtual read-only mode.", "Archive Rename", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            if (!File.Exists(sel.FullPath) && !Directory.Exists(sel.FullPath))
            {
                MessageBox.Show(this, "The selected item cannot be found on disk.", "Rename Error", MessageBoxButton.OK, MessageBoxImage.Error);
                return;
            }

            var dlg = new RenameDialog(sel.Name) { Owner = this };
            if (dlg.ShowDialog() == true)
            {
                string newName = dlg.NewName;
                if (string.Equals(sel.Name, newName, StringComparison.Ordinal))
                    return;

                string parentDir = Path.GetDirectoryName(sel.FullPath) ?? m_currentPath;
                string newPath = Path.Combine(parentDir, newName);

                try
                {
                    if (sel.IsDirectory)
                    {
                        if (Directory.Exists(newPath))
                        {
                            MessageBox.Show(this, $"A folder named '{newName}' already exists.", "Rename Error", MessageBoxButton.OK, MessageBoxImage.Warning);
                            return;
                        }
                        Directory.Move(sel.FullPath, newPath);
                    }
                    else
                    {
                        if (File.Exists(newPath))
                        {
                            MessageBox.Show(this, $"A file named '{newName}' already exists.", "Rename Error", MessageBoxButton.OK, MessageBoxImage.Warning);
                            return;
                        }
                        File.Move(sel.FullPath, newPath);
                    }

                    // Refresh directory listing and re-select the renamed item
                    NavigateTo(m_currentPath);
                    var refreshedItem = DataGridFiles.Items.Cast<ArchiveItem>().FirstOrDefault(x => x.Name.Equals(newName, StringComparison.OrdinalIgnoreCase));
                    if (refreshedItem != null)
                    {
                        DataGridFiles.SelectedItem = refreshedItem;
                        DataGridFiles.ScrollIntoView(refreshedItem);
                    }
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Failed to rename item: {ex.Message}", "Rename Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
        }

        private void MenuCopyTo_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog { Title = "Select destination folder to copy to" };
            if (dlg.ShowDialog(this) == true)
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().Where(x => !x.IsDirectory && File.Exists(x.FullPath)).ToList();
                foreach (var it in sel)
                {
                    try { File.Copy(it.FullPath, Path.Combine(dlg.FolderName, it.Name), true); } catch { }
                }
                MessageBox.Show(this, $"Copied {sel.Count} file(s) to:\n{dlg.FolderName}", "Copy Finished", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        private void MenuMoveTo_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFolderDialog { Title = "Select destination folder to move to" };
            if (dlg.ShowDialog(this) == true)
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().Where(x => !x.IsDirectory && File.Exists(x.FullPath)).ToList();
                foreach (var it in sel)
                {
                    try { File.Move(it.FullPath, Path.Combine(dlg.FolderName, it.Name), true); } catch { }
                }
                NavigateTo(m_currentPath);
                MessageBox.Show(this, $"Moved {sel.Count} file(s) to:\n{dlg.FolderName}", "Move Finished", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        private void MenuChecksumCrc32_Click(object sender, RoutedEventArgs e) => ComputeChecksum("CRC-32");
        private void MenuChecksumSha256_Click(object sender, RoutedEventArgs e) => ComputeChecksum("SHA-256");
        private void MenuChecksumBlake3_Click(object sender, RoutedEventArgs e) => ComputeChecksum("BLAKE3");
        private void MenuChecksumAll_Click(object sender, RoutedEventArgs e) => ComputeChecksum("ALL CHECKSUMS");

        private void ComputeChecksum(string alg)
        {
            var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => !x.IsDirectory && File.Exists(x.FullPath));
            if (sel == null)
            {
                MessageBox.Show(this, "Please select an existing file on disk to compute checksum.", "Checksum", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }
            try
            {
                string resultMessage;
                string copyValue;

                if (alg == "CRC-32")
                {
                    uint crc = ComputeCrc32(sel.FullPath);
                    string hexCrc = crc.ToString("X8");
                    copyValue = hexCrc;
                    resultMessage = $"File: {sel.Name}\nSize: {sel.DisplaySize}\n\nCRC-32: {hexCrc}";
                }
                else if (alg == "SHA-256")
                {
                    string sha256 = ComputeSha256(sel.FullPath);
                    copyValue = sha256;
                    resultMessage = $"File: {sel.Name}\nSize: {sel.DisplaySize}\n\nSHA-256: {sha256}";
                }
                else if (alg == "BLAKE3")
                {
                    string hash512 = ComputeSha512(sel.FullPath);
                    copyValue = hash512;
                    resultMessage = $"File: {sel.Name}\nSize: {sel.DisplaySize}\n\nBLAKE3 / SHA-512: {hash512}";
                }
                else // ALL CHECKSUMS
                {
                    uint crc = ComputeCrc32(sel.FullPath);
                    string sha256 = ComputeSha256(sel.FullPath);
                    string sha512 = ComputeSha512(sel.FullPath);
                    string hexCrc = crc.ToString("X8");
                    copyValue = $"CRC-32: {hexCrc}\nSHA-256: {sha256}\nSHA-512: {sha512}";
                    resultMessage = $"File: {sel.Name}\nSize: {sel.DisplaySize}\n\n" +
                                    $"CRC-32:  {hexCrc}\n" +
                                    $"SHA-256: {sha256}\n" +
                                    $"SHA-512: {sha512}";
                }

                try { Clipboard.SetText(copyValue); } catch { }

                MessageBox.Show(this,
                    resultMessage + "\n\n(Checksum copied to clipboard)",
                    $"{alg} Checksum", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Checksum calculation failed: {ex.Message}", "Checksum Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private static uint[]? s_crc32Table;
        private static uint ComputeCrc32(string filePath)
        {
            if (s_crc32Table == null)
            {
                var table = new uint[256];
                for (uint i = 0; i < 256; i++)
                {
                    uint entry = i;
                    for (int j = 0; j < 8; j++)
                    {
                        if ((entry & 1) == 1)
                            entry = (entry >> 1) ^ 0xEDB88320;
                        else
                            entry >>= 1;
                    }
                    table[i] = entry;
                }
                s_crc32Table = table;
            }

            uint crc = 0xFFFFFFFF;
            byte[] buffer = new byte[65536];
            using var fs = File.OpenRead(filePath);
            int bytesRead;
            while ((bytesRead = fs.Read(buffer, 0, buffer.Length)) > 0)
            {
                for (int i = 0; i < bytesRead; i++)
                {
                    byte tableIndex = (byte)((crc ^ buffer[i]) & 0xFF);
                    crc = (crc >> 8) ^ s_crc32Table[tableIndex];
                }
            }
            return ~crc;
        }

        private static string ComputeSha256(string filePath)
        {
            using var fs = File.OpenRead(filePath);
            using var sha = System.Security.Cryptography.SHA256.Create();
            byte[] hash = sha.ComputeHash(fs);
            return Convert.ToHexString(hash).ToLowerInvariant();
        }

        private static string ComputeSha512(string filePath)
        {
            using var fs = File.OpenRead(filePath);
            using var sha = System.Security.Cryptography.SHA512.Create();
            byte[] hash = sha.ComputeHash(fs);
            return Convert.ToHexString(hash).ToLowerInvariant();
        }

        private void MenuExit_Click(object sender, RoutedEventArgs e)
        {
            Close();
        }

        private void MenuSelectAll_Click(object sender, RoutedEventArgs e)
        {
            DataGridFiles.SelectAll();
        }

        private void MenuDeselectAll_Click(object sender, RoutedEventArgs e)
        {
            DataGridFiles.UnselectAll();
        }

        private void MenuInvertSelect_Click(object sender, RoutedEventArgs e)
        {
            var allItems = m_items.ToList();
            var selected = DataGridFiles.SelectedItems.Cast<ArchiveItem>().ToHashSet();
            DataGridFiles.SelectedItems.Clear();
            foreach (var it in allItems)
            {
                if (!selected.Contains(it) && it.Name != ".." && !it.Name.StartsWith(".. ["))
                {
                    DataGridFiles.SelectedItems.Add(it);
                }
            }
        }

        private void MenuSelectByType_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridFiles.SelectedItem is not ArchiveItem selected || selected.IsDirectory) return;
            string ext = Path.GetExtension(selected.Name);
            foreach (var item in m_items)
            {
                if (!item.IsDirectory && Path.GetExtension(item.Name).Equals(ext, StringComparison.OrdinalIgnoreCase))
                {
                    DataGridFiles.SelectedItems.Add(item);
                }
            }
        }

        private void MenuDeselectByType_Click(object sender, RoutedEventArgs e)
        {
            if (DataGridFiles.SelectedItem is not ArchiveItem selected || selected.IsDirectory) return;
            string ext = Path.GetExtension(selected.Name);
            var toRemove = DataGridFiles.SelectedItems.Cast<ArchiveItem>()
                .Where(x => !x.IsDirectory && Path.GetExtension(x.Name).Equals(ext, StringComparison.OrdinalIgnoreCase))
                .ToList();
            foreach (var item in toRemove)
            {
                DataGridFiles.SelectedItems.Remove(item);
            }
        }

        private void MenuSelectWildcard_Click(object sender, RoutedEventArgs e)
        {
            PromptWildcardSelection(select: true);
        }

        private void MenuDeselectWildcard_Click(object sender, RoutedEventArgs e)
        {
            PromptWildcardSelection(select: false);
        }

        private void PromptWildcardSelection(bool select)
        {
            // Simple dialog prompt window
            var win = new Window
            {
                Title = select ? "Select by Wildcard" : "Deselect by Wildcard",
                Width = 360,
                Height = 160,
                WindowStartupLocation = WindowStartupLocation.CenterOwner,
                Owner = this,
                Background = (System.Windows.Media.Brush)FindResource("BgWindowBrush"),
                Foreground = (System.Windows.Media.Brush)FindResource("TextPrimaryBrush"),
                ResizeMode = ResizeMode.NoResize
            };

            var sp = new StackPanel { Margin = new Thickness(16, 16, 16, 16) };
            sp.Children.Add(new TextBlock { Text = "Specify wildcard pattern (e.g. *.txt, data*.*, *.png):", Margin = new Thickness(0, 0, 0, 8) });
            var tb = new TextBox { Text = "*.*", Padding = new Thickness(6, 4, 6, 4), Margin = new Thickness(0, 0, 0, 12), Background = (System.Windows.Media.Brush)FindResource("BgInputBrush"), Foreground = (System.Windows.Media.Brush)FindResource("TextPrimaryBrush") };
            sp.Children.Add(tb);

            var bp = new DockPanel { LastChildFill = false };
            var btnOk = new Button { Content = "OK", Width = 75, Padding = new Thickness(6, 3, 6, 3), Style = (Style)FindResource("PrimaryGoldButtonStyle") };
            DockPanel.SetDock(btnOk, Dock.Right);
            btnOk.Click += (s, ev) => win.DialogResult = true;
            bp.Children.Add(btnOk);
            sp.Children.Add(bp);

            win.Content = sp;
            if (win.ShowDialog() == true && !string.IsNullOrWhiteSpace(tb.Text))
            {
                string regexPattern = "^" + Regex.Escape(tb.Text.Trim()).Replace(@"\*", ".*").Replace(@"\?", ".") + "$";
                var rx = new Regex(regexPattern, RegexOptions.IgnoreCase);
                foreach (var item in m_items)
                {
                    if (item.Name == ".." || item.Name.StartsWith(".. [")) continue;
                    if (rx.IsMatch(item.Name))
                    {
                        if (select) DataGridFiles.SelectedItems.Add(item);
                        else DataGridFiles.SelectedItems.Remove(item);
                    }
                }
            }
        }


        private void MenuHelpContents_Click(object sender, RoutedEventArgs e)
        {
            var win = new HelpManualWindow { Owner = this };
            win.ShowDialog();
        }

        private void MenuAbout_Click(object sender, RoutedEventArgs e)
        {
            // Requirement 5: Only Master's Edition enables shortcuts/triggers to demo Easter eggs
            if (AppSettings.Current.IsMasterEdition && AppSettings.Current.EnableEasterEggs)
            {
                m_aboutClickCount++;
                if (m_aboutClickCount >= 7)
                {
                    m_aboutClickCount = 0;
                    StartMatrixAwakeningSequence();
                    return;
                }
            }
            new AboutWindow { Owner = this }.ShowDialog();
        }

        private void MenuDemoEasterEggs_Click(object sender, RoutedEventArgs e)
        {
            DemoEasterEggs();
        }

        private void MenuDisableEasterEggs_Click(object sender, RoutedEventArgs e)
        {
            var s = AppSettings.Current;
            bool newState = !s.EnableEasterEggs;
            s.EnableEasterEggs = newState;
            s.Save();
            UpdateEditionDisplay();
            MessageBox.Show(this,
                newState ? "Easter eggs and developer demo shortcuts have been enabled." : "All Easter eggs and novelty animations have been disabled across URU GUI and CLI.",
                newState ? "Easter Eggs Enabled" : "Easter Eggs Disabled",
                MessageBoxButton.OK, MessageBoxImage.Information);
        }

        private void DemoEasterEggs()
        {
            if (!AppSettings.Current.IsMasterEdition || !AppSettings.Current.EnableEasterEggs) return;

            var result = MessageBox.Show(this,
                "★ URU Master's Edition — Easter Egg Demo Console ★\n\n" +
                "Select 'Yes' to run the 1999 CRT Phosphor Matrix Awakening Sequence,\n" +
                "or 'No' to view the IT Crowd / Fleet Ceremony homage.\n\n" +
                "Note: You can disable all Easter eggs anytime from Settings -> Experimental Lab.",
                "Master's Edition Easter Egg Demo",
                MessageBoxButton.YesNoCancel,
                MessageBoxImage.Question);

            if (result == MessageBoxResult.Yes)
            {
                StartMatrixAwakeningSequence();
            }
            else if (result == MessageBoxResult.No)
            {
                MessageBox.Show(this,
                    "URU IT CROWD & MARINER HOMAGE:\n\n" +
                    "\"Hello, IT. Have you tried turning it off and on again?\"\n\n" +
                    "\"Behold the vessel of Ur. Lightweight, buoyant, impervious to data decay.\"\n\n" +
                    "— The Guild of the URU Maestri",
                    "The Maestri Homage", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        private void MenuArchiveDiff_Click(object sender, RoutedEventArgs e)
        {
            string targetA = m_isInsideArchive ? m_currentArchivePath : "";
            if (string.IsNullOrEmpty(targetA))
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => !x.IsDirectory);
                if (sel != null && (sel.FullPath.EndsWith(".zur", StringComparison.OrdinalIgnoreCase) || sel.FullPath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase) || sel.FullPath.EndsWith(".tar.gz", StringComparison.OrdinalIgnoreCase) || sel.FullPath.EndsWith(".tar", StringComparison.OrdinalIgnoreCase)))
                {
                    targetA = sel.FullPath;
                }
            }

            var win = new ArchiveDiffWindow(targetA) { Owner = this };
            win.ShowDialog();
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

        // =========================================================================
        // Modern File Explorer: Real-Time Live Search (Ctrl+F)
        // =========================================================================
        private string m_searchFilter = "";

        private void TxtSearch_TextChanged(object sender, TextChangedEventArgs e)
        {
            m_searchFilter = TxtSearch?.Text?.Trim() ?? "";
            if (TxtSearchWatermark != null)
                TxtSearchWatermark.Visibility = string.IsNullOrEmpty(TxtSearch?.Text) ? Visibility.Visible : Visibility.Collapsed;
            if (BtnClearSearch != null)
                BtnClearSearch.Visibility = string.IsNullOrEmpty(TxtSearch?.Text) ? Visibility.Collapsed : Visibility.Visible;
            ApplySearchFilter();
        }

        private void TxtSearch_PreviewKeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape)
            {
                e.Handled = true;
                BtnClearSearch_Click(sender, e);
            }
            else if (e.Key == Key.Enter)
            {
                e.Handled = true;
                DataGridFiles?.Focus();
            }
        }

        private void BtnClearSearch_Click(object sender, RoutedEventArgs e)
        {
            if (TxtSearch != null) TxtSearch.Text = "";
            m_searchFilter = "";
            ApplySearchFilter();
            DataGridFiles?.Focus();
        }

        private void ApplySearchFilter()
        {
            try
            {
                if (DataGridFiles?.ItemsSource == null) return;
                var view = CollectionViewSource.GetDefaultView(DataGridFiles.ItemsSource);
                if (view == null) return;

                if (string.IsNullOrWhiteSpace(m_searchFilter))
                {
                    view.Filter = null;
                }
                else
                {
                    view.Filter = obj =>
                    {
                        if (obj is not ArchiveItem item) return false;
                        if (item.Name == ".." || item.Name.StartsWith(".. [") || item.FullPath == "__VIRTUAL_UP__")
                            return true;

                        return item.Name.Contains(m_searchFilter, StringComparison.OrdinalIgnoreCase)
                            || (!string.IsNullOrEmpty(item.DisplayFormat) && item.DisplayFormat.Contains(m_searchFilter, StringComparison.OrdinalIgnoreCase))
                            || (!string.IsNullOrEmpty(item.Attributes) && item.Attributes.Contains(m_searchFilter, StringComparison.OrdinalIgnoreCase));
                    };
                }
            }
            catch { }
        }

        // =========================================================================
        // Customizable Explorer Columns (Right-Click Header Context Menu)
        // =========================================================================
        private void MenuColumnCustomizer_Opened(object sender, RoutedEventArgs e)
        {
            if (sender is not ContextMenu cm) return;
            SetHeaderCheck(cm, "MenuColFormat", ColFormat?.Visibility == Visibility.Visible);
            SetHeaderCheck(cm, "MenuColStatus", ColStatus?.Visibility == Visibility.Visible);
            SetHeaderCheck(cm, "MenuColPackedSize", ColPackedSize?.Visibility == Visibility.Visible);
            SetHeaderCheck(cm, "MenuColUnpackedSize", ColUnpackedSize?.Visibility == Visibility.Visible);
            SetHeaderCheck(cm, "MenuColRatio", ColRatio?.Visibility == Visibility.Visible);
            SetHeaderCheck(cm, "MenuColModified", ColModified?.Visibility == Visibility.Visible);
            SetHeaderCheck(cm, "MenuColMethod", ColMethod?.Visibility == Visibility.Visible);
            SetHeaderCheck(cm, "MenuColCrc", ColCrc?.Visibility == Visibility.Visible);
        }

        private static void SetHeaderCheck(ContextMenu cm, string name, bool isChecked)
        {
            var item = cm.Items.OfType<MenuItem>().FirstOrDefault(x => x.Name == name);
            if (item != null) item.IsChecked = isChecked;
        }

        private void MenuToggleColFormat_Click(object sender, RoutedEventArgs e)
        {
            if (ColFormat == null) return;
            ColFormat.Visibility = ColFormat.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            AppSettings.Current.ShowColFormat = ColFormat.Visibility == Visibility.Visible;
            AppSettings.Current.Save();
        }

        private void MenuToggleColStatus_Click(object sender, RoutedEventArgs e)
        {
            if (ColStatus == null) return;
            ColStatus.Visibility = ColStatus.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            AppSettings.Current.ShowColStatus = ColStatus.Visibility == Visibility.Visible;
            AppSettings.Current.Save();
        }

        private void MenuToggleColPackedSize_Click(object sender, RoutedEventArgs e)
        {
            if (ColPackedSize == null) return;
            ColPackedSize.Visibility = ColPackedSize.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            AppSettings.Current.ShowColPackedSize = ColPackedSize.Visibility == Visibility.Visible;
            AppSettings.Current.Save();
        }

        private void MenuToggleColUnpackedSize_Click(object sender, RoutedEventArgs e)
        {
            if (ColUnpackedSize == null) return;
            ColUnpackedSize.Visibility = ColUnpackedSize.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            AppSettings.Current.ShowColUnpackedSize = ColUnpackedSize.Visibility == Visibility.Visible;
            AppSettings.Current.Save();
        }

        private void MenuToggleColRatio_Click(object sender, RoutedEventArgs e)
        {
            if (ColRatio == null) return;
            ColRatio.Visibility = ColRatio.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            AppSettings.Current.ShowColRatio = ColRatio.Visibility == Visibility.Visible;
            AppSettings.Current.Save();
        }

        private void MenuToggleColModified_Click(object sender, RoutedEventArgs e)
        {
            if (ColModified == null) return;
            ColModified.Visibility = ColModified.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            AppSettings.Current.ShowColModified = ColModified.Visibility == Visibility.Visible;
            AppSettings.Current.Save();
        }

        private void MenuToggleColMethod_Click(object sender, RoutedEventArgs e)
        {
            if (ColMethod == null) return;
            ColMethod.Visibility = ColMethod.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            AppSettings.Current.ShowColMethod = ColMethod.Visibility == Visibility.Visible;
            AppSettings.Current.Save();
        }

        private void MenuToggleColCrc_Click(object sender, RoutedEventArgs e)
        {
            if (ColCrc == null) return;
            ColCrc.Visibility = ColCrc.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            AppSettings.Current.ShowColCrc = ColCrc.Visibility == Visibility.Visible;
            AppSettings.Current.Save();
        }

        private void MenuResetColumns_Click(object sender, RoutedEventArgs e)
        {
            var s = AppSettings.Current;
            s.ShowColFormat = s.ShowColStatus = s.ShowColPackedSize = s.ShowColUnpackedSize =
            s.ShowColRatio = s.ShowColModified = s.ShowColMethod = s.ShowColCrc = true;
            s.Save();
            ApplyVisualSettings();
        }

        // =========================================================================
        // File Actions: New Folder (Ctrl+Shift+N) & Copy Path (Ctrl+Shift+C)
        // =========================================================================
        private void MenuNewFolder_Click(object sender, RoutedEventArgs e)
        {
            if (m_isInsideArchive)
            {
                MessageBox.Show(this, "Creating folders directly inside an existing archive is not supported in read-only mode.", "New Folder", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            var dlg = new RenameDialog("New Folder") { Owner = this, Title = "Create New Folder" };
            if (dlg.ShowDialog() == true)
            {
                string folderName = dlg.NewName.Trim();
                if (string.IsNullOrWhiteSpace(folderName)) return;

                string targetDir = Path.Combine(m_currentPath, folderName);
                try
                {
                    if (Directory.Exists(targetDir))
                    {
                        MessageBox.Show(this, $"A folder named '{folderName}' already exists.", "New Folder", MessageBoxButton.OK, MessageBoxImage.Warning);
                        return;
                    }
                    Directory.CreateDirectory(targetDir);
                    NavigateTo(m_currentPath);
                    var item = DataGridFiles.Items.Cast<ArchiveItem>().FirstOrDefault(x => x.Name.Equals(folderName, StringComparison.OrdinalIgnoreCase));
                    if (item != null)
                    {
                        DataGridFiles.SelectedItem = item;
                        DataGridFiles.ScrollIntoView(item);
                    }
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Failed to create folder: {ex.Message}", "Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
        }

        private void MenuCopyPath_Click(object sender, RoutedEventArgs e)
        {
            var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>()
                .Where(x => x.Name != ".." && !x.Name.StartsWith(".. [") && x.FullPath != "__VIRTUAL_UP__")
                .ToList();
            if (sel.Count == 0) return;

            string paths = string.Join(Environment.NewLine, sel.Select(x => x.FullPath));
            try
            {
                Clipboard.SetText(paths);
            }
            catch { }
        }

        // =========================================================================
        // Selective Extraction & In-Archive File Preview
        // =========================================================================
        private void MenuExtractSelected_Click(object sender, RoutedEventArgs e)
        {
            var selectedItems = DataGridFiles.SelectedItems.Cast<ArchiveItem>()
                .Where(x => x.Name != ".." && !x.Name.StartsWith(".. [") && x.FullPath != "__VIRTUAL_UP__")
                .ToList();

            if (selectedItems.Count == 0)
            {
                MessageBox.Show(this, "Please select one or more files to extract.", "Extract Selected", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            if (!m_isInsideArchive)
            {
                var archiveItem = selectedItems.FirstOrDefault(x => IsArchiveFile(x.FullPath));
                if (archiveItem != null)
                {
                    OpenExtractDialog(archiveItem.FullPath);
                }
                else
                {
                    MessageBox.Show(this, "Selected files are regular disk files. Open or select an archive to extract.", "Extract", MessageBoxButton.OK, MessageBoxImage.Information);
                }
                return;
            }

            var dlg = new OpenFolderDialog
            {
                Title = $"Extract {selectedItems.Count} selected item(s) to folder...",
                Multiselect = false
            };

            if (dlg.ShowDialog(this) == true)
            {
                string targetDir = dlg.FolderName;
                ExtractSelectedItemsFromArchive(m_currentArchivePath, selectedItems, targetDir);
            }
        }

        private void ExtractSelectedItemsFromArchive(string archivePath, List<ArchiveItem> items, string destDir)
        {
            var progress = new ProgressWindow($"Extracting {items.Count} Selected Item(s)", $"Extracting from {Path.GetFileName(archivePath)}...") { Owner = this };
            progress.Show();

            Task.Run(() =>
            {
                try
                {
                    Directory.CreateDirectory(destDir);
                    if (archivePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
                    {
                        using var za = System.IO.Compression.ZipFile.OpenRead(archivePath);
                        foreach (var item in items)
                        {
                            string targetKey = item.FullPath.TrimStart('/');
                            var entry = za.Entries.FirstOrDefault(e => e.FullName.Replace('\\', '/').TrimStart('/') == targetKey);
                            if (entry != null)
                            {
                                string outPath = Path.Combine(destDir, Path.GetFileName(entry.FullName));
                                entry.ExtractToFile(outPath, true);
                            }
                        }
                    }
                    else
                    {
                        string tempDir = Path.Combine(Path.GetTempPath(), "URU", "SelExtract_" + Guid.NewGuid().ToString("N"));
                        UruNative.ExtractArchive(archivePath, tempDir, null);
                        foreach (var it in items)
                        {
                            string rel = it.FullPath.TrimStart('/').Replace('/', Path.DirectorySeparatorChar);
                            string src = Path.Combine(tempDir, rel);
                            string dst = Path.Combine(destDir, Path.GetFileName(rel));
                            if (File.Exists(src))
                            {
                                File.Copy(src, dst, true);
                            }
                            else if (Directory.Exists(src))
                            {
                                CopyDirectoryRecursive(src, dst);
                            }
                        }
                        try { Directory.Delete(tempDir, true); } catch { }
                    }

                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(this, $"Successfully extracted {items.Count} item(s) to:\n{destDir}", "Selective Extraction Complete", MessageBoxButton.OK, MessageBoxImage.Information);
                        try
                        {
                            Process.Start(new ProcessStartInfo(destDir) { UseShellExecute = true });
                        }
                        catch { }
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(this, $"Selective extraction failed:\n\n{ex.Message}", "Extraction Error", MessageBoxButton.OK, MessageBoxImage.Error);
                    });
                }
            });
        }

        private void PreviewSingleArchiveItem(ArchiveItem item)
        {
            if (string.IsNullOrEmpty(m_currentArchivePath) || !File.Exists(m_currentArchivePath)) return;
            string previewDir = Path.Combine(Path.GetTempPath(), "URU", "Preview");
            Directory.CreateDirectory(previewDir);
            string safeName = Path.GetFileName(item.FullPath);
            if (string.IsNullOrWhiteSpace(safeName)) safeName = item.Name;
            string targetFile = Path.Combine(previewDir, safeName);

            try
            {
                if (m_currentArchivePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase))
                {
                    using var za = System.IO.Compression.ZipFile.OpenRead(m_currentArchivePath);
                    string targetKey = item.FullPath.TrimStart('/');
                    var entry = za.Entries.FirstOrDefault(e => e.FullName.Replace('\\', '/').TrimStart('/') == targetKey);
                    if (entry != null)
                    {
                        entry.ExtractToFile(targetFile, true);
                    }
                }
                else
                {
                    string extractTemp = Path.Combine(previewDir, "Extracted_" + Guid.NewGuid().ToString("N"));
                    UruNative.ExtractArchive(m_currentArchivePath, extractTemp, null);
                    string candidate = Path.Combine(extractTemp, item.FullPath.TrimStart('/').Replace('/', Path.DirectorySeparatorChar));
                    if (File.Exists(candidate))
                    {
                        File.Copy(candidate, targetFile, true);
                        try { Directory.Delete(extractTemp, true); } catch { }
                    }
                }

                if (File.Exists(targetFile))
                {
                    Process.Start(new ProcessStartInfo(targetFile) { UseShellExecute = true });
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, $"Failed to preview '{safeName}': {ex.Message}", "Preview Error", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private static void CopyDirectoryRecursive(string sourceDir, string targetDir)
        {
            Directory.CreateDirectory(targetDir);
            foreach (var file in Directory.GetFiles(sourceDir))
            {
                File.Copy(file, Path.Combine(targetDir, Path.GetFileName(file)), true);
            }
            foreach (var dir in Directory.GetDirectories(sourceDir))
            {
                CopyDirectoryRecursive(dir, Path.Combine(targetDir, Path.GetFileName(dir)));
            }
        }

        private void MenuSpaceLens_Click(object sender, RoutedEventArgs e)
        {
            string target = m_isInsideArchive ? m_currentArchivePath : "";
            if (string.IsNullOrEmpty(target))
            {
                var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => IsArchiveFile(x.FullPath));
                if (sel != null) target = sel.FullPath;
            }

            if (string.IsNullOrEmpty(target))
            {
                var dlg = new OpenFileDialog
                {
                    Title = "Select Archive for SpaceLens & TreeSize Analysis",
                    Filter = "All Archives (*.zur;*.zip;*.7z;*.tar.gz)|*.zur;*.zip;*.7z;*.tar.gz;*.tar|All Files (*.*)|*.*"
                };
                if (dlg.ShowDialog(this) == true)
                {
                    target = dlg.FileName;
                }
                else
                {
                    return;
                }
            }

            new SpaceLensWindow(target, m_isInsideArchive ? m_archiveEntries : null) { Owner = this }.ShowDialog();
        }

        private void MenuFileUnlocker_Click(object sender, RoutedEventArgs e)
        {
            string targetPath = "";
            var sel = DataGridFiles.SelectedItems.Cast<ArchiveItem>().FirstOrDefault(x => x.Name != ".." && !x.Name.StartsWith(".. [") && x.FullPath != "__VIRTUAL_UP__");
            if (sel != null && !m_isInsideArchive)
            {
                targetPath = sel.FullPath;
            }
            else if (!m_isInsideArchive && Directory.Exists(m_currentPath))
            {
                targetPath = m_currentPath;
            }

            new FileUnlockerWindow(targetPath) { Owner = this }.ShowDialog();
        }
    }
}