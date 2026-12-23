# NPB Rush — Aplikasi Desktop (Rust + Tauri)

Aplikasi desktop yang membuka `index.html` **tanpa browser**, lengkap dengan
**jembatan file lokal** (semua fitur folder data, Hasil_Proses, Data_Diproses,
pemilih folder, dan lainnya tetap berfungsi persis seperti di npb-rush.exe
yang lama) serta **pembaruan manual MENYELURUH** — dari `index.html` sampai
semua file — lewat folder update atau GitHub.

---

## 1. Arsitektur singkat

| Bagian | Isi |
| --- | --- |
| `npb-rush.exe` | Cangkang aplikasi (Rust/Tauri). Membuka index.html lewat protokol lokal `applocal://`, menjalankan server jembatan file di `127.0.0.1` (port + token acak tiap dibuka) |
| `app-content/` | **Index.html + semua file aplikasimu**. Isi folder inilah yang di-push ke GitHub dan yang dipasang ke komputer pemakai |
| `%APPDATA%\com.npbrush.desktop\app` | Salinan konten yang sedang AKTIF dipakai aplikasi |
| `%APPDATA%\com.npbrush.desktop\backup` | Cadangan versi lama (`app-...`) — otomatis dibatasi 10 terbaru |
| `%APPDATA%\com.npbrush.desktop\update` | Folder pembaruan lokal: taruh file `.html` / `.zip` di sini lalu klik "Pasang pembaruan sekarang" |
| `push_update.py` / `push-update.bat` | Pengirim versi baru ke GitHub (kamu jalankan sendiri) |
| `update-config.json` | Username & nama repo GitHub tempat file aplikasi di-host |

Jembatan file mengimplementasikan API yang sama dengan host lama:
`fs/read`, `fs/write`, `fs/list`, `fs/stat`, `fs/mkdir`, `fs/touch`,
`fs/remove`, `pick`, `config`, `release`, `log`, `versions`,
`update/apply`, `rollback`, `restart`.

---

## 2. Persiapan (sekali saja, di komputer pembangun)

1. **Rust** — unduh & jalankan `rustup-init.exe` dari <https://rustup.rs>
   (pilih instalasi standar).
2. **Microsoft C++ Build Tools** — unduh dari
   <https://visualstudio.microsoft.com/visual-cpp-build-tools/>
   lalu centang beban **"Desktop development with C++"** saat memasang.
   (Tanpa ini `cargo build` akan gagal dengan error linking.)
3. **Git for Windows** — <https://git-scm.com> (dipakai `push-update.bat`).
4. **Python** — sudah ada di komputermu (dipakai `push_update.py`).
5. **WebView2 Runtime** — biasanya sudah ada di Windows 10/11. Bila belum:
   <https://developer.microsoft.com/microsoft-edge/webview2/>
6. **Repo GitHub `npb-rush`** — sudah dikonfigurasi otomatis ke
   <https://github.com/b6296475-cpu/npb-rush> (repo **PUBLIC**). Bila kamu
   membuatnya sendiri di komputermu, cukup buat repo kosong bernama
   `npb-rush` (jangan centang "Add a README") — sisanya otomatis.

## 3. Setup proyek (sekali saja)

1. Salin `index.html` milikmu **beserta semua file pendukungnya** ke folder
   `app-content/` (index.html v1.71 sudah tersedia sebagai contoh isian).
2. `update-config.json` **sudah terisi dan siap pakai** — mengarah langsung
   ke repo pembaruan:
   ```json
   {
     "github_user": "b6296475-cpu",
     "github_repo": "npb-rush",
     "branch": "main",
     "app_name": "NPB Rush"
   }
   ```
   Semua pengguna aplikasi akan mengambil update dari
   `github.com/b6296475-cpu/npb-rush` secara otomatis.
3. Kirim versi pertama ke GitHub: **klik dua kali `push-update.bat`**.
   Skrip otomatis membaca versi dari `<meta name="npb-version" ...>` di
   index.html, menulis `version.json` (daftar semua file), lalu commit + push.

## 4. Build aplikasi

Buka Command Prompt di folder proyek:

```
cd src-tauri
cargo build --release
```

Hasilnya: **`src-tauri\target\release\npb-rush.exe`** — satu file exe
mandiri (bisa dipindah/dikirim ke komputer lain; WebView2 harus ada di sana).
Percobaan cepat tanpa build final: `cargo run`.

> Setiap kamu mengubah isi `app-content/` **sebelum build**, versi bawaan di
> dalam exe ikut berubah (build.rs menempelkan seluruh isi app-content).
> Mengubah `update-config.json` saja tidak perlu build ulang bila file itu
> diletakkan **di sebelah .exe**.

---

## 5. CARA UPDATE — dua arah (penting!)

```
        KAMU (pengembang)                     PEMAKAI APLIKASI
   ubah file di app-content/            klik kanan ikon tray -> Update Sekarang
                |                                       ^
                |  push-update.bat  ->  GITHUB  ->  unduh semua file
                |                        (repo)    (menyeluruh: index.html
                +------------ (kirim) ---^            sampai semua file)
```

### Arah 1 — MENGIRIM update (kamu mengubah file): MANUAL, tidak otomatis

1. Ubah/tambah file di folder `app-content/` (index.html, css, js, dll.).
2. Naikkan versi di `index.html`: `<meta name="npb-version" content="v1.72">`.
3. Klik dua kali **`push-update.bat`** → skrip memeriksa, menulis
   `version.json`, commit, dan push ke GitHub.
4. Selesai. Tidak ada yang dikirim ke GitHub sebelum kamu menjalankan
   langkah ini.

### Arah 2 — MENGAMBIL update (di aplikasi pemakai)

Ada **dua tempat tombolnya**:

- **Dalam aplikasi**: klik tombol **"NPB Rush vX.XX"** di pojok kanan atas
  halaman → **"Pasang pembaruan sekarang"**. Urutan yang diperiksa:
  1. folder update lokal (`%APPDATA%\com.npbrush.desktop\update`) — bila
     berisi file `.html`/`.zip`, file itu yang dipasang;
  2. bila kosong → **GitHub** diperiksa; bila ada versi baru, SEMUA file
     diunduh dan folder aplikasi diganti penuh (menyeluruh).
- **System tray**: klik kanan ikon NPB Rush dekat jam Windows →
  **Update Sekarang** / **Cek Update**. (Jalan terakhir bila halaman rusak.)

Setelah terpasang, aplikasi menawarkan mulai ulang; versi lama otomatis
tersimpan sebagai cadangan (lihat "Kembalikan versi sebelumnya" di jendela
versi). Pembaruan berjalan di latar belakang — aplikasi tetap responsif,
dan bila gagal (internet putus dsb.) versi lama tetap dipakai, tidak rusak.

---

## 6. FAQ

**T: Saat update, apakah otomatis ter-push ke GitHub?**
J: **TIDAK.** Aplikasi hanya bisa **mengunduh (pull)** dari GitHub — tidak
pernah mengirim apa pun ke GitHub. Pengiriman (push) hanya terjadi ketika
kamu sendiri menjalankan `push-update.bat` / `git push`. Ini disengaja:
menulis ke repo GitHub membutuhkan akun/pataka (token) pribadimu, dan tidak
aman disimpan di dalam aplikasi yang dibagikan.

**T: Apakah repo GitHub harus PUBLIC?**
J: Ya. Aplikasi mengambil file langsung dari
`raw.githubusercontent.com`, yang hanya bisa diakses tanpa token bila repo
public.

**T: Kapan versi dianggap "perlu update"?**
J: Bila versi di GitHub **berbeda** dengan yang terpasang, atau daftar
filenya berubah, atau ada file yang belum ada di komputer. Karena itu
**selalu naikkan meta `npb-version`** setiap mengubah isi app-content
(skrip push juga mengingatkan bila lupa).

**T: File lama yang sudah tidak terpakai bagaimana?**
J: Pemasangan dari GitHub/ZIP mengganti folder aplikasi **penuh** — file
lama yang tidak ada di daftar baru otomatis terhapus. Itulah maksud update
yang menyeluruh.

**T: Di mana data pengguna (folder data yang dipilih) disimpan?**
J: Tetap di folder yang kamu pilih saat pertama memakai aplikasi (pilihan
tersimpan permanen — sama seperti versi exe lama). Cadangan browser
(localStorage/IndexedDB) tersimpan per aplikasi dan tidak hilang saat update.

**T: Bagaimana mengembalikan versi lama?**
J: Tombol "NPB Rush vX.XX" → daftar cadangan → "Kembalikan". Ada pula
"Versi bawaan exe" untuk kembali ke versi yang ditempel saat build.

**T: Batas ukuran file?**
J: Per file maksimal ±50 MB (batas GitHub), total bebas. Unduh dicoba ulang
otomatis 3x bila koneksi tersendat.

---

## 7. Kalau ada masalah

| Gejala | Penyebab & solusi |
| --- | --- |
| `cargo build` error `link.exe not found` / MSVC | Belum pasang VS Build Tools "Desktop development with C++", lalu buka ulang Command Prompt |
| Aplikasi terbuka putih/kosong | WebView2 belum ada — pasang WebView2 Evergreen Runtime |
| "version.json tidak bisa diambil (HTTP 404)" | Repo belum public / `push-update.bat` belum dijalankan / nama repo di `update-config.json` salah |
| Push minta password | Gunakan **Personal Access Token** (GitHub → Settings → Developer settings), atau pakai GitHub Desktop / Git Credential Manager |
| Ikon tray tidak terlihat | Klik panah `^` di taskbar; ikon bisa disematkan dengan menyeretnya ke taskbar |
| Update gagal di tengah jalan | Aman — versi lama tetap dipakai. Periksa internet lalu jalankan Update Sekarang lagi |
| Ingin mulai bersih | Tutup aplikasi, hapus folder `%APPDATA%\com.npbrush.desktop`, buka lagi (konten bawaan dipasang ulang) |

Log jembatan tersimpan di `%APPDATA%\com.npbrush.desktop\host.log`.
