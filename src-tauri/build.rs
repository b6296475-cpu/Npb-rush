// build.rs - selain membangun Tauri, skrip ini MENEMPELKAN semua file di
// folder ../app-content ke dalam exe sebagai "versi bawaan" (builtin),
// sehingga aplikasi bisa langsung dipakai saat pertama dibuka tanpa internet.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn kumpulkan(dir: &Path, hasil: &mut Vec<PathBuf>) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                kumpulkan(&p, hasil);
            } else {
                hasil.push(p);
            }
        }
    }
}

// Dekode base64 tanpa crate tambahan (std saja).
fn b64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a' + 26) as u32,
            b'0'..=b'9' => (c - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => continue, // spasi / '=' diabaikan
        };
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let konten = manifest_dir.join("..").join("app-content");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let tujuan = out_dir.join("embedded_content.rs");

    let mut files: Vec<PathBuf> = Vec::new();
    if konten.is_dir() {
        kumpulkan(&konten, &mut files);
        files.sort();
    }

    let mut isi = String::new();
    for p in &files {
        let rel = p
            .strip_prefix(&konten)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        isi.push_str(&format!(
            "    ({:?}, include_bytes!({:?})),\n",
            rel,
            p.to_string_lossy().to_string()
        ));
    }
    if files.is_empty() {
        println!(
            "cargo:warning=Folder app-content kosong/tidak ada: {} - aplikasi akan mencoba unduh dari GitHub saat pertama dibuka",
            konten.display()
        );
    }
    fs::write(
        &tujuan,
        format!(
            "// DIHASILKAN OLEH build.rs - JANGAN DIEDIT LANGSUNG.\npub static EMBEDDED_FILES: &[(&str, &[u8])] = &[\n{}];\n",
            isi
        ),
    )
    .expect("gagal menulis embedded_content.rs");

    println!("cargo:rerun-if-changed={}", konten.display());

    // Pulihkan icons/icon.ico dari icon.ico.b64 jika file binernya belum ada.
    // (Repo GitHub hanya menyimpan versi teks base64 agar aman di-push via API;
    //  zip lokal sudah berisi icon.ico asli dan tidak akan tertimpa.)
    let icon = manifest_dir.join("icons").join("icon.ico");
    if !icon.exists() {
        let sumber = manifest_dir.join("icons").join("icon.ico.b64");
        if let Ok(teks) = fs::read_to_string(&sumber) {
            let data = b64_decode(&teks);
            if !data.is_empty() {
                fs::create_dir_all(icon.parent().unwrap()).ok();
                fs::write(&icon, &data).expect("gagal menulis icons/icon.ico hasil decode");
                println!("cargo:warning=icons/icon.ico dipulihkan dari icon.ico.b64");
            }
        }
    }
    println!("cargo:rerun-if-changed={}", icon.display());

    tauri_build::build();
}
