//! Memasang pembaruan sendiri, khusus macOS: unduh zip rilis, periksa tanda tangannya,
//! tukar bundel `.app` yang sedang jalan, lalu nyalakan ulang.
//!
//! Tidak ada klien HTTP di server ini dan tidak perlu ada: `curl`, `ditto`, dan `codesign`
//! sudah ada di tiap Mac. Windows dan Linux tidak ditangani di sini — di sana `bundle()`
//! mengembalikan `None` dan UI kembali menawarkan halaman unduhan.
//!
//! Penukarannya tidak dikerjakan proses ini. Port harus bebas dulu sebelum salinan baru bisa
//! jalan, jadi yang menukar adalah skrip kecil yang ditinggalkan di /tmp: ia menunggu server
//! ini mati, memindahkan bundelnya, lalu membuka yang baru.
use crate::error::{AppError, Result};
use serde::Deserialize;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
pub struct Asset {
	pub name: String,
	pub url: String,
}

/// Bundel `.app` tempat binary ini berada, kalau memang dijalankan dari dalam bundel.
/// `cargo run` dan zip Windows tidak punya satu pun, dan itu jawaban yang benar: di sana
/// tidak ada yang bisa ditukar dengan aman.
#[cfg(target_os = "macos")]
pub fn bundle() -> Option<PathBuf> {
	let exe = std::env::current_exe().ok()?;
	exe.ancestors().find(|p| p.extension() == Some(OsStr::new("app"))).map(Path::to_path_buf)
}

#[cfg(not(target_os = "macos"))]
pub fn bundle() -> Option<PathBuf> {
	None
}

/// Berkas rilis yang cocok untuk mesin ini. Universal lebih dulu — itu yang dibangun
/// `build-mac.sh` — baru zip satu arsitektur sebagai cadangan.
fn pilih(assets: &[Asset]) -> Option<&str> {
	let arch = if cfg!(target_arch = "aarch64") { "-macos-arm64" } else { "-macos-x64" };
	let cari = |pola: &str| {
		assets.iter().find(|a| a.name.ends_with(".zip") && a.name.contains(pola)).map(|a| a.url.as_str())
	};
	cari("-macos-universal").or_else(|| cari(arch))
}

/// Hanya berkas dari halaman rilis repo ini. URL-nya datang dari UI, dan UI percaya pada
/// jawaban GitHub — jadi di sinilah batas itu dijaga, bukan di sana.
fn tepercaya(url: &str) -> bool {
	let repo = env!("CARGO_PKG_REPOSITORY").trim_end_matches('/');
	url.starts_with(&format!("{repo}/releases/download/"))
}

/// Path jadi satu kata untuk `sh`. Petik tunggal menutup segalanya kecuali petik tunggal.
fn kutip(p: &Path) -> String {
	format!("'{}'", p.to_string_lossy().replace('\'', r"'\''"))
}

fn jalankan(program: &str, args: &[&OsStr]) -> Result<String> {
	let out = std::process::Command::new(program)
		.args(args)
		.output()
		.map_err(|e| AppError::internal(format!("{program} tidak bisa dijalankan: {e}")))?;
	if !out.status.success() {
		let pesan = String::from_utf8_lossy(&out.stderr);
		let pesan = pesan.trim();
		let nama = Path::new(program).file_name().unwrap_or_default().to_string_lossy();
		return Err(AppError::internal(format!("{nama} gagal: {}", if pesan.is_empty() { "tanpa pesan" } else { pesan })));
	}
	Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Team ID penanda tangan sebuah bundel, `None` kalau ad-hoc. `codesign -d` menulis ke stderr.
fn team(app: &Path) -> Option<String> {
	let out = std::process::Command::new("/usr/bin/codesign")
		.args([OsStr::new("-d"), OsStr::new("--verbose=2"), app.as_os_str()])
		.output()
		.ok()?;
	String::from_utf8_lossy(&out.stderr)
		.lines()
		.find_map(|l| l.strip_prefix("TeamIdentifier="))
		.filter(|t| *t != "not set")
		.map(str::to_owned)
}

/// Unduh, periksa, lalu titipkan penukarannya ke skrip yang akan menunggu proses ini mati.
/// Kembali sebelum apa pun ditukar: jawabannya masih harus sampai ke browser.
pub fn install(assets: &[Asset], port: u16, home: &Path) -> Result<()> {
	let app = bundle().ok_or_else(|| {
		AppError::bad("Open File ini tidak berjalan dari bundel .app, jadi tidak ada yang bisa ditukar. Pasang pembaruannya dengan membuka zip yang baru.")
	})?;
	let url = pilih(assets).ok_or_else(|| AppError::not_found("Rilis itu belum punya berkas macOS."))?;
	if !tepercaya(url) {
		return Err(AppError::forbidden("Berkasnya bukan dari halaman rilis Open File."));
	}

	// Folder kerja dibuat bersebelahan dengan bundelnya: satu volume, jadi penukarannya nanti
	// cuma ganti nama — dan kalau folder itu tidak bisa ditulis, kegagalannya di sini, sebelum
	// ada yang diunduh.
	let induk = app.parent().ok_or_else(|| AppError::internal("Bundelnya tidak punya folder induk"))?;
	let kerja = induk.join(format!(".open-file-update-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&kerja);
	std::fs::create_dir(&kerja).map_err(|e| {
		AppError::forbidden(format!("Tidak bisa menulis di {}: {e}. Pindahkan Open File.app ke folder yang bisa Anda tulis.", induk.display()))
	})?;

	let hasil = siapkan(&app, &kerja, url);
	if hasil.is_err() {
		let _ = std::fs::remove_dir_all(&kerja);
	}
	let baru = hasil?;

	// Skripnya di /tmp, bukan di folder kerja: ia menghapus folder itu sendiri sebelum selesai.
	let skrip = std::env::temp_dir().join(format!("open-file-update-{}.sh", std::process::id()));
	std::fs::write(&skrip, isi_skrip(&app, &baru, &kerja, std::process::id(), port, home))?;
	std::process::Command::new("/bin/sh")
		.arg(&skrip)
		.stdin(std::process::Stdio::null())
		.stdout(std::process::Stdio::null())
		.stderr(std::process::Stdio::null())
		.spawn()
		.map_err(|e| AppError::internal(format!("Pemasangnya tidak bisa dijalankan: {e}")))?;
	Ok(())
}

/// Unduh dan buka zip-nya, lalu pastikan isinya memang Open File yang ditandatangani pihak
/// yang sama. Mengembalikan bundel baru yang siap ditukar.
fn siapkan(app: &Path, kerja: &Path, url: &str) -> Result<PathBuf> {
	let zip = kerja.join("baru.zip");
	jalankan("/usr/bin/curl", &[
		OsStr::new("-fsSL"),
		OsStr::new("--proto"),
		OsStr::new("=https"),
		OsStr::new("--tlsv1.2"),
		OsStr::new("-o"),
		zip.as_os_str(),
		OsStr::new(url),
	])?;
	// ditto, bukan unzip: cuma ini yang membawa tanda tangan dan atribut bundel utuh.
	jalankan("/usr/bin/ditto", &[OsStr::new("-x"), OsStr::new("-k"), zip.as_os_str(), kerja.as_os_str()])?;

	let baru = std::fs::read_dir(kerja)?
		.flatten()
		.map(|e| e.path())
		.find(|p| p.extension() == Some(OsStr::new("app")))
		.ok_or_else(|| AppError::internal("Zip itu tidak berisi bundel .app."))?;

	// TLS sudah menjamin berkasnya datang dari GitHub; yang diperiksa di sini adalah isinya:
	// bundel yang tanda tangannya rusak atau dari penanda tangan lain tidak dipasang.
	jalankan("/usr/bin/codesign", &[OsStr::new("--verify"), OsStr::new("--strict"), OsStr::new("--deep"), baru.as_os_str()])?;
	let lama = team(app);
	if lama.is_some() && team(&baru) != lama {
		return Err(AppError::forbidden("Bundel baru itu ditandatangani pihak lain; pemasangan dibatalkan."));
	}
	Ok(baru)
}

fn isi_skrip(app: &Path, baru: &Path, kerja: &Path, pid: u32, port: u16, home: &Path) -> String {
	format!(
		r#"#!/bin/sh
# Ditulis Open File saat memasang pembaruan. Aman dihapus.
set -u
APP={app}
BARU={baru}
KERJA={kerja}

# Jeda sebentar supaya jawaban RPC-nya sempat sampai ke tab yang memintanya, lalu servernya
# dimatikan: portnya harus bebas sebelum salinan baru bisa jalan.
sleep 1
kill -TERM {pid} 2>/dev/null
i=0
while kill -0 {pid} 2>/dev/null && [ $i -lt 40 ]; do
	sleep 0.25
	i=$((i + 1))
done

# Dua kali ganti nama di satu volume. Kalau yang kedua gagal, yang lama dikembalikan — lebih
# baik tetap di versi lama daripada tidak punya aplikasi sama sekali.
mv "$APP" "$KERJA/lama.app" || exit 1
mv "$BARU" "$APP" || {{ mv "$KERJA/lama.app" "$APP"; exit 1; }}
rm -rf "$KERJA"

# Port dan folder data diulang apa adanya: `open` tidak membawa env proses yang tadi, jadi
# tanpa ini salinan baru akan naik di port bawaan. --no-open karena tab yang memanggil
# pembaruan ini masih terbuka dan akan memuat ulang sendiri.
open -a "$APP" --args --no-open --port {port} --home {home}
"#,
		app = kutip(app),
		baru = kutip(baru),
		kerja = kutip(kerja),
		home = kutip(home),
	)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn a(nama: &str) -> Asset {
		Asset { name: nama.into(), url: format!("https://github.com/merchantid/open-file/releases/download/v9/{nama}") }
	}

	#[test]
	fn universal_lebih_dulu() {
		let v = vec![a("open-file-1.0-windows.zip"), a("open-file-1.0-macos-arm64.zip"), a("open-file-1.0-macos-universal.zip")];
		assert!(pilih(&v).unwrap().ends_with("macos-universal.zip"));
	}

	#[test]
	fn jatuh_ke_arsitektur_mesin_ini() {
		let v = vec![a("open-file-1.0-macos-arm64.zip"), a("open-file-1.0-macos-x64.zip")];
		let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
		assert!(pilih(&v).unwrap().contains(arch));
	}

	#[test]
	fn tanpa_berkas_mac_tidak_memilih_apa_pun() {
		assert!(pilih(&[a("open-file-1.0-windows-x64.zip"), a("SHA256SUMS")]).is_none());
	}

	#[test]
	fn hanya_rilis_repo_ini() {
		assert!(tepercaya("https://github.com/merchantid/open-file/releases/download/v1/x.zip"));
		assert!(!tepercaya("https://github.com/orang-lain/open-file/releases/download/v1/x.zip"));
		assert!(!tepercaya("https://contoh.test/x.zip"));
	}

	#[test]
	fn petik_tunggal_di_path_tidak_memutus_skrip() {
		assert_eq!(kutip(Path::new("/a/Bob's.app")), r"'/a/Bob'\''s.app'");
		let s = isi_skrip(Path::new("/a/Bob's.app"), Path::new("/a/b/baru.app"), Path::new("/a/b"), 7, 5379, Path::new("/a/data"));
		assert!(s.contains(r"APP='/a/Bob'\''s.app'"));
		assert!(s.contains("kill -TERM 7"));
		assert!(s.contains("--port 5379 --home '/a/data'"), "port dan home ikut: {s}");
	}
}
