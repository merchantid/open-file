//! Operasi berkas. Setiap fungsi menerima `Sandbox` dan memanggil `check` lebih dulu — tidak
//! ada jalan pintas, karena path di sini datang dari permintaan HTTP.
use crate::error::{AppError, Result};
use crate::models::{DirEntry, FileDoc, FileInfo, Stat, display_name, ms, name_problem};
use crate::sandbox::Sandbox;
use std::path::{Path, PathBuf};

/// Berkas lebih besar dari ini tidak dibuka di editor. Bukan batas teknis — editor teks di
/// browser mulai tersendat jauh sebelum ini, dan membaca 200 MB ke dalam RAM bukan yang
/// Anda maksud ketika salah klik.
const MAX_READ: u64 = 8 * 1024 * 1024;

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

fn s(p: &Path) -> String {
	p.to_string_lossy().into_owned()
}

/// Berawalan titik, atau beratribut hidden di Windows.
#[cfg(windows)]
fn is_hidden(path: &Path, meta: &std::fs::Metadata) -> bool {
	use std::os::windows::fs::MetadataExt;
	const HIDDEN: u32 = 0x2;
	const SYSTEM: u32 = 0x4;
	let attr = meta.file_attributes();
	attr & (HIDDEN | SYSTEM) != 0 || display_name(path).starts_with('.')
}

#[cfg(not(windows))]
fn is_hidden(path: &Path, _meta: &std::fs::Metadata) -> bool {
	display_name(path).starts_with('.')
}

fn entry(path: &Path, meta: &std::fs::Metadata, symlink: bool) -> DirEntry {
	DirEntry {
		path: s(path),
		name: display_name(path),
		is_dir: meta.is_dir(),
		size: if meta.is_dir() { 0 } else { meta.len() },
		mtime_ms: ms(meta.modified()),
		hidden: is_hidden(path, meta),
		symlink,
	}
}

fn stat_of(meta: &std::fs::Metadata) -> Stat {
	Stat { size: meta.len(), mtime_ms: ms(meta.modified()), read_only: meta.permissions().readonly() }
}

/// Isi satu folder. Folder duluan, lalu berkas, masing-masing menurut abjad — urutan yang
/// sama dengan yang diharapkan orang dari panel project mana pun.
pub fn list_dir(sb: &Sandbox, path: &Path, show_hidden: bool) -> Result<Vec<DirEntry>> {
	let dir = sb.check(path)?;
	let mut out = Vec::new();
	for e in std::fs::read_dir(&dir)? {
		let Ok(e) = e else { continue };
		let p = e.path();
		// `symlink_metadata` dulu: tautan yang menggantung tetap tampil, tidak menghilang diam-diam.
		let Ok(link_meta) = e.metadata() else { continue };
		let symlink = link_meta.file_type().is_symlink();
		let meta = if symlink { std::fs::metadata(&p).unwrap_or(link_meta) } else { link_meta };
		let row = entry(&p, &meta, symlink);
		if row.hidden && !show_hidden {
			continue;
		}
		out.push(row);
	}
	out.sort_by(|a, b| {
		b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
	});
	Ok(out)
}

/// Berkas biner dikenali dari byte NUL di 8 KB pertama. Tidak sempurna, tapi inilah yang
/// dipakai `git diff` dan cukup untuk mencegah editor menelan berkas `.png`.
fn looks_binary(bytes: &[u8]) -> bool {
	bytes.iter().take(8192).any(|b| *b == 0)
}

pub fn read_file(sb: &Sandbox, path: &Path) -> Result<FileDoc> {
	let p = sb.check(path)?;
	let meta = std::fs::metadata(&p)?;
	if meta.is_dir() {
		return Err(AppError::bad("Itu folder, bukan berkas"));
	}
	if meta.len() > MAX_READ {
		return Err(AppError::bad(format!(
			"Berkas terlalu besar untuk dibuka ({} MB, batasnya {} MB)",
			meta.len() / 1_048_576,
			MAX_READ / 1_048_576
		)));
	}
	let raw = std::fs::read(&p)?;
	if looks_binary(&raw) {
		return Err(AppError::bad("Berkas ini biner, bukan teks"));
	}
	// BOM dibuang dari isi yang dikirim ke editor, tapi berkasnya tidak diubah; `write_file`
	// memasangnya kembali kalau memang ada. Tanpa ini, BOM tampil sebagai karakter hantu.
	let body = raw.strip_prefix(BOM).unwrap_or(&raw);
	let content = String::from_utf8_lossy(body).into_owned();

	Ok(FileDoc { path: s(&p), name: display_name(&p), content, stat: stat_of(&meta) })
}

/// Hasil simpan. `conflict` berarti **tidak ada yang ditulis**: berkasnya berubah di disk
/// sejak terakhir Anda baca, dan menimpanya diam-diam akan menghapus perubahan itu.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteResult {
	pub stat: Stat,
	pub conflict: bool,
}

/// Menyimpan isi berkas.
///
/// `expected_mtime` adalah `stat.mtimeMs` dari waktu berkas itu dibaca. Kalau tidak cocok,
/// penulisan dibatalkan dan `conflict: true` dikembalikan bersama keadaan berkas sekarang;
/// UI menampilkan peringatan, dan menyimpan ulang **tanpa** `expectedMtimeMs` memaksa timpa.
///
/// Ditulis di tempat, bukan lewat berkas sementara lalu `rename`: `rename` akan mengganti
/// tautan simbolik dengan berkas biasa dan memutus hardlink.
pub fn write_file(
	sb: &Sandbox,
	path: &Path,
	content: &str,
	expected_mtime: Option<u64>,
) -> Result<WriteResult> {
	let p = sb.check(path)?;
	let ada = std::fs::metadata(&p).ok();

	if let (Some(want), Some(meta)) = (expected_mtime, ada.as_ref()) {
		let now = ms(meta.modified());
		// `0` berarti sistem berkas tidak memberi waktu; jangan menolak simpan karenanya.
		if now != 0 && want != 0 && now != want {
			return Ok(WriteResult { stat: stat_of(meta), conflict: true });
		}
	}

	// BOM dipertahankan apa adanya: berkas yang datang dengan BOM tetap punya BOM.
	let had_bom = ada.is_some() && {
		let mut head = [0u8; 3];
		std::fs::File::open(&p)
			.and_then(|mut f| std::io::Read::read(&mut f, &mut head))
			.map(|n| n == 3 && head == BOM)
			.unwrap_or(false)
	};

	if let Some(dir) = p.parent() {
		std::fs::create_dir_all(dir)?;
	}
	if had_bom {
		let mut bytes = BOM.to_vec();
		bytes.extend_from_slice(content.as_bytes());
		std::fs::write(&p, bytes)?;
	} else {
		std::fs::write(&p, content.as_bytes())?;
	}

	Ok(WriteResult { stat: stat_of(&std::fs::metadata(&p)?), conflict: false })
}

/// `catatan.md` yang sudah ada jadi `catatan 2.md`, lalu `catatan 3.md`. Tidak pernah menimpa.
pub fn unique_path(p: &Path) -> PathBuf {
	if !p.exists() {
		return p.to_path_buf();
	}
	let dir = p.parent().unwrap_or(Path::new("."));
	let name = display_name(p);
	let (stem, ext) = match name.rsplit_once('.') {
		// Berkas seperti `.gitignore` itu nama, bukan akhiran.
		Some((stem, ext)) if !stem.is_empty() => (stem.to_string(), format!(".{ext}")),
		_ => (name.clone(), String::new()),
	};
	for n in 2..10_000 {
		let coba = dir.join(format!("{stem} {n}{ext}"));
		if !coba.exists() {
			return coba;
		}
	}
	p.to_path_buf()
}

pub fn create_file(sb: &Sandbox, dir: &Path, name: &str, content: &str) -> Result<FileDoc> {
	if let Some(m) = name_problem(name) {
		return Err(AppError::bad(m));
	}
	let dir = sb.check(dir)?;
	if !dir.is_dir() {
		return Err(AppError::bad("Tujuannya bukan folder"));
	}
	let p = unique_path(&dir.join(name));
	sb.check(&p)?;
	std::fs::write(&p, content.as_bytes())?;
	let meta = std::fs::metadata(&p)?;
	Ok(FileDoc { path: s(&p), name: display_name(&p), content: content.to_string(), stat: stat_of(&meta) })
}

pub fn create_folder(sb: &Sandbox, dir: &Path, name: &str) -> Result<PathBuf> {
	if let Some(m) = name_problem(name) {
		return Err(AppError::bad(m));
	}
	let dir = sb.check(dir)?;
	let p = unique_path(&dir.join(name));
	sb.check(&p)?;
	std::fs::create_dir_all(&p)?;
	Ok(p)
}

/// Ganti nama berkas atau folder di tempatnya. Nama baru yang sudah terpakai ditolak, bukan
/// ditimpa dan bukan diberi akhiran diam-diam — mengganti nama itu niat yang tepat.
pub fn rename(sb: &Sandbox, path: &Path, name: &str) -> Result<PathBuf> {
	if let Some(m) = name_problem(name) {
		return Err(AppError::bad(m));
	}
	let p = sb.check(path)?;
	let dir = p.parent().ok_or_else(|| AppError::bad("Tidak ada folder induk"))?;
	let tujuan = dir.join(name);
	sb.check(&tujuan)?;
	if tujuan == p {
		return Ok(p);
	}
	// Di Windows berganti huruf besar-kecil saja (`Catatan.md` -> `catatan.md`) membuat
	// `exists()` tetap true; itu bukan bentrok, itu memang berkas yang sama.
	let sama_dengan_sendiri =
		cfg!(windows) && tujuan.to_string_lossy().eq_ignore_ascii_case(&p.to_string_lossy());
	if tujuan.exists() && !sama_dengan_sendiri {
		return Err(AppError::bad(format!("\"{name}\" sudah ada di folder itu")));
	}
	std::fs::rename(&p, &tujuan)?;
	Ok(tujuan)
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
	let meta = std::fs::symlink_metadata(from)?;
	if meta.is_dir() {
		std::fs::create_dir_all(to)?;
		for e in std::fs::read_dir(from)? {
			let e = e?;
			copy_tree(&e.path(), &to.join(e.file_name()))?;
		}
	} else {
		if let Some(d) = to.parent() {
			std::fs::create_dir_all(d)?;
		}
		std::fs::copy(from, to)?;
	}
	Ok(())
}

/// Pindah atau salin ke folder lain. Keduanya harus ada di dalam folder yang Anda buka —
/// memindahkan keluar dari sana sama saja dengan menulis ke tempat yang tidak diizinkan.
pub fn move_entry(sb: &Sandbox, path: &Path, dir: &Path, copy: bool) -> Result<PathBuf> {
	let from = sb.check(path)?;
	let to_dir = sb.check(dir)?;
	if !to_dir.is_dir() {
		return Err(AppError::bad("Tujuannya bukan folder"));
	}
	// Memindahkan folder ke dalam dirinya sendiri akan menyalin tanpa henti.
	if crate::sandbox::under(&to_dir, &from) {
		return Err(AppError::bad("Tidak bisa memindahkan folder ke dalam dirinya sendiri"));
	}
	let tujuan = unique_path(&to_dir.join(display_name(&from)));
	sb.check(&tujuan)?;

	if copy {
		copy_tree(&from, &tujuan)?;
	} else if std::fs::rename(&from, &tujuan).is_err() {
		// Beda drive: `rename` gagal, jadi salin lalu buang yang lama.
		copy_tree(&from, &tujuan)?;
		if std::fs::symlink_metadata(&from)?.is_dir() {
			std::fs::remove_dir_all(&from)?;
		} else {
			std::fs::remove_file(&from)?;
		}
	}
	Ok(tujuan)
}

/// Ke Recycle Bin, bukan dihapus. Kalau Recycle Bin menolak, operasinya **gagal** — berkas
/// Anda tidak pernah dihapus permanen hanya karena jalur amannya tidak tersedia.
pub fn delete_entry(sb: &Sandbox, path: &Path) -> Result<bool> {
	let p = sb.check(path)?;
	match trash::delete(&p) {
		Ok(()) => Ok(true),
		Err(e) => Err(AppError::internal(format!(
			"Tidak bisa memindahkan ke Recycle Bin: {e}. Berkasnya dibiarkan utuh."
		))),
	}
}

/// Hapus betulan, tanpa Recycle Bin. Dipakai hanya lewat butir menu yang mengatakannya
/// sejelas mungkin, karena di sini tidak ada jalan pulang.
pub fn delete_forever(sb: &Sandbox, path: &Path) -> Result<()> {
	let p = sb.check(path)?;
	if std::fs::symlink_metadata(&p)?.is_dir() {
		std::fs::remove_dir_all(&p)?;
	} else {
		std::fs::remove_file(&p)?;
	}
	Ok(())
}

pub fn path_exists(sb: &Sandbox, path: &Path) -> Result<bool> {
	Ok(sb.check(path)?.exists())
}

pub fn file_info(sb: &Sandbox, path: &Path) -> Result<FileInfo> {
	let p = sb.check(path)?;
	let meta = std::fs::metadata(&p)?;
	Ok(FileInfo {
		path: s(&p),
		name: display_name(&p),
		is_dir: meta.is_dir(),
		size: if meta.is_dir() { 0 } else { meta.len() },
		mtime_ms: ms(meta.modified()),
		created_ms: ms(meta.created()),
		read_only: meta.permissions().readonly(),
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::sandbox::resolve;

	fn siap() -> (tempfile::TempDir, Sandbox, PathBuf) {
		let dir = tempfile::tempdir().unwrap();
		let root = resolve(dir.path()).unwrap();
		let sb = Sandbox::new(vec![root.clone()]);
		(dir, sb, root)
	}

	#[test]
	fn hapus_permanen_membuang_folder_beserta_isinya() {
		let (_d, sb, root) = siap();
		let folder = create_folder(&sb, &root, "catatan").unwrap();
		create_file(&sb, &folder, "a.md", "halo").unwrap();
		delete_forever(&sb, &folder).unwrap();
		assert!(!folder.exists());
		// Di luar folder yang dibuka tetap ditolak, sama seperti operasi berkas lainnya.
		assert!(delete_forever(&sb, Path::new("/tidak/boleh")).is_err());
	}

	#[test]
	fn tulis_lalu_baca() {
		let (_d, sb, root) = siap();
		let p = root.join("a.md");
		write_file(&sb, &p, "# halo", None).unwrap();
		let doc = read_file(&sb, &p).unwrap();
		assert_eq!(doc.content, "# halo");
		assert_eq!(doc.name, "a.md");
	}

	#[test]
	fn bentrok_tidak_menimpa() {
		let (_d, sb, root) = siap();
		let p = root.join("a.md");
		write_file(&sb, &p, "asli", None).unwrap();
		let doc = read_file(&sb, &p).unwrap();

		// Orang lain menulis duluan. mtime harus benar-benar bergerak.
		std::thread::sleep(std::time::Duration::from_millis(1100));
		std::fs::write(&p, "dari tempat lain").unwrap();

		let hasil = write_file(&sb, &p, "punya saya", Some(doc.stat.mtime_ms)).unwrap();
		assert!(hasil.conflict, "harus melapor bentrok");
		assert_eq!(std::fs::read_to_string(&p).unwrap(), "dari tempat lain", "isi disk tidak disentuh");

		// Menyimpan ulang tanpa mtime memaksa timpa.
		let paksa = write_file(&sb, &p, "punya saya", None).unwrap();
		assert!(!paksa.conflict);
		assert_eq!(std::fs::read_to_string(&p).unwrap(), "punya saya");
	}

	#[test]
	fn bom_dipertahankan_tapi_tidak_tampil() {
		let (_d, sb, root) = siap();
		let p = root.join("a.md");
		let mut bytes = BOM.to_vec();
		bytes.extend_from_slice(b"judul");
		std::fs::write(&p, bytes).unwrap();

		assert_eq!(read_file(&sb, &p).unwrap().content, "judul", "BOM tidak ikut ke editor");
		write_file(&sb, &p, "judul baru", None).unwrap();
		assert_eq!(std::fs::read(&p).unwrap(), [BOM, b"judul baru"].concat(), "BOM kembali ke disk");
	}

	#[test]
	fn akhir_baris_tidak_diubah() {
		let (_d, sb, root) = siap();
		let p = root.join("a.md");
		std::fs::write(&p, "satu\r\ndua\r\n").unwrap();
		let doc = read_file(&sb, &p).unwrap();
		assert_eq!(doc.content, "satu\r\ndua\r\n");
		write_file(&sb, &p, &doc.content, None).unwrap();
		assert_eq!(std::fs::read(&p).unwrap(), b"satu\r\ndua\r\n");
	}

	#[test]
	fn biner_ditolak() {
		let (_d, sb, root) = siap();
		let p = root.join("gambar.png");
		std::fs::write(&p, [0x89, 0x50, 0x00, 0x01]).unwrap();
		assert!(read_file(&sb, &p).is_err());
	}

	#[test]
	fn daftar_folder_duluan_lalu_abjad() {
		let (_d, sb, root) = siap();
		std::fs::write(root.join("b.md"), "").unwrap();
		std::fs::write(root.join("a.md"), "").unwrap();
		std::fs::create_dir(root.join("zz")).unwrap();
		std::fs::write(root.join(".tersembunyi"), "").unwrap();

		let rows = list_dir(&sb, &root, false).unwrap();
		assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["zz", "a.md", "b.md"]);

		let semua = list_dir(&sb, &root, true).unwrap();
		assert_eq!(semua.len(), 4, "yang tersembunyi ikut kalau diminta");
	}

	#[test]
	fn nama_bentrok_dapat_akhiran_angka() {
		let (_d, sb, root) = siap();
		create_file(&sb, &root, "catatan.md", "satu").unwrap();
		let kedua = create_file(&sb, &root, "catatan.md", "dua").unwrap();
		assert_eq!(kedua.name, "catatan 2.md");
		assert_eq!(std::fs::read_to_string(root.join("catatan.md")).unwrap(), "satu");
	}

	#[test]
	fn nama_berawalan_titik_bukan_akhiran() {
		let (_d, _sb, root) = siap();
		std::fs::write(root.join(".gitignore"), "").unwrap();
		assert_eq!(display_name(&unique_path(&root.join(".gitignore"))), ".gitignore 2");
	}

	#[test]
	fn ganti_nama_ke_yang_sudah_ada_ditolak() {
		let (_d, sb, root) = siap();
		std::fs::write(root.join("a.md"), "a").unwrap();
		std::fs::write(root.join("b.md"), "b").unwrap();
		assert!(rename(&sb, &root.join("a.md"), "b.md").is_err());
		assert_eq!(std::fs::read_to_string(root.join("b.md")).unwrap(), "b", "tidak tertimpa");
	}

	#[test]
	fn ganti_nama_biasa() {
		let (_d, sb, root) = siap();
		std::fs::write(root.join("a.md"), "isi").unwrap();
		let baru = rename(&sb, &root.join("a.md"), "c.md").unwrap();
		assert_eq!(display_name(&baru), "c.md");
		assert_eq!(std::fs::read_to_string(&baru).unwrap(), "isi");
	}

	#[test]
	fn pindah_dan_salin() {
		let (_d, sb, root) = siap();
		let sub = root.join("sub");
		std::fs::create_dir(&sub).unwrap();
		std::fs::write(root.join("a.md"), "isi").unwrap();

		let disalin = move_entry(&sb, &root.join("a.md"), &sub, true).unwrap();
		assert!(root.join("a.md").exists(), "asalnya masih ada setelah salin");
		assert_eq!(std::fs::read_to_string(&disalin).unwrap(), "isi");

		std::fs::create_dir(root.join("lain")).unwrap();
		let dipindah = move_entry(&sb, &root.join("a.md"), &root.join("lain"), false).unwrap();
		assert!(!root.join("a.md").exists(), "asalnya hilang setelah pindah");
		assert_eq!(std::fs::read_to_string(&dipindah).unwrap(), "isi");
	}

	#[test]
	fn folder_tidak_bisa_masuk_ke_dirinya_sendiri() {
		let (_d, sb, root) = siap();
		let a = root.join("a");
		let dalam = a.join("dalam");
		std::fs::create_dir_all(&dalam).unwrap();
		assert!(move_entry(&sb, &a, &dalam, false).is_err());
	}

	#[test]
	fn di_luar_root_ditolak_di_setiap_pintu() {
		let (_d, sb, root) = siap();
		let luar = tempfile::tempdir().unwrap();
		let p = luar.path().join("rahasia.md");
		std::fs::write(&p, "jangan").unwrap();

		assert!(read_file(&sb, &p).is_err());
		assert!(write_file(&sb, &p, "x", None).is_err());
		assert!(list_dir(&sb, luar.path(), false).is_err());
		assert!(file_info(&sb, &p).is_err());
		assert!(delete_entry(&sb, &p).is_err());
		assert!(move_entry(&sb, &p, &root, false).is_err());
		assert!(move_entry(&sb, &root.join("a.md"), luar.path(), false).is_err());
		assert_eq!(std::fs::read_to_string(&p).unwrap(), "jangan", "tetap utuh");
	}

	#[test]
	fn nama_tidak_sah_ditolak_sebelum_menyentuh_disk() {
		let (_d, sb, root) = siap();
		assert!(create_file(&sb, &root, "a/b.md", "").is_err());
		assert!(create_file(&sb, &root, "..", "").is_err());
		assert!(create_folder(&sb, &root, "CON").is_err());
		assert_eq!(list_dir(&sb, &root, true).unwrap().len(), 0);
	}

	#[test]
	fn keterangan_berkas() {
		let (_d, sb, root) = siap();
		std::fs::write(root.join("a.md"), "12345").unwrap();
		let info = file_info(&sb, &root.join("a.md")).unwrap();
		assert_eq!(info.size, 5);
		assert!(!info.is_dir);
		assert!(path_exists(&sb, &root.join("a.md")).unwrap());
		assert!(!path_exists(&sb, &root.join("tidak-ada.md")).unwrap());
	}
}
