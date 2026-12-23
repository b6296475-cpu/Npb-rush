// NPB Rush - aplikasi desktop (Rust + Tauri).
// Membuka index.html TANPA browser, menyediakan jembatan file lokal
// (API 127.0.0.1) dan pembaruan MENYELURUH dari folder update / GitHub.
//
// Saat mode release di Windows, jangan tampilkan jendela konsol.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bridge;
mod config;
mod content;
mod flows;
mod versions;

use std::borrow::Cow;
use std::sync::Arc;
use tauri::http::{Request, Response};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

struct State {
    dirs: Arc<content::Dirs>,
}

fn main() {
    // Mode penunggu restart: tunggu proses lama keluar total, lalu buka aplikasi lagi.
    // (dipakai endpoint restart agar tidak bentrok dengan single-instance)
    let args: Vec<String> = std::env::args().collect();
    if args.iter().skip(1).any(|a| a == "--tunggu-restart") {
        std::thread::sleep(std::time::Duration::from_secs(2));
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).spawn();
        }
        return;
    }

    tauri::Builder::default()
        // cegah aplikasi dibuka dua kali (dua jendela bisa merusak proses update)
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        // protokol applocal:// untuk menyajikan file aplikasi dari folder lokal
        .register_uri_scheme_protocol("applocal", |ctx, request| {
            serve_content(ctx.app_handle(), request)
        })
        .setup(|app| {
            setup_app(app)?;
            Ok(())
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "update-sekarang" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    let dirs = dirs_of(&app);
                    flows::update_now(&app, &dirs);
                });
            }
            "cek-update" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    let dirs = dirs_of(&app);
                    flows::check_update(&app, &dirs);
                });
            }
            "muat-ulang" => {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.eval("location.reload()");
                }
            }
            "keluar" => app.exit(0),
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("gagal menjalankan NPB Rush");
}

fn dirs_of<R: tauri::Runtime>(app: &AppHandle<R>) -> Arc<content::Dirs> {
    app.state::<State>().dirs.clone()
}

fn setup_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir()?;
    let dirs = Arc::new(content::Dirs::new(&data_dir));
    dirs.ensure().map_err(|e| format!("gagal menyiapkan folder data aplikasi: {e}"))?;

    // pasang konten bawaan bila belum ada; bila gagal, coba unduh dari GitHub
    if let Err(e) = content::ensure_installed(&dirs) {
        eprintln!("konten bawaan: {e} - mencoba mengunduh dari GitHub...");
        if let Ok(cfg) = config::load() {
            let d2 = dirs.clone();
            let _ = content::github_download_install(&d2, &cfg, |_, _| {});
        }
        if !dirs.content.join("index.html").is_file() {
            eprintln!("PERINGATAN: konten aplikasi belum tersedia.");
        }
    }

    // server jembatan file (dipakai index.html lewat ?npb=PORT:TOKEN)
    let b = bridge::start(app.handle().clone(), dirs.clone())?;

    app.manage(State { dirs: dirs.clone() });

    // jendela utama
    let nama = config::load()
        .map(|c| c.app_name)
        .unwrap_or_else(|_| "NPB Rush".into());
    let judul = format!("{} {}", nama, versions::active_version(&dirs.content));
    let url = format!("applocal://localhost/index.html?npb={}:{}", b.port, b.token);
    WebviewWindowBuilder::new(
        app,
        "main",
        WebviewUrl::External(url.parse().expect("URL internal tidak valid")),
    )
    .title(&judul)
    .inner_size(1280.0, 820.0)
    .min_inner_size(760.0, 500.0)
    .center()
    .build()?;

    // ikon system tray + menu pembaruan
    let upd = MenuItem::with_id(app, "update-sekarang", "Update Sekarang", true, None::<&str>)?;
    let cek = MenuItem::with_id(app, "cek-update", "Cek Update", true, None::<&str>)?;
    let rel = MenuItem::with_id(app, "muat-ulang", "Muat Ulang Halaman", true, None::<&str>)?;
    let kel = MenuItem::with_id(app, "keluar", "Keluar", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&upd, &cek, &PredefinedMenuItem::separator(app)?, &rel, &kel])?;

    let mut tray = TrayIconBuilder::with_id("npb-tray")
        .menu(&menu)
        .tooltip(&nama);
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;

    Ok(())
}

// ---------------- penyaji file applocal:// ----------------

fn serve_content<R: tauri::Runtime>(
    app: &AppHandle<R>,
    request: Request<Vec<u8>>,
) -> Response<Cow<'static, [u8]>> {
    let raw = request.uri().path().to_string();
    let path = bridge::percent_decode(raw.trim_start_matches('/'));

    let base = match app.try_state::<State>() {
        Some(s) => s.dirs.content.clone(),
        None => {
            return build_response(500, "text/plain; charset=utf-8", b"status aplikasi belum siap".to_vec())
        }
    };

    // konten belum terpasang -> halaman galat
    if !base.join("index.html").is_file() {
        return build_response(200, "text/html; charset=utf-8", GALAT_HTML.as_bytes().to_vec());
    }

    if path.is_empty() {
        return match std::fs::read(base.join("index.html")) {
            Ok(d) => build_response(200, "text/html; charset=utf-8", d),
            Err(_) => build_response(500, "text/plain; charset=utf-8", b"gagal membaca index.html".to_vec()),
        };
    }
    if path.contains("..") || path.contains('\\') || path.contains(':') {
        return build_response(403, "text/plain; charset=utf-8", b"akses ditolak".to_vec());
    }
    let full = base.join(&path);
    match std::fs::read(&full) {
        Ok(data) => build_response(200, mime_for(&path), data),
        Err(_) => build_response(
            404,
            "text/plain; charset=utf-8",
            format!("404 - file tidak ditemukan: /{path}").into_bytes(),
        ),
    }
}

fn build_response(status: u16, tipe: &str, body: Vec<u8>) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(status)
        .header("Content-Type", tipe)
        .header("Cache-Control", "no-store")
        .body(Cow::Owned(body))
        .unwrap_or_else(|_| Response::new(Cow::Borrowed(b"error" as &[u8])))
}

fn mime_for(p: &str) -> &'static str {
    let p = p.to_lowercase();
    if p.ends_with(".html") || p.ends_with(".htm") {
        "text/html; charset=utf-8"
    } else if p.ends_with(".js") || p.ends_with(".mjs") {
        "text/javascript; charset=utf-8"
    } else if p.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if p.ends_with(".json") {
        "application/json; charset=utf-8"
    } else if p.ends_with(".png") {
        "image/png"
    } else if p.ends_with(".jpg") || p.ends_with(".jpeg") {
        "image/jpeg"
    } else if p.ends_with(".gif") {
        "image/gif"
    } else if p.ends_with(".svg") {
        "image/svg+xml"
    } else if p.ends_with(".ico") {
        "image/x-icon"
    } else if p.ends_with(".webp") {
        "image/webp"
    } else if p.ends_with(".bmp") {
        "image/bmp"
    } else if p.ends_with(".mp3") {
        "audio/mpeg"
    } else if p.ends_with(".wav") {
        "audio/wav"
    } else if p.ends_with(".ogg") {
        "audio/ogg"
    } else if p.ends_with(".mp4") {
        "video/mp4"
    } else if p.ends_with(".webm") {
        "video/webm"
    } else if p.ends_with(".woff") {
        "font/woff"
    } else if p.ends_with(".woff2") {
        "font/woff2"
    } else if p.ends_with(".ttf") {
        "font/ttf"
    } else if p.ends_with(".otf") {
        "font/otf"
    } else if p.ends_with(".txt") {
        "text/plain; charset=utf-8"
    } else if p.ends_with(".xml") {
        "application/xml"
    } else if p.ends_with(".pdf") {
        "application/pdf"
    } else if p.ends_with(".csv") {
        "text/csv; charset=utf-8"
    } else if p.ends_with(".wasm") {
        "application/wasm"
    } else {
        "application/octet-stream"
    }
}

const GALAT_HTML: &str = r#"<!doctype html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>NPB Rush</title>
<style>
 body{margin:0;font-family:"Segoe UI",system-ui,sans-serif;background:#0f172a;color:#e2e8f0;
      min-height:100vh;display:flex;align-items:center;justify-content:center;padding:24px}
 .c{max-width:600px;text-align:center;line-height:1.8}
 b{color:#38bdf8}
 button{margin-top:16px;padding:9px 22px;border:0;border-radius:8px;background:#0284c7;
        color:#fff;font:600 14px system-ui,sans-serif;cursor:pointer}
</style>
</head>
<body>
 <div class="c">
  <h2>Konten aplikasi belum terpasang</h2>
  <p>File aplikasi belum tersedia di komputer ini.<br><br>
  Buka <b>klik kanan ikon NPB Rush di system tray</b> (dekat jam Windows)<br>
  lalu pilih <b>Update Sekarang</b> untuk mengunduh dari GitHub.</p>
  <button onclick="location.reload()">Coba Lagi</button>
 </div>
</body>
</html>"#;
