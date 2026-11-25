#!/usr/bin/env python3
"""
verify_public_cleanliness.py
============================
Automated Public Release & Repository Cleanliness Auditor for URU / ZUR.

Enforces strict separation between public open-source distribution files and
internal intellectual property, patent claims, and private manuscripts.
"""

import sys
import subprocess
import os

FORBIDDEN_EXTENSIONS = {'.docx', '.pdf', '.pptx', '.xlsx', '.doc', '.key'}
FORBIDDEN_PATTERNS = [
    'THE_URU_BIBLE',
    'RECENT_UPDATES',
    'PATENT_AND_RESEARCH_SPECIFICATION',
    'PROJECT_CONTINUITY_AND_IP_DOSSIER',
    'private_ip',
    'internal_ip',
    'discussions',
]

def get_git_files():
    # 1. All tracked files
    tracked = subprocess.check_output(['git', 'ls-files'], text=True).splitlines()
    # 2. All staged files
    try:
        staged = subprocess.check_output(['git', 'diff', '--cached', '--name-only'], text=True).splitlines()
    except subprocess.CalledProcessError:
        staged = []
    return set(tracked + staged)

def verify_cleanliness():
    print("🔍 Auditing repository index for confidential IP, manuscripts, and private documents...")
    files = get_git_files()
    violations = []

    for f in files:
        _, ext = os.path.splitext(f)
        if ext.lower() in FORBIDDEN_EXTENSIONS:
            violations.append(f"Forbidden extension '{ext}': {f}")
        for pat in FORBIDDEN_PATTERNS:
            if pat in f:
                violations.append(f"Forbidden internal IP pattern '{pat}': {f}")

    if violations:
        print("\n❌ CRITICAL ERROR: Found private/internal intellectual property in git index!")
        for v in violations:
            print(f"  • {v}")
        print("\nAborting: Remove these files from git staging via 'git rm --cached <file>' before proceeding.")
        sys.exit(1)
    else:
        print(f"✔ Public cleanliness VERIFIED! All {len(files)} tracked files are strictly public open-source assets.")

if __name__ == "__main__":
    verify_cleanliness()

