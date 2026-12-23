# NPB Rush

**NPB Rush** adalah aplikasi desktop (Rust + Tauri) yang menjalankan
`index.html` **tanpa browser** — lengkap dengan **jembatan file lokal**
(semua fitur folder data, Hasil_Proses, Data_Diproses, pemilih folder, dan
lainnya berfungsi persis seperti di aplikasi lama) serta **pembaruan manual
MENYELURUH** langsung dari repo ini: dari `index.html` sampai semua file
pendukungnya.

Repo ini sekaligus menjadi **sumber pembaruan (update source)** — setiap
kali pengguna aplikasi menekan *Update Sekarang*, aplikasi mengunduh semua file
terbaru dari folder [`app-content/`](app-content/) di repo ini.

```
   PENGEMBANG                                PEMAKAI APLIKASI
   ubah file di app-content/            klik "Update Sekarang" di aplikasi
        |                                         ^
        |  push-update.bat  ->  REPO INI  ->  unduh semua file
        +----------- (kirim/push) ---^       (menyeluruh + cadangan otomatis)
```

> Aplikasi **hanya mengunduh (pull)** dari repo ini — tidak pernah menulis /
> push otomatis ke GitHub. Pengiriman update hanya terjadi saat pengembang
> menjalankan `push-update.bat` / `git push` sendiri.

## Struktur repo

```
npb-rush/
├── app-content/            ← ISI INI yang didistribusikan ke pengguna
│   ├── index.html          aplikasi web (v1.71) + meta npb-version
│   └── version.json        daftar versi & file (ditulis push_update.py)
├── src-tauri/              cangkang aplikasi desktop (Rust + Tauri 2)
│   ├── src/
│   │   ├── main.rs         jendela, system tray, protokol applocal://
│   │   ├── bridge.rs       server jembatan file 127.0.0.1 (API NPB)
│   │   ├── content.rs      pemasangan konten + unduh menyeluruh dari GitHub
│   │   ├── config.rs       pembaca update-config.json (repo tujuan update)
│   │   ├── flows.rs        alur "Cek Update" / "Update Sekarang"
│   │   └── versions.rs     version.json, cadangan, stempel waktu
│   ├── tauri.conf.json     productName: NPB Rush
│   └── Cargo.toml
├── update-config.json      ← repo update: b6296475-cpu/npb-rush (branch main)
├── push_update.py          pengirim versi baru ke repo ini (dijalankan dev)
├── push-update.bat         pembungkus Windows untuk push_update.py
├── dist/                   halaman placeholder (frontendDist Tauri)
└── CARA-PAKAI.md           panduan lengkap build, update, & pemecahan masalah
```

## Build (Windows 10/11)

Kebutuhan sekali saja: [Rust](https://rustup.rs) + [VS C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (*Desktop development with C++*).

```bat
cd src-tauri
cargo build --release
```

> Catatan: ikon aplikasi disimpan di repo sebagai teks
> `src-tauri/icons/icon.ico.b64`. Saat `cargo build` dijalankan, `build.rs`
> otomatis mendekodenya menjadi `icons/icon.ico` — tidak perlu langkah manual.
> (File `icon.ico.b64` ini TIDAK ikut didistribusikan ke pengguna.)

Hasil: `src-tauri\target\release\npb-rush.exe` — satu file mandiri
(butuh WebView2 Runtime di komputer pengguna; biasanya sudah ada di Windows 10).

## Mengirim update baru (pengembang)

1. Ubah file di `app-content/` (index.html, js, css, dll.).
2. Naikkan versi: `<meta name="npb-version" content="v1.72">` di index.html.
3. Jalankan `python push_update.py` (atau klik dua kali `push-update.bat`).

Semua pengguna lalu tinggal klik **Update Sekarang** di aplikasi mereka.

## Dokumentasi lengkap

Lihat [CARA-PAKAI.md](CARA-PAKAI.md) — arsitektur, cara update dua arah,
FAQ, dan tabel pemecahan masalah.
