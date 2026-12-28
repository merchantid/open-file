//! Satu berkas, apa adanya: `GET /api/raw?path=...`.
//!
//! Hanya ada untuk editor builder. Markdown menyebut gambarnya sebagai path relatif
//! (`![](gambar/a.png)`), dan `<img>` di browser tidak bisa membaca disk — tanpa rute ini,
//! setiap gambar di mode builder tampil sebagai kotak patah.
//!
//! Gerbangnya sama dengan RPC: token diperiksa `auth::guard` sebelum sampai ke sini, dan
//! path tetap lewat `Sandbox` — jadi `GET /api/raw?path=C:\Windows\win.ini` ditolak sama
//! kerasnya dengan `readFile` untuk path itu.
use crate::app::App;
use crate::error::{AppError, Result};
use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::Arc;

/// Gambar lebih besar dari ini tidak dikirim. Batasnya longgar — ini untuk gambar di dalam
/// catatan, bukan untuk melayani unduhan.
const MAX: u64 = 32 * 1024 * 1024;

#[derive(Deserialize)]
pub struct RawQuery {
	pub path: String,
}

pub async fn serve(State(app): State<Arc<App>>, Query(q): Query<RawQuery>) -> Response {
	let hasil = tokio::task::spawn_blocking(move || baca(&app, PathBuf::from(q.path))).await;
	match hasil {
		Ok(Ok((mime, bytes))) => (
			[
				(header::CONTENT_TYPE, mime),
				// Tidak di-cache: berkasnya bisa berubah di disk kapan saja, dan jawaban
				// basi untuk gambar yang baru diganti lebih membingungkan daripada lambat.
				(header::CACHE_CONTROL, "no-store".into()),
			],
			Body::from(bytes),
		)
			.into_response(),
		Ok(Err(e)) => (e.status(), e.to_string()).into_response(),
		Err(e) => {
			let e = AppError::internal(format!("Permintaan berkas berhenti mendadak: {e}"));
			(e.status(), e.to_string()).into_response()
		}
	}
}

fn baca(app: &App, path: PathBuf) -> Result<(String, Vec<u8>)> {
	let p = app.sandbox().check(&path)?;
	let meta = std::fs::metadata(&p)?;
	if meta.is_dir() {
		return Err(AppError::bad("Itu folder, bukan berkas"));
	}
	if meta.len() > MAX {
		return Err(AppError::bad("Berkasnya terlalu besar untuk ditampilkan"));
	}
	let mime = mime_guess::from_path(&p).first_or_octet_stream().to_string();
	Ok((mime, std::fs::read(&p)?))
}
