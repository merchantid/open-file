//! Berkas JSON kecil yang dibaca dan ditulis utuh. Cukup untuk daftar folder dan pengaturan —
//! ukurannya kilobyte, bukan megabyte, jadi tidak ada gunanya basis data di sini.
//!
//! Tulisnya atomik: ke berkas `.tmp` lalu `rename`. Listrik mati di tengah penulisan tidak
//! meninggalkan JSON setengah jadi yang membuat aplikasi gagal start berikutnya.
use crate::error::{AppError, Result};
use serde::{Serialize, de::DeserializeOwned};
use std::path::Path;

/// Isi berkas, atau nilai bawaan kalau belum ada.
///
/// JSON rusak **tidak** menghapus berkasnya: ia disisihkan jadi `.rusak` dan aplikasi jalan
/// dengan nilai bawaan, supaya daftar folder Anda masih bisa diselamatkan dengan tangan.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
	let Ok(text) = std::fs::read_to_string(path) else {
		return T::default();
	};
	match serde_json::from_str(&text) {
		Ok(v) => v,
		Err(e) => {
			eprintln!("[store] {} tidak terbaca ({e}); dipindah ke .rusak", path.display());
			let _ = std::fs::rename(path, path.with_extension("rusak"));
			T::default()
		}
	}
}

pub fn save<T: Serialize>(path: &Path, value: &T) -> Result<()> {
	if let Some(dir) = path.parent() {
		std::fs::create_dir_all(dir)?;
	}
	let text = serde_json::to_string_pretty(value).map_err(|e| AppError::internal(e.to_string()))?;
	let tmp = path.with_extension("tmp");
	std::fs::write(&tmp, text)?;
	// `rename` di Windows gagal kalau tujuannya ada, jadi buang dulu.
	let _ = std::fs::remove_file(path);
	std::fs::rename(&tmp, path)?;
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde::Deserialize;

	#[derive(Default, Serialize, Deserialize, PartialEq, Debug)]
	struct Contoh {
		nama: String,
		angka: u32,
	}

	#[test]
	fn bolak_balik() {
		let dir = tempfile::tempdir().unwrap();
		let p = dir.path().join("a.json");
		assert_eq!(load::<Contoh>(&p), Contoh::default());

		let v = Contoh { nama: "satu".into(), angka: 7 };
		save(&p, &v).unwrap();
		assert_eq!(load::<Contoh>(&p), v);
	}

	#[test]
	fn json_rusak_disisihkan_bukan_dihapus() {
		let dir = tempfile::tempdir().unwrap();
		let p = dir.path().join("a.json");
		std::fs::write(&p, "{ bukan json").unwrap();

		assert_eq!(load::<Contoh>(&p), Contoh::default());
		assert!(!p.exists());
		assert_eq!(std::fs::read_to_string(p.with_extension("rusak")).unwrap(), "{ bukan json");
	}

	#[test]
	fn menimpa_berkas_yang_sudah_ada() {
		let dir = tempfile::tempdir().unwrap();
		let p = dir.path().join("a.json");
		save(&p, &Contoh { nama: "lama".into(), angka: 1 }).unwrap();
		save(&p, &Contoh { nama: "baru".into(), angka: 2 }).unwrap();
		assert_eq!(load::<Contoh>(&p).nama, "baru");
		assert!(!p.with_extension("tmp").exists());
	}
}
