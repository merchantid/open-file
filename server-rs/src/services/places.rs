//! **Satu-satunya modul yang melihat ke luar sandbox**, dan sengaja dipisah supaya pengecualian
//! itu kelihatan.
//!
//! Alasannya: untuk menambah folder, Anda harus bisa mengetikkan path yang belum pernah dibuka.
//! Jadi di sini boleh melihat *nama folder*, dan hanya itu — tidak ada isi berkas yang dibaca,
//! tidak ada berkas yang didaftar. Pintunya tetap di balik token.
use crate::error::{AppError, Result};
use crate::models::display_name;
use crate::sandbox;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Berapa banyak nama folder yang dikembalikan sekali lengkapi. Folder dengan ribuan subfolder
/// tidak perlu dikirim seluruhnya ke sebuah daftar saran.
const MAX: usize = 200;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Completion {
	/// Folder induk yang dipakai sebagai dasar saran.
	pub base: String,
	pub dirs: Vec<Suggestion>,
	pub truncated: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
	pub path: String,
	pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Places {
	pub home: String,
	pub places: Vec<Suggestion>,
}

/// Tempat-tempat yang biasa jadi titik awal: folder rumah, Desktop, Documents, dan di
/// Windows tiap drive yang terpasang.
pub fn places() -> Places {
	let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
	let mut places = Vec::new();

	let mut tambah = |p: Option<PathBuf>| {
		if let Some(p) = p
			&& p.is_dir()
		{
			places.push(Suggestion { name: display_name(&p), path: p.to_string_lossy().into_owned() });
		}
	};
	tambah(Some(home.clone()));
	tambah(dirs::desktop_dir());
	tambah(dirs::document_dir());
	tambah(dirs::download_dir());

	#[cfg(windows)]
	for huruf in b'A'..=b'Z' {
		let drive = PathBuf::from(format!(r"{}:\", huruf as char));
		// `is_dir` pada drive yang tidak ada langsung false, tanpa dialog "masukkan disk".
		if drive.is_dir() {
			places.push(Suggestion {
				name: format!("{}:", huruf as char),
				path: drive.to_string_lossy().into_owned(),
			});
		}
	}

	Places { home: home.to_string_lossy().into_owned(), places }
}

/// Lengkapi path yang sedang diketik. `C:\pro` memberi `C:\project`, `C:\Program Files`, dst.
///
/// Path yang diakhiri pemisah dianggap folder itu sendiri, jadi `C:\project\` mendaftar isinya.
pub fn complete(input: &str) -> Result<Completion> {
	let input = input.trim();
	if input.is_empty() {
		let p = places();
		return Ok(Completion { base: p.home, dirs: p.places, truncated: false });
	}

	let raw = Path::new(input);
	let berakhir_pemisah = input.ends_with(['\\', '/']);
	let (dir, awalan) = if berakhir_pemisah {
		(raw.to_path_buf(), String::new())
	} else {
		match (raw.parent(), raw.file_name()) {
			(Some(parent), Some(name)) if !parent.as_os_str().is_empty() => {
				(parent.to_path_buf(), name.to_string_lossy().to_lowercase())
			}
			// `C:\` atau `/`: tidak ada induk, daftar isinya sendiri.
			_ => (raw.to_path_buf(), String::new()),
		}
	};

	let dir = sandbox::resolve(&dir)?;
	let Ok(baca) = std::fs::read_dir(&dir) else {
		// Folder yang belum ada atau tidak terbaca bukan galat: orang masih mengetik.
		return Ok(Completion {
			base: dir.to_string_lossy().into_owned(),
			dirs: Vec::new(),
			truncated: false,
		});
	};

	let mut dirs = Vec::new();
	let mut truncated = false;
	for e in baca {
		let Ok(e) = e else { continue };
		// `file_type` dari `read_dir` tidak mengikuti tautan; folder nyata saja yang disarankan.
		if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
			continue;
		}
		let name = e.file_name().to_string_lossy().into_owned();
		if !awalan.is_empty() && !name.to_lowercase().starts_with(&awalan) {
			continue;
		}
		if dirs.len() >= MAX {
			truncated = true;
			break;
		}
		dirs.push(Suggestion { path: e.path().to_string_lossy().into_owned(), name });
	}
	dirs.sort_by_key(|d| d.name.to_lowercase());

	Ok(Completion { base: dir.to_string_lossy().into_owned(), dirs, truncated })
}

/// Folder yang hendak dibuka harus benar-benar folder. Diperiksa di sini supaya pesannya
/// jelas sebelum sampai ke `roots::add`.
pub fn check_openable(path: &str) -> Result<PathBuf> {
	let p = sandbox::resolve(Path::new(path))?;
	if !p.is_dir() {
		return Err(AppError::bad(format!("Bukan folder: {}", p.display())));
	}
	Ok(p)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn melengkapi_dengan_awalan() {
		let dir = tempfile::tempdir().unwrap();
		std::fs::create_dir(dir.path().join("proyek-satu")).unwrap();
		std::fs::create_dir(dir.path().join("proyek-dua")).unwrap();
		std::fs::create_dir(dir.path().join("lain")).unwrap();
		std::fs::write(dir.path().join("proyek.md"), "").unwrap();

		let input = dir.path().join("proyek").to_string_lossy().into_owned();
		let hasil = complete(&input).unwrap();
		let nama: Vec<_> = hasil.dirs.iter().map(|d| d.name.as_str()).collect();
		assert_eq!(nama, ["proyek-dua", "proyek-satu"], "folder saja, urut abjad");
	}

	#[test]
	fn diakhiri_pemisah_mendaftar_isinya() {
		let dir = tempfile::tempdir().unwrap();
		std::fs::create_dir(dir.path().join("a")).unwrap();
		std::fs::create_dir(dir.path().join("b")).unwrap();

		let input = format!("{}{}", dir.path().to_string_lossy(), std::path::MAIN_SEPARATOR);
		assert_eq!(complete(&input).unwrap().dirs.len(), 2);
	}

	#[test]
	fn folder_belum_ada_bukan_galat() {
		let hasil = complete(r"C:\tidak\ada\xyz").unwrap();
		assert!(hasil.dirs.is_empty());
	}

	#[test]
	fn input_kosong_memberi_tempat_awal() {
		let hasil = complete("").unwrap();
		assert!(!hasil.dirs.is_empty(), "paling tidak folder rumah");
	}

	#[test]
	fn berkas_bukan_folder_ditolak() {
		let dir = tempfile::tempdir().unwrap();
		let f = dir.path().join("a.md");
		std::fs::write(&f, "").unwrap();
		assert!(check_openable(&f.to_string_lossy()).is_err());
		assert!(check_openable(&dir.path().to_string_lossy()).is_ok());
	}
}
