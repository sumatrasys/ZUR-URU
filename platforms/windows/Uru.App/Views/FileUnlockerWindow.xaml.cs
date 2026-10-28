/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * URU MasterKey - Windows Restart Manager File & Handle Unlocker
 */

using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Media;
using Microsoft.Win32;

namespace UruApp.Views
{
    public class LockingProcessDto
    {
        public int ProcessId { get; set; }
        public string AppName { get; set; } = "";
        public string AppTypeString { get; set; } = "Application";
        public string WindowTitle { get; set; } = "";
        public string FullPath { get; set; } = "";
        public Process? RawProcess { get; set; }
    }

    public partial class FileUnlockerWindow : Window
    {
        private string m_targetPath;
        private readonly ObservableCollection<LockingProcessDto> m_lockingProcs = new();

        public FileUnlockerWindow(string targetPath)
        {
            InitializeComponent();
            m_targetPath = targetPath;
            TxtTargetPath.Text = m_targetPath;
            DataGridLockingProcs.ItemsSource = m_lockingProcs;
            Loaded += (s, e) => ScanFileLocks();
        }

        private void ScanFileLocks()
        {
            m_lockingProcs.Clear();
            if (string.IsNullOrWhiteSpace(m_targetPath) || (!File.Exists(m_targetPath) && !Directory.Exists(m_targetPath)))
            {
                TxtLockStatus.Text = "FILE NOT FOUND";
                BadgeLockStatus.Background = new SolidColorBrush(Color.FromRgb(0x2B, 0x1A, 0x24));
                BadgeLockStatus.BorderBrush = new SolidColorBrush(Color.FromRgb(0xE1, 0x1D, 0x48));
                return;
            }

            TxtLockStatus.Text = "SCANNING...";
            var procs = GetLockingProcesses(m_targetPath);

            foreach (var p in procs)
            {
                m_lockingProcs.Add(p);
            }

            if (m_lockingProcs.Count > 0)
            {
                TxtLockStatus.Text = $"🔒 LOCKED BY {m_lockingProcs.Count} PROCESS(ES)";
                BadgeLockStatus.Background = new SolidColorBrush(Color.FromRgb(0x3D, 0x12, 0x1B));
                BadgeLockStatus.BorderBrush = new SolidColorBrush(Color.FromRgb(0xE1, 0x1D, 0x48));
                TxtLockStatus.Foreground = new SolidColorBrush(Color.FromRgb(0xFD, 0xA4, 0xAF));
                BtnKillProcess.IsEnabled = true;
                BtnCloseGraceful.IsEnabled = true;
            }
            else
            {
                TxtLockStatus.Text = "🔓 NO LOCKS DETECTED (FILE UNLOCKED)";
                BadgeLockStatus.Background = new SolidColorBrush(Color.FromRgb(0x13, 0x2E, 0x22));
                BadgeLockStatus.BorderBrush = new SolidColorBrush(Color.FromRgb(0x10, 0xB9, 0x81));
                TxtLockStatus.Foreground = new SolidColorBrush(Color.FromRgb(0xA7, 0xF3, 0xD0));
                BtnKillProcess.IsEnabled = false;
                BtnCloseGraceful.IsEnabled = false;
            }
        }

        private static List<LockingProcessDto> GetLockingProcesses(string path)
        {
            var results = new List<LockingProcessDto>();
            string key = Guid.NewGuid().ToString();
            int res = RmStartSession(out uint sessionHandle, 0, key);
            if (res != 0) return results;

            try
            {
                string[] resources = new string[] { path };
                res = RmRegisterResources(sessionHandle, (uint)resources.Length, resources, 0, null, 0, null);
                if (res != 0) return results;

                uint procInfoNeeded = 0;
                uint procInfo = 0;
                uint rebootReasons = 0;

                res = RmGetList(sessionHandle, out procInfoNeeded, ref procInfo, null, out rebootReasons);
                if (res == 234 /* ERROR_MORE_DATA */ && procInfoNeeded > 0)
                {
                    var processInfo = new RM_PROCESS_INFO[procInfoNeeded];
                    procInfo = procInfoNeeded;
                    res = RmGetList(sessionHandle, out procInfoNeeded, ref procInfo, processInfo, out rebootReasons);
                    if (res == 0)
                    {
                        for (int i = 0; i < procInfo; i++)
                        {
                            int pid = processInfo[i].Process.dwProcessId;
                            string appName = processInfo[i].strAppName;
                            string appType = processInfo[i].ApplicationType.ToString();
                            string windowTitle = "";
                            string fullPath = "";
                            Process? p = null;

                            try
                            {
                                p = Process.GetProcessById(pid);
                                windowTitle = p.MainWindowTitle;
                                fullPath = p.MainModule?.FileName ?? "";
                            }
                            catch { }

                            results.Add(new LockingProcessDto
                            {
                                ProcessId = pid,
                                AppName = string.IsNullOrWhiteSpace(appName) && p != null ? p.ProcessName : appName,
                                AppTypeString = appType,
                                WindowTitle = windowTitle,
                                FullPath = fullPath,
                                RawProcess = p
                            });
                        }
                    }
                }
            }
            finally
            {
                RmEndSession(sessionHandle);
            }

            return results;
        }

        private void BtnKillProcess_Click(object sender, RoutedEventArgs e)
        {
            var selected = DataGridLockingProcs.SelectedItems.Cast<LockingProcessDto>().ToList();
            if (selected.Count == 0) selected = new List<LockingProcessDto>(m_lockingProcs);
            if (selected.Count == 0) return;

            var confirm = MessageBox.Show(this,
                $"Are you sure you want to terminate {selected.Count} locking process(es)?\n\nTerminating unsaved applications may cause data loss.",
                "Confirm Process Termination", MessageBoxButton.YesNo, MessageBoxImage.Warning);

            if (confirm != MessageBoxResult.Yes) return;

            int killed = 0;
            foreach (var item in selected)
            {
                try
                {
                    var p = Process.GetProcessById(item.ProcessId);
                    p.Kill();
                    p.WaitForExit(1000);
                    killed++;
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, $"Could not terminate {item.AppName} (PID {item.ProcessId}):\n{ex.Message}", "Kill Error", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }

            MessageBox.Show(this, $"Successfully terminated {killed} process(es). File handle is now released.", "Unlocked", MessageBoxButton.OK, MessageBoxImage.Information);
            ScanFileLocks();
        }

        private void BtnCloseGraceful_Click(object sender, RoutedEventArgs e)
        {
            var selected = DataGridLockingProcs.SelectedItems.Cast<LockingProcessDto>().ToList();
            if (selected.Count == 0) selected = new List<LockingProcessDto>(m_lockingProcs);
            if (selected.Count == 0) return;

            int closed = 0;
            foreach (var item in selected)
            {
                try
                {
                    var p = Process.GetProcessById(item.ProcessId);
                    if (p.CloseMainWindow())
                    {
                        p.WaitForExit(2000);
                        closed++;
                    }
                }
                catch { }
            }

            MessageBox.Show(this, $"Sent graceful close message to {closed} application(s).", "Graceful Close", MessageBoxButton.OK, MessageBoxImage.Information);
            ScanFileLocks();
        }

        private void BtnDeleteOnReboot_Click(object sender, RoutedEventArgs e)
        {
            if (string.IsNullOrEmpty(m_targetPath) || (!File.Exists(m_targetPath) && !Directory.Exists(m_targetPath)))
            {
                MessageBox.Show(this, "Target file does not exist.", "Notice", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }

            bool ok = MoveFileEx(m_targetPath, null, MOVEFILE_DELAY_UNTIL_REBOOT);
            if (ok)
            {
                BannerPendingReboot.Visibility = Visibility.Visible;
                MessageBox.Show(this,
                    $"The file:\n{m_targetPath}\n\nhas been registered with the Windows Kernel to be permanently deleted on the next system restart (PendingFileRenameOperations).",
                    "Scheduled for Deletion", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            else
            {
                int err = Marshal.GetLastWin32Error();
                MessageBox.Show(this, $"Failed to schedule deletion on reboot (Win32 Error: {err}). Please run URU as Administrator.", "Error", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void BtnBrowseTarget_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new OpenFileDialog
            {
                Title = "Select File to Inspect Locks",
                Multiselect = false
            };

            if (dlg.ShowDialog(this) == true)
            {
                m_targetPath = dlg.FileName;
                TxtTargetPath.Text = m_targetPath;
                ScanFileLocks();
            }
        }

        private void BtnRescan_Click(object sender, RoutedEventArgs e) => ScanFileLocks();
        private void BtnClose_Click(object sender, RoutedEventArgs e) => Close();

        // Win32 Restart Manager P/Invoke Signatures
        [DllImport("rstrtmgr.dll", CharSet = CharSet.Unicode)]
        private static extern int RmStartSession(out uint pSessionHandle, int dwSessionFlags, string strSessionKey);

        [DllImport("rstrtmgr.dll")]
        private static extern int RmEndSession(uint pSessionHandle);

        [DllImport("rstrtmgr.dll", CharSet = CharSet.Unicode)]
        private static extern int RmRegisterResources(uint pSessionHandle, uint nFiles, string[]? rgsFileNames, uint nApplications, [In] RM_UNIQUE_PROCESS[]? rgApplications, uint nServices, string[]? rgsServiceNames);

        [DllImport("rstrtmgr.dll", CharSet = CharSet.Auto)]
        private static extern int RmGetList(uint dwSessionHandle, out uint pnProcInfoNeeded, ref uint pnProcInfo, [In, Out] RM_PROCESS_INFO[]? rgAffectedApps, out uint lpdwRebootReasons);

        [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
        private static extern bool MoveFileEx(string lpExistingFileName, string? lpNewFileName, int dwFlags);
        private const int MOVEFILE_DELAY_UNTIL_REBOOT = 0x00000004;

        [StructLayout(LayoutKind.Sequential)]
        private struct RM_UNIQUE_PROCESS
        {
            public int dwProcessId;
            public System.Runtime.InteropServices.ComTypes.FILETIME ProcessStartTime;
        }

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct RM_PROCESS_INFO
        {
            public RM_UNIQUE_PROCESS Process;
            [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 256)]
            public string strAppName;
            [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 64)]
            public string strServiceShortName;
            public RM_APP_TYPE ApplicationType;
            public uint AppStatus;
            public uint TSSessionId;
            [MarshalAs(UnmanagedType.Bool)]
            public bool bRestartable;
        }

        private enum RM_APP_TYPE
        {
            RmUnknownApp = 0,
            RmMainWindow = 1,
            RmOtherWindow = 2,
            RmService = 3,
            RmExplorer = 4,
            RmConsole = 5,
            RmCritical = 1000
        }
    }
}
