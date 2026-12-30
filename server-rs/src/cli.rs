//! Argumen baris perintah, ditangani dengan tangan. Programnya punya empat pilihan; satu crate
//! parser akan lebih panjang daripada ini.
use std::path::PathBuf;

pub const DEFAULT_PORT: u16 = 5378;

pub struct Args {
	pub port: u16,
	pub ui_dir: PathBuf,
	pub home: PathBuf,
	/// Cetak tautan masuk lalu buka di browser bawaan.
	pub open: bool,
	/// Browser lokal pun harus membawa token.
	pub require_token: bool,
	/// Folder yang langsung dibuka saat start, selain yang sudah tersimpan.
	pub projects: Vec<PathBuf>,
}

pub const USAGE: &str = "\
open-file — buka banyak folder sekaligus, UI-nya di tab browser

  open-file [pilihan] [folder...]

  --port <n>        Port server (bawaan 5378, atau OPEN_FILE_PORT)
  --ui-dir <path>   Folder hasil build UI (bawaan: ui/build terdekat, atau OPEN_FILE_UI_DIR)
  --home <path>     Folder data aplikasi (bawaan: %APPDATA%\\open-file, atau OPEN_FILE_HOME)
  --open            Buka di browser bawaan
  --no-open         Jangan buka browser (menimpa --open yang ditulis sebelumnya)
  --require-token   Browser di mesin ini pun harus masuk lewat tautan bertoken
  -h, --help        Tampilkan ini

Folder yang disebut di akhir ditambahkan ke daftar, seperti menambahkannya dari UI.
Browser di mesin ini langsung masuk tanpa token. Dengan --require-token, tautan bertoken
dicetak saat start; buka sekali per browser, lalu bookmark.
";

/// Cari `ui/build` dari folder kerja lalu dari letak binary, naik beberapa tingkat. Ini yang
/// membuat `cargo run` dan exe hasil rilis sama-sama menemukan UI tanpa diberi tahu.
fn find_ui_dir() -> PathBuf {
	let mut kandidat: Vec<PathBuf> = Vec::new();
	if let Ok(cwd) = std::env::current_dir() {
		kandidat.push(cwd.clone());
		if let Some(p) = cwd.parent() {
			kandidat.push(p.to_path_buf());
		}
	}
	if let Ok(exe) = std::env::current_exe() {
		// `target/debug/open-file.exe` -> naik tiga tingkat sampai akar repo.
		let mut d = exe.parent().map(|p| p.to_path_buf());
		for _ in 0..4 {
			let Some(p) = d else { break };
			kandidat.push(p.clone());
			d = p.parent().map(|q| q.to_path_buf());
		}
	}
	for base in &kandidat {
		let coba = base.join("ui").join("build");
		if coba.is_dir() {
			return coba;
		}
	}
	// Tidak ketemu: tetap kembalikan tebakan terbaik, dan `ui.rs` akan menjelaskan sendiri.
	kandidat.first().cloned().unwrap_or_default().join("ui").join("build")
}

pub fn parse(argv: &[String]) -> Result<Args, String> {
	let mut args = Args {
		port: std::env::var("OPEN_FILE_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_PORT),
		ui_dir: std::env::var_os("OPEN_FILE_UI_DIR").map(PathBuf::from).unwrap_or_else(find_ui_dir),
		home: crate::paths::home(),
		open: false,
		require_token: false,
		projects: Vec::new(),
	};

	let mut it = argv.iter();
	while let Some(a) = it.next() {
		match a.as_str() {
			"-h" | "--help" => return Err(USAGE.to_string()),
			"--open" => args.open = true,
			// Dipakai pemasang pembaruan: salinan baru tidak boleh membuka tab kedua, karena
			// tab yang memintanya masih terbuka dan memuat ulang sendiri.
			"--no-open" => args.open = false,
			"--require-token" => args.require_token = true,
			"--port" => {
				let v = it.next().ok_or("--port perlu angka")?;
				args.port = v.parse().map_err(|_| format!("Port tidak sah: {v}"))?;
			}
			"--ui-dir" => args.ui_dir = PathBuf::from(it.next().ok_or("--ui-dir perlu path")?),
			"--home" => args.home = PathBuf::from(it.next().ok_or("--home perlu path")?),
			lain if lain.starts_with('-') => return Err(format!("Pilihan tidak dikenal: {lain}")),
			folder => args.projects.push(PathBuf::from(folder)),
		}
	}
	Ok(args)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn p(v: &[&str]) -> Result<Args, String> {
		parse(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>())
	}

	#[test]
	fn bawaan_tanpa_argumen() {
		// Hanya benar kalau env tidak menimpanya; uji ini berjalan tanpa env itu.
		let a = p(&[]).unwrap();
		assert!(a.port == DEFAULT_PORT || std::env::var("OPEN_FILE_PORT").is_ok());
		assert!(!a.open);
		assert!(a.projects.is_empty());
	}

	#[test]
	fn port_dan_folder() {
		let a = p(&["--port", "9000", r"C:\a", r"C:\b"]).unwrap();
		assert_eq!(a.port, 9000);
		assert_eq!(a.projects.len(), 2);
	}

	#[test]
	fn pilihan_salah_dilaporkan() {
		assert!(p(&["--port"]).is_err(), "nilai kurang");
		assert!(p(&["--port", "bukan-angka"]).is_err());
		assert!(p(&["--entah"]).is_err());
		assert!(p(&["--help"]).is_err(), "help keluar lewat Err, dicetak oleh main");
	}

	#[test]
	fn open_dan_ui_dir() {
		let a = p(&["--open", "--ui-dir", r"C:\x\build"]).unwrap();
		assert!(a.open);
		assert!(!p(&["--open", "--no-open"]).unwrap().open, "yang terakhir menang");
		assert_eq!(a.ui_dir, PathBuf::from(r"C:\x\build"));
	}
}
