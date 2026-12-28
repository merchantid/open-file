//! UI ini disajikan lewat HTTP, dan di baliknya ada izin baca-tulis ke folder Anda. Jadi ada
//! satu token, persis seperti OpenIDEA mode web: dikirim sekali lewat `?token=`, lalu disimpan
//! browser sebagai cookie supaya tidak perlu muncul lagi di bilah alamat.
//!
//! Token bukan nama pengguna dan bukan sesi — satu rahasia, satu mesin. Itu memang cukup
//! untuk alat pribadi, dan tidak cukup untuk apa pun yang lebih dari itu.
use crate::error::{AppError, Result};
use std::path::Path;

pub const COOKIE: &str = "of_token";

/// Token tetap di `<data>/token`, dibuat sekali lalu dipakai terus — kalau berganti tiap start,
/// bookmark Anda mati setiap kali server dinyalakan ulang.
pub fn ensure_token(home: &Path) -> Result<String> {
	let path = crate::paths::token_file(home);
	if let Ok(t) = std::fs::read_to_string(&path) {
		let t = t.trim().to_string();
		if t.len() >= 32 {
			return Ok(t);
		}
	}
	let mut raw = [0u8; 32];
	getrandom::fill(&mut raw).map_err(|e| AppError::internal(format!("Gagal membuat token: {e}")))?;
	let token: String = raw.iter().map(|b| format!("{b:02x}")).collect();
	std::fs::create_dir_all(home)?;
	std::fs::write(&path, &token)?;
	restrict(&path);
	Ok(token)
}

/// Hanya pemilik yang boleh membaca berkas token.
#[cfg(unix)]
fn restrict(path: &Path) {
	use std::os::unix::fs::PermissionsExt;
	let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}

/// Di Windows izin bawaan folder `%APPDATA%` sudah per-pengguna; tidak ada yang perlu diubah.
#[cfg(not(unix))]
fn restrict(_path: &Path) {}

/// Bandingkan tanpa membocorkan di karakter ke berapa dua token mulai berbeda.
pub fn same_token(a: &str, b: &str) -> bool {
	if a.len() != b.len() {
		return false;
	}
	let mut beda = 0u8;
	for (x, y) in a.bytes().zip(b.bytes()) {
		beda |= x ^ y;
	}
	beda == 0
}

/// Ambil `token` dari query string mentah (`a=1&token=xyz`).
pub fn token_from_query(query: &str) -> Option<String> {
	for pair in query.split('&') {
		if let Some(v) = pair.strip_prefix("token=") {
			let decoded = percent_encoding::percent_decode_str(v).decode_utf8_lossy();
			return Some(decoded.into_owned());
		}
	}
	None
}

/// Ambil `of_token` dari header `Cookie`.
pub fn token_from_cookie(header: &str) -> Option<String> {
	for pair in header.split(';') {
		let pair = pair.trim_start();
		if let Some(v) = pair.strip_prefix(concat!("of_token", "=")) {
			return Some(v.trim().to_string());
		}
	}
	None
}

/// Nilai `Set-Cookie`. `Path=/` supaya satu kali masuk berlaku untuk UI dan `/api` sekaligus;
/// `HttpOnly` supaya skrip halaman tidak bisa membacanya; `SameSite=Lax` supaya situs lain
/// tidak bisa memanggil `/api` atas nama Anda.
pub fn set_cookie(token: &str) -> String {
	format!("{COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=31536000")
}

/// Query string tanpa `token`, supaya token tidak tertinggal di bilah alamat dan di riwayat
/// browser setelah berhasil masuk.
pub fn query_without_token(query: &str) -> String {
	query.split('&').filter(|p| !p.starts_with("token=") && !p.is_empty()).collect::<Vec<_>>().join("&")
}

/// Pintu masuk tanpa token: `GET /api/login` memasang cookie lalu mengalihkan ke `/`. Dipakai UI
/// saat mendapat 401, dan saat `vite dev` (di sana halamannya tidak datang dari server ini).
pub const LOGIN_PATH: &str = "/api/login";

/// `Host` menunjuk mesin ini sendiri. Menolak nama lain menutup DNS rebinding: situs luar yang
/// mengarahkan namanya ke 127.0.0.1 tetap datang dengan `Host` miliknya sendiri.
pub fn host_lokal(host: &str) -> bool {
	let nama = match host.strip_prefix('[') {
		Some(sisa) => sisa.split(']').next().unwrap_or(""),
		None => host.split(':').next().unwrap_or(""),
	};
	matches!(nama.to_ascii_lowercase().as_str(), "localhost" | "127.0.0.1" | "::1")
}

/// Orang yang membuka alamat ini sendiri di tab browser, di mesin ini: boleh masuk tanpa
/// mengetik token.
///
/// Yang lolos hanya navigasi tingkat atas (`Sec-Fetch-Mode: navigate`, `Sec-Fetch-Dest:
/// document`) yang tidak dipicu situs lain. `fetch`, `<img>`, `<iframe>`, dan tautan dari situs
/// luar tidak memenuhi syarat itu, dan browser tidak membiarkan halaman memalsukan header
/// `Sec-Fetch-*`. Jadi situs jahat tetap tidak bisa memanggil `/api` atas nama Anda.
///
/// Yang dilepas: program lain di mesin ini bisa memalsukan header tersebut. Program milik
/// pengguna yang sama toh bisa membaca berkas token; untuk mesin yang dipakai bersama, ada
/// `--require-token`.
pub fn navigasi_lokal(headers: &axum::http::HeaderMap) -> bool {
	let ambil = |nama: &str| headers.get(nama).and_then(|v| v.to_str().ok()).unwrap_or("");
	host_lokal(ambil("host"))
		&& ambil("sec-fetch-mode") == "navigate"
		&& ambil("sec-fetch-dest") == "document"
		&& matches!(ambil("sec-fetch-site"), "none" | "same-origin" | "same-site")
}

/// Gerbang untuk setiap permintaan.
///
/// Browser di mesin ini masuk sendiri (lihat `navigasi_lokal`) dan mendapat cookie. Token
/// tetap diterima dari `?token=` atau cookie; dengan `--require-token` hanya itu jalannya.
/// Yang lewat query langsung dialihkan ke URL yang sama tanpa token, dengan cookie terpasang.
pub async fn guard(
	axum::extract::State(app): axum::extract::State<std::sync::Arc<crate::app::App>>,
	req: axum::extract::Request,
	next: axum::middleware::Next,
) -> axum::response::Response {
	use axum::http::{StatusCode, header};
	use axum::response::IntoResponse;

	let path = req.uri().path().to_string();
	let query = req.uri().query().unwrap_or("").to_string();

	// Satu-satunya pintu tanpa token: balasannya hanya kata "ok", dipakai skrip start untuk
	// tahu kapan server sudah siap.
	if path == "/api/health" {
		return next.run(req).await;
	}

	let dari_query = token_from_query(&query);
	let dari_cookie =
		req.headers().get(header::COOKIE).and_then(|v| v.to_str().ok()).and_then(token_from_cookie);

	let login = path == LOGIN_PATH;
	let ke_depan = || {
		(
			StatusCode::SEE_OTHER,
			[(header::LOCATION, "/".to_string()), (header::SET_COOKIE, set_cookie(&app.token))],
		)
			.into_response()
	};

	if dari_query.as_deref().is_some_and(|t| same_token(t, &app.token)) {
		if login {
			return ke_depan();
		}
		// Halaman biasa: alihkan supaya tokennya lenyap dari URL.
		if !path.starts_with("/api/") {
			let sisa = query_without_token(&query);
			let tujuan = if sisa.is_empty() { path } else { format!("{path}?{sisa}") };
			return (
				StatusCode::SEE_OTHER,
				[(header::LOCATION, tujuan), (header::SET_COOKIE, set_cookie(&app.token))],
			)
				.into_response();
		}
		let mut res = next.run(req).await;
		if let Ok(v) = header::HeaderValue::from_str(&set_cookie(&app.token)) {
			res.headers_mut().insert(header::SET_COOKIE, v);
		}
		return res;
	}

	if dari_cookie.as_deref().is_some_and(|t| same_token(t, &app.token)) {
		if login {
			return ke_depan();
		}
		return next.run(req).await;
	}

	// Tanpa token: hanya halaman (bukan `/api`) dan pintu login, dan hanya untuk navigasi
	// tingkat atas dari mesin ini. `/api` sendiri tetap menuntut cookie.
	let wajib_token = app.require_token.load(std::sync::atomic::Ordering::Relaxed);
	if !wajib_token && (login || !path.starts_with("/api/")) && navigasi_lokal(req.headers()) {
		if login {
			return ke_depan();
		}
		let mut res = next.run(req).await;
		if let Ok(v) = header::HeaderValue::from_str(&set_cookie(&app.token)) {
			res.headers_mut().insert(header::SET_COOKIE, v);
		}
		return res;
	}

	if path.starts_with("/api/") && !login {
		return (
			StatusCode::UNAUTHORIZED,
			axum::Json(serde_json::json!({ "error": "Token tidak cocok. Buka ulang tautan masuknya." })),
		)
			.into_response();
	}

	// Halaman yang menjelaskan sendiri: tanpa ini, orang hanya melihat 401 kosong dan mengira
	// servernya rusak.
	(
		StatusCode::UNAUTHORIZED,
		[(header::CONTENT_TYPE, "text/html; charset=utf-8")],
		"<!doctype html><meta charset=utf-8><title>Token required</title>\
		 <body style=\"font:14px system-ui;padding:3rem;max-width:40rem;margin:auto\">\
		 <h1>Token required</h1>\
		 <p>Server ini bisa membaca dan menulis berkas di folder yang Anda buka. Browser di \
		 mesin ini biasanya masuk sendiri; permintaan ini tidak dikenali sebagai itu (dibuka \
		 lewat tautan dari situs lain, lewat nama host selain <code>localhost</code>, atau \
		 server dijalankan dengan <code>--require-token</code>).</p>\
		 <p>Coba ketik alamatnya langsung di bilah alamat. Kalau tetap diminta, tokennya \
		 dicetak saat server start dan tersimpan di berkas <code>token</code> di folder data \
		 aplikasi (<code>%APPDATA%\\open-file\\token</code>): buka <code>?token=…</code> sekali.</p>",
	)
		.into_response()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn token_dibuat_sekali_lalu_dipakai_lagi() {
		let dir = tempfile::tempdir().unwrap();
		let a = ensure_token(dir.path()).unwrap();
		let b = ensure_token(dir.path()).unwrap();
		assert_eq!(a, b);
		assert_eq!(a.len(), 64);
		assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
	}

	#[test]
	fn token_pendek_diganti() {
		let dir = tempfile::tempdir().unwrap();
		std::fs::write(crate::paths::token_file(dir.path()), "pendek").unwrap();
		assert_eq!(ensure_token(dir.path()).unwrap().len(), 64);
	}

	#[test]
	fn banding_token() {
		assert!(same_token("abc", "abc"));
		assert!(!same_token("abc", "abd"));
		assert!(!same_token("abc", "abcd"));
	}

	#[test]
	fn baca_dari_query() {
		assert_eq!(token_from_query("token=xyz").as_deref(), Some("xyz"));
		assert_eq!(token_from_query("window=a&token=xyz").as_deref(), Some("xyz"));
		assert_eq!(token_from_query("tokenish=xyz"), None);
		assert_eq!(token_from_query(""), None);
	}

	#[test]
	fn host_lokal_saja() {
		assert!(host_lokal("localhost:5378"));
		assert!(host_lokal("LOCALHOST"));
		assert!(host_lokal("127.0.0.1:5377"));
		assert!(host_lokal("[::1]:5378"));
		assert!(!host_lokal("jahat.example:5378"));
		assert!(!host_lokal("localhost.jahat.example"));
		assert!(!host_lokal(""));
	}

	fn kepala(isi: &[(&'static str, &'static str)]) -> axum::http::HeaderMap {
		let mut h = axum::http::HeaderMap::new();
		for (k, v) in isi {
			h.insert(*k, axum::http::HeaderValue::from_static(v));
		}
		h
	}

	#[test]
	fn masuk_sendiri_hanya_navigasi_lokal() {
		let tab = [
			("host", "localhost:5378"),
			("sec-fetch-mode", "navigate"),
			("sec-fetch-dest", "document"),
			("sec-fetch-site", "none"),
		];
		assert!(navigasi_lokal(&kepala(&tab)));

		let ganti = |nama: &'static str, nilai: &'static str| {
			let mut t = tab;
			for p in t.iter_mut().filter(|p| p.0 == nama) {
				p.1 = nilai;
			}
			kepala(&t)
		};
		assert!(!navigasi_lokal(&ganti("host", "jahat.example:5378")), "DNS rebinding");
		assert!(!navigasi_lokal(&ganti("sec-fetch-site", "cross-site")), "tautan dari situs lain");
		assert!(!navigasi_lokal(&ganti("sec-fetch-mode", "no-cors")), "fetch/img dari situs lain");
		assert!(!navigasi_lokal(&ganti("sec-fetch-dest", "iframe")), "ditanam di iframe");
		assert!(!navigasi_lokal(&kepala(&[("host", "localhost:5378")])), "bukan browser");
	}

	#[test]
	fn baca_dari_cookie() {
		assert_eq!(token_from_cookie("of_token=xyz").as_deref(), Some("xyz"));
		assert_eq!(token_from_cookie("lain=1; of_token=xyz").as_deref(), Some("xyz"));
		assert_eq!(token_from_cookie("of_tokenish=xyz"), None);
	}
}
