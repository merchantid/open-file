//! Di mana data aplikasi tinggal. Tidak ada satu pun berkas aplikasi yang ditulis ke folder
//! yang Anda buka — itu janji inti produk ini, dan di sinilah ia ditegakkan.
use std::path::PathBuf;

/// `%APPDATA%\open-file` di Windows, `~/.config/open-file` di Linux.
/// `OPEN_FILE_HOME` menimpanya: dipakai uji dan untuk menjalankan dua salinan sekaligus.
pub fn home() -> PathBuf {
	if let Some(dir) = std::env::var_os("OPEN_FILE_HOME") {
		return PathBuf::from(dir);
	}
	dirs::config_dir().map(|d| d.join("open-file")).unwrap_or_else(|| PathBuf::from(".open-file"))
}

pub fn roots_file(home: &std::path::Path) -> PathBuf {
	home.join("roots.json")
}

pub fn settings_file(home: &std::path::Path) -> PathBuf {
	home.join("settings.json")
}

pub fn token_file(home: &std::path::Path) -> PathBuf {
	home.join("token")
}
