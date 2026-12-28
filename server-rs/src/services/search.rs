//! Cari tanpa index. Tiap pencarian berjalan di atas disk saat itu juga, dengan batas waktu
//! dan batas jumlah — itulah tukar tambahnya: tidak ada proses latar yang memindai folder
//! Anda, tapi pencarian di folder raksasa berhenti di tengah dan mengaku terpotong.
//!
//! `.gitignore` dihormati, jadi `node_modules` dan `target` tidak ikut dibaca. Itu yang
//! membuat perbedaannya antara setengah detik dan setengah menit.
use crate::error::Result;
use crate::models::{QuickOpenHit, TextHit, display_name};
use crate::sandbox::{Sandbox, under};
use crate::services::roots::RootsFile;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use std::path::Path;
use std::time::{Duration, Instant};

/// Batas satu pencarian. Berhenti di sini bukan karena tidak mampu, tapi supaya satu tab yang
/// mengetik cepat tidak membuat server sibuk memindai disk untuk kata yang sudah tidak relevan.
const BUDGET: Duration = Duration::from_millis(1500);
const MAX_SCAN: usize = 200_000;
/// Berkas lebih besar dari ini dilewati saat mencari isi.
const MAX_GREP_BYTES: u64 = 2 * 1024 * 1024;

pub struct Found<T> {
	pub hits: Vec<T>,
	pub truncated: bool,
	pub scanned: usize,
}

fn walker(root: &Path, show_hidden: bool) -> ignore::Walk {
	ignore::WalkBuilder::new(root)
		.hidden(!show_hidden)
		.git_ignore(true)
		// Hormati `.gitignore` walau foldernya bukan repo git. Tanpa ini, `node_modules`
		// dan `target` ikut dibaca di folder mana pun yang belum pernah di-`git init`.
		.require_git(false)
		.git_global(false)
		.git_exclude(true)
		.parents(false)
		// Satu utas: pencarian ini sudah berjalan di kolam blocking, dan urutannya jadi tetap.
		.threads(1)
		.build()
}

/// Ctrl+P: cocokkan huruf yang diketik dengan nama berkas di semua folder sekaligus.
///
/// Yang dicocokkan nama berkasnya, bukan seluruh path — mengetik "svelte" tidak boleh
/// memunculkan setiap berkas di dalam folder bernama `svelte`. Path relatif tetap dikirim
/// untuk baris kedua di daftar.
pub fn quick_open(f: &RootsFile, query: &str, limit: usize, show_hidden: bool) -> Found<QuickOpenHit> {
	let mut matcher = Matcher::new(Config::DEFAULT);
	let pattern = Pattern::parse(query, CaseMatching::Ignore, Normalization::Smart);
	let mulai = Instant::now();
	let mut buf = Vec::new();
	let mut idx = Vec::new();
	let mut hits: Vec<QuickOpenHit> = Vec::new();
	let mut scanned = 0usize;
	let mut truncated = false;

	for root in super::roots::list(f) {
		let root_path = std::path::PathBuf::from(&root.path);
		for e in walker(&root_path, show_hidden) {
			scanned += 1;
			if scanned > MAX_SCAN || mulai.elapsed() > BUDGET {
				truncated = true;
				break;
			}
			let Ok(e) = e else { continue };
			// Entri pertama adalah root-nya sendiri; tidak ada gunanya mencocokkannya.
			if e.depth() == 0 {
				continue;
			}
			let path = e.path();
			let name = display_name(path);
			idx.clear();
			let Some(score) = pattern.indices(Utf32Str::new(&name, &mut buf), &mut matcher, &mut idx) else {
				continue;
			};
			idx.sort_unstable();
			idx.dedup();
			let is_dir = e.file_type().is_some_and(|t| t.is_dir());
			hits.push(QuickOpenHit {
				rel: path.strip_prefix(&root_path).unwrap_or(path).to_string_lossy().replace('\\', "/"),
				path: path.to_string_lossy().into_owned(),
				name,
				root_id: root.id.clone(),
				// Berkas lebih dulu daripada folder pada skor yang sama.
				score: score + if is_dir { 0 } else { 1 },
				positions: idx.clone(),
				is_dir,
			});
		}
		if truncated {
			break;
		}
	}

	hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.rel.len().cmp(&b.rel.len())));
	if hits.len() > limit {
		hits.truncate(limit);
		truncated = true;
	}
	Found { hits, truncated, scanned }
}

/// Saring pohon project: path yang cocok, plus setiap folder di atasnya supaya UI tahu
/// cabang mana yang harus dibuka.
pub struct TreeFilter {
	pub paths: Vec<String>,
	pub dirs: Vec<String>,
	pub truncated: bool,
}

pub fn filter_tree(f: &RootsFile, query: &str, limit: usize, show_hidden: bool) -> TreeFilter {
	let found = quick_open(f, query, limit, show_hidden);
	let mut dirs: Vec<String> = Vec::new();
	for h in &found.hits {
		let mut p = Path::new(&h.path);
		while let Some(parent) = p.parent() {
			let s = parent.to_string_lossy().into_owned();
			if f.roots.iter().any(|r| under(parent, Path::new(&r.path))) {
				if !dirs.contains(&s) {
					dirs.push(s);
				}
				p = parent;
			} else {
				break;
			}
		}
	}
	TreeFilter {
		paths: found.hits.iter().map(|h| h.path.clone()).collect(),
		dirs,
		truncated: found.truncated,
	}
}

/// Cari isi berkas di bawah satu folder. Pencocokannya harfiah dan tidak peduli huruf
/// besar-kecil — bukan regex, karena satu pola salah ketik tidak boleh membuat server
/// menggiling seluruh folder.
pub fn search_under(
	sb: &Sandbox,
	f: &RootsFile,
	dir: &Path,
	query: &str,
	limit: usize,
	show_hidden: bool,
) -> Result<Found<TextHit>> {
	let dir = sb.check(dir)?;
	if query.is_empty() {
		return Ok(Found { hits: Vec::new(), truncated: false, scanned: 0 });
	}
	let needle = query.to_lowercase();
	let root_path = super::roots::owning(f, &dir).map(|r| std::path::PathBuf::from(r.path));
	let mulai = Instant::now();
	let mut hits = Vec::new();
	let mut scanned = 0usize;
	let mut truncated = false;

	'luar: for e in walker(&dir, show_hidden) {
		scanned += 1;
		if scanned > MAX_SCAN || mulai.elapsed() > BUDGET {
			truncated = true;
			break;
		}
		let Ok(e) = e else { continue };
		if !e.file_type().is_some_and(|t| t.is_file()) {
			continue;
		}
		let path = e.path();
		if e.metadata().map(|m| m.len() > MAX_GREP_BYTES).unwrap_or(true) {
			continue;
		}
		let Ok(raw) = std::fs::read(path) else { continue };
		if raw.iter().take(8192).any(|b| *b == 0) {
			continue;
		}
		let text = String::from_utf8_lossy(&raw);
		let name = display_name(path);
		let rel = root_path
			.as_ref()
			.and_then(|r| path.strip_prefix(r).ok())
			.unwrap_or(path)
			.to_string_lossy()
			.replace('\\', "/");

		for (n, line) in text.lines().enumerate() {
			let Some(byte_at) = line.to_lowercase().find(&needle) else { continue };
			// Kolom dihitung dalam karakter, bukan byte: UI menyorotnya di teks, bukan di memori.
			let from = line[..byte_at.min(line.len())].chars().count() as u32;
			hits.push(TextHit {
				path: path.to_string_lossy().into_owned(),
				name: name.clone(),
				rel: rel.clone(),
				line: n as u32 + 1,
				// Baris sangat panjang dipotong; satu berkas terminifikasi tidak boleh
				// mengirim satu megabyte ke browser.
				text: line.chars().take(400).collect(),
				from,
				to: from + query.chars().count() as u32,
			});
			if hits.len() >= limit {
				truncated = true;
				break 'luar;
			}
			// Satu kecocokan per baris sudah cukup untuk daftar hasil.
		}
	}

	Ok(Found { hits, truncated, scanned })
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::sandbox::resolve;

	fn siap() -> (tempfile::TempDir, RootsFile, Sandbox, std::path::PathBuf) {
		let dir = tempfile::tempdir().unwrap();
		let root = resolve(dir.path()).unwrap();
		let mut f = RootsFile::default();
		super::super::roots::add(&mut f, &root).unwrap();
		let sb = Sandbox::new(super::super::roots::paths(&f));
		(dir, f, sb, root)
	}

	#[test]
	fn ctrl_p_menemukan_lintas_dua_folder() {
		let a = tempfile::tempdir().unwrap();
		let b = tempfile::tempdir().unwrap();
		std::fs::write(a.path().join("catatan-rapat.md"), "").unwrap();
		std::fs::write(b.path().join("catatan-harian.md"), "").unwrap();

		let mut f = RootsFile::default();
		super::super::roots::add(&mut f, a.path()).unwrap();
		super::super::roots::add(&mut f, b.path()).unwrap();

		let hasil = quick_open(&f, "catatan", 20, false);
		assert_eq!(hasil.hits.len(), 2, "dua folder dicari sekaligus");
	}

	#[test]
	fn cocok_sebagian_dan_posisi_huruf() {
		let (_d, f, _sb, root) = siap();
		std::fs::write(root.join("laporan-tahunan.md"), "").unwrap();

		let hasil = quick_open(&f, "lprn", 10, false);
		assert_eq!(hasil.hits.len(), 1, "huruf berjauhan tetap cocok");
		assert!(!hasil.hits[0].positions.is_empty(), "posisi huruf dikirim untuk disorot");
		assert!(hasil.hits[0].positions.windows(2).all(|w| w[0] < w[1]), "urut dan tanpa kembar");
	}

	#[test]
	fn yang_tidak_cocok_tidak_muncul() {
		let (_d, f, _sb, root) = siap();
		std::fs::write(root.join("a.md"), "").unwrap();
		assert_eq!(quick_open(&f, "zzqq", 10, false).hits.len(), 0);
	}

	#[test]
	fn gitignore_dihormati() {
		let (_d, f, _sb, root) = siap();
		std::fs::write(root.join(".gitignore"), "diabaikan/\n").unwrap();
		std::fs::create_dir(root.join("diabaikan")).unwrap();
		std::fs::write(root.join("diabaikan").join("target.md"), "").unwrap();
		std::fs::write(root.join("target.md"), "").unwrap();

		let hasil = quick_open(&f, "target", 10, false);
		assert_eq!(hasil.hits.len(), 1, "yang di folder terabaikan tidak ikut");
	}

	#[test]
	fn saring_pohon_memberi_folder_induk() {
		let (_d, f, _sb, root) = siap();
		let dalam = root.join("sub").join("lebih-dalam");
		std::fs::create_dir_all(&dalam).unwrap();
		std::fs::write(dalam.join("temuan.md"), "").unwrap();

		let hasil = filter_tree(&f, "temuan", 10, false);
		assert_eq!(hasil.paths.len(), 1);
		assert!(hasil.dirs.iter().any(|d| d.ends_with("lebih-dalam")), "induk ikut dibuka");
		assert!(hasil.dirs.iter().any(|d| d.ends_with("sub")));
	}

	#[test]
	fn cari_isi_memberi_baris_dan_kolom() {
		let (_d, f, sb, root) = siap();
		std::fs::write(root.join("a.md"), "baris satu\nada KATA di sini\nbaris tiga\n").unwrap();

		let hasil = search_under(&sb, &f, &root, "kata", 10, false).unwrap();
		assert_eq!(hasil.hits.len(), 1);
		assert_eq!(hasil.hits[0].line, 2, "nomor baris mulai dari 1");
		assert_eq!(hasil.hits[0].from, 4);
		assert_eq!(hasil.hits[0].to, 8);
		assert_eq!(hasil.hits[0].text, "ada KATA di sini");
	}

	#[test]
	fn cari_isi_melewati_biner() {
		let (_d, f, sb, root) = siap();
		std::fs::write(root.join("b.bin"), [b'k', b'a', b't', b'a', 0, 1]).unwrap();
		assert_eq!(search_under(&sb, &f, &root, "kata", 10, false).unwrap().hits.len(), 0);
	}

	#[test]
	fn cari_isi_di_luar_root_ditolak() {
		let (_d, f, sb, _root) = siap();
		let luar = tempfile::tempdir().unwrap();
		assert!(search_under(&sb, &f, luar.path(), "apa", 10, false).is_err());
	}

	#[test]
	fn batas_jumlah_melaporkan_terpotong() {
		let (_d, f, sb, root) = siap();
		for n in 0..20 {
			std::fs::write(root.join(format!("f{n}.md")), "kata\n").unwrap();
		}
		let hasil = search_under(&sb, &f, &root, "kata", 5, false).unwrap();
		assert_eq!(hasil.hits.len(), 5);
		assert!(hasil.truncated, "dipotong harus diakui, bukan disembunyikan");
	}
}
