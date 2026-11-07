/*
 * Project Architect: Saleesh (https://github.com/saleesh4u)
 * Contact: https://github.com/saleesh4u
 */

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows;

namespace UruApp
{
    public partial class App : Application
    {
        public static string[] StartupArgs { get; private set; } = Array.Empty<string>();

        private static DateTime s_lastExceptionTime = DateTime.MinValue;
        private static int s_consecutiveExceptionCount = 0;

        private void Application_Startup(object sender, StartupEventArgs e)
        {
            DispatcherUnhandledException += (s, args) =>
            {
                try
                {
                    File.AppendAllText(Path.Combine(Path.GetTempPath(), "uru_crash.log"),
                        $"[DispatcherUnhandledException] {DateTime.Now}: {args.Exception}\n");
                }
                catch { }

                var now = DateTime.Now;
                if ((now - s_lastExceptionTime).TotalSeconds < 1.5)
                {
                    s_consecutiveExceptionCount++;
                }
                else
                {
                    s_consecutiveExceptionCount = 1;
                }
                s_lastExceptionTime = now;

                if (s_consecutiveExceptionCount <= 2)
                {
                    MessageBox.Show($"An unexpected error occurred in URU - Universal aRchiving Utility:\n\n{args.Exception.Message}\n\nType: {args.Exception.GetType().Name}",
                        "URU - Universal aRchiving Utility", MessageBoxButton.OK, MessageBoxImage.Warning);
                }
                args.Handled = true;
            };

            AppDomain.CurrentDomain.UnhandledException += (s, args) =>
            {
                try
                {
                    File.AppendAllText(Path.Combine(Path.GetTempPath(), "uru_crash.log"),
                        $"[AppDomain.UnhandledException] {DateTime.Now}: {args.ExceptionObject}\n");
                }
                catch { }
                if (args.ExceptionObject is Exception ex)
                {
                    MessageBox.Show($"Critical error in URU - Universal aRchiving Utility:\n\n{ex.Message}",
                        "URU - Universal aRchiving Utility - Fatal", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            };

            var cmdArgs = Environment.GetCommandLineArgs();
            var rawArgs = (cmdArgs.Length > 1) ? cmdArgs.Skip(1).ToArray() : e.Args;
            StartupArgs = NormalizeArgs(rawArgs);

            // Handle background right-click operations with visual progress bar dialog
            if (StartupArgs.Length > 0 && IsProgressOperation(StartupArgs))
            {
                ShutdownMode = ShutdownMode.OnExplicitShutdown;
                try
                {
                    UruApp.Models.LanguageManager.Current.InitializeFromSettings();
                }
                catch { }

                try
                {
                    ExecuteProgressOperation(StartupArgs);
                }
                catch (Exception ex)
                {
                    try
                    {
                        File.AppendAllText(Path.Combine(Path.GetTempPath(), "uru_crash.log"),
                            $"[ExecuteProgressOperation] {DateTime.Now}: {ex}\n");
                    }
                    catch { }
                    Shutdown();
                }
                return;
            }

            try
            {
                UruApp.Models.LanguageManager.Current.InitializeFromSettings();
            }
            catch { }

            MainWindow mainWin = new MainWindow();
            mainWin.Show();

            if (StartupArgs.Length > 0)
            {
                mainWin.ProcessCommandLine(StartupArgs);
            }
        }

        private void Application_Exit(object sender, ExitEventArgs e)
        {
            try
            {
                UruApp.Native.UruCloudFilterMount.UnmountAll();
                UruApp.Native.UruNative.CleanupDanglingVirtualDrives();
            }
            catch { }
        }

        private static string[] NormalizeArgs(string[] rawArgs)
        {
            var list = new List<string>();
            foreach (var arg in rawArgs)
            {
                if (string.IsNullOrWhiteSpace(arg)) continue;
                if (arg.Contains("--progress-") || arg.Contains("/add-") || arg.Contains("/extract"))
                {
                    var matches = Regex.Matches(arg, @"[\""].+?[\""]|[^ ]+");
                    foreach (Match m in matches)
                    {
                        string val = m.Value.Trim().Trim('"');
                        if (!string.IsNullOrEmpty(val)) list.Add(val);
                    }
                }
                else
                {
                    list.Add(arg.Trim().Trim('"'));
                }
            }
            return list.ToArray();
        }

        private static bool IsProgressOperation(string[] args)
        {
            if (args.Length == 0) return false;
            foreach (var a in args)
            {
                string v = a.Trim().ToLowerInvariant();
                if (v == "--progress-add" || v == "/add-zur" || v == "/add-zip" ||
                    v == "--progress-extract" || v == "/extract-here" || v == "/extract" ||
                    v == "--progress-test" || v == "/test")
                {
                    return true;
                }
            }
            return false;
        }

        private void ExecuteProgressOperation(string[] args)
        {
            int verbIdx = -1;
            string verb = "";
            for (int i = 0; i < args.Length; i++)
            {
                string v = args[i].Trim().ToLowerInvariant();
                if (v == "--progress-add" || v == "/add-zur" || v == "/add-zip" ||
                    v == "--progress-extract" || v == "/extract-here" || v == "/extract" ||
                    v == "--progress-test" || v == "/test")
                {
                    verbIdx = i;
                    verb = v;
                    break;
                }
            }

            if (verbIdx == -1) { Shutdown(); return; }

            if (verb == "--progress-add" || verb == "/add-zur" || verb == "/add-zip")
            {
                if (args.Length <= verbIdx + 1) { Shutdown(); return; }
                string target;
                var items = new List<string>();

                if (verb == "--progress-add")
                {
                    target = args[verbIdx + 1];
                    for (int i = verbIdx + 2; i < args.Length; i++)
                    {
                        if (!string.IsNullOrWhiteSpace(args[i])) items.Add(args[i]);
                    }
                    if (items.Count == 0) items.Add(target);
                }
                else
                {
                    string source = args[verbIdx + 1];
                    string parent = Path.GetDirectoryName(source) ?? @"C:\";
                    string baseName = Path.GetFileNameWithoutExtension(source);
                    string ext = (verb == "/add-zip") ? ".zip" : ".zur";
                    target = Path.Combine(parent, baseName + ext);
                    items.Add(source);
                }

                RunCompressionProgress(target, items);
            }
            else if (verb == "--progress-extract" || verb == "/extract-here" || verb == "/extract")
            {
                if (args.Length <= verbIdx + 1) { Shutdown(); return; }
                string archivePath = args[verbIdx + 1];
                string destDir;

                if (verb == "--progress-extract")
                {
                    destDir = (args.Length > verbIdx + 2) ? args[verbIdx + 2] : ".";
                }
                else if (verb == "/extract")
                {
                    string parent = Path.GetDirectoryName(archivePath) ?? @"C:\";
                    string baseName = Path.GetFileNameWithoutExtension(archivePath);
                    destDir = Path.Combine(parent, baseName);
                }
                else // /extract-here
                {
                    destDir = Path.GetDirectoryName(archivePath) ?? ".";
                }

                RunExtractionProgress(archivePath, destDir);
            }
            else if (verb == "--progress-test" || verb == "/test")
            {
                if (args.Length <= verbIdx + 1) { Shutdown(); return; }
                RunVerifyProgress(args[verbIdx + 1]);
            }
            else
            {
                Shutdown();
            }
        }

        private void RunCompressionProgress(string target, List<string> items)
        {
            string fileName = Path.GetFileName(target);
            var progress = new UruApp.Views.ProgressWindow($"Compressing to {fileName}", $"Scanning {items.Count} items...")
            {
                WindowStartupLocation = WindowStartupLocation.CenterScreen
            };
            MainWindow = progress;
            progress.Show();

            Task.Run(async () =>
            {
                try
                {
                    long totalInputBytes = 0;
                    foreach (var item in items)
                    {
                        if (File.Exists(item))
                        {
                            try { totalInputBytes += new FileInfo(item).Length; } catch { }
                        }
                        else if (Directory.Exists(item))
                        {
                            try
                            {
                                foreach (var f in Directory.EnumerateFiles(item, "*", SearchOption.AllDirectories))
                                {
                                    try { totalInputBytes += new FileInfo(f).Length; } catch { }
                                }
                            }
                            catch { }
                        }
                    }

                    string ext = Path.GetExtension(target).ToLowerInvariant();
                    string format = ext == ".zip" ? "zip" : "zur";
                    int level = ext == ".zip" ? 6 : 16;

                    var cts = progress.CancellationSource;

                    var compressTask = Task.Run(() =>
                    {
                        UruApp.Native.UruNative.CreateArchive(target, items.ToArray(), format, level, null);
                    }, cts.Token);

                    var sw = Stopwatch.StartNew();
                    double expectedOut = Math.Max(128 * 1024, totalInputBytes * (format == "zip" ? 0.65 : 0.45));

                    while (!compressTask.IsCompleted)
                    {
                        if (cts.IsCancellationRequested) break;

                        await Task.Delay(80);

                        long currentOut = 0;
                        if (File.Exists(target))
                        {
                            try { currentOut = new FileInfo(target).Length; } catch { }
                        }

                        double elapsedSec = sw.Elapsed.TotalSeconds;
                        double rawRatioPercent = (currentOut / expectedOut) * 92.0;
                        double timeCurvePercent = (1.0 - Math.Exp(-elapsedSec / 3.5)) * 85.0;
                        int displayPercent = Math.Clamp((int)Math.Max(rawRatioPercent, timeCurvePercent), 4, 96);

                        string statusText = totalInputBytes > 0
                            ? $"Packing {items.Count} items ({currentOut / (1024.0 * 1024.0):F2} MB written)..."
                            : "Writing compressed archive stream...";

                        progress.UpdateProgress(statusText, displayPercent);
                    }

                    if (cts.IsCancellationRequested)
                    {
                        try { if (File.Exists(target)) File.Delete(target); } catch { }
                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            Shutdown();
                        });
                        return;
                    }

                    await compressTask;

                    progress.UpdateProgress($"Finished successfully: {fileName}", 100);
                    await Task.Delay(400);

                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        Shutdown();
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show($"Failed to create archive '{fileName}':\n\n{ex.Message}",
                            "URU Error", MessageBoxButton.OK, MessageBoxImage.Error);
                        Shutdown();
                    });
                }
            });
        }

        private void RunExtractionProgress(string archivePath, string destDir)
        {
            string fileName = Path.GetFileName(archivePath);
            var progress = new UruApp.Views.ProgressWindow($"Extracting {fileName}", $"Extracting to {destDir}...")
            {
                WindowStartupLocation = WindowStartupLocation.CenterScreen
            };
            MainWindow = progress;
            progress.Show();

            Task.Run(async () =>
            {
                try
                {
                    if (destDir == "." || string.IsNullOrWhiteSpace(destDir))
                    {
                        destDir = Path.GetDirectoryName(archivePath) ?? Directory.GetCurrentDirectory();
                    }

                    var cts = progress.CancellationSource;

                    var extractTask = Task.Run(() =>
                    {
                        UruApp.Native.UruNative.ExtractArchive(archivePath, destDir, null);
                    }, cts.Token);

                    var sw = Stopwatch.StartNew();

                    while (!extractTask.IsCompleted)
                    {
                        if (cts.IsCancellationRequested) break;

                        await Task.Delay(80);

                        double elapsedSec = sw.Elapsed.TotalSeconds;
                        double timeCurvePercent = (1.0 - Math.Exp(-elapsedSec / 2.5)) * 92.0;
                        int displayPercent = Math.Clamp((int)timeCurvePercent, 5, 96);

                        progress.UpdateProgress($"Unpacking {fileName}...", displayPercent);
                    }

                    if (cts.IsCancellationRequested)
                    {
                        Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            Shutdown();
                        });
                        return;
                    }

                    await extractTask;

                    progress.UpdateProgress("Extraction completed successfully!", 100);
                    await Task.Delay(400);

                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        Shutdown();
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show($"Failed to extract '{fileName}':\n\n{ex.Message}",
                            "URU Error", MessageBoxButton.OK, MessageBoxImage.Error);
                        Shutdown();
                    });
                }
            });
        }

        private void RunVerifyProgress(string archivePath)
        {
            string fileName = Path.GetFileName(archivePath);
            var progress = new UruApp.Views.ProgressWindow($"Testing Archive: {fileName}", "Verifying cryptographic integrity...")
            {
                WindowStartupLocation = WindowStartupLocation.CenterScreen
            };
            MainWindow = progress;
            progress.Show();

            Task.Run(async () =>
            {
                try
                {
                    var cts = progress.CancellationSource;
                    var testTask = Task.Run(() => UruApp.Native.UruNative.VerifyArchive(archivePath), cts.Token);
                    var sw = Stopwatch.StartNew();

                    while (!testTask.IsCompleted)
                    {
                        if (cts.IsCancellationRequested) break;
                        await Task.Delay(80);
                        double elapsedSec = sw.Elapsed.TotalSeconds;
                        int displayPercent = Math.Clamp((int)((1.0 - Math.Exp(-elapsedSec / 2.0)) * 92.0), 5, 96);
                        progress.UpdateProgress("Auditing cryptographic frame hashes...", displayPercent);
                    }

                    if (cts.IsCancellationRequested)
                    {
                        Dispatcher.Invoke(() => { progress.Close(); Shutdown(); });
                        return;
                    }

                    var res = await testTask;
                    progress.UpdateProgress("Verification completed!", 100);
                    await Task.Delay(300);

                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        if (res.Success)
                        {
                            MessageBox.Show($"Archive integrity test PASSED (100% OK).\n\nRoot Hash: {res.RootHash}",
                                "Test Passed - URU", MessageBoxButton.OK, MessageBoxImage.Information);
                        }
                        else
                        {
                            MessageBox.Show($"Archive integrity test FAILED:\n\n{res.ErrorMessage}",
                                "Test Failed - URU", MessageBoxButton.OK, MessageBoxImage.Warning);
                        }
                        Shutdown();
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show($"Failed to test archive '{fileName}':\n\n{ex.Message}",
                            "URU Error", MessageBoxButton.OK, MessageBoxImage.Error);
                        Shutdown();
                    });
                }
            });
        }
    }
}
