//! Bentuk data yang dilihat UI. Semua medan `camelCase` supaya sisi TypeScript tidak perlu
//! menerjemahkan apa pun; padanannya ada di `ui/src/lib/rpc.ts` dan harus ikut berubah.
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Milidetik sejak epoch. `0` berarti sistem berkas tidak memberi tahu — jangan dipakai untuk
/// membandingkan versi kalau nilainya `0`.
pub fn ms(t: std::io::Result<SystemTime>) -> u64 {
	t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Satu folder yang Anda buka. `id` tetap seumur hidup entri, jadi UI boleh memakainya
/// sebagai kunci walau foldernya dipindah atau diganti nama.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Root {
	pub id: String,
	pub path: String,
	pub name: String,
	#[serde(default)]
	pub collapsed: bool,
	#[serde(default)]
	pub pinned: bool,
	/// Urutan tampil. Yang `pinned` selalu naik ke atas, apa pun urutannya.
	#[serde(default)]
	pub order: i64,
}

/// Satu baris di pohon project.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirEntry {
	pub path: String,
	pub name: String,
	pub is_dir: bool,
	pub size: u64,
	pub mtime_ms: u64,
	/// Berawalan titik, atau beratribut hidden di Windows.
	pub hidden: bool,
	/// Tautan simbolik atau junction. UI menandainya; isinya tetap dibaca lewat sandbox.
	pub symlink: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stat {
	pub size: u64,
	pub mtime_ms: u64,
	pub read_only: bool,
}

/// Isi satu berkas teks beserta keadaannya saat dibaca. `mtimeMs` di `stat` itulah yang
/// dikirim balik sebagai `expectedMtimeMs` ketika menyimpan.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDoc {
	pub path: String,
	pub name: String,
	pub content: String,
	pub stat: Stat,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
	pub path: String,
	pub name: String,
	pub is_dir: bool,
	pub size: u64,
	pub mtime_ms: u64,
	pub created_ms: u64,
	pub read_only: bool,
}

/// Hasil Ctrl+P. `positions` adalah indeks karakter yang cocok di `name`, dipakai UI untuk
/// menebalkan huruf yang Anda ketik.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickOpenHit {
	pub path: String,
	pub name: String,
	/// Path relatif terhadap root-nya, untuk baris kedua di daftar.
	pub rel: String,
	pub root_id: String,
	pub score: u32,
	pub positions: Vec<u32>,
	pub is_dir: bool,
}

/// Satu kecocokan isi berkas dari `searchUnder`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextHit {
	pub path: String,
	pub name: String,
	pub rel: String,
	pub line: u32,
	pub text: String,
	/// Kolom awal dan akhir kecocokan di dalam `text`, dalam karakter.
	pub from: u32,
	pub to: u32,
}

/// Pengaturan aplikasi. Sengaja sedikit; tiap tambahan harus punya nilai bawaan supaya
/// berkas pengaturan lama tetap terbaca.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
	pub theme: String,
	pub font_size: u32,
	pub editor_font_size: u32,
	pub show_hidden: bool,
	pub word_wrap: bool,
	pub line_numbers: bool,
	pub reduce_motion: bool,
	/// Mode awal berkas markdown: `code` (teks) atau `builder` (WYSIWYG).
	///
	/// Punya `default` sendiri karena berkas pengaturan yang ditulis versi sebelumnya belum
	/// memuatnya — tanpa itu seluruh berkas dianggap rusak dan tema serta ukuran huruf yang
	/// sudah dipilih orang ikut hilang.
	#[serde(default = "mode_markdown_bawaan")]
	pub markdown_mode: String,
}

fn mode_markdown_bawaan() -> String {
	"code".into()
}

impl Default for Settings {
	fn default() -> Self {
		Self {
			// Islands Light adalah tema bawaan OpenIDEA; ikut di sini.
			theme: "light".into(),
			font_size: 13,
			editor_font_size: 13,
			show_hidden: false,
			word_wrap: true,
			line_numbers: true,
			reduce_motion: false,
			// Teks dulu: itu yang menjaga berkas di disk sama persis dengan yang terlihat.
			markdown_mode: "code".into(),
		}
	}
}

/// Nama yang tidak boleh dipakai saat membuat atau mengganti nama. Ditolak di server, bukan
/// hanya di UI: `createFile` bisa dipanggil langsung lewat `/api/rpc`.
pub fn name_problem(name: &str) -> Option<String> {
	if name.is_empty() {
		return Some("Nama kosong".into());
	}
	if name == "." || name == ".." {
		return Some("Nama itu dipakai sistem berkas".into());
	}
	if name.contains(['/', '\\']) {
		return Some("Nama tidak boleh memuat garis miring".into());
	}
	if let Some(c) = name.chars().find(|c| matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
		return Some(format!("Nama tidak boleh memuat {c}"));
	}
	if name.chars().any(|c| (c as u32) < 0x20) {
		return Some("Nama memuat karakter kendali".into());
	}
	// Windows menolak nama-nama ini di folder mana pun, juga dengan akhiran.
	let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
	const DIPESAN: [&str; 22] = [
		"CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
		"LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
	];
	if DIPESAN.contains(&stem.as_str()) {
		return Some(format!("{stem} adalah nama yang dipesan Windows"));
	}
	if name.ends_with('.') || name.ends_with(' ') {
		return Some("Nama tidak boleh berakhir dengan titik atau spasi".into());
	}
	None
}

/// Nama tampilan sebuah folder: nama dasarnya, atau seluruh path kalau ia sebuah drive.
pub fn display_name(p: &Path) -> String {
	p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| {
		let s = p.to_string_lossy();
		// `/` di macOS dan Linux tidak menyisakan apa pun kalau pemisahnya dibuang; akar itu
		// sendiri yang jadi namanya, supaya tidak ada folder bernama kosong di daftar.
		match s.trim_end_matches(['\\', '/']) {
			"" => s.into_owned(),
			dasar => dasar.to_string(),
		}
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn nama_yang_ditolak() {
		assert!(name_problem("catatan.md").is_none());
		assert!(name_problem("").is_some());
		assert!(name_problem("..").is_some());
		assert!(name_problem("a/b").is_some());
		assert!(name_problem("a:b").is_some());
		assert!(name_problem("con").is_some(), "nama dipesan tanpa peduli huruf besar-kecil");
		assert!(name_problem("CON.txt").is_some(), "juga dengan akhiran");
		assert!(name_problem("console.md").is_none(), "hanya nama persis, bukan awalan");
		assert!(name_problem("akhir.").is_some());
	}

	#[test]
	fn nama_tampilan_akar() {
		let (sep, akar, nama_akar) = if cfg!(windows) { ('\\', r"C:\", "C:") } else { ('/', "/", "/") };
		assert_eq!(display_name(Path::new(&format!("{akar}proyek{sep}situs"))), "situs");
		// Akar tidak punya nama dasar; path-nya sendiri yang dipakai.
		assert_eq!(display_name(Path::new(akar)), nama_akar);
	}
}
