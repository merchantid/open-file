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
	/// Berkas di folder yang sama. Dipakai untuk membuka satu berkas langsung dari kotak ini;
	/// yang dibuka tetap folder induknya — lihat `check_openable`.
	pub files: Vec<Suggestion>,
	pub truncated: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
	pub path: String,
	pub name: String,
}

/// Satu level dari rantai folder, siap digambar sebagai satu kolom.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Column {
	pub dir: String,
	pub dirs: Vec<Suggestion>,
	pub files: Vec<Suggestion>,
	pub truncated: bool,
}

/// Path yang sedang diketik sebagai seluruh rantai folder menuju ke sana, satu kolom per
/// level. Satu daftar cuma bisa bilang "Anda ada di sini"; kolom-kolom juga menunjukkan apa
/// yang ada di samping tiap belokan yang membawa ke sini, jadi salah belok tinggal naik satu
/// baris di kolom yang tidak pernah ditinggalkan.
///
/// Satu panggilan, bukan satu per kolom: rantainya sudah tersirat di path, jadi memintanya
/// sepotong-sepotong berarti UI menghitung ulang apa yang sudah dikatakan path itu, empat
/// kali, tiap ketikan.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Columns {
	/// Folder kolom terakhir — yang sedang dibaca.
	pub base: String,
	pub columns: Vec<Column>,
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

/// Folder yang pernah dibuka, siap ditaruh di daftar riwayat. Yang sudah hilang dari disk
/// dilewati — riwayat yang menawarkan tempat yang tidak ada lagi cuma bikin salah klik.
pub fn recent(paths: &[String]) -> Vec<Suggestion> {
	paths
		.iter()
		.map(PathBuf::from)
		.filter(|p| p.is_dir())
		.map(|p| Suggestion { name: display_name(&p), path: p.to_string_lossy().into_owned() })
		.collect()
}

/// Lengkapi path yang sedang diketik. `C:\pro` memberi `C:\project`, `C:\Program Files`, dst.
///
/// Path yang diakhiri pemisah dianggap folder itu sendiri, jadi `C:\project\` mendaftar isinya.
pub fn complete(input: &str, hidden: bool) -> Result<Completion> {
	let input = input.trim();
	if input.is_empty() {
		let p = places();
		return Ok(Completion { base: p.home, dirs: p.places, files: Vec::new(), truncated: false });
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

	Ok(isi(&sandbox::resolve(&dir)?, &awalan, hidden))
}

/// Isi satu folder, disaring oleh awalan nama. Dipakai `complete` dan `columns`: keduanya
/// membaca folder dengan cara yang sama, yang berbeda cuma folder mana yang dibaca.
fn isi(dir: &Path, awalan: &str, hidden: bool) -> Completion {
	let Ok(baca) = std::fs::read_dir(dir) else {
		// Folder yang belum ada atau tidak terbaca bukan galat: orang masih mengetik.
		return Completion {
			base: dir.to_string_lossy().into_owned(),
			dirs: Vec::new(),
			files: Vec::new(),
			truncated: false,
		};
	};

	let mut dirs = Vec::new();
	let mut files = Vec::new();
	let mut truncated = false;
	for e in baca {
		let Ok(e) = e else { continue };
		// `file_type` dari `read_dir` tidak mengikuti tautan; folder dan berkas nyata saja.
		let Ok(t) = e.file_type() else { continue };
		let name = e.file_name().to_string_lossy().into_owned();
		// Berkas titik menyingkir sampai diminta namanya — satu-satunya cara mencapai
		// `.github/workflows` sama sekali, tanpa membanjiri folder rumah dengan belasan
		// folder alat yang tidak pernah dibuka orang.
		if name.starts_with('.') && !hidden && !awalan.starts_with('.') {
			continue;
		}
		if !awalan.is_empty() && !name.to_lowercase().starts_with(awalan) {
			continue;
		}
		if dirs.len() + files.len() >= MAX {
			truncated = true;
			break;
		}
		let s = Suggestion { path: e.path().to_string_lossy().into_owned(), name };
		if t.is_dir() {
			dirs.push(s);
		} else if t.is_file() {
			files.push(s);
		}
	}
	dirs.sort_by_key(|d| d.name.to_lowercase());
	files.sort_by_key(|f| f.name.to_lowercase());

	Completion { base: dir.to_string_lossy().into_owned(), dirs, files, truncated }
}

/// Leluhur `dir`, dari rumah ke bawah — atau dari akar kalau `dir` ada di luar rumah.
/// Tanpa `dir` sendiri. Dimulai dari rumah karena dua kolom pertama sebuah path (`/Users`
/// lalu nama akun) bukan tempat siapa pun mencari, alasan yang sama kenapa path ditulis `~`.
fn rantai(dir: &Path, home: &Path) -> Vec<PathBuf> {
	let mut out = Vec::new();
	if dir == home {
		return out;
	}
	for a in dir.ancestors().skip(1) {
		out.push(a.to_path_buf());
		if a == home {
			break;
		}
	}
	out.reverse();
	out
}

/// Path yang sedang diketik sebagai rantai kolom. Hanya kolom terakhir yang disaring oleh
/// yang diketik; kolom di belakangnya adalah jalan ke sini, jadi isinya utuh.
pub fn columns(input: &str, hidden: bool) -> Result<Columns> {
	columns_from(input, &dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")), hidden)
}

/// Rumah sebagai parameter supaya bisa diuji di folder sementara.
fn columns_from(input: &str, home: &Path, hidden: bool) -> Result<Columns> {
	// Kotak yang kosong berarti rumah, bukan daftar tempat awal: di sini kolomnya harus
	// benar-benar sebuah folder supaya bisa dimasuki.
	let terakhir = if input.trim().is_empty() { isi(home, "", hidden) } else { complete(input, hidden)? };
	let base = PathBuf::from(&terakhir.base);

	let jalur = rantai(&base, home);
	let mut columns: Vec<Column> = Vec::with_capacity(jalur.len() + 1);
	for (i, f) in jalur.iter().enumerate() {
		let c = isi(f, "", hidden);
		let mut dirs = c.dirs;
		// Kolom di belakang harus memuat baris yang dilalui path. Folder dengan ribuan anak
		// terpotong di `MAX`, dan tanpa ini rantainya menunjukkan jalan yang tidak sampai ke
		// tempat yang tertulis di kotak isian.
		let berikut = jalur.get(i + 1).map(PathBuf::as_path).unwrap_or(base.as_path());
		if !dirs.iter().any(|d| Path::new(&d.path) == berikut) {
			dirs.push(Suggestion {
				path: berikut.to_string_lossy().into_owned(),
				name: display_name(berikut),
			});
			dirs.sort_by_key(|d| d.name.to_lowercase());
		}
		columns.push(Column { dir: c.base, dirs, files: c.files, truncated: c.truncated });
	}
	columns.push(Column {
		dir: terakhir.base.clone(),
		dirs: terakhir.dirs,
		files: terakhir.files,
		truncated: terakhir.truncated,
	});

	Ok(Columns { base: terakhir.base, columns })
}

/// Folder yang hendak dibuka harus benar-benar folder. Diperiksa di sini supaya pesannya
/// jelas sebelum sampai ke `roots::add`. Membuka satu berkas tetap lewat jalan ini: UI
/// menambahkan folder induknya dulu, baru membaca berkasnya — tanpa root, sandbox menolak.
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
		let hasil = complete(&input, false).unwrap();
		let nama: Vec<_> = hasil.dirs.iter().map(|d| d.name.as_str()).collect();
		assert_eq!(nama, ["proyek-dua", "proyek-satu"], "folder, urut abjad");
		let berkas: Vec<_> = hasil.files.iter().map(|f| f.name.as_str()).collect();
		assert_eq!(berkas, ["proyek.md"], "berkas terpisah dari folder, awalan yang sama");
	}

	#[test]
	fn diakhiri_pemisah_mendaftar_isinya() {
		let dir = tempfile::tempdir().unwrap();
		std::fs::create_dir(dir.path().join("a")).unwrap();
		std::fs::create_dir(dir.path().join("b")).unwrap();

		let input = format!("{}{}", dir.path().to_string_lossy(), std::path::MAIN_SEPARATOR);
		assert_eq!(complete(&input, false).unwrap().dirs.len(), 2);
	}

	#[test]
	fn folder_belum_ada_bukan_galat() {
		let hasil = complete(r"C:\tidak\ada\xyz", false).unwrap();
		assert!(hasil.dirs.is_empty());
	}

	#[test]
	fn input_kosong_memberi_tempat_awal() {
		let hasil = complete("", false).unwrap();
		assert!(!hasil.dirs.is_empty(), "paling tidak folder rumah");
	}

	#[test]
	fn kolom_satu_per_level_sampai_folder_yang_diketik() {
		let dir = tempfile::tempdir().unwrap();
		let rumah = sandbox::resolve(dir.path()).unwrap();
		std::fs::create_dir_all(rumah.join("project").join("ppt")).unwrap();
		std::fs::create_dir(rumah.join("project").join("lain")).unwrap();

		let input = rumah.join("project").join("pp").to_string_lossy().into_owned();
		let hasil = columns_from(&input, &rumah, false).unwrap();

		let jalur: Vec<_> = hasil.columns.iter().map(|c| c.dir.as_str()).collect();
		assert_eq!(
			jalur,
			[rumah.to_string_lossy().as_ref(), rumah.join("project").to_string_lossy().as_ref()],
			"rumah, lalu folder yang sedang diketik di dalamnya"
		);
		// Kolom terakhir disaring oleh yang diketik; kolom di belakangnya tidak.
		let akhir = hasil.columns.last().unwrap();
		assert_eq!(akhir.dirs.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["ppt"]);
		assert_eq!(hasil.columns[0].dirs.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["project"]);
	}

	#[test]
	fn kolom_di_belakang_tetap_memuat_baris_yang_dilalui() {
		let dir = tempfile::tempdir().unwrap();
		let rumah = sandbox::resolve(dir.path()).unwrap();
		// Lebih banyak dari `MAX`, jadi daftarnya pasti terpotong.
		for i in 0..MAX + 20 {
			std::fs::create_dir(rumah.join(format!("f{i:04}"))).unwrap();
		}
		let tujuan = rumah.join("zzz-terakhir");
		std::fs::create_dir(&tujuan).unwrap();

		let input = format!("{}{}", tujuan.to_string_lossy(), std::path::MAIN_SEPARATOR);
		let hasil = columns_from(&input, &rumah, false).unwrap();
		let belakang = &hasil.columns[0];
		assert!(belakang.truncated, "folder sebesar ini memang dipotong");
		assert!(
			belakang.dirs.iter().any(|d| d.name == "zzz-terakhir"),
			"baris yang dilalui path tetap ada walau daftarnya terpotong"
		);
	}

	#[test]
	fn berkas_titik_disembunyikan_sampai_diminta() {
		let dir = tempfile::tempdir().unwrap();
		std::fs::create_dir(dir.path().join(".github")).unwrap();
		std::fs::create_dir(dir.path().join("src")).unwrap();
		let base = dir.path().to_string_lossy().into_owned();
		let sep = std::path::MAIN_SEPARATOR;

		let nama = |input: &str, hidden: bool| -> Vec<String> {
			complete(input, hidden).unwrap().dirs.iter().map(|d| d.name.clone()).collect()
		};
		assert_eq!(nama(&format!("{base}{sep}"), false), ["src"]);
		assert_eq!(nama(&format!("{base}{sep}.gi"), false), [".github"], "diketik dengan titik, muncul");
		assert_eq!(nama(&format!("{base}{sep}"), true).len(), 2, "showHidden memunculkan keduanya");
	}

	#[test]
	fn rantai_berhenti_di_rumah() {
		let home = Path::new(if cfg!(windows) { r"C:\Users\a" } else { "/Users/a" });
		let dalam = home.join("project").join("ppt");
		let jalur: Vec<_> = rantai(&dalam, home).iter().map(|p| p.to_string_lossy().into_owned()).collect();
		assert_eq!(
			jalur,
			[home.to_string_lossy().into_owned(), home.join("project").to_string_lossy().into_owned()]
		);
		assert!(rantai(home, home).is_empty(), "berdiri di rumah berarti tidak ada kolom di belakangnya");
		// Di luar rumah rantainya dari akar, bukan kosong.
		let luar = Path::new(if cfg!(windows) { r"C:\tmp\x" } else { "/tmp/x" });
		assert!(rantai(luar, home).len() >= 2);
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
