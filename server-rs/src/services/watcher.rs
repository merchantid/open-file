//! Memantau folder yang dibuka, supaya mengubah berkas dari Notepad atau `git checkout`
//! langsung terlihat di UI. Ini satu-satunya hal yang berjalan terus di latar, dan ia hanya
//! mendengarkan — tidak membaca isi, tidak membangun index.
use crate::models::display_name;
use notify::{EventKind, RecursiveMode, Watcher as _};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

/// Satu perubahan berkas, seperti yang dilihat UI lewat SSE.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChange {
	/// `create`, `modify`, atau `remove`.
	pub kind: String,
	pub path: String,
	pub name: String,
	/// Folder induknya: itulah daftar yang perlu UI muat ulang.
	pub dir: String,
}

/// Satu berkas yang disimpan bisa memicu beberapa kejadian dari sistem berkas. Yang sama
/// dalam jendela ini dianggap satu.
const DEDUPE: Duration = Duration::from_millis(200);

pub struct Watcher {
	inner: Mutex<Option<notify::RecommendedWatcher>>,
	watching: Mutex<Vec<PathBuf>>,
	tx: broadcast::Sender<FileChange>,
}

impl Watcher {
	pub fn new(tx: broadcast::Sender<FileChange>) -> Self {
		Self { inner: Mutex::new(None), watching: Mutex::new(Vec::new()), tx }
	}

	/// Samakan daftar folder yang dipantau dengan daftar root sekarang. Dipanggil setiap kali
	/// root ditambah atau ditutup; yang sudah dipantau tidak disentuh.
	pub fn sync(&self, roots: &[PathBuf]) {
		let mut inner = self.inner.lock().unwrap();
		if inner.is_none() {
			let tx = self.tx.clone();
			let seen: Mutex<HashMap<PathBuf, Instant>> = Mutex::new(HashMap::new());
			match notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
				let Ok(ev) = res else { return };
				let kind = match ev.kind {
					EventKind::Create(_) => "create",
					EventKind::Modify(_) => "modify",
					EventKind::Remove(_) => "remove",
					// `Access` berarti dibaca, bukan diubah: tidak ada yang perlu dimuat ulang.
					_ => return,
				};
				for path in ev.paths {
					{
						let mut seen = seen.lock().unwrap();
						let now = Instant::now();
						if let Some(last) = seen.get(&path)
							&& now.duration_since(*last) < DEDUPE
						{
							continue;
						}
						seen.insert(path.clone(), now);
						// Jangan biarkan peta ini tumbuh selamanya.
						if seen.len() > 4096 {
							seen.retain(|_, t| now.duration_since(*t) < DEDUPE * 10);
						}
					}
					// Galat kirim hanya berarti tidak ada tab yang mendengarkan.
					let _ = tx.send(FileChange {
						kind: kind.to_string(),
						name: display_name(&path),
						dir: path.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default(),
						path: path.to_string_lossy().into_owned(),
					});
				}
			}) {
				Ok(w) => *inner = Some(w),
				Err(e) => {
					eprintln!("[watcher] tidak bisa dijalankan: {e}");
					return;
				}
			}
		}
		let Some(w) = inner.as_mut() else { return };
		let mut watching = self.watching.lock().unwrap();

		watching.retain(|p| {
			if roots.iter().any(|r| r == p) {
				true
			} else {
				let _ = w.unwatch(p);
				false
			}
		});
		for r in roots {
			if watching.iter().any(|p| p == r) {
				continue;
			}
			match w.watch(r, RecursiveMode::Recursive) {
				Ok(()) => watching.push(r.clone()),
				// Folder yang hilang atau tidak terbaca bukan alasan untuk menghentikan server.
				Err(e) => eprintln!("[watcher] {} tidak bisa dipantau: {e}", r.display()),
			}
		}
	}

	#[cfg(test)]
	pub fn watched(&self) -> Vec<PathBuf> {
		self.watching.lock().unwrap().clone()
	}
}

/// Perubahan di luar folder yang dibuka tidak pernah sampai ke UI. Pemantaunya memang hanya
/// dipasang di root, tapi `rename` bisa memunculkan path di luar — jadi disaring sekali lagi.
pub fn relevant(change: &FileChange, roots: &[PathBuf]) -> bool {
	let p = Path::new(&change.path);
	roots.iter().any(|r| crate::sandbox::under(p, r))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn sync_memasang_dan_melepas() {
		let a = tempfile::tempdir().unwrap();
		let b = tempfile::tempdir().unwrap();
		let (tx, _rx) = broadcast::channel(16);
		let w = Watcher::new(tx);

		w.sync(&[a.path().to_path_buf(), b.path().to_path_buf()]);
		assert_eq!(w.watched().len(), 2);

		w.sync(&[a.path().to_path_buf()]);
		assert_eq!(w.watched(), vec![a.path().to_path_buf()], "yang ditutup dilepas");

		w.sync(&[]);
		assert!(w.watched().is_empty());
	}

	#[test]
	fn hanya_yang_di_dalam_root_diteruskan() {
		let dir = tempfile::tempdir().unwrap();
		let root = crate::sandbox::resolve(dir.path()).unwrap();
		let di_dalam = FileChange {
			kind: "modify".into(),
			path: root.join("a.md").to_string_lossy().into_owned(),
			name: "a.md".into(),
			dir: root.to_string_lossy().into_owned(),
		};
		let di_luar = FileChange {
			kind: "modify".into(),
			path: r"C:\Windows\notepad.exe".into(),
			name: "notepad.exe".into(),
			dir: r"C:\Windows".into(),
		};
		assert!(relevant(&di_dalam, std::slice::from_ref(&root)));
		assert!(!relevant(&di_luar, &[root]));
	}

	#[tokio::test]
	async fn perubahan_sampai_ke_pelanggan() {
		let dir = tempfile::tempdir().unwrap();
		let (tx, mut rx) = broadcast::channel(64);
		let w = Watcher::new(tx);
		w.sync(&[dir.path().to_path_buf()]);

		std::fs::write(dir.path().join("baru.md"), "halo").unwrap();

		// Pemantau sistem berkas punya jedanya sendiri; beri waktu secukupnya.
		let ev = tokio::time::timeout(Duration::from_secs(10), rx.recv()).await;
		let ev = ev.expect("tidak ada kabar dari pemantau").expect("saluran tertutup");
		assert_eq!(ev.name, "baru.md");
	}
}
