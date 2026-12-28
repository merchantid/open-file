//! UI disajikan dari **folder**, tidak ditanam di dalam binary.
//!
//! Alasannya sama dengan di team-agent: UI sering berubah, server jarang. Mengganti tampilan
//! berarti `bun run build` di `ui/` lalu menyegarkan tab — binary Rust tidak dibangun ulang,
//! server tidak dinyalakan ulang, berkas yang sedang Anda buka tidak hilang.
//!
//! Folder ini berisi hasil `adapter-static`: satu `index.html` plus `_app/`. Setiap URL yang
//! bukan berkas nyata jatuh ke `index.html`, karena routing terjadi di browser.
use axum::body::Body;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use std::path::{Component, Path, PathBuf};

pub struct Ui {
	dir: PathBuf,
}

/// Apa yang harus dikirim untuk sebuah URL.
#[derive(Debug, PartialEq)]
pub enum Page {
	/// Berkas nyata di folder UI.
	File(PathBuf),
	/// Bukan berkas: kirim `index.html` dan biarkan router di browser yang memutuskan.
	App,
	/// Folder UI-nya sendiri tidak ada — biasanya karena `ui/` belum pernah dibangun.
	Missing,
}

impl Ui {
	pub fn new(dir: PathBuf) -> Self {
		Self { dir }
	}

	/// Pecahkan URL jadi path berkas. `..` dan path mutlak dibuang di sini, bukan dipercaya:
	/// `GET /../../secrets` tidak boleh keluar dari folder UI.
	pub fn resolve(&self, url_path: &str) -> Page {
		if !self.dir.is_dir() {
			return Page::Missing;
		}
		let decoded = percent_encoding::percent_decode_str(url_path.trim_start_matches('/'))
			.decode_utf8_lossy()
			.into_owned();

		let mut p = self.dir.clone();
		for c in Path::new(&decoded).components() {
			match c {
				Component::Normal(n) => p.push(n),
				// Semua yang lain — `..`, akar, awalan drive — dibuang tanpa ampun.
				_ => return Page::App,
			}
		}
		// Jaring kedua: kalaupun ada yang lolos di atas, hasilnya harus tetap di dalam folder UI.
		let real = crate::sandbox::resolve(&p).unwrap_or_else(|_| p.clone());
		let base = crate::sandbox::resolve(&self.dir).unwrap_or_else(|_| self.dir.clone());
		if !crate::sandbox::under(&real, &base) {
			return Page::App;
		}
		if real.is_file() { Page::File(real) } else { Page::App }
	}

	pub fn serve(&self, url_path: &str) -> Response {
		match self.resolve(url_path) {
			Page::File(p) => send(&p, immutable(url_path)),
			Page::App => match self.resolve("/index.html") {
				Page::File(p) => send(&p, false),
				_ => missing_page(&self.dir),
			},
			Page::Missing => missing_page(&self.dir),
		}
	}
}

/// Berkas di `_app/immutable/` namanya memuat hash isinya, jadi boleh di-cache selamanya.
/// Yang lain tidak: `index.html` harus selalu yang terbaru, kalau tidak build baru Anda tidak
/// pernah terlihat sampai cache browser kedaluwarsa.
fn immutable(url_path: &str) -> bool {
	url_path.contains("/_app/immutable/")
}

fn send(path: &Path, immutable: bool) -> Response {
	let Ok(bytes) = std::fs::read(path) else {
		return (StatusCode::NOT_FOUND, "Berkas tidak terbaca").into_response();
	};
	let mime = mime_guess::from_path(path).first_or_octet_stream();
	let cache = if immutable { "public, max-age=31536000, immutable" } else { "no-cache" };
	Response::builder()
		.header(header::CONTENT_TYPE, mime.as_ref())
		.header(header::CACHE_CONTROL, cache)
		.body(Body::from(bytes))
		.unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// Halaman yang menjelaskan sendiri apa yang kurang. Lebih berguna daripada 404 kosong ketika
/// Anda baru meng-clone repo dan belum menjalankan `bun run build`.
fn missing_page(dir: &Path) -> Response {
	let html = format!(
		"<!doctype html><meta charset=utf-8><title>UI belum dibangun</title>\
		 <body style=\"font:14px system-ui;padding:3rem;max-width:40rem;margin:auto\">\
		 <h1>UI belum dibangun</h1>\
		 <p>Server berjalan, tapi folder UI-nya tidak ada:</p>\
		 <pre style=\"background:#eee;padding:.75rem;border-radius:4px\">{}</pre>\
		 <p>Bangun dulu, lalu segarkan halaman ini:</p>\
		 <pre style=\"background:#eee;padding:.75rem;border-radius:4px\">cd ui\nbun install\nbun run build</pre>\
		 <p>Atau jalankan <code>vite dev</code> di port 5377 dan buka port itu.</p>",
		dir.display()
	);
	Response::builder()
		.status(StatusCode::SERVICE_UNAVAILABLE)
		.header(header::CONTENT_TYPE, "text/html; charset=utf-8")
		.body(Body::from(html))
		.unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

#[cfg(test)]
mod tests {
	use super::*;

	fn siap() -> (tempfile::TempDir, Ui) {
		let dir = tempfile::tempdir().unwrap();
		std::fs::write(dir.path().join("index.html"), "<html>").unwrap();
		std::fs::create_dir_all(dir.path().join("_app").join("immutable")).unwrap();
		std::fs::write(dir.path().join("_app").join("immutable").join("a.js"), "//").unwrap();
		let ui = Ui::new(dir.path().to_path_buf());
		(dir, ui)
	}

	#[test]
	fn berkas_nyata_dikirim_apa_adanya() {
		let (d, ui) = siap();
		assert_eq!(
			ui.resolve("/index.html"),
			Page::File(crate::sandbox::resolve(&d.path().join("index.html")).unwrap())
		);
		assert!(matches!(ui.resolve("/_app/immutable/a.js"), Page::File(_)));
	}

	#[test]
	fn url_tanpa_berkas_jatuh_ke_aplikasi() {
		let (_d, ui) = siap();
		assert_eq!(ui.resolve("/"), Page::App);
		assert_eq!(ui.resolve("/pengaturan"), Page::App);
	}

	#[test]
	fn naik_folder_tidak_bisa_keluar() {
		let (d, ui) = siap();
		std::fs::write(d.path().parent().unwrap().join("rahasia.txt"), "jangan").unwrap();
		assert_eq!(ui.resolve("/../rahasia.txt"), Page::App);
		assert_eq!(ui.resolve("/%2e%2e/rahasia.txt"), Page::App, "juga yang disandikan persen");
		assert_eq!(ui.resolve(r"/..\rahasia.txt"), Page::App);
		assert_eq!(ui.resolve("/C:/Windows/notepad.exe"), Page::App);
	}

	#[test]
	fn folder_ui_hilang_dijelaskan() {
		let ui = Ui::new(PathBuf::from(r"C:\tidak\ada\ui"));
		assert_eq!(ui.resolve("/index.html"), Page::Missing);
		assert_eq!(ui.serve("/").status(), StatusCode::SERVICE_UNAVAILABLE);
	}

	#[test]
	fn hanya_berkas_berhash_yang_dicache_lama() {
		assert!(immutable("/_app/immutable/chunk.abc123.js"));
		assert!(!immutable("/index.html"));
		assert!(!immutable("/_app/version.json"));
	}
}
