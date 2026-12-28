//! Server ini mendengarkan di HTTP, jadi setiap path yang datang dari UI lewat sini dulu.
//! Tanpa gerbang ini, satu permintaan `readFile` dengan path `C:\Windows\...` akan dilayani.
//!
//! Dua langkah: path dibersihkan jadi mutlak dan tanpa `..`, lalu diperiksa harus berada di
//! dalam salah satu folder yang sudah Anda tambahkan sendiri. Bagian path yang sudah ada di
//! disk di-`canonicalize`, jadi symlink dan junction Windows ikut diurai — tanpa itu, sebuah
//! tautan di dalam folder Anda bisa menunjuk ke mana saja.
use crate::error::{AppError, Result};
use std::path::{Component, Path, PathBuf};

/// `\\?\C:\x` -> `C:\x`. `canonicalize` di Windows selalu memberi awalan verbatim; awalan itu
/// membingungkan kalau sampai ke UI, dan membuat dua path yang sama tidak terlihat sama.
pub fn strip_verbatim(p: &Path) -> PathBuf {
	let s = p.to_string_lossy();
	if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
		return PathBuf::from(format!(r"\\{rest}"));
	}
	match s.strip_prefix(r"\\?\") {
		Some(rest) => PathBuf::from(rest),
		None => p.to_path_buf(),
	}
}

/// Buang `.` dan `..` tanpa menyentuh disk. `..` yang mencoba naik melewati akar dibuang,
/// bukan diikuti: hasilnya tidak pernah keluar dari awalan path.
fn lexical(p: &Path) -> PathBuf {
	let mut out = PathBuf::new();
	let mut depth = 0usize;
	for c in p.components() {
		match c {
			Component::Prefix(_) | Component::RootDir => out.push(c.as_os_str()),
			Component::CurDir => {}
			Component::ParentDir => {
				if depth > 0 {
					out.pop();
					depth -= 1;
				}
			}
			Component::Normal(n) => {
				out.push(n);
				depth += 1;
			}
		}
	}
	out
}

/// Path mutlak, bersih, dan — sejauh berkasnya sudah ada — tanpa symlink.
///
/// Path yang belum ada tetap boleh (itulah `createFile`): bagian terdalam yang sudah ada
/// di-`canonicalize`, sisanya ditempel kembali. Jadi folder induknya tidak bisa dipalsukan.
pub fn resolve(p: &Path) -> Result<PathBuf> {
	if p.as_os_str().is_empty() {
		return Err(AppError::bad("Path kosong"));
	}
	let abs = if p.is_absolute() {
		p.to_path_buf()
	} else {
		std::env::current_dir().map_err(AppError::from)?.join(p)
	};
	let clean = lexical(&abs);

	// Cari leluhur terdalam yang sudah ada, lalu tempel kembali ekornya.
	let mut tail: Vec<&std::ffi::OsStr> = Vec::new();
	let mut probe = clean.as_path();
	loop {
		match probe.canonicalize() {
			Ok(real) => {
				let mut out = strip_verbatim(&real);
				for part in tail.iter().rev() {
					out.push(part);
				}
				return Ok(out);
			}
			Err(_) => match (probe.file_name(), probe.parent()) {
				(Some(name), Some(parent)) => {
					tail.push(name);
					probe = parent;
				}
				// Sudah sampai akar dan tetap tidak ada: drive-nya memang tidak ada.
				_ => return Ok(clean),
			},
		}
	}
}

/// Satu komponen path sama dengan yang lain. Windows tidak membedakan huruf besar-kecil;
/// kedua sisi sudah lewat `canonicalize` jadi biasanya identik, ini hanya jaring pengaman.
fn same(a: &std::ffi::OsStr, b: &std::ffi::OsStr) -> bool {
	if a == b {
		return true;
	}
	cfg!(windows) && a.as_encoded_bytes().eq_ignore_ascii_case(b.as_encoded_bytes())
}

/// `child` berada di dalam `parent`, atau memang `parent` itu sendiri.
pub fn under(child: &Path, parent: &Path) -> bool {
	let mut c = child.components();
	for want in parent.components() {
		match c.next() {
			Some(got) if same(got.as_os_str(), want.as_os_str()) => {}
			_ => return false,
		}
	}
	true
}

/// Daftar folder yang boleh disentuh pada satu permintaan.
pub struct Sandbox {
	roots: Vec<PathBuf>,
}

impl Sandbox {
	pub fn new(roots: Vec<PathBuf>) -> Self {
		Self { roots }
	}

	/// Path yang sudah bersih dan terbukti ada di dalam salah satu root.
	pub fn check(&self, p: &Path) -> Result<PathBuf> {
		let real = resolve(p)?;
		if self.roots.iter().any(|r| under(&real, r)) {
			Ok(real)
		} else {
			// Pesannya sengaja tidak menyebut daftar root: UI sudah tahu, penyerang tidak perlu.
			Err(AppError::forbidden(format!("Path di luar folder yang dibuka: {}", real.display())))
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Path mutlak dalam gaya sistem yang sedang dipakai: `C:\a\b` di Windows, `/a/b` di luar itu.
	/// Perlu karena backslash bukan pemisah di Unix — literal Windows akan terbaca sebagai satu
	/// nama berkas, jadi uji di bawah ini lolos tanpa menguji apa pun.
	fn p(rel: &str) -> PathBuf {
		if cfg!(windows) {
			PathBuf::from(format!(r"C:\{}", rel.replace('/', r"\")))
		} else {
			PathBuf::from(format!("/{rel}"))
		}
	}

	#[test]
	fn lexical_membuang_titik_dan_naik() {
		assert_eq!(lexical(&p("a/./b/../c")), p("a/c"));
	}

	#[test]
	fn naik_melewati_akar_tidak_keluar() {
		// Enam `..` dari akar tidak boleh menghasilkan apa pun di luar akar itu.
		assert_eq!(lexical(&p("a/../../../../sistem")), p("sistem"));
	}

	#[test]
	fn under_mengenali_diri_sendiri_dan_anak() {
		assert!(under(&p("a/b"), &p("a/b")));
		assert!(under(&p("a/b/c.md"), &p("a/b")));
		assert!(!under(&p("a/bb/c.md"), &p("a/b")));
		assert!(!under(&p("a"), &p("a/b")));
	}

	#[test]
	fn under_tidak_peduli_besar_kecil_di_windows() {
		assert_eq!(under(&p("A/B/c.md"), &p("a/b")), cfg!(windows));
	}

	#[test]
	fn sandbox_menolak_luar_root() {
		let dir = tempfile::tempdir().unwrap();
		let root = resolve(dir.path()).unwrap();
		let sb = Sandbox::new(vec![root.clone()]);

		assert!(sb.check(&root.join("catatan.md")).is_ok());
		assert!(sb.check(&p("sistem/rahasia")).is_err());
		// Keluar lewat `..` tidak bisa: dibersihkan dulu, baru diperiksa.
		assert!(sb.check(&root.join("..").join("tetangga.md")).is_err());
	}

	#[test]
	fn sandbox_menerima_berkas_yang_belum_ada() {
		let dir = tempfile::tempdir().unwrap();
		let root = resolve(dir.path()).unwrap();
		let sb = Sandbox::new(vec![root.clone()]);
		let baru = root.join("belum").join("ada.md");
		// Induknya pun belum ada; `resolve` tetap memberi path bersih di dalam root.
		assert!(sb.check(&baru).is_ok());
	}

	#[test]
	fn sandbox_kosong_menolak_semua() {
		let dir = tempfile::tempdir().unwrap();
		let sb = Sandbox::new(vec![]);
		assert!(sb.check(dir.path()).is_err());
	}
}
