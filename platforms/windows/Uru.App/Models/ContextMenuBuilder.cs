/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 * Copyright (c) 2026 Saleesh — Sumatra Singularity
 */

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;

namespace UruApp.Models
{
    public sealed class PaneMenuCallbacks
    {
        public required Action OpenSelected { get; init; }
        public required Action<string> ExtractWithDialog { get; init; }
        public required Action<string> ExtractHereSingle { get; init; }
        public required Action<string> ExtractToFolderSingle { get; init; }
        public required Action ExtractSelectedInsideArchive { get; init; }
        public required Action<IReadOnlyList<string>, bool> BatchExtractSeparate { get; init; }
        public required Action<IReadOnlyList<string>> BatchExtractMerged { get; init; }
        public required Action<IReadOnlyList<string>> BatchExtractHereAll { get; init; }
        public required Action<IReadOnlyList<string>> TestArchives { get; init; }
        public required Action<IReadOnlyList<string>, string> OpenAddDialog { get; init; }
        public required Action<IReadOnlyList<string>, string, string> CompressSingleQuick { get; init; }
        public required Action<IReadOnlyList<string>, string, bool> BatchCompressSeparate { get; init; }
        public required Action<string, string> CompareTwoArchives { get; init; }
        public required Action IntelligenceAudit { get; init; }
        public required Action SpaceLens { get; init; }
        public required Action EntropyAudit { get; init; }
        public required Action MountArchive { get; init; }
        public required Action FileUnlocker { get; init; }
        public required Action<string> ChecksumAlgo { get; init; }
        public required Action<string> AddToFavorites { get; init; }
        public required Action CreateNewFolder { get; init; }
        public required Action RenameSelected { get; init; }
        public required Action CopyPaths { get; init; }
        public required Action DeleteSelected { get; init; }
        public required Action PropertiesSelected { get; init; }
        public required Action RefreshPane { get; init; }
    }

    public static class ContextMenuBuilder
    {
        public static void Populate(ContextMenu menu, SelectionProfile profile, string currentDir, PaneMenuCallbacks cb)
        {
            menu.Items.Clear();

            switch (profile.Kind)
            {
                case SelectionKind.InsideArchive:
                    BuildInsideArchiveMenu(menu, profile, cb);
                    break;
                case SelectionKind.SingleArchive:
                    BuildSingleArchiveMenu(menu, profile, currentDir, cb);
                    break;
                case SelectionKind.SingleFolderOrFile:
                    BuildSingleFolderOrFileMenu(menu, profile, currentDir, cb);
                    break;
                case SelectionKind.MultipleArchives:
                    BuildMultipleArchivesMenu(menu, profile, cb);
                    break;
                case SelectionKind.MultipleFoldersOrFiles:
                    BuildMultipleFoldersOrFilesMenu(menu, profile, currentDir, cb);
                    break;
                case SelectionKind.MixedSelection:
                    BuildMixedMenu(menu, profile, currentDir, cb);
                    break;
                case SelectionKind.EmptySpace:
                default:
                    BuildEmptySpaceMenu(menu, profile, currentDir, cb);
                    break;
            }
        }

        private static void BuildSingleArchiveMenu(ContextMenu menu, SelectionProfile profile, string currentDir, PaneMenuCallbacks cb)
        {
            string arcPath = profile.ArchivePaths[0];
            string stem = profile.SingleArchiveStem;
            string parentDir = Path.GetDirectoryName(arcPath) ?? currentDir;

            menu.Items.Add(MakeItem("Open in URU", () => cb.OpenSelected(), bold: true, gesture: "Enter"));

            var extractMenu = MakeItem("Extract", null);
            extractMenu.Items.Add(MakeItem("Extract files...", () => cb.ExtractWithDialog(arcPath)));
            extractMenu.Items.Add(MakeItem("Extract Here", () => cb.ExtractHereSingle(arcPath)));
            extractMenu.Items.Add(MakeItem($"Extract to \"{stem}\\\"", () => cb.ExtractToFolderSingle(arcPath)));
            menu.Items.Add(extractMenu);

            menu.Items.Add(MakeItem("Test Archive Integrity", () => cb.TestArchives(profile.ArchivePaths)));
            menu.Items.Add(new Separator());

            menu.Items.Add(MakeItem("Audit Intelligence & Preservation", () => cb.IntelligenceAudit()));
            menu.Items.Add(MakeItem("Archive SpaceLens (TreeSize)...", () => cb.SpaceLens()));
            menu.Items.Add(MakeItem("Audit Entropy", () => cb.EntropyAudit()));
            menu.Items.Add(MakeItem("Ghost Mount (Virtual Drive)...", () => cb.MountArchive()));
            menu.Items.Add(MakeItem("Unlock File (MasterKey)...", () => cb.FileUnlocker()));
            menu.Items.Add(new Separator());

            var moreMenu = MakeItem("More & File Actions", null);
            moreMenu.Items.Add(MakeItem("Repack / Convert Archive...", () => cb.OpenAddDialog(profile.AllPaths, $"{stem}.zur")));
            moreMenu.Items.Add(MakeChecksumSubmenu(cb));
            moreMenu.Items.Add(new Separator());
            moreMenu.Items.Add(MakeItem("Rename", () => cb.RenameSelected(), gesture: "F2"));
            moreMenu.Items.Add(MakeItem("Copy Path", () => cb.CopyPaths(), gesture: "Ctrl+Shift+C"));
            moreMenu.Items.Add(MakeItem("Delete", () => cb.DeleteSelected(), gesture: "Del"));
            moreMenu.Items.Add(MakeItem("Properties", () => cb.PropertiesSelected(), gesture: "Alt+Enter"));
            menu.Items.Add(moreMenu);
        }

        private static void BuildSingleFolderOrFileMenu(ContextMenu menu, SelectionProfile profile, string currentDir, PaneMenuCallbacks cb)
        {
            string targetPath = profile.NonArchivePaths[0];
            string baseName = profile.SingleArchiveStem;
            string parentDir = Path.GetDirectoryName(targetPath.TrimEnd('\\', '/')) ?? currentDir;

            menu.Items.Add(MakeItem(profile.SingleItemIsDirectory ? "Open Folder in URU" : "Open File", () => cb.OpenSelected(), bold: true, gesture: "Enter"));

            var compressMenu = MakeItem("Compress / Add to Archive", null);
            compressMenu.Items.Add(MakeItem($"Add to \"{baseName}.zur\" (High-Ratio .ZUR)", () =>
                cb.CompressSingleQuick(profile.AllPaths, Path.Combine(parentDir, $"{baseName}.zur"), "zur")));
            compressMenu.Items.Add(MakeItem($"Add to \"{baseName}.zip\" (Universal .ZIP)", () =>
                cb.CompressSingleQuick(profile.AllPaths, Path.Combine(parentDir, $"{baseName}.zip"), "zip")));
            compressMenu.Items.Add(MakeItem($"Add to \"{baseName}.7z\"", () =>
                cb.CompressSingleQuick(profile.AllPaths, Path.Combine(parentDir, $"{baseName}.7z"), "7z")));
            compressMenu.Items.Add(new Separator());
            compressMenu.Items.Add(MakeItem("Custom Archive Settings & Encryption...", () =>
                cb.OpenAddDialog(profile.AllPaths, $"{baseName}.zur")));
            menu.Items.Add(compressMenu);

            menu.Items.Add(new Separator());

            if (profile.SingleItemIsDirectory)
            {
                menu.Items.Add(MakeItem("Add to Favorites", () => cb.AddToFavorites(targetPath)));
            }
            else
            {
                menu.Items.Add(MakeChecksumSubmenu(cb));
                menu.Items.Add(MakeItem("Audit Entropy", () => cb.EntropyAudit()));
            }
            menu.Items.Add(MakeItem("Unlock File (MasterKey)...", () => cb.FileUnlocker()));

            menu.Items.Add(new Separator());
            menu.Items.Add(MakeItem("New Folder", () => cb.CreateNewFolder(), gesture: "Ctrl+Shift+N"));
            menu.Items.Add(MakeItem("Rename", () => cb.RenameSelected(), gesture: "F2"));
            menu.Items.Add(MakeItem("Copy Path", () => cb.CopyPaths(), gesture: "Ctrl+Shift+C"));
            menu.Items.Add(MakeItem("Delete", () => cb.DeleteSelected(), gesture: "Del"));
            menu.Items.Add(MakeItem("Properties", () => cb.PropertiesSelected(), gesture: "Alt+Enter"));
        }

        private static void BuildMultipleArchivesMenu(ContextMenu menu, SelectionProfile profile, PaneMenuCallbacks cb)
        {
            int count = profile.ArchivePaths.Count;

            var extractMenu = MakeItem($"Extract All Archives ({count})", null, bold: true);
            extractMenu.Items.Add(MakeItem("Each Archive to Separate Folders (*\\)", () =>
                cb.BatchExtractSeparate(profile.ArchivePaths, false)));
            extractMenu.Items.Add(MakeItem("All Archives into a Single Folder...", () =>
                cb.BatchExtractMerged(profile.ArchivePaths)));
            extractMenu.Items.Add(MakeItem("Each Archive to Separate Folders in...", () =>
                cb.BatchExtractSeparate(profile.ArchivePaths, true)));
            extractMenu.Items.Add(new Separator());
            extractMenu.Items.Add(MakeItem($"Extract Here (All {count} Archives)", () =>
                cb.BatchExtractHereAll(profile.ArchivePaths)));
            menu.Items.Add(extractMenu);

            menu.Items.Add(MakeItem($"Test Integrity (All {count} Archives)", () =>
                cb.TestArchives(profile.ArchivePaths)));

            if (count == 2)
            {
                menu.Items.Add(MakeItem("Compare / Semantic Diff Archives...", () =>
                    cb.CompareTwoArchives(profile.ArchivePaths[0], profile.ArchivePaths[1])));
            }

            menu.Items.Add(new Separator());
            menu.Items.Add(MakeItem($"Copy {count} Paths", () => cb.CopyPaths(), gesture: "Ctrl+Shift+C"));
            menu.Items.Add(MakeItem($"Delete {count} Selected Archives", () => cb.DeleteSelected(), gesture: "Del"));
            menu.Items.Add(MakeItem("Properties", () => cb.PropertiesSelected(), gesture: "Alt+Enter"));
        }

        private static void BuildMultipleFoldersOrFilesMenu(ContextMenu menu, SelectionProfile profile, string currentDir, PaneMenuCallbacks cb)
        {
            int count = profile.NonArchivePaths.Count;
            string parentDir = Path.GetDirectoryName(profile.NonArchivePaths[0].TrimEnd('\\', '/')) ?? currentDir;

            var separateMenu = MakeItem($"Convert Each Item ({count}) to Separate Archives", null, bold: true);
            separateMenu.Items.Add(MakeItem("Each as .ZUR (Separate *.zur)", () =>
                cb.BatchCompressSeparate(profile.NonArchivePaths, "zur", false)));
            separateMenu.Items.Add(MakeItem("Each as .ZIP (Separate *.zip)", () =>
                cb.BatchCompressSeparate(profile.NonArchivePaths, "zip", false)));
            separateMenu.Items.Add(MakeItem("Each as .7z (Separate *.7z)", () =>
                cb.BatchCompressSeparate(profile.NonArchivePaths, "7z", false)));
            separateMenu.Items.Add(MakeItem("Each as .TAR.ZST (Separate *.tar.zst)", () =>
                cb.BatchCompressSeparate(profile.NonArchivePaths, "tar.zst", false)));
            separateMenu.Items.Add(new Separator());
            separateMenu.Items.Add(MakeItem("Choose Output Folder & Options...", () =>
                cb.BatchCompressSeparate(profile.NonArchivePaths, "zur", true)));
            menu.Items.Add(separateMenu);

            var singleMenu = MakeItem($"Compress All ({count} Items) into a Single Archive", null);
            singleMenu.Items.Add(MakeItem($"As \"{profile.MergedArchiveDefaultName}\" (High-Ratio .ZUR)", () =>
                cb.CompressSingleQuick(profile.NonArchivePaths, Path.Combine(parentDir, profile.MergedArchiveDefaultName), "zur")));
            singleMenu.Items.Add(MakeItem($"As \"{profile.MergedArchiveDefaultZipName}\" (Universal .ZIP)", () =>
                cb.CompressSingleQuick(profile.NonArchivePaths, Path.Combine(parentDir, profile.MergedArchiveDefaultZipName), "zip")));
            singleMenu.Items.Add(new Separator());
            singleMenu.Items.Add(MakeItem("Custom Archive Settings & Encryption...", () =>
                cb.OpenAddDialog(profile.NonArchivePaths, profile.MergedArchiveDefaultName)));
            menu.Items.Add(singleMenu);

            menu.Items.Add(new Separator());
            menu.Items.Add(MakeItem($"Copy {count} Paths", () => cb.CopyPaths(), gesture: "Ctrl+Shift+C"));
            menu.Items.Add(MakeItem($"Delete {count} Selected Items", () => cb.DeleteSelected(), gesture: "Del"));
            menu.Items.Add(MakeItem("Properties", () => cb.PropertiesSelected(), gesture: "Alt+Enter"));
        }

        private static void BuildMixedMenu(ContextMenu menu, SelectionProfile profile, string currentDir, PaneMenuCallbacks cb)
        {
            int total = profile.AllPaths.Count;
            int arcCount = profile.ArchivePaths.Count;
            string parentDir = Path.GetDirectoryName(profile.AllPaths[0].TrimEnd('\\', '/')) ?? currentDir;

            var singleMenu = MakeItem($"Compress All ({total} Items) into Single Archive", null, bold: true);
            singleMenu.Items.Add(MakeItem($"As \"{profile.MergedArchiveDefaultName}\"", () =>
                cb.CompressSingleQuick(profile.AllPaths, Path.Combine(parentDir, profile.MergedArchiveDefaultName), "zur")));
            singleMenu.Items.Add(MakeItem($"As \"{profile.MergedArchiveDefaultZipName}\"", () =>
                cb.CompressSingleQuick(profile.AllPaths, Path.Combine(parentDir, profile.MergedArchiveDefaultZipName), "zip")));
            singleMenu.Items.Add(MakeItem("Custom Archive Settings...", () =>
                cb.OpenAddDialog(profile.AllPaths, profile.MergedArchiveDefaultName)));
            menu.Items.Add(singleMenu);

            var separateMenu = MakeItem($"Convert Each Item ({total}) to Separate Archives", null);
            separateMenu.Items.Add(MakeItem("Each as .ZUR (Separate *.zur)", () =>
                cb.BatchCompressSeparate(profile.AllPaths, "zur", false)));
            separateMenu.Items.Add(MakeItem("Each as .ZIP (Separate *.zip)", () =>
                cb.BatchCompressSeparate(profile.AllPaths, "zip", false)));
            separateMenu.Items.Add(MakeItem("Choose Output Folder & Options...", () =>
                cb.BatchCompressSeparate(profile.AllPaths, "zur", true)));
            menu.Items.Add(separateMenu);

            menu.Items.Add(new Separator());

            var extractArcs = MakeItem($"Extract Selected Archives ({arcCount} of {total})", null);
            extractArcs.Items.Add(MakeItem("Each Archive to Separate Folders (*\\)", () =>
                cb.BatchExtractSeparate(profile.ArchivePaths, false)));
            extractArcs.Items.Add(MakeItem("All Selected Archives into a Single Folder...", () =>
                cb.BatchExtractMerged(profile.ArchivePaths)));
            extractArcs.Items.Add(MakeItem("Each Archive to Separate Folders in...", () =>
                cb.BatchExtractSeparate(profile.ArchivePaths, true)));
            menu.Items.Add(extractArcs);

            menu.Items.Add(MakeItem($"Test Selected Archives ({arcCount})", () =>
                cb.TestArchives(profile.ArchivePaths)));

            menu.Items.Add(new Separator());
            menu.Items.Add(MakeItem($"Copy {total} Paths", () => cb.CopyPaths(), gesture: "Ctrl+Shift+C"));
            menu.Items.Add(MakeItem($"Delete {total} Selected Items", () => cb.DeleteSelected(), gesture: "Del"));
            menu.Items.Add(MakeItem("Properties", () => cb.PropertiesSelected(), gesture: "Alt+Enter"));
        }

        private static void BuildInsideArchiveMenu(ContextMenu menu, SelectionProfile profile, PaneMenuCallbacks cb)
        {
            int count = profile.Items.Count;
            menu.Items.Add(MakeItem("View / Preview Entry", () => cb.OpenSelected(), bold: true, gesture: "F3"));
            if (count > 0)
            {
                menu.Items.Add(MakeItem($"Extract {count} Selected Item(s) to...", () => cb.ExtractSelectedInsideArchive()));
            }
            menu.Items.Add(MakeItem("Extract Entire Archive...", () => cb.ExtractWithDialog("")));
            menu.Items.Add(MakeItem("Add Files into Open Archive...", () => cb.OpenAddDialog(new List<string>(), "Archive.zur")));
            menu.Items.Add(new Separator());
            if (count > 0)
            {
                menu.Items.Add(MakeItem("Copy Internal Path", () => cb.CopyPaths(), gesture: "Ctrl+Shift+C"));
                menu.Items.Add(MakeItem("Properties", () => cb.PropertiesSelected(), gesture: "Alt+Enter"));
            }
        }

        private static void BuildEmptySpaceMenu(ContextMenu menu, SelectionProfile profile, string currentDir, PaneMenuCallbacks cb)
        {
            menu.Items.Add(MakeItem("New Folder", () => cb.CreateNewFolder(), gesture: "Ctrl+Shift+N"));
            menu.Items.Add(MakeItem($"Compress Current Folder \"{profile.SingleItemDisplayName}\" to Archive...", () =>
            {
                if (Directory.Exists(currentDir))
                {
                    cb.OpenAddDialog(new List<string> { currentDir }, $"{profile.SingleItemDisplayName}.zur");
                }
            }));
            menu.Items.Add(new Separator());
            menu.Items.Add(MakeItem("Refresh", () => cb.RefreshPane(), gesture: "F5"));
        }

        private static MenuItem MakeChecksumSubmenu(PaneMenuCallbacks cb)
        {
            var m = MakeItem("Calculate Checksum", null);
            m.Items.Add(MakeItem("CRC-32", () => cb.ChecksumAlgo("CRC32")));
            m.Items.Add(MakeItem("SHA-256", () => cb.ChecksumAlgo("SHA256")));
            m.Items.Add(MakeItem("BLAKE3", () => cb.ChecksumAlgo("BLAKE3")));
            m.Items.Add(new Separator());
            m.Items.Add(MakeItem("All Checksums (*)", () => cb.ChecksumAlgo("ALL")));
            return m;
        }

        private static MenuItem MakeItem(string header, Action? onClick, bool bold = false, string? gesture = null)
        {
            var mi = new MenuItem
            {
                Header = header,
                FontWeight = bold ? FontWeights.SemiBold : FontWeights.Normal
            };
            if (!string.IsNullOrEmpty(gesture))
            {
                mi.InputGestureText = gesture;
            }
            if (onClick != null)
            {
                mi.Click += (s, e) => onClick();
            }
            return mi;
        }
    }
}
