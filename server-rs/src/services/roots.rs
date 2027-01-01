//! Daftar folder yang Anda buka. Ini seluruh "konfigurasi project" aplikasi ini: tidak ada
//! vault, tidak ada berkas `.open-file` yang dijatuhkan ke folder Anda, tidak ada index yang
//! dibangun di latar. Hanya daftar path, dan izin untuk menyentuh isinya.
use crate::error::{AppError, Result};
use crate::models::{Root, display_name};
use crate::sandbox;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RootsFile {
	#[serde(default)]
	pub roots: Vec<Root>,
	/// Naik setiap kali ada root baru, jadi urutan tambah selalu terjaga.
	#[serde(default)]
	pub next_order: i64,
	/// Folder yang pernah dibuka, terbaru di depan — termasuk yang sudah ditutup lagi. Satu-
	/// satunya yang tertinggal dari folder yang ditutup: daftar path, tanpa izin apa pun.
	#[serde(default)]
	pub recents: Vec<String>,
}

/// Panjang riwayat. Daftar yang lebih panjang dari satu layar bukan lagi jalan pintas.
const RECENTS_MAX: usize = 12;

/// Urutan tampil: yang dipin di atas, sisanya menurut urutan ditambahkan.
pub fn list(f: &RootsFile) -> Vec<Root> {
	let mut out = f.roots.clone();
	out.sort_by_key(|r| (!r.pinned, r.order, r.name.to_lowercase()));
	out
}

/// Path mentah untuk membangun sandbox satu permintaan.
pub fn paths(f: &RootsFile) -> Vec<PathBuf> {
	f.roots.iter().map(|r| PathBuf::from(&r.path)).collect()
}

/// Root yang memuat path ini, kalau ada. Dipakai untuk menghitung path relatif di hasil cari.
pub fn owning(f: &RootsFile, path: &std::path::Path) -> Option<Root> {
	f.roots
		.iter()
		.filter(|r| sandbox::under(path, std::path::Path::new(&r.path)))
		// Root terdalam yang cocok, kalau satu folder dibuka di dalam folder lain.
		.max_by_key(|r| r.path.len())
		.cloned()
}

/// Catat ke riwayat, terbaru di depan. Yang sudah ada dipindah ke depan, bukan digandakan.
fn ingat(f: &mut RootsFile, path: &str) {
	f.recents.retain(|p| p != path);
	f.recents.insert(0, path.to_string());
	f.recents.truncate(RECENTS_MAX);
}

/// Menambah folder yang sudah ada di daftar tidak menggandakannya — ia hanya dibuka kembali.
pub fn add(f: &mut RootsFile, path: &std::path::Path) -> Result<Root> {
	let real = sandbox::resolve(path)?;
	let meta = std::fs::metadata(&real)
		.map_err(|_| AppError::not_found(format!("Folder tidak ada: {}", real.display())))?;
	if !meta.is_dir() {
		return Err(AppError::bad("Yang ditambahkan harus folder, bukan berkas"));
	}
	// Di sini, bukan di pemanggil: semua jalan menuju "folder ini dibuka" lewat sini — dialog,
	// berkas yang dibuka dari luar, sesi yang dipulihkan.
	ingat(f, &real.to_string_lossy());

	if let Some(ada) = f.roots.iter_mut().find(|r| {
		sandbox::under(&real, std::path::Path::new(&r.path)) && r.path.len() == real.to_string_lossy().len()
	}) {
		ada.collapsed = false;
		return Ok(ada.clone());
	}

	let root = Root {
		id: uuid::Uuid::new_v4().to_string(),
		path: real.to_string_lossy().into_owned(),
		name: display_name(&real),
		collapsed: false,
		pinned: false,
		order: f.next_order,
	};
	f.next_order += 1;
	f.roots.push(root.clone());
	Ok(root)
}

/// Menutup folder hanya melepas izinnya. Tidak ada satu berkas pun yang disentuh.
pub fn remove(f: &mut RootsFile, id: &str) -> Result<()> {
	let sebelum = f.roots.len();
	f.roots.retain(|r| r.id != id);
	if f.roots.len() == sebelum {
		return Err(AppError::not_found("Folder itu tidak ada di daftar"));
	}
	Ok(())
}

pub fn set_collapsed(f: &mut RootsFile, id: &str, collapsed: bool) -> Result<()> {
	let r = f
		.roots
		.iter_mut()
		.find(|r| r.id == id)
		.ok_or_else(|| AppError::not_found("Folder itu tidak ada di daftar"))?;
	r.collapsed = collapsed;
	Ok(())
}

pub fn set_pinned(f: &mut RootsFile, id: &str, pinned: bool) -> Result<()> {
	let r = f
		.roots
		.iter_mut()
		.find(|r| r.id == id)
		.ok_or_else(|| AppError::not_found("Folder itu tidak ada di daftar"))?;
	r.pinned = pinned;
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn tambah_lalu_temukan() {
		let dir = tempfile::tempdir().unwrap();
		let mut f = RootsFile::default();
		let r = add(&mut f, dir.path()).unwrap();
		assert_eq!(r.name, crate::models::display_name(&sandbox::resolve(dir.path()).unwrap()));
		assert_eq!(list(&f).len(), 1);
		assert_eq!(list(&f)[0].id, r.id);
	}

	#[test]
	fn tambah_dua_kali_tidak_menggandakan() {
		let dir = tempfile::tempdir().unwrap();
		let mut f = RootsFile::default();
		let a = add(&mut f, dir.path()).unwrap();
		let b = add(&mut f, dir.path()).unwrap();
		assert_eq!(a.id, b.id);
		assert_eq!(f.roots.len(), 1);
	}

	#[test]
	fn berkas_bukan_folder_ditolak() {
		let dir = tempfile::tempdir().unwrap();
		let berkas = dir.path().join("a.md");
		std::fs::write(&berkas, "halo").unwrap();
		let mut f = RootsFile::default();
		assert!(add(&mut f, &berkas).is_err());
	}

	#[test]
	fn folder_tidak_ada_ditolak() {
		let mut f = RootsFile::default();
		assert!(add(&mut f, std::path::Path::new(r"C:\tidak\ada\sama\sekali\xyz")).is_err());
	}

	#[test]
	fn dipin_naik_ke_atas() {
		let a = tempfile::tempdir().unwrap();
		let b = tempfile::tempdir().unwrap();
		let mut f = RootsFile::default();
		add(&mut f, a.path()).unwrap();
		let kedua = add(&mut f, b.path()).unwrap();

		assert_eq!(list(&f)[1].id, kedua.id);
		set_pinned(&mut f, &kedua.id, true).unwrap();
		assert_eq!(list(&f)[0].id, kedua.id, "yang dipin tampil duluan");
	}

	#[test]
	fn tutup_folder_tidak_menyentuh_berkas() {
		let dir = tempfile::tempdir().unwrap();
		let berkas = dir.path().join("a.md");
		std::fs::write(&berkas, "halo").unwrap();

		let mut f = RootsFile::default();
		let r = add(&mut f, dir.path()).unwrap();
		remove(&mut f, &r.id).unwrap();

		assert!(f.roots.is_empty());
		assert_eq!(std::fs::read_to_string(&berkas).unwrap(), "halo");
		assert!(remove(&mut f, &r.id).is_err(), "menutup dua kali itu galat");
	}

	#[test]
	fn riwayat_menyimpan_yang_sudah_ditutup() {
		let a = tempfile::tempdir().unwrap();
		let b = tempfile::tempdir().unwrap();
		let jalan = |d: &tempfile::TempDir| sandbox::resolve(d.path()).unwrap().to_string_lossy().into_owned();

		let mut f = RootsFile::default();
		let r = add(&mut f, a.path()).unwrap();
		add(&mut f, b.path()).unwrap();
		assert_eq!(f.recents, [jalan(&b), jalan(&a)], "terbaru di depan");

		add(&mut f, a.path()).unwrap();
		assert_eq!(f.recents, [jalan(&a), jalan(&b)], "dibuka lagi naik ke depan, tidak digandakan");

		remove(&mut f, &r.id).unwrap();
		assert_eq!(f.recents.len(), 2, "menutup folder tidak menghapus jejaknya");
	}

	#[test]
	fn riwayat_dipotong_di_batasnya() {
		let dir = tempfile::tempdir().unwrap();
		let mut f = RootsFile::default();
		for i in 0..RECENTS_MAX + 3 {
			let anak = dir.path().join(format!("f{i}"));
			std::fs::create_dir(&anak).unwrap();
			add(&mut f, &anak).unwrap();
		}
		assert_eq!(f.recents.len(), RECENTS_MAX);
		assert!(f.recents[0].ends_with(&format!("f{}", RECENTS_MAX + 2)));
	}

	#[test]
	fn root_terdalam_yang_memiliki_path() {
		let dir = tempfile::tempdir().unwrap();
		let dalam = dir.path().join("dalam");
		std::fs::create_dir(&dalam).unwrap();

		let mut f = RootsFile::default();
		let luar = add(&mut f, dir.path()).unwrap();
		let anak = add(&mut f, &dalam).unwrap();

		let p = sandbox::resolve(&dalam.join("a.md")).unwrap();
		assert_eq!(owning(&f, &p).unwrap().id, anak.id);
		let q = sandbox::resolve(&dir.path().join("b.md")).unwrap();
		assert_eq!(owning(&f, &q).unwrap().id, luar.id);
	}
}
