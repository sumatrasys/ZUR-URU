/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Saleesh — Sumatra Singularity
 */

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using Microsoft.Win32;
using UruApp.Native;
using UruApp.Views;

namespace UruApp.Models
{
    public enum SelectionKind
    {
        EmptySpace,
        InsideArchive,
        SingleArchive,
        SingleFolderOrFile,
        MultipleArchives,
        MultipleFoldersOrFiles,
        MixedSelection
    }

    public enum CollisionPolicy
    {
        Ask,
        Overwrite,
        Skip,
        AutoRename
    }

    public sealed class SelectionProfile
    {
        private static readonly string[] CompoundTarExts =
        {
            ".tar.gz", ".tar.zst", ".tar.bz2", ".tar.xz", ".tar.lz4"
        };

        private static readonly HashSet<string> ArchiveExts = new(StringComparer.OrdinalIgnoreCase)
        {
            ".zur", ".zip", ".tar", ".tgz", ".tzst", ".7z", ".rar", ".gz", ".xz", ".bz2", ".zst", ".iso", ".cab", ".wim"
        };

        public SelectionKind Kind { get; init; }
        public List<ArchiveItem> Items { get; init; } = new();
        public List<string> AllPaths { get; init; } = new();
        public List<string> ArchivePaths { get; init; } = new();
        public List<string> NonArchivePaths { get; init; } = new();
        public bool SingleItemIsDirectory { get; init; }
        public string SingleItemDisplayName { get; init; } = "Item";
        public string SingleArchiveStem { get; init; } = "Archive";
        public string MergedArchiveDefaultName { get; init; } = "Archive.zur";
        public string MergedArchiveDefaultZipName { get; init; } = "Archive.zip";

        public static bool IsArchiveFile(string path)
        {
            if (string.IsNullOrWhiteSpace(path)) return false;
            try
            {
                if (Directory.Exists(path)) return false;
            }
            catch { }

            foreach (var comp in CompoundTarExts)
            {
                if (path.EndsWith(comp, StringComparison.OrdinalIgnoreCase)) return true;
            }
            string ext = Path.GetExtension(path);
            return !string.IsNullOrEmpty(ext) && ArchiveExts.Contains(ext);
        }

        public static string GetCleanArchiveStem(string path)
        {
            string fileName = Path.GetFileName(path.TrimEnd('\\', '/'));
            if (string.IsNullOrEmpty(fileName)) return "Archive";

            foreach (var comp in CompoundTarExts)
            {
                if (fileName.EndsWith(comp, StringComparison.OrdinalIgnoreCase))
                {
                    return fileName.Substring(0, fileName.Length - comp.Length);
                }
            }

            string stem = Path.GetFileNameWithoutExtension(fileName);
            return string.IsNullOrEmpty(stem) ? fileName : stem;
        }

        public static string GetItemArchiveBaseName(string path)
        {
            string trimmed = path.TrimEnd('\\', '/');
            string fileName = Path.GetFileName(trimmed);
            if (string.IsNullOrEmpty(fileName)) return "Archive";

            try
            {
                if (Directory.Exists(trimmed))
                {
                    return fileName;
                }
            }
            catch { }

            string stem = Path.GetFileNameWithoutExtension(fileName);
            return string.IsNullOrEmpty(stem) ? fileName : stem;
        }

        public static string GetParentFolderArchiveBaseName(IEnumerable<string> paths, string fallbackDir)
        {
            string? first = paths.FirstOrDefault();
            string parent = "";
            if (!string.IsNullOrEmpty(first))
            {
                parent = Path.GetDirectoryName(first.TrimEnd('\\', '/')) ?? "";
            }
            if (string.IsNullOrEmpty(parent)) parent = fallbackDir;
            string folderName = Path.GetFileName(parent.TrimEnd('\\', '/'));
            return string.IsNullOrWhiteSpace(folderName) ? "Archive" : folderName;
        }

        public static SelectionProfile Classify(IEnumerable<ArchiveItem> rawSelected, bool isInsideArchive, string currentDir)
        {
            if (isInsideArchive)
            {
                var insideItems = rawSelected
                    .Where(x => x.Name != ".." && !x.Name.StartsWith(".. [") && x.FullPath != "__VIRTUAL_UP__")
                    .ToList();
                return new SelectionProfile
                {
                    Kind = SelectionKind.InsideArchive,
                    Items = insideItems,
                    AllPaths = insideItems.Select(x => x.FullPath).ToList()
                };
            }

            var filtered = rawSelected
                .Where(x => x.Name != ".." && !x.Name.StartsWith(".. [") && x.FullPath != "__VIRTUAL_UP__" && !string.IsNullOrWhiteSpace(x.FullPath))
                .ToList();

            var allPaths = filtered.Select(x => x.FullPath).ToList();
            return ClassifyPaths(allPaths, filtered, currentDir);
        }

        public static SelectionProfile ClassifyPaths(IReadOnlyList<string> paths, List<ArchiveItem>? items = null, string currentDir = "")
        {
            if (paths.Count == 0)
            {
                string dirBase = string.IsNullOrWhiteSpace(currentDir) ? "Archive" : Path.GetFileName(currentDir.TrimEnd('\\', '/'));
                if (string.IsNullOrWhiteSpace(dirBase)) dirBase = "Archive";
                return new SelectionProfile
                {
                    Kind = SelectionKind.EmptySpace,
                    SingleItemDisplayName = dirBase,
                    MergedArchiveDefaultName = $"{dirBase}.zur",
                    MergedArchiveDefaultZipName = $"{dirBase}.zip"
                };
            }

            var archives = new List<string>();
            var nonArchives = new List<string>();
            foreach (var p in paths)
            {
                if (IsArchiveFile(p)) archives.Add(p);
                else nonArchives.Add(p);
            }

            if (paths.Count == 1)
            {
                string p = paths[0];
                bool isDir = Directory.Exists(p.TrimEnd('\\', '/'));
                if (archives.Count == 1)
                {
                    string stem = GetCleanArchiveStem(p);
                    return new SelectionProfile
                    {
                        Kind = SelectionKind.SingleArchive,
                        Items = items ?? new List<ArchiveItem>(),
                        AllPaths = paths.ToList(),
                        ArchivePaths = archives,
                        SingleItemIsDirectory = false,
                        SingleItemDisplayName = Path.GetFileName(p),
                        SingleArchiveStem = stem,
                        MergedArchiveDefaultName = $"{stem}.zur",
                        MergedArchiveDefaultZipName = $"{stem}.zip"
                    };
                }
                else
                {
                    string baseName = GetItemArchiveBaseName(p);
                    return new SelectionProfile
                    {
                        Kind = SelectionKind.SingleFolderOrFile,
                        Items = items ?? new List<ArchiveItem>(),
                        AllPaths = paths.ToList(),
                        NonArchivePaths = nonArchives,
                        SingleItemIsDirectory = isDir,
                        SingleItemDisplayName = Path.GetFileName(p.TrimEnd('\\', '/')),
                        SingleArchiveStem = baseName,
                        MergedArchiveDefaultName = $"{baseName}.zur",
                        MergedArchiveDefaultZipName = $"{baseName}.zip"
                    };
                }
            }

            string mergedBase = GetParentFolderArchiveBaseName(paths, currentDir);
            SelectionKind kind = archives.Count == paths.Count
                ? SelectionKind.MultipleArchives
                : nonArchives.Count == paths.Count
                    ? SelectionKind.MultipleFoldersOrFiles
                    : SelectionKind.MixedSelection;

            return new SelectionProfile
            {
                Kind = kind,
                Items = items ?? new List<ArchiveItem>(),
                AllPaths = paths.ToList(),
                ArchivePaths = archives,
                NonArchivePaths = nonArchives,
                MergedArchiveDefaultName = $"{mergedBase}.zur",
                MergedArchiveDefaultZipName = $"{mergedBase}.zip"
            };
        }
    }

    public static class BatchWorkflowService
    {
        public static List<string> LoadBatchListFile(string listPath)
        {
            var result = new List<string>();
            if (!File.Exists(listPath)) return result;
            foreach (var line in File.ReadAllLines(listPath))
            {
                string trimmed = line.Trim().Trim('"');
                if (!string.IsNullOrWhiteSpace(trimmed))
                {
                    result.Add(trimmed);
                }
            }
            return result;
        }

        public static void RunBatchCompressSingle(
            Window? owner,
            IReadOnlyList<string> inputPaths,
            string targetArchivePath,
            string format,
            int level = -1,
            string? password = null,
            bool shutdownOnComplete = false,
            Action? onSuccessUi = null)
        {
            if (inputPaths.Count == 0)
            {
                if (shutdownOnComplete) Application.Current.Shutdown();
                return;
            }

            if (level < 0) level = format == "zip" ? 6 : 16;
            string archiveName = Path.GetFileName(targetArchivePath);

            var progress = new ProgressWindow($"Compressing to {archiveName}", $"Packing {inputPaths.Count} selected item(s)...")
            {
                Owner = owner,
                WindowStartupLocation = owner != null ? WindowStartupLocation.CenterOwner : WindowStartupLocation.CenterScreen
            };
            progress.Show();

            Task.Run(async () =>
            {
                try
                {
                    var cts = progress.CancellationSource;
                    long totalBytes = EstimateTotalBytes(inputPaths);
                    var sw = Stopwatch.StartNew();

                    var compressTask = Task.Run(() =>
                    {
                        UruNative.CreateArchive(targetArchivePath, inputPaths.ToArray(), format, level, 0, password, false, null);
                    }, cts.Token);

                    while (!compressTask.IsCompleted)
                    {
                        if (cts.IsCancellationRequested) break;
                        await Task.Delay(80);
                        long outBytes = File.Exists(targetArchivePath) ? SafeFileLen(targetArchivePath) : 0;
                        int pct = EstimatePercent(outBytes, totalBytes, sw.Elapsed.TotalSeconds, format);
                        progress.UpdateBatchProgress($"Packing {inputPaths.Count} item(s) ({outBytes / (1024.0 * 1024.0):F2} MB)...", pct, pct, $"{outBytes / (1024.0 * 1024.0):F1} MB");
                    }

                    if (cts.IsCancellationRequested)
                    {
                        TryDeleteFile(targetArchivePath);
                        progress.Dispatcher.Invoke(() =>
                        {
                            progress.Close();
                            if (shutdownOnComplete) Application.Current.Shutdown();
                        });
                        return;
                    }

                    await compressTask;
                    progress.UpdateBatchProgress($"Completed: {archiveName}", 100, 100);
                    await Task.Delay(300);

                    progress.Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        onSuccessUi?.Invoke();
                        MessageBox.Show(owner, $"Archive created successfully!\n\nOutput: {targetArchivePath}", "Compression Complete", MessageBoxButton.OK, MessageBoxImage.Information);
                        if (shutdownOnComplete) Application.Current.Shutdown();
                    });
                }
                catch (Exception ex)
                {
                    TryDeleteFile(targetArchivePath);
                    progress.Dispatcher.Invoke(() =>
                    {
                        progress.Close();
                        MessageBox.Show(owner, $"Compression failed:\n\n{ex.Message}", "URU Error", MessageBoxButton.OK, MessageBoxImage.Error);
                        if (shutdownOnComplete) Application.Current.Shutdown();
                    });
                }
            });
        }

        public static void RunBatchCompressSeparate(
            Window? owner,
            IReadOnlyList<string> inputPaths,
            string format,
            int level = -1,
            string? outputDir = null,
            bool testAfter = false,
            bool deleteAfter = false,
            bool shutdownOnComplete = false,
            Action? onCompleteUi = null)
        {
            if (inputPaths.Count == 0)
            {
                if (shutdownOnComplete) Application.Current.Shutdown();
                return;
            }

            if (level < 0) level = format == "zip" ? 6 : 16;
            string ext = format.StartsWith('.') ? format : "." + format;
            int total = inputPaths.Count;

            var progress = new ProgressWindow($"Batch Compressing {total} Items to Separate {ext.ToUpperInvariant()} Archives", $"Preparing queue (0 / {total})...")
            {
                Owner = owner,
                WindowStartupLocation = owner != null ? WindowStartupLocation.CenterOwner : WindowStartupLocation.CenterScreen
            };
            progress.Show();

            Task.Run(async () =>
            {
                int succeeded = 0;
                var failures = new List<string>();
                string? lastOutDir = null;
                var cts = progress.CancellationSource;

                for (int idx = 0; idx < total; idx++)
                {
                    if (cts.IsCancellationRequested) break;

                    string src = inputPaths[idx];
                    string parent = !string.IsNullOrWhiteSpace(outputDir)
                        ? outputDir
                        : (Path.GetDirectoryName(src.TrimEnd('\\', '/')) ?? Directory.GetCurrentDirectory());
                    Directory.CreateDirectory(parent);
                    lastOutDir = parent;

                    string stem = SelectionProfile.GetItemArchiveBaseName(src);
                    string target = MakeUniqueFilePath(Path.Combine(parent, stem + ext));
                    string label = Path.GetFileName(src.TrimEnd('\\', '/'));

                    int baseOverall = (int)((idx * 100.0) / total);
                    progress.UpdateBatchProgress($"[{idx + 1}/{total}] Compressing '{label}' → {Path.GetFileName(target)}", 5, Math.Max(2, baseOverall), $"{idx}/{total} items");

                    try
                    {
                        var itemBytes = EstimateTotalBytes(new[] { src });
                        var sw = Stopwatch.StartNew();
                        var t = Task.Run(() => UruNative.CreateArchive(target, new[] { src }, format.TrimStart('.'), level, 0, null, false, null), cts.Token);

                        while (!t.IsCompleted)
                        {
                            if (cts.IsCancellationRequested) break;
                            await Task.Delay(70);
                            long curOut = File.Exists(target) ? SafeFileLen(target) : 0;
                            int itemPct = EstimatePercent(curOut, itemBytes, sw.Elapsed.TotalSeconds, format.TrimStart('.'));
                            int overallPct = (int)(((idx + (itemPct / 100.0)) * 100.0) / total);
                            progress.UpdateBatchProgress($"[{idx + 1}/{total}] Compressing '{label}'...", itemPct, Math.Clamp(overallPct, 1, 99), $"{idx + 1}/{total} items");
                        }

                        if (cts.IsCancellationRequested)
                        {
                            TryDeleteFile(target);
                            break;
                        }

                        await t;

                        if (testAfter)
                        {
                            var vr = UruNative.VerifyArchive(target);
                            if (!vr.Success)
                            {
                                throw new InvalidOperationException($"Post-archive verification failed: {vr.ErrorMessage}");
                            }
                        }

                        if (deleteAfter)
                        {
                            try
                            {
                                if (File.Exists(src)) File.Delete(src);
                                else if (Directory.Exists(src)) Directory.Delete(src, true);
                            }
                            catch { }
                        }

                        succeeded++;
                    }
                    catch (Exception ex)
                    {
                        TryDeleteFile(target);
                        failures.Add($"• {label}: {ex.Message}");
                    }
                }

                progress.UpdateBatchProgress(cts.IsCancellationRequested ? "Batch cancelled." : "Batch compression complete!", 100, 100, $"{succeeded}/{total} done");
                await Task.Delay(250);

                progress.Dispatcher.Invoke(() =>
                {
                    progress.Close();
                    onCompleteUi?.Invoke();
                    ShowBatchSummary(owner, "Batch Separate Archive Creation", succeeded, total, failures, lastOutDir, cts.IsCancellationRequested);
                    if (shutdownOnComplete) Application.Current.Shutdown();
                });
            });
        }

        public static void RunBatchExtractSeparate(
            Window? owner,
            IReadOnlyList<string> archivePaths,
            string? rootOutputDir = null,
            bool extractHereOnly = false,
            bool shutdownOnComplete = false,
            Action? onCompleteUi = null)
        {
            if (archivePaths.Count == 0)
            {
                if (shutdownOnComplete) Application.Current.Shutdown();
                return;
            }

            int total = archivePaths.Count;
            string modeLabel = extractHereOnly ? "Extract Here (All)" : "Extract Each Archive to Separate Folders";
            var progress = new ProgressWindow($"{modeLabel} ({total} archives)", $"Preparing queue (0 / {total})...")
            {
                Owner = owner,
                WindowStartupLocation = owner != null ? WindowStartupLocation.CenterOwner : WindowStartupLocation.CenterScreen
            };
            progress.Show();

            Task.Run(async () =>
            {
                int succeeded = 0;
                var failures = new List<string>();
                string? lastOutDir = null;
                var cts = progress.CancellationSource;

                for (int idx = 0; idx < total; idx++)
                {
                    if (cts.IsCancellationRequested) break;

                    string arc = archivePaths[idx];
                    string parent = !string.IsNullOrWhiteSpace(rootOutputDir)
                        ? rootOutputDir
                        : (Path.GetDirectoryName(arc) ?? Directory.GetCurrentDirectory());
                    string dest = extractHereOnly
                        ? parent
                        : Path.Combine(parent, SelectionProfile.GetCleanArchiveStem(arc));

                    lastOutDir = extractHereOnly ? parent : (rootOutputDir ?? parent);
                    string label = Path.GetFileName(arc);

                    int baseOverall = (int)((idx * 100.0) / total);
                    progress.UpdateBatchProgress($"[{idx + 1}/{total}] Extracting '{label}'...", 5, Math.Max(2, baseOverall), $"{idx}/{total} archives");

                    try
                    {
                        Directory.CreateDirectory(dest);
                        var t = Task.Run(() => UruNative.ExtractArchive(arc, dest, null), cts.Token);
                        string eng = ProgressWindow.DetectEngineLabel(arc);
                        long expBytes = 0;
                        try
                        {
                            foreach (var e in UruNative.ListArchive(arc))
                                if (!e.IsDir) expBytes += (long)e.UncompressedSize;
                        }
                        catch { }

                        while (!t.IsCompleted)
                        {
                            if (cts.IsCancellationRequested) break;
                            await Task.Delay(150);
                            int itemPct = expBytes > 0
                                ? Math.Clamp((int)((ProgressWindow.MeasureDirectoryBytes(dest) * 99.0) / expBytes), 1, 99)
                                : 0;
                            int overallPct = (int)(((idx + (itemPct / 100.0)) * 100.0) / total);
                            progress.UpdateBatchProgress($"[{idx + 1}/{total}] Extracting '{label}' → {Path.GetFileName(dest)}\\", itemPct, Math.Clamp(overallPct, 1, 99), $"{idx + 1}/{total} archives");
                            progress.SetEngineLabel(eng);
                        }

                        if (cts.IsCancellationRequested) break;
                        await t;
                        succeeded++;
                    }
                    catch (Exception ex)
                    {
                        failures.Add($"• {label}: {ex.Message}");
                    }
                }

                progress.UpdateBatchProgress(cts.IsCancellationRequested ? "Batch cancelled." : "Batch extraction complete!", 100, 100, $"{succeeded}/{total} done");
                await Task.Delay(250);

                progress.Dispatcher.Invoke(() =>
                {
                    progress.Close();
                    onCompleteUi?.Invoke();
                    ShowBatchSummary(owner, modeLabel, succeeded, total, failures, lastOutDir, cts.IsCancellationRequested);
                    if (shutdownOnComplete) Application.Current.Shutdown();
                });
            });
        }

        public static void RunBatchExtractMerged(
            Window? owner,
            IReadOnlyList<string> archivePaths,
            string? destinationDir = null,
            bool shutdownOnComplete = false,
            Action? onCompleteUi = null)
        {
            if (archivePaths.Count == 0)
            {
                if (shutdownOnComplete) Application.Current.Shutdown();
                return;
            }

            if (string.IsNullOrWhiteSpace(destinationDir))
            {
                string initial = Path.GetDirectoryName(archivePaths[0]) ?? Directory.GetCurrentDirectory();
                var dlg = new OpenFolderDialog
                {
                    Title = $"Extract all {archivePaths.Count} archive(s) into a single folder...",
                    InitialDirectory = Directory.Exists(initial) ? initial : @"C:\"
                };
                if (dlg.ShowDialog(owner) != true)
                {
                    if (shutdownOnComplete) Application.Current.Shutdown();
                    return;
                }
                destinationDir = dlg.FolderName;
            }

            Directory.CreateDirectory(destinationDir);
            CollisionPolicy policy = CollisionPolicy.Ask;

            int total = archivePaths.Count;
            var progress = new ProgressWindow($"Extracting {total} Archives into Single Folder", $"Target: {destinationDir}")
            {
                Owner = owner,
                WindowStartupLocation = owner != null ? WindowStartupLocation.CenterOwner : WindowStartupLocation.CenterScreen
            };
            progress.Show();

            Task.Run(async () =>
            {
                int succeeded = 0;
                var failures = new List<string>();
                var cts = progress.CancellationSource;

                for (int idx = 0; idx < total; idx++)
                {
                    if (cts.IsCancellationRequested) break;

                    string arc = archivePaths[idx];
                    string label = Path.GetFileName(arc);
                    string stageDir = Path.Combine(Path.GetTempPath(), "URU", "BatchMerge_" + Guid.NewGuid().ToString("N"));

                    int baseOverall = (int)((idx * 100.0) / total);
                    progress.UpdateBatchProgress($"[{idx + 1}/{total}] Unpacking '{label}'...", 5, Math.Max(2, baseOverall), $"{idx}/{total} archives");

                    try
                    {
                        Directory.CreateDirectory(stageDir);
                        var t = Task.Run(() => UruNative.ExtractArchive(arc, stageDir, null), cts.Token);
                        progress.SetEngineLabel(ProgressWindow.DetectEngineLabel(arc));
                        long expBytes = 0;
                        try
                        {
                            foreach (var e in UruNative.ListArchive(arc))
                                if (!e.IsDir) expBytes += (long)e.UncompressedSize;
                        }
                        catch { }

                        while (!t.IsCompleted)
                        {
                            if (cts.IsCancellationRequested) break;
                            await Task.Delay(150);
                            int itemPct = expBytes > 0
                                ? Math.Clamp((int)((ProgressWindow.MeasureDirectoryBytes(stageDir) * 85.0) / expBytes), 1, 85)
                                : 0;
                            int overallPct = (int)(((idx + (itemPct / 100.0)) * 100.0) / total);
                            progress.UpdateBatchProgress($"[{idx + 1}/{total}] Unpacking '{label}'...", itemPct, Math.Clamp(overallPct, 1, 99), $"{idx + 1}/{total} archives");
                        }

                        if (cts.IsCancellationRequested) break;
                        await t;

                        progress.UpdateBatchProgress($"[{idx + 1}/{total}] Merging '{label}' into destination...", 92, Math.Clamp((int)(((idx + 0.92) * 100.0) / total), 1, 99));
                        policy = MergeDirectoryWithPolicy(owner, progress, stageDir, destinationDir, policy);
                        succeeded++;
                    }
                    catch (OperationCanceledException)
                    {
                        cts.Cancel();
                        break;
                    }
                    catch (Exception ex)
                    {
                        failures.Add($"• {label}: {ex.Message}");
                    }
                    finally
                    {
                        try { if (Directory.Exists(stageDir)) Directory.Delete(stageDir, true); } catch { }
                    }
                }

                progress.UpdateBatchProgress(cts.IsCancellationRequested ? "Batch cancelled." : "Merged extraction complete!", 100, 100, $"{succeeded}/{total} done");
                await Task.Delay(250);

                progress.Dispatcher.Invoke(() =>
                {
                    progress.Close();
                    onCompleteUi?.Invoke();
                    ShowBatchSummary(owner, "Extract All Archives into Single Folder", succeeded, total, failures, destinationDir, cts.IsCancellationRequested);
                    if (shutdownOnComplete) Application.Current.Shutdown();
                });
            });
        }

        public static void RunBatchTest(
            Window? owner,
            IReadOnlyList<string> archivePaths,
            bool shutdownOnComplete = false)
        {
            if (archivePaths.Count == 0)
            {
                if (shutdownOnComplete) Application.Current.Shutdown();
                return;
            }

            int total = archivePaths.Count;
            var progress = new ProgressWindow($"Batch Testing Integrity ({total} archives)", $"Scanning 0 / {total}...")
            {
                Owner = owner,
                WindowStartupLocation = owner != null ? WindowStartupLocation.CenterOwner : WindowStartupLocation.CenterScreen
            };
            progress.Show();

            Task.Run(async () =>
            {
                int passed = 0;
                var results = new List<string>();
                var cts = progress.CancellationSource;

                for (int idx = 0; idx < total; idx++)
                {
                    if (cts.IsCancellationRequested) break;
                    string arc = archivePaths[idx];
                    string name = Path.GetFileName(arc);
                    int pct = (int)(((idx + 0.5) * 100.0) / total);
                    progress.UpdateBatchProgress($"[{idx + 1}/{total}] Verifying '{name}'...", 50, Math.Clamp(pct, 2, 98), $"{idx + 1}/{total}");

                    try
                    {
                        var vr = await Task.Run(() => UruNative.VerifyArchive(arc), cts.Token);
                        if (vr.Success)
                        {
                            passed++;
                            string shortHash = vr.RootHash.Length > 16 ? vr.RootHash.Substring(0, 16) + "..." : vr.RootHash;
                            results.Add($"✔ {name} — OK ({shortHash})");
                        }
                        else
                        {
                            results.Add($"✘ {name} — FAILED: {vr.ErrorMessage}");
                        }
                    }
                    catch (Exception ex)
                    {
                        results.Add($"✘ {name} — ERROR: {ex.Message}");
                    }
                }

                progress.UpdateBatchProgress("Integrity audit finished!", 100, 100, $"{passed}/{total} passed");
                await Task.Delay(250);

                progress.Dispatcher.Invoke(() =>
                {
                    progress.Close();
                    string body = string.Join("\n", results.Take(20));
                    if (results.Count > 20) body += $"\n... and {results.Count - 20} more archive(s).";
                    MessageBox.Show(owner,
                        $"Batch Integrity Test Summary: {passed} / {total} Passed\n\n{body}",
                        "Batch Integrity Report - URU",
                        MessageBoxButton.OK,
                        passed == total ? MessageBoxImage.Information : MessageBoxImage.Warning);
                    if (shutdownOnComplete) Application.Current.Shutdown();
                });
            });
        }

        private static CollisionPolicy MergeDirectoryWithPolicy(
            Window? owner,
            Window progressWindow,
            string srcRoot,
            string destRoot,
            CollisionPolicy currentPolicy)
        {
            foreach (var dirPath in Directory.EnumerateDirectories(srcRoot, "*", SearchOption.AllDirectories))
            {
                string rel = Path.GetRelativePath(srcRoot, dirPath);
                Directory.CreateDirectory(Path.Combine(destRoot, rel));
            }

            CollisionPolicy oneShotOrSticky = currentPolicy;
            foreach (var srcFile in Directory.EnumerateFiles(srcRoot, "*", SearchOption.AllDirectories))
            {
                string rel = Path.GetRelativePath(srcRoot, srcFile);
                string destFile = Path.Combine(destRoot, rel);
                string? destDir = Path.GetDirectoryName(destFile);
                if (!string.IsNullOrEmpty(destDir)) Directory.CreateDirectory(destDir);

                if (!File.Exists(destFile))
                {
                    File.Move(srcFile, destFile);
                    continue;
                }

                CollisionPolicy effective = oneShotOrSticky;
                if (effective == CollisionPolicy.Ask)
                {
                    CollisionPolicy chosen = CollisionPolicy.Overwrite;
                    bool applyAll = false;
                    bool cancelled = false;

                    progressWindow.Dispatcher.Invoke(() =>
                    {
                        var res = MessageBox.Show(owner ?? progressWindow,
                            $"The destination folder already contains:\n{rel}\n\n" +
                            "Yes = Overwrite all remaining conflicts\n" +
                            "No = Auto-rename all conflicting files (e.g. file (2).ext)\n" +
                            "Cancel = Skip all conflicting files",
                            "File Name Conflict — Merged Extraction",
                            MessageBoxButton.YesNoCancel,
                            MessageBoxImage.Question);

                        if (res == MessageBoxResult.Yes) { chosen = CollisionPolicy.Overwrite; applyAll = true; }
                        else if (res == MessageBoxResult.No) { chosen = CollisionPolicy.AutoRename; applyAll = true; }
                        else { chosen = CollisionPolicy.Skip; applyAll = true; }
                    });

                    if (cancelled) throw new OperationCanceledException();
                    effective = chosen;
                    if (applyAll) oneShotOrSticky = chosen;
                }

                switch (effective)
                {
                    case CollisionPolicy.Overwrite:
                        File.Move(srcFile, destFile, overwrite: true);
                        break;
                    case CollisionPolicy.Skip:
                        break;
                    case CollisionPolicy.AutoRename:
                        File.Move(srcFile, MakeUniqueFilePath(destFile));
                        break;
                }
            }

            return oneShotOrSticky;
        }

        private static string MakeUniqueFilePath(string candidatePath)
        {
            if (!File.Exists(candidatePath)) return candidatePath;
            string dir = Path.GetDirectoryName(candidatePath) ?? ".";
            string stem = Path.GetFileNameWithoutExtension(candidatePath);
            string ext = Path.GetExtension(candidatePath);
            int n = 2;
            while (true)
            {
                string next = Path.Combine(dir, $"{stem} ({n}){ext}");
                if (!File.Exists(next)) return next;
                n++;
            }
        }

        private static long EstimateTotalBytes(IEnumerable<string> paths)
        {
            long total = 0;
            foreach (var item in paths)
            {
                if (File.Exists(item)) total += SafeFileLen(item);
                else if (Directory.Exists(item))
                {
                    try
                    {
                        foreach (var f in Directory.EnumerateFiles(item, "*", SearchOption.AllDirectories))
                        {
                            total += SafeFileLen(f);
                            if (total > 4L * 1024 * 1024 * 1024) break;
                        }
                    }
                    catch { }
                }
            }
            return total;
        }

        private static long SafeFileLen(string p)
        {
            try { return new FileInfo(p).Length; } catch { return 0; }
        }

        private static int EstimatePercent(long outBytes, long inputBytes, double elapsedSec, string format)
        {
            double expectedOut = Math.Max(128 * 1024, inputBytes * (format == "zip" ? 0.65 : 0.45));
            double ratioPct = (outBytes / expectedOut) * 92.0;
            double timePct = (1.0 - Math.Exp(-elapsedSec / 3.5)) * 85.0;
            return Math.Clamp((int)Math.Max(ratioPct, timePct), 4, 96);
        }

        private static void TryDeleteFile(string path)
        {
            try { if (File.Exists(path)) File.Delete(path); } catch { }
        }

        private static void ShowBatchSummary(Window? owner, string operationTitle, int succeeded, int total, List<string> failures, string? outputDir, bool wasCancelled)
        {
            string header = wasCancelled
                ? $"{operationTitle} Cancelled ({succeeded}/{total} completed before cancel)"
                : $"{operationTitle} Completed: {succeeded} / {total} succeeded";

            string detail = failures.Count > 0
                ? "\n\nFailures:\n" + string.Join("\n", failures.Take(10))
                : string.IsNullOrWhiteSpace(outputDir) ? "" : $"\n\nOutput Location:\n{outputDir}";

            MessageBox.Show(owner, header + detail, "URU Batch Summary",
                MessageBoxButton.OK, failures.Count > 0 ? MessageBoxImage.Warning : MessageBoxImage.Information);
        }
    }
}
