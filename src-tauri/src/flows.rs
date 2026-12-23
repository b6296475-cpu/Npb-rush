// flows.rs - alur "Cek Update" dan "Update Sekarang" dari menu system tray.
// Jalankan di thread terpisah supaya aplikasi tetap responsif (tidak ngelag).
use crate::content::{self, Dirs, LocalInstall};
use crate::versions::active_version;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

pub fn check_update<R: tauri::Runtime>(app: &AppHandle<R>, dirs: &Dirs) {
    // adakah file pembaruan lokal di folder update?
    let scan = content::scan_update_dir(dirs);
    if !scan.valid.is_empty() {
        let nama: Vec<String> = scan
            .valid
            .iter()
            .map(|p| p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())
            .collect();
        app.dialog()
            .message(format!(
                "Ada {} file pembaruan lokal di folder update:\n\n{}\n\nKlik \"Update Sekarang\" untuk memasang.",
                nama.len(),
                nama.join("\n")
            ))
            .title("Cek Update")
            .show(|_| {});
        return;
    }

    let cfg = match crate::config::load() {
        Ok(c) => c,
        Err(e) => {
            app.dialog()
                .message(format!("Update dari GitHub belum bisa dipakai:\n\n{e}"))
                .title("Cek Update")
                .show(|_| {});
            return;
        }
    };
    match content::fetch_remote_manifest(&cfg) {
        Ok(remote) => {
            if content::needs_update(dirs, &remote) {
                app.dialog()
                    .message(format!(
                        "Update tersedia dari GitHub!\n\nTerpasang : {}\nTerbaru   : {}\nJumlah file : {}\n\nKlik \"Update Sekarang\" untuk mengunduh dan memasang (menyeluruh).",
                        active_version(&dirs.content),
                        remote.version,
                        remote.files.len()
                    ))
                    .title("Cek Update")
                    .show(|_| {});
            } else {
                app.dialog()
                    .message(format!(
                        "Sudah versi terbaru ({}). Tidak ada perubahan di GitHub.",
                        active_version(&dirs.content)
                    ))
                    .title("Cek Update")
                    .show(|_| {});
            }
        }
        Err(e) => {
            app.dialog()
                .message(format!("Gagal menghubungi GitHub:\n\n{e}"))
                .title("Cek Update")
                .show(|_| {});
        }
    }
}

pub fn update_now<R: tauri::Runtime>(app: &AppHandle<R>, dirs: &Dirs) {
    let nama = crate::config::load()
        .map(|c| c.app_name)
        .unwrap_or_else(|_| "NPB Rush".into());
    let set_judul = |t: String| {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.set_title(&t);
        }
    };
    set_judul("Mengunduh update...".into());

    let hasil = content::local_update_install(dirs).and_then(|l| match l {
        LocalInstall::Installed { old, new } => Ok(format!("Pembaruan lokal terpasang: {old} -> {new}.")),
        LocalInstall::Rejected(alasan) => Err(format!("File pembaruan lokal DITOLAK:\n{}", alasan.join("\n"))),
        LocalInstall::None => {
            // tidak ada file lokal -> lanjut ke GitHub
            let cfg = crate::config::load().map_err(|e| format!("GitHub belum diatur: {e}"))?;
            let remote =
                content::fetch_remote_manifest(&cfg).map_err(|e| format!("Gagal menghubungi GitHub: {e}"))?;
            if !content::needs_update(dirs, &remote) {
                return Ok("Sudah versi terbaru - tidak ada yang perlu dipasang.".to_string());
            }
            let app2 = app.clone();
            content::github_download_install(dirs, &cfg, move |selesai, total| {
                if let Some(w) = app2.get_webview_window("main") {
                    let _ = w.set_title(&format!("Mengunduh update... ({selesai}/{total})"));
                }
            })
            .map(|(old, new)| format!("Update dari GitHub terpasang: {old} -> {new}."))
        }
    });

    set_judul(format!("{} {}", nama, active_version(&dirs.content)));

    match hasil {
        Ok(pesan) => {
            app.dialog()
                .message(format!("{pesan}\n\nSemua file sudah diperbarui. Halaman dimuat ulang otomatis."))
                .title("Update")
                .show(|_| {});
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.eval("location.reload()");
            }
        }
        Err(e) => {
            app.dialog()
                .message(format!("Update gagal:\n\n{e}\n\nAplikasi tetap memakai versi lama. Coba lagi nanti."))
                .title("Update Gagal")
                .show(|_| {});
        }
    }
}
