//! Keadaan server dan susunan rutenya.
//!
//! Dua berkas JSON kecil dipegang di memori dan ditulis setiap kali berubah. Hanya ada satu
//! proses yang memilikinya — itu sengaja: dua proses yang menulis berkas yang sama secara
//! utuh akan saling menimpa daftar folder.
use crate::error::Result;
use crate::models::Settings;
use crate::sandbox::Sandbox;
use crate::services::roots::{self, RootsFile};
use crate::services::watcher::{FileChange, Watcher};
use crate::ui::Ui;
use crate::{auth, paths, store};
use axum::Router;
use axum::routing::{get, post};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tokio::sync::broadcast;

pub struct App {
	pub home: PathBuf,
	pub token: String,
	/// `--require-token`: matikan masuk-sendiri untuk browser lokal (lihat `auth::guard`).
	pub require_token: std::sync::atomic::AtomicBool,
	/// Port yang akhirnya dipakai. Disimpan supaya salinan yang dinyalakan pemasang pembaruan
	/// naik di port yang sama, bukan di port bawaan (lihat `services/update.rs`).
	pub port: std::sync::atomic::AtomicU16,
	pub roots: RwLock<RootsFile>,
	pub settings: RwLock<Settings>,
	pub watcher: Watcher,
	pub events: broadcast::Sender<FileChange>,
	pub ui: Ui,
}

impl App {
	pub fn new(home: PathBuf, ui_dir: PathBuf) -> Result<Arc<Self>> {
		std::fs::create_dir_all(&home)?;
		let token = auth::ensure_token(&home)?;
		let roots: RootsFile = store::load(&paths::roots_file(&home));
		let settings: Settings = store::load(&paths::settings_file(&home));
		// 256 kejadian: satu `git checkout` besar bisa mengirim banyak sekaligus. Tab yang
		// tertinggal akan diberi tahu bahwa ia melewatkan sebagian, dan memuat ulang.
		let (events, _) = broadcast::channel(256);

		let app = Arc::new(Self {
			home,
			token,
			require_token: std::sync::atomic::AtomicBool::new(false),
			port: std::sync::atomic::AtomicU16::new(crate::cli::DEFAULT_PORT),
			roots: RwLock::new(roots),
			settings: RwLock::new(settings),
			watcher: Watcher::new(events.clone()),
			events,
			ui: Ui::new(ui_dir),
		});
		app.sync_watcher();
		Ok(app)
	}

	pub fn root_paths(&self) -> Vec<PathBuf> {
		roots::paths(&self.roots.read().unwrap())
	}

	/// Sandbox dibuat baru untuk tiap permintaan, dari daftar root saat itu juga. Jadi folder
	/// yang baru ditutup langsung tidak bisa disentuh lagi, tanpa perlu menyalakan ulang.
	///
	/// **Jangan panggil ini sambil memegang penjaga `roots`.** Ia mengambil kunci baca sendiri,
	/// dan `RwLock` tidak reentrant — di Windows ia SRWLock, jadi penjaga kedua akan menggantung
	/// begitu ada satu penulis mengantre. Kalau penjaganya sudah ada di tangan, bangun sendiri:
	/// `Sandbox::new(roots::paths(&f))`.
	pub fn sandbox(&self) -> Sandbox {
		Sandbox::new(self.root_paths())
	}

	pub fn show_hidden(&self) -> bool {
		self.settings.read().unwrap().show_hidden
	}

	pub fn save_roots(&self) -> Result<()> {
		let out = store::save(&paths::roots_file(&self.home), &*self.roots.read().unwrap());
		self.sync_watcher();
		out
	}

	pub fn save_settings(&self) -> Result<()> {
		store::save(&paths::settings_file(&self.home), &*self.settings.read().unwrap())
	}

	pub fn sync_watcher(&self) {
		self.watcher.sync(&self.root_paths());
	}
}

pub fn router(app: Arc<App>) -> Router {
	Router::new()
		.route("/api/rpc", post(crate::rpc::handle))
		.route("/api/events", get(crate::events::stream))
		.route("/api/raw", get(crate::raw::serve))
		.route("/api/health", get(health))
		// Dijawab seluruhnya oleh `auth::guard`; rute ini hanya supaya POST dkk. dapat 405.
		.route(auth::LOGIN_PATH, get(health))
		.fallback(get(serve_ui))
		.layer(axum::middleware::from_fn_with_state(app.clone(), auth::guard))
		.with_state(app)
}

/// Dipakai skrip start untuk tahu kapan server siap; tidak membocorkan apa pun.
async fn health() -> &'static str {
	"ok"
}

async fn serve_ui(
	axum::extract::State(app): axum::extract::State<Arc<App>>,
	uri: axum::http::Uri,
) -> axum::response::Response {
	app.ui.serve(uri.path())
}
