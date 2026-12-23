#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
push_update.py - KIRIM versi baru aplikasi ke GitHub (arah: komputer -> GitHub).
Jalankan SETIAP KALI kamu mengubah file di folder app-content/.

Cara pakai:
    python push_update.py              -> kirim versi baru (versi dibaca dari
                                          meta npb-version di index.html)
    python push_update.py --paksa      -> kirim walau versi tidak berubah
    python push_update.py --dry-run    -> lihat hasil tanpa mengirim

Syarat:
    - Git for Windows sudah terpasang (https://git-scm.com)
    - Repo GitHub sudah dibuat (PUBLIC) sesuai update-config.json
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.abspath(__file__))
CONTENT = os.path.join(ROOT, "app-content")
CONFIG = os.path.join(ROOT, "update-config.json")
IGNORE_DIRS = {".git", "node_modules", "__pycache__", ".vscode", "ditolak"}


def jalankan(args):
    print("  > " + " ".join(args))
    return subprocess.run(args, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")


def baca_versi_html(berkas):
    try:
        with open(berkas, encoding="utf-8", errors="replace") as f:
            isi = f.read()
    except OSError:
        return None
    m = re.search(
        r"""name=["']npb-version["'][^>]*content=["']([^"']+)["']""", isi, re.I
    ) or re.search(
        r"""content=["']([^"']+)["'][^>]*name=["']npb-version["']""", isi, re.I
    )
    return m.group(1).strip() if m else None


def main():
    kering = "--dry-run" in sys.argv
    paksa = "--paksa" in sys.argv

    index = os.path.join(CONTENT, "index.html")
    if not os.path.isfile(index):
        sys.exit(
            "ERROR: app-content/index.html tidak ditemukan.\n"
            "Letakkan index.html beserta semua file aplikasi di dalam folder app-content/."
        )

    try:
        with open(CONFIG, encoding="utf-8") as f:
            cfg = json.load(f)
    except Exception as e:
        sys.exit(f"ERROR: update-config.json tidak bisa dibaca: {e}")

    user = str(cfg.get("github_user", "")).strip()
    repo = str(cfg.get("github_repo", "")).strip()
    cabang = str(cfg.get("branch", "main")).strip() or "main"

    if not user or not repo or "GANTI" in (user + repo):
        sys.exit(
            "ERROR: isi dulu update-config.json (github_user & github_repo)\n"
            "sebelum mengirim update ke GitHub."
        )

    # --- versi dari meta npb-version di index.html ---
    versi = baca_versi_html(index)
    if not versi:
        sys.exit(
            "ERROR: tidak menemukan <meta name=\"npb-version\" content=\"...\"> di app-content/index.html.\n"
            'Tambahkan di bagian <head>, contoh: <meta name="npb-version" content="v1.72">'
        )

    # --- daftar semua file di app-content ---
    files = []
    for base, dirs, names in os.walk(CONTENT):
        dirs[:] = [d for d in dirs if d not in IGNORE_DIRS]
        for n in names:
            if n == "version.json":
                continue
            rel = os.path.relpath(os.path.join(base, n), CONTENT).replace(os.sep, "/")
            files.append(rel)
    files.sort()

    # --- bandingkan dengan version.json yang lama ---
    vfile = os.path.join(CONTENT, "version.json")
    lama = None
    if os.path.isfile(vfile):
        try:
            with open(vfile, encoding="utf-8") as f:
                lama = json.load(f)
        except Exception:
            lama = None
    versi_lama = (lama or {}).get("version", "-")

    print(f"Versi terkirim sebelumnya : {versi_lama}")
    print(f"Versi yang akan dikirim   : {versi}")
    print(f"Jumlah file               : {len(files)}")
    for f in files:
        print("  - " + f)

    if versi == versi_lama and not paksa:
        sys.exit(
            f"\nBELUM DIKIRIM: versi masih {versi} (sama dengan yang sudah ada di GitHub).\n"
            "Naikkan dulu versinya di index.html, contoh:\n"
            '    <meta name="npb-version" content="v1.72">\n'
            "lalu jalankan lagi. (paksa kirim: python push_update.py --paksa)"
        )

    if kering:
        print("\n[DRY-RUN] version.json TIDAK ditulis, tidak ada yang dikirim ke GitHub.")
        return

    # --- tulis version.json ---
    with open(vfile, "w", encoding="utf-8") as f:
        json.dump({"version": versi, "files": files}, f, indent=2, ensure_ascii=False)
    print("\nversion.json ditulis.")

    # --- git ---
    origin = f"https://github.com/{user}/{repo}.git"
    if not os.path.isdir(os.path.join(ROOT, ".git")):
        print("Repo git belum ada - membuat baru...")
        r = jalankan(["git", "init", "-b", cabang])
        if r.returncode != 0:
            jalankan(["git", "init"])
            jalankan(["git", "checkout", "-b", cabang])
        jalankan(["git", "remote", "add", "origin", origin])
    else:
        ada = jalankan(["git", "remote"])
        if "origin" not in (ada.stdout or "").split():
            jalankan(["git", "remote", "add", "origin", origin])
        else:
            jalankan(["git", "remote", "set-url", "origin", origin])

    jalankan(["git", "add", "-A"])
    c = jalankan(["git", "commit", "-m", f"Update aplikasi {versi} ({len(files)} file)"])
    if c.returncode != 0:
        gabung = (c.stdout or "") + (c.stderr or "")
        if "nothing to commit" in gabung:
            print("Tidak ada perubahan baru untuk di-commit.")
        elif "tell me who you are" in gabung or "user.name" in gabung:
            sys.exit(
                "Git belum diatur identitasnya. Jalankan SEKALI di Command Prompt:\n"
                '  git config --global user.name "Nama Kamu"\n'
                '  git config --global user.email "email@kamu.com"'
            )
        else:
            print((c.stdout or "").strip())
            print((c.stderr or "").strip())

    p = jalankan(["git", "push", "-u", "origin", cabang])
    if p.returncode != 0:
        print("Push pertama gagal - mencoba sinkronkan dengan isi repo GitHub dulu...")
        jalankan(["git", "pull", "origin", cabang, "--rebase", "-X", "theirs",
                  "--allow-unrelated-histories"])
        p = jalankan(["git", "push", "-u", "origin", cabang])
        if p.returncode != 0:
            print(p.stdout)
            print(p.stderr)
            sys.exit(
                f"""Push gagal. Periksa:
1) Repo github.com/{user}/{repo} sudah dibuat? Harus bersifat PUBLIC.
2) Git for Windows sudah terpasang? (https://git-scm.com)
3) Saat diminta password, pakai Personal Access Token GitHub
   (GitHub > Settings > Developer settings > Personal access tokens),
   atau pakai Git Credential Manager / GitHub Desktop."""
            )

    print(f"""
SUKSES! Versi {versi} ({len(files)} file) sudah terkirim ke GitHub.

Di komputer pemakai aplikasi: klik kanan ikon NPB Rush di system tray
lalu pilih "Update Sekarang" - SEMUA file akan diunduh dan dipasang
menyeluruh (folder lama diganti penuh, otomatis ada cadangan).""")


if __name__ == "__main__":
    main()
