//! Satu pintu untuk semua perintah: `POST /api/rpc` dengan `{ "method": ..., "params": ... }`.
//!
//! Bentuk ini sengaja sama dengan milik Orbit Lite, supaya kode UI-nya bisa dipinjam tanpa
//! diterjemahkan. Satu rute berarti satu tempat untuk gerbang token, satu tempat untuk
//! penanganan galat, dan daftar perintah yang bisa dibaca sekali lihat di `dispatch`.
//!
//! Semua penangan di sini **sinkron** dan berjalan di `spawn_blocking`: pekerjaannya operasi
//! berkas, bukan jaringan. Menulisnya async hanya akan menambah `await` tanpa menambah apa pun.
use crate::app::App;
use crate::error::{AppError, Result};
use crate::services::{files, places, roots, search, settings, update};
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct RpcRequest {
	pub method: String,
	#[serde(default)]
	pub params: Value,
}

pub async fn handle(State(app): State<Arc<App>>, body: axum::body::Bytes) -> Response {
	let req: RpcRequest = match serde_json::from_slice(&body) {
		Ok(r) => r,
		Err(e) => return fail(&AppError::bad(format!("Badan permintaan bukan JSON yang sah: {e}"))),
	};
	let metode = req.method.clone();

	match tokio::task::spawn_blocking(move || dispatch(&app, &req.method, req.params)).await {
		Ok(Ok(v)) => axum::Json(json!({ "result": v })).into_response(),
		Ok(Err(e)) => {
			eprintln!("[rpc] {metode} gagal: {e}");
			fail(&e)
		}
		// Panic di penangan tidak boleh menjatuhkan server; satu permintaan yang gagal cukup.
		Err(e) => fail(&AppError::internal(format!("Perintah {metode} berhenti mendadak: {e}"))),
	}
}

fn fail(e: &AppError) -> Response {
	(e.status(), axum::Json(json!({ "error": e.to_string() }))).into_response()
}

fn arg<T: DeserializeOwned>(v: Value) -> Result<T> {
	serde_json::from_value(v).map_err(|e| AppError::bad(format!("Parameter tidak sesuai: {e}")))
}

fn ok<T: serde::Serialize>(v: T) -> Result<Value> {
	serde_json::to_value(v).map_err(|e| AppError::internal(e.to_string()))
}

#[derive(Deserialize)]
struct PathArg {
	path: String,
}
#[derive(Deserialize)]
struct IdArg {
	id: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IdFlag {
	id: String,
	#[serde(default)]
	value: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListDirArg {
	path: String,
	/// Menimpa pengaturan `showHidden` untuk satu panggilan.
	hidden: Option<bool>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WriteArg {
	path: String,
	content: String,
	/// `stat.mtimeMs` dari waktu berkas dibaca. Dihilangkan berarti "timpa saja".
	expected_mtime_ms: Option<u64>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateFileArg {
	dir: String,
	name: String,
	#[serde(default)]
	content: String,
}
#[derive(Deserialize)]
struct DirNameArg {
	dir: String,
	name: String,
}
#[derive(Deserialize)]
struct RenameArg {
	path: String,
	name: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MoveArg {
	path: String,
	dir: String,
	#[serde(default)]
	copy: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueryArg {
	#[serde(default)]
	query: String,
	limit: Option<usize>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchUnderArg {
	dir: String,
	#[serde(default)]
	query: String,
	limit: Option<usize>,
}
#[derive(Deserialize)]
struct AssetsArg {
	assets: Vec<update::Asset>,
}
#[derive(Deserialize)]
struct PatchArg {
	patch: Value,
}
#[derive(Deserialize)]
struct InputArg {
	#[serde(default)]
	input: String,
}

/// Daftar lengkap perintah. Kalau sebuah nama tidak ada di sini, ia tidak ada.
fn dispatch(app: &App, method: &str, params: Value) -> Result<Value> {
	let hidden = app.show_hidden();
	match method {
		// ---- folder yang dibuka ----
		"listRoots" => ok(roots::list(&app.roots.read().unwrap())),

		"addRoot" => {
			let a: PathArg = arg(params)?;
			let p = places::check_openable(&a.path)?;
			let root = {
				let mut f = app.roots.write().unwrap();
				roots::add(&mut f, &p)?
			};
			app.save_roots()?;
			ok(root)
		}

		"removeRoot" => {
			let a: IdArg = arg(params)?;
			{
				let mut f = app.roots.write().unwrap();
				roots::remove(&mut f, &a.id)?;
			}
			app.save_roots()?;
			ok(roots::list(&app.roots.read().unwrap()))
		}

		"setRootCollapsed" => {
			let a: IdFlag = arg(params)?;
			{
				let mut f = app.roots.write().unwrap();
				roots::set_collapsed(&mut f, &a.id, a.value)?;
			}
			app.save_roots()?;
			ok(Value::Null)
		}

		"setRootPinned" => {
			let a: IdFlag = arg(params)?;
			{
				let mut f = app.roots.write().unwrap();
				roots::set_pinned(&mut f, &a.id, a.value)?;
			}
			app.save_roots()?;
			ok(roots::list(&app.roots.read().unwrap()))
		}

		// ---- berkas ----
		"listDir" => {
			let a: ListDirArg = arg(params)?;
			ok(files::list_dir(&app.sandbox(), &PathBuf::from(a.path), a.hidden.unwrap_or(hidden))?)
		}

		"readFile" => {
			let a: PathArg = arg(params)?;
			ok(files::read_file(&app.sandbox(), &PathBuf::from(a.path))?)
		}

		"writeFile" => {
			let a: WriteArg = arg(params)?;
			ok(files::write_file(&app.sandbox(), &PathBuf::from(a.path), &a.content, a.expected_mtime_ms)?)
		}

		"createFile" => {
			let a: CreateFileArg = arg(params)?;
			ok(files::create_file(&app.sandbox(), &PathBuf::from(a.dir), &a.name, &a.content)?)
		}

		"createFolder" => {
			let a: DirNameArg = arg(params)?;
			let p = files::create_folder(&app.sandbox(), &PathBuf::from(a.dir), &a.name)?;
			ok(json!({ "path": p.to_string_lossy() }))
		}

		// Berkas dan folder sama saja bagi `rename`; dua nama supaya UI terbaca jelas.
		"renameFile" | "renameFolder" => {
			let a: RenameArg = arg(params)?;
			let p = files::rename(&app.sandbox(), &PathBuf::from(a.path), &a.name)?;
			ok(json!({ "path": p.to_string_lossy() }))
		}

		"moveEntry" => {
			let a: MoveArg = arg(params)?;
			let p = files::move_entry(&app.sandbox(), &PathBuf::from(a.path), &PathBuf::from(a.dir), a.copy)?;
			ok(json!({ "path": p.to_string_lossy() }))
		}

		"deleteFile" => {
			let a: PathArg = arg(params)?;
			ok(json!({ "trashed": files::delete_entry(&app.sandbox(), &PathBuf::from(a.path))? }))
		}

		// Hapus betulan. Namanya panjang dengan sengaja: tidak ada bendera `permanent: true`
		// yang bisa salah terkirim dari pemanggil yang mengira ia memakai Recycle Bin.
		"deleteForever" => {
			let a: PathArg = arg(params)?;
			files::delete_forever(&app.sandbox(), &PathBuf::from(a.path))?;
			ok(json!({ "deleted": true }))
		}

		"pathExists" => {
			let a: PathArg = arg(params)?;
			ok(files::path_exists(&app.sandbox(), &PathBuf::from(a.path))?)
		}

		"fileInfo" => {
			let a: PathArg = arg(params)?;
			ok(files::file_info(&app.sandbox(), &PathBuf::from(a.path))?)
		}

		// ---- cari ----
		"quickOpen" => {
			let a: QueryArg = arg(params)?;
			let f = app.roots.read().unwrap();
			let out = search::quick_open(&f, &a.query, a.limit.unwrap_or(50).min(500), hidden);
			ok(json!({ "hits": out.hits, "truncated": out.truncated, "scanned": out.scanned }))
		}

		"filterTree" => {
			let a: QueryArg = arg(params)?;
			let f = app.roots.read().unwrap();
			let out = search::filter_tree(&f, &a.query, a.limit.unwrap_or(200).min(2000), hidden);
			ok(json!({ "paths": out.paths, "dirs": out.dirs, "truncated": out.truncated }))
		}

		"searchUnder" => {
			let a: SearchUnderArg = arg(params)?;
			let f = app.roots.read().unwrap();
			// Sandbox dibangun dari penjaga yang sudah dipegang, bukan lewat `app.sandbox()`:
			// itu akan mengambil kunci baca yang sama untuk kedua kalinya di utas yang sama.
			// `RwLock` di Windows memakai SRWLock yang tidak reentrant, jadi begitu ada satu
			// penulis mengantre, permintaan ini akan menggantung selamanya.
			let sb = crate::sandbox::Sandbox::new(roots::paths(&f));
			let out = search::search_under(
				&sb,
				&f,
				&PathBuf::from(a.dir),
				&a.query,
				a.limit.unwrap_or(200).min(2000),
				hidden,
			)?;
			ok(json!({ "hits": out.hits, "truncated": out.truncated, "scanned": out.scanned }))
		}

		// ---- memilih folder baru (di luar sandbox, lihat services/places.rs) ----
		"completePath" => {
			let a: InputArg = arg(params)?;
			ok(places::complete(&a.input, hidden)?)
		}

		"pathColumns" => {
			let a: InputArg = arg(params)?;
			ok(places::columns(&a.input, hidden)?)
		}

		// Riwayat ikut di sini, bukan perintah kedua: dialog yang sama memakai keduanya,
		// sekali, waktu dibuka.
		"listPlaces" => {
			let p = places::places();
			let recents = places::recent(&app.roots.read().unwrap().recents);
			ok(json!({ "home": p.home, "places": p.places, "recents": recents }))
		}

		// ---- tentang aplikasi ----
		// Versi diambil dari Cargo.toml saat dibangun, jadi tidak ada angka kedua yang bisa
		// ketinggalan. `repo` ikut supaya UI tahu halaman rilis mana yang harus ditanya —
		// pengecekannya sendiri dilakukan browser, langsung ke GitHub, dan hanya saat diminta.
		"about" => ok(json!({
			"version": env!("CARGO_PKG_VERSION"),
			"repo": env!("CARGO_PKG_REPOSITORY"),
			// `canInstall` palsu di mana saja kecuali bundel macOS; di sana UI cuma menawarkan
			// halaman unduhan, karena tidak ada yang bisa ditukar dengan aman.
			"canInstall": update::bundle().is_some(),
		})),

		// Memasang sendiri: daftar berkas rilis masuk, server yang memilih mana yang cocok
		// untuk mesin ini. Jawabannya datang sebelum apa pun ditukar — lihat services/update.rs.
		"installUpdate" => {
			let a: AssetsArg = arg(params)?;
			update::install(&a.assets, app.port.load(std::sync::atomic::Ordering::Relaxed), &app.home)?;
			ok(json!({ "restarting": true }))
		}

		// ---- pengaturan ----
		"getSettings" => ok(app.settings.read().unwrap().clone()),

		"saveSettings" => {
			let a: PatchArg = arg(params)?;
			let baru = {
				let mut s = app.settings.write().unwrap();
				*s = settings::patch(&s, &a.patch)?;
				s.clone()
			};
			app.save_settings()?;
			ok(baru)
		}

		lain => Err(AppError::not_found(format!("Perintah tidak dikenal: {lain}"))),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn siap() -> (tempfile::TempDir, tempfile::TempDir, Arc<App>) {
		let home = tempfile::tempdir().unwrap();
		let kerja = tempfile::tempdir().unwrap();
		let app = App::new(home.path().to_path_buf(), kerja.path().join("ui-tak-ada")).unwrap();
		(home, kerja, app)
	}

	fn panggil(app: &App, method: &str, params: Value) -> Result<Value> {
		dispatch(app, method, params)
	}

	#[test]
	fn perintah_tak_dikenal_ditolak() {
		let (_h, _k, app) = siap();
		let e = panggil(&app, "rmRf", json!({})).unwrap_err();
		assert_eq!(e.status(), axum::http::StatusCode::NOT_FOUND);
	}

	#[test]
	fn alur_lengkap_buka_folder_lalu_tulis_dan_baca() {
		let (_h, kerja, app) = siap();

		let root = panggil(&app, "addRoot", json!({ "path": kerja.path() })).unwrap();
		let root_path = root["path"].as_str().unwrap().to_string();
		assert_eq!(panggil(&app, "listRoots", json!({})).unwrap().as_array().unwrap().len(), 1);

		let doc = panggil(
			&app,
			"createFile",
			json!({ "dir": &root_path, "name": "catatan.md", "content": "# halo" }),
		)
		.unwrap();
		let p = doc["path"].as_str().unwrap().to_string();

		let dibaca = panggil(&app, "readFile", json!({ "path": &p })).unwrap();
		assert_eq!(dibaca["content"], "# halo");

		let mtime = dibaca["stat"]["mtimeMs"].as_u64().unwrap();
		let tulis = panggil(
			&app,
			"writeFile",
			json!({ "path": &p, "content": "# halo lagi", "expectedMtimeMs": mtime }),
		)
		.unwrap();
		assert_eq!(tulis["conflict"], false);
		assert_eq!(panggil(&app, "readFile", json!({ "path": &p })).unwrap()["content"], "# halo lagi");

		let hasil = panggil(&app, "quickOpen", json!({ "query": "catatan" })).unwrap();
		assert_eq!(hasil["hits"].as_array().unwrap().len(), 1);
	}

	#[test]
	fn tanpa_root_tidak_ada_berkas_yang_bisa_dibaca() {
		let (_h, kerja, app) = siap();
		std::fs::write(kerja.path().join("a.md"), "rahasia").unwrap();
		let p = kerja.path().join("a.md");

		let e = panggil(&app, "readFile", json!({ "path": p })).unwrap_err();
		assert_eq!(e.status(), axum::http::StatusCode::FORBIDDEN);
	}

	#[test]
	fn menutup_folder_mencabut_izinnya_seketika() {
		let (_h, kerja, app) = siap();
		std::fs::write(kerja.path().join("a.md"), "isi").unwrap();
		let root = panggil(&app, "addRoot", json!({ "path": kerja.path() })).unwrap();
		let p = kerja.path().join("a.md");
		assert!(panggil(&app, "readFile", json!({ "path": &p })).is_ok());

		panggil(&app, "removeRoot", json!({ "id": root["id"] })).unwrap();
		assert!(panggil(&app, "readFile", json!({ "path": &p })).is_err(), "tanpa restart");
		assert_eq!(std::fs::read_to_string(kerja.path().join("a.md")).unwrap(), "isi");
	}

	#[test]
	fn daftar_root_bertahan_setelah_server_dibuat_ulang() {
		let home = tempfile::tempdir().unwrap();
		let kerja = tempfile::tempdir().unwrap();
		let ui = kerja.path().join("ui");

		let app = App::new(home.path().to_path_buf(), ui.clone()).unwrap();
		panggil(&app, "addRoot", json!({ "path": kerja.path() })).unwrap();
		drop(app);

		let lagi = App::new(home.path().to_path_buf(), ui).unwrap();
		assert_eq!(panggil(&lagi, "listRoots", json!({})).unwrap().as_array().unwrap().len(), 1);
	}

	#[test]
	fn pengaturan_ditambal_sebagian() {
		let (_h, _k, app) = siap();
		let awal = panggil(&app, "getSettings", json!({})).unwrap();
		let baru = panggil(&app, "saveSettings", json!({ "patch": { "theme": "dark" } })).unwrap();
		assert_eq!(baru["theme"], "dark");
		assert_eq!(baru["fontSize"], awal["fontSize"]);
	}

	#[test]
	fn parameter_kurang_jadi_galat_yang_jelas() {
		let (_h, _k, app) = siap();
		let e = panggil(&app, "readFile", json!({})).unwrap_err();
		assert_eq!(e.status(), axum::http::StatusCode::BAD_REQUEST);
		assert!(e.to_string().contains("Parameter"));
	}

	#[test]
	fn buang_ke_recycle_bin_bukan_hapus() {
		let (_h, kerja, app) = siap();
		panggil(&app, "addRoot", json!({ "path": kerja.path() })).unwrap();
		let p = kerja.path().join("buang.md");
		std::fs::write(&p, "isi").unwrap();

		let hasil = panggil(&app, "deleteFile", json!({ "path": &p })).unwrap();
		assert_eq!(hasil["trashed"], true);
		assert!(!p.exists());
	}
}
