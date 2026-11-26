#!/usr/bin/env python3
"""
URU (Universal aRchiving Utility) Nautilus Extension
Provides context-aware 5-state menus and nested batch submenus inside GNOME Files (Nautilus).
- Project Architect: Saleesh (https://github.com/saleesh4u)
- Project Contact: Sumatra Singularity (https://github.com/sumatrasys)
"""

import os
import shlex
import shutil
import subprocess
import threading
import urllib.parse
from gi.repository import GObject, Nautilus

ARCHIVE_EXTS = (
    ".tar.gz",
    ".tar.zst",
    ".tar.bz2",
    ".tar.xz",
    ".tar.lz4",
    ".zur",
    ".zip",
    ".tar",
    ".tgz",
    ".tzst",
    ".7z",
    ".rar",
    ".zst",
    ".gz",
    ".xz",
    ".bz2",
    ".iso",
    ".cab",
    ".wim",
)


def _is_archive_path(path: str) -> bool:
    if os.path.isdir(path):
        return False
    lower = path.lower()
    return any(lower.endswith(ext) for ext in ARCHIVE_EXTS)


def _clean_archive_stem(path: str) -> str:
    name = os.path.basename(path.rstrip(os.sep)) or "Archive"
    lower = name.lower()
    for compound in (".tar.gz", ".tar.zst", ".tar.bz2", ".tar.xz", ".tar.lz4"):
        if len(lower) > len(compound) and lower.endswith(compound):
            return name[: -len(compound)]
    stem, _ext = os.path.splitext(name)
    return stem or name


def _item_base_name(path: str) -> str:
    name = os.path.basename(path.rstrip(os.sep)) or "Archive"
    if os.path.isdir(path):
        return name
    return _clean_archive_stem(path)


def _parent_base_name(path: str) -> str:
    parent = os.path.dirname(path.rstrip(os.sep))
    name = os.path.basename(parent)
    return name or "Archive"


def _unique_output_path(path: str) -> str:
    if not os.path.exists(path):
        return path
    root, ext = os.path.splitext(path)
    for compound in (".tar.gz", ".tar.zst", ".tar.bz2", ".tar.xz", ".tar.lz4"):
        if path.lower().endswith(compound):
            root = path[: -len(compound)]
            ext = path[-len(compound) :]
            break
    counter = 1
    while True:
        cand = f"{root} ({counter}){ext}"
        if not os.path.exists(cand):
            return cand
        counter += 1


def _notify(title: str, body: str) -> None:
    if shutil.which("notify-send"):
        subprocess.Popen(
            ["notify-send", "-a", "URU Archive Manager", title, body],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )


def _pick_directory(title: str) -> str | None:
    if shutil.which("zenity"):
        res = subprocess.run(
            ["zenity", "--file-selection", "--directory", f"--title={title}"],
            capture_output=True,
            text=True,
        )
        if res.returncode == 0 and res.stdout.strip():
            return res.stdout.strip()
    elif shutil.which("kdialog"):
        res = subprocess.run(
            ["kdialog", "--getexistingdirectory", os.path.expanduser("~"), "--title", title],
            capture_output=True,
            text=True,
        )
        if res.returncode == 0 and res.stdout.strip():
            return res.stdout.strip()
    return None


def _run_bg(fn) -> None:
    threading.Thread(target=fn, daemon=True).start()


class UruExtension(GObject.GObject, Nautilus.MenuProvider):
    """Dynamic Nautilus right-click integration with 5-state classification and batch menus."""

    def _uri_to_path(self, file_info) -> str | None:
        uri = file_info.get_uri()
        if not uri.startswith("file://"):
            return None
        return urllib.parse.unquote(uri[7:])

    def _classify(self, paths: list[str]):
        archives = [p for p in paths if _is_archive_path(p)]
        non_archives = [p for p in paths if not _is_archive_path(p)]
        if len(paths) == 1:
            kind = "single_archive" if len(archives) == 1 else "single_item"
        elif len(archives) == len(paths):
            kind = "multiple_archives"
        elif not archives:
            kind = "multiple_items"
        else:
            kind = "mixed"
        return kind, archives, non_archives

    def _open_gui(self, _menu, paths: list[str]) -> None:
        cmd = ["uru-gui"] + paths[:1]
        subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def _compress_single(self, _menu, paths: list[str], fmt: str) -> None:
        if not paths:
            return
        parent = os.path.dirname(paths[0].rstrip(os.sep)) or os.getcwd()
        base = _item_base_name(paths[0]) if len(paths) == 1 else _parent_base_name(paths[0])
        target = _unique_output_path(os.path.join(parent, f"{base}.{fmt}"))

        def work():
            cmd = ["uru", "a", target] + paths
            if fmt == "zur":
                cmd = ["uru", "a", target, "-p", "5"] + paths
            res = subprocess.run(cmd, capture_output=True, text=True)
            if res.returncode == 0:
                _notify("URU Compression Complete", f"Created {os.path.basename(target)}")
            else:
                _notify("URU Compression Error", res.stderr.strip() or "Failed to create archive")

        _run_bg(work)

    def _batch_compress_separate(self, _menu, paths: list[str], fmt: str) -> None:
        def work():
            ok = 0
            fail = 0
            for p in paths:
                parent = os.path.dirname(p.rstrip(os.sep)) or os.getcwd()
                target = _unique_output_path(os.path.join(parent, f"{_item_base_name(p)}.{fmt}"))
                cmd = ["uru", "a", target] + (["-p", "5"] if fmt == "zur" else []) + [p]
                res = subprocess.run(cmd, capture_output=True, text=True)
                if res.returncode == 0:
                    ok += 1
                else:
                    fail += 1
            _notify("URU Batch Compression", f"Created {ok} .{fmt} archive(s) ({fail} failed)")

        _run_bg(work)

    def _extract_archives(self, _menu, archives: list[str], mode: str) -> None:
        picked_dir = None
        if mode in ("separate_pick", "merged"):
            title = (
                "Choose Root Folder for Separate Folders"
                if mode == "separate_pick"
                else "Extract All Archives into Single Folder"
            )
            picked_dir = _pick_directory(title)
            if not picked_dir:
                return

        def work():
            ok = 0
            fail = 0
            for arc in archives:
                parent = os.path.dirname(arc.rstrip(os.sep)) or os.getcwd()
                if mode == "here":
                    dest = parent
                elif mode == "merged":
                    dest = picked_dir
                elif mode == "separate_pick":
                    dest = os.path.join(picked_dir, _clean_archive_stem(arc))
                else:
                    dest = os.path.join(parent, _clean_archive_stem(arc))
                os.makedirs(dest, exist_ok=True)
                res = subprocess.run(["uru", "x", arc, "-o", dest], capture_output=True, text=True)
                if res.returncode == 0:
                    ok += 1
                else:
                    fail += 1
            _notify("URU Batch Extraction", f"Extracted {ok}/{len(archives)} archive(s) ({fail} failed)")

        _run_bg(work)

    def _test_archives(self, _menu, archives: list[str]) -> None:
        def work():
            ok = 0
            fail = 0
            for arc in archives:
                res = subprocess.run(["uru", "t", arc], capture_output=True, text=True)
                if res.returncode == 0:
                    ok += 1
                else:
                    fail += 1
            _notify("URU Integrity Check", f"Verified {len(archives)} archive(s): {ok} OK, {fail} failed")

        _run_bg(work)

    def _compare_two(self, _menu, archives: list[str]) -> None:
        if len(archives) != 2:
            return
        term = shutil.which("x-terminal-emulator") or shutil.which("gnome-terminal")
        if term:
            cmd = f"uru diff {shlex.quote(archives[0])} {shlex.quote(archives[1])}; echo; read -p 'Press Enter to close...'"
            if "gnome-terminal" in term:
                subprocess.Popen([term, "--", "bash", "-lc", cmd])
            else:
                subprocess.Popen([term, "-e", f"bash -lc {shlex.quote(cmd)}"])
        else:
            subprocess.Popen(["uru-gui", archives[0]])

    def _add_compress_submenus(self, submenu: Nautilus.Menu, target_paths: list[str], merge_base: str) -> None:
        sep_item = Nautilus.MenuItem(
            name="Uru::CompressSeparate",
            label="Convert each to separate archive",
            tip="Create an individual archive for each selected item",
        )
        sep_menu = Nautilus.Menu()
        for fmt, label in (
            ("zur", "Each as .ZUR (*.zur)"),
            ("zip", "Each as .ZIP (*.zip)"),
            ("7z", "Each as .7z (*.7z)"),
            ("tar.zst", "Each as .TAR.ZST (*.tar.zst)"),
        ):
            mi = Nautilus.MenuItem(name=f"Uru::BatchAdd::{fmt}", label=label)
            mi.connect("activate", self._batch_compress_separate, target_paths, fmt)
            sep_menu.append_item(mi)
        sep_item.set_submenu(sep_menu)
        submenu.append_item(sep_item)

        single_item = Nautilus.MenuItem(
            name="Uru::CompressSingle",
            label="Compress all into single archive",
            tip="Combine all selected items into one archive",
        )
        single_menu = Nautilus.Menu()
        for fmt in ("zur", "zip", "7z"):
            mi = Nautilus.MenuItem(
                name=f"Uru::SingleAdd::{fmt}",
                label=f'Add all to "{merge_base}.{fmt}"',
            )
            mi.connect("activate", self._compress_single, target_paths, fmt)
            single_menu.append_item(mi)
        single_item.set_submenu(single_menu)
        submenu.append_item(single_item)

    def _add_extract_batch_submenu(self, submenu: Nautilus.Menu, archives: list[str]) -> None:
        batch_item = Nautilus.MenuItem(
            name="Uru::ExtractBatch",
            label=f"Extract all selected ({len(archives)} archives)",
            tip="Batch extraction modes for multiple archives",
        )
        batch_menu = Nautilus.Menu()
        for mode, label in (
            ("separate", "Each archive to separate folders (*/)"),
            ("separate_pick", "Each archive to separate folders in..."),
            ("merged", "All archives into a single folder..."),
            ("here", "Extract All Here"),
        ):
            mi = Nautilus.MenuItem(name=f"Uru::BatchExtract::{mode}", label=label)
            mi.connect("activate", self._extract_archives, archives, mode)
            batch_menu.append_item(mi)
        batch_item.set_submenu(batch_menu)
        submenu.append_item(batch_item)

    def get_file_items(self, *args):
        files = args[-1] if args else []
        paths = [p for f in files if (p := self._uri_to_path(f))]
        if not paths:
            return []

        kind, archives, _non_archives = self._classify(paths)

        root_item = Nautilus.MenuItem(
            name="Uru::RootMenu",
            label="URU",
            tip="Universal aRchiving Utility Actions",
        )
        submenu = Nautilus.Menu()

        if kind == "single_archive":
            arc = archives[0]
            stem = _clean_archive_stem(arc)

            m_open = Nautilus.MenuItem(name="Uru::Open", label="Open with URU")
            m_open.connect("activate", self._open_gui, [arc])
            submenu.append_item(m_open)

            m_here = Nautilus.MenuItem(name="Uru::ExtractHere", label="Extract Here")
            m_here.connect("activate", self._extract_archives, [arc], "here")
            submenu.append_item(m_here)

            m_sub = Nautilus.MenuItem(name="Uru::ExtractSub", label=f'Extract to "{stem}/"')
            m_sub.connect("activate", self._extract_archives, [arc], "separate")
            submenu.append_item(m_sub)

            m_test = Nautilus.MenuItem(name="Uru::TestSingle", label="Test Archive Integrity")
            m_test.connect("activate", self._test_archives, [arc])
            submenu.append_item(m_test)

        elif kind == "single_item":
            target = paths[0]
            base = _item_base_name(target)
            if os.path.isdir(target):
                m_open = Nautilus.MenuItem(name="Uru::OpenFolder", label="Open folder in URU")
                m_open.connect("activate", self._open_gui, [target])
                submenu.append_item(m_open)

            for fmt in ("zur", "zip", "7z"):
                mi = Nautilus.MenuItem(
                    name=f"Uru::AddSingle::{fmt}",
                    label=f'Add to "{base}.{fmt}"',
                )
                mi.connect("activate", self._compress_single, [target], fmt)
                submenu.append_item(mi)

        elif kind == "multiple_archives":
            self._add_extract_batch_submenu(submenu, archives)

            m_test = Nautilus.MenuItem(
                name="Uru::BatchTest",
                label=f"Test all {len(archives)} selected archives",
            )
            m_test.connect("activate", self._test_archives, archives)
            submenu.append_item(m_test)

            if len(archives) == 2:
                m_cmp = Nautilus.MenuItem(
                    name="Uru::CompareTwo",
                    label="Compare selected archives",
                )
                m_cmp.connect("activate", self._compare_two, archives)
                submenu.append_item(m_cmp)

        elif kind == "multiple_items":
            merge_base = _parent_base_name(paths[0])
            self._add_compress_submenus(submenu, paths, merge_base)

        elif kind == "mixed":
            merge_base = _parent_base_name(paths[0])
            self._add_compress_submenus(submenu, paths, merge_base)
            self._add_extract_batch_submenu(submenu, archives)
            m_test = Nautilus.MenuItem(
                name="Uru::MixedTest",
                label=f"Test {len(archives)} selected archive(s)",
            )
            m_test.connect("activate", self._test_archives, archives)
            submenu.append_item(m_test)

        root_item.set_submenu(submenu)
        return [root_item]
