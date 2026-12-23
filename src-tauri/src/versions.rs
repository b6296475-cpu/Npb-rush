// versions.rs - pembacaan/penulisan version.json, pengambilan versi dari
// meta "npb-version" di index.html, daftar cadangan (backup), dan stempel
// waktu untuk nama folder cadangan.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct VersionFile {
    pub version: String,
    #[serde(default)]
    pub files: Vec<String>,
}

/// Ambil versi dari <meta name="npb-version" content="v1.71"> di dalam HTML.
/// Mendukung urutan atribut name/content bolak-balik dan kutip ganda/tunggal.
pub fn extract_html_version(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut from = 0usize;
    loop {
        let i = lower[from..].find("npb-version")? + from;
        // batasi pada tag <meta ...> yang memuat kemunculan ini
        let buka = lower[..i].rfind('<').unwrap_or(0);
        let tutup = i + lower[i..].find('>')?;
        let tag = &lower[buka..tutup];
        if tag.contains("meta") {
            if let Some(ci) = tag.find("content") {
                let b = tag.as_bytes();
                let mut j = ci + 7;
                while j < b.len() && (b[j] as char).is_ascii_whitespace() {
                    j += 1;
                }
                if j < b.len() && b[j] == b'=' {
                    j += 1;
                    while j < b.len() && (b[j] as char).is_ascii_whitespace() {
                        j += 1;
                    }
                    if j < b.len() && (b[j] == b'"' || b[j] == b'\'') {
                        let tanda = b[j] as char;
                        if let Some(akhir) = tag[j + 1..].find(tanda) {
                            let awal = buka + j + 1;
                            let val = html[awal..awal + akhir].trim().to_string();
                            if !val.is_empty() {
                                return Some(val);
                            }
                        }
                    }
                }
            }
        }
        from = tutup + 1;
        if from >= lower.len() {
            return None;
        }
    }
}

pub fn read_version_file(dir: &Path) -> Option<VersionFile> {
    let text = fs::read_to_string(dir.join("version.json")).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_version_file(dir: &Path, v: &VersionFile) -> Result<(), String> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir).map_err(|e| format!("gagal membuat folder: {e}"))?;
    fs::write(dir.join("version.json"), text).map_err(|e| format!("gagal menulis version.json: {e}"))
}

pub fn html_version_of(dir: &Path) -> Option<String> {
    let html = fs::read_to_string(dir.join("index.html")).ok()?;
    extract_html_version(&html)
}

/// Versi aplikasi yang sedang terpasang.
pub fn active_version(dir: &Path) -> String {
    if let Some(v) = read_version_file(dir) {
        if !v.version.is_empty() {
            return v.version;
        }
    }
    html_version_of(dir).unwrap_or_else(|| "v?".into())
}

/// Stempel waktu UTC "YYYYMMDD-HHMMSS" untuk nama folder cadangan.
pub fn stamp_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let detik = now.as_secs() as i64;
    let hari = detik.div_euclid(86400);
    let sisa = detik.rem_euclid(86400);
    let (h, m, s) = (sisa / 3600, (sisa % 3600) / 60, sisa % 60);
    let (y, mo, d) = civil_from_days(hari);
    format!("{y:04}{mo:02}{d:02}-{h:02}{m:02}{s:02}")
}

/// Algoritma hari-since-epoch -> tanggal (Howard Hinnant).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// "20261223-101530" -> "23-12-2026 10:15" untuk tampilan daftar cadangan.
pub fn stamp_to_display(stamp: &str) -> String {
    if stamp.len() >= 14 && stamp.as_bytes()[8] == b'-' {
        let y = &stamp[0..4];
        let mo = &stamp[4..6];
        let d = &stamp[6..8];
        let h = &stamp[9..11];
        let mi = &stamp[11..13];
        return format!("{d}-{mo}-{y} {h}:{mi}");
    }
    stamp.to_string()
}

#[derive(Serialize, Clone, Debug)]
pub struct BackupInfo {
    pub name: String,
    pub version: String,
    pub time: String,
}

/// Daftar cadangan versi (folder backup/app-*) dari yang terbaru.
pub fn list_backups(backup_dir: &Path) -> Vec<BackupInfo> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(backup_dir) {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if !p.is_dir() || !name.starts_with("app-") {
                continue;
            }
            let version = active_version(&p);
            let time = stamp_to_display(name.trim_start_matches("app-"));
            out.push(BackupInfo { name, version, time });
        }
    }
    out.sort_by(|a, b| b.name.cmp(&a.name));
    out
}
