// config.rs - membaca update-config.json (info repo GitHub tempat file
// aplikasi di-push). Config dibaca dari file di sebelah .exe (bisa diganti
// tanpa build ulang); bila tidak ada, dipakai config yang ditempelkan ke
// dalam exe saat build.
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct RepoConfig {
    pub github_user: String,
    pub github_repo: String,
    #[serde(default = "default_cabang")]
    pub branch: String,
    #[serde(default = "default_nama")]
    pub app_name: String,
}

fn default_cabang() -> String {
    "main".into()
}
fn default_nama() -> String {
    "NPB Rush".into()
}

const EMBEDDED: &str = include_str!("../../update-config.json");

pub fn load() -> Result<RepoConfig, String> {
    // 1) utamakan file di sebelah .exe
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let f = dir.join("update-config.json");
            if f.is_file() {
                if let Ok(text) = std::fs::read_to_string(&f) {
                    return serde_json::from_str::<RepoConfig>(&text)
                        .map_err(|e| format!("update-config.json di sebelah aplikasi tidak valid: {e}"))
                        .and_then(validasi);
                }
            }
        }
    }
    // 2) fallback: config yang ditempel saat build
    serde_json::from_str::<RepoConfig>(EMBEDDED)
        .map_err(|e| format!("update-config.json tidak valid: {e}"))
        .and_then(validasi)
}

fn validasi(c: RepoConfig) -> Result<RepoConfig, String> {
    if c.github_user.trim().is_empty() || c.github_user.contains("GANTI") {
        return Err("update-config.json belum diisi: github_user masih kosong/placeholder.".into());
    }
    if c.github_repo.trim().is_empty() || c.github_repo.contains("GANTI") {
        return Err(
            "update-config.json belum diisi: github_repo masih kosong/placeholder (isi nama repo GitHub tempat file aplikasi di-push)."
                .into(),
        );
    }
    Ok(c)
}

/// Enkode nama file agar aman dipakai di URL (spasi, karakter non-ASCII, dsb.).
pub fn encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.as_bytes() {
        let c = *b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | '~' | '/') {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

impl RepoConfig {
    /// URL file di repo GitHub (folder app-content).
    pub fn raw_url(&self, path: &str) -> String {
        format!(
            "https://raw.githubusercontent.com/{}/{}/{}/app-content/{}",
            self.github_user.trim(),
            self.github_repo.trim(),
            self.branch.trim(),
            encode_path(path)
        )
    }
}
