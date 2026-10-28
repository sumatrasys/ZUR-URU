# ==============================================================================
# URU Archiving Suite - GNOME Nautilus Context Menu Extension
# Project Architect: Saleesh (https://github.com/saleesh4u)
# ==============================================================================
import os
import subprocess
from gi.repository import Nautilus, GObject

class UruNautilusExtension(GObject.GObject, Nautilus.MenuProvider):
    def get_file_items(self, files):
        if not files:
            return []

        paths = [f.get_location().get_path() for f in files if f.get_location()]
        if not paths:
            return []

        top_menu = Nautilus.MenuItem(
            name='UruMenu::Top',
            label='URU Archiving Suite',
            tip='High-performance archiving with URU',
            icon='uru'
        )
        submenu = Nautilus.Menu()
        top_menu.set_submenu(submenu)

        # 1. Compress
        item_compress = Nautilus.MenuItem(
            name='UruMenu::Compress',
            label='Compress to .ZUR (High-Ratio Deduplicated)',
            tip='Compress selected items to next-gen .ZUR container'
        )
        item_compress.connect('activate', self._on_compress, paths)
        submenu.append_item(item_compress)

        # 2. Extract & Test (if archive selected)
        is_archive = any(p.endswith(('.zur', '.zip', '.tar', '.tar.gz', '.tar.zst', '.7z', '.gz')) for p in paths)
        if is_archive:
            item_extract = Nautilus.MenuItem(
                name='UruMenu::Extract',
                label='Extract Here (Zero-Trust Sanitized)',
                tip='Extract archive safely with path traversal protection'
            )
            item_extract.connect('activate', self._on_extract, paths)
            submenu.append_item(item_extract)

            item_test = Nautilus.MenuItem(
                name='UruMenu::Test',
                label='Test Archive Integrity & Merkle Roots',
                tip='Verify multi-hash digests and bit-rot self-healing'
            )
            item_test.connect('activate', self._on_test, paths)
            submenu.append_item(item_test)

        # 3. Security DLP
        item_dlp = Nautilus.MenuItem(
            name='UruMenu::Dlp',
            label='Scan for Leaked Secrets & Keys (DLP)',
            tip='Scan for AWS, GitHub tokens, RSA private keys, and passwords'
        )
        item_dlp.connect('activate', self._on_dlp, paths)
        submenu.append_item(item_dlp)

        return [top_menu]

    def _on_compress(self, menu, paths):
        target = f"{paths[0]}.zur" if len(paths) == 1 else "Archive.zur"
        cmd = ['uru', 'a', target] + paths
        self._spawn_term(cmd)

    def _on_extract(self, menu, paths):
        for p in paths:
            cmd = ['uru', 'x', p]
            self._spawn_term(cmd)

    def _on_test(self, menu, paths):
        for p in paths:
            cmd = ['uru', 't', p]
            self._spawn_term(cmd)

    def _on_dlp(self, menu, paths):
        for p in paths:
            cmd = ['uru', 'dlp', p]
            self._spawn_term(cmd)

    def _spawn_term(self, cmd):
        # Try preferred terminal emulators
        terms = [
            ['x-terminal-emulator', '-e'],
            ['gnome-terminal', '--'],
            ['konsole', '-e'],
            ['xfce4-terminal', '-e'],
            ['xterm', '-e']
        ]
        for t in terms:
            try:
                subprocess.Popen(t + cmd)
                return
            except FileNotFoundError:
                continue
        subprocess.Popen(cmd)
