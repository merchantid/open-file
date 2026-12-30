//! Server open-file: satu proses yang memiliki daftar folder, menyajikan UI, dan melayani
//! perintah berkas dari tab browser.
mod app;
mod auth;
mod cli;
mod error;
mod events;
mod models;
mod paths;
mod raw;
mod rpc;
mod sandbox;
mod services;
mod store;
mod ui;

use std::sync::Arc;

#[tokio::main]
async fn main() {
	let argv: Vec<String> = std::env::args().skip(1).collect();
	let args = match cli::parse(&argv) {
		Ok(a) => a,
		Err(pesan) => {
			// `--help` juga lewat sini; itu bukan galat, jadi keluar dengan 0.
			let help = pesan == cli::USAGE;
			if help {
				print!("{pesan}");
			} else {
				eprintln!("{pesan}\n\n{}", cli::USAGE);
			}
			std::process::exit(if help { 0 } else { 2 });
		}
	};

	let app = match app::App::new(args.home.clone(), args.ui_dir.clone()) {
		Ok(a) => a,
		Err(e) => {
			eprintln!("Tidak bisa menyiapkan folder data {}: {e}", args.home.display());
			std::process::exit(1);
		}
	};

	// Folder yang disebut di baris perintah ditambahkan seperti kalau ditambahkan dari UI.
	for folder in &args.projects {
		let hasil = services::places::check_openable(&folder.to_string_lossy()).and_then(|p| {
			let mut f = app.roots.write().unwrap();
			services::roots::add(&mut f, &p)
		});
		match hasil {
			Ok(r) => println!("  + {}", r.path),
			Err(e) => eprintln!("  ! {} tidak dibuka: {e}", folder.display()),
		}
	}
	if !args.projects.is_empty()
		&& let Err(e) = app.save_roots()
	{
		eprintln!("Daftar folder tidak tersimpan: {e}");
	}

	let addr = std::net::SocketAddr::from(([127, 0, 0, 1], args.port));
	let listener = match tokio::net::TcpListener::bind(addr).await {
		Ok(l) => l,
		Err(e) => {
			eprintln!("Port {} tidak bisa dipakai: {e}", args.port);
			eprintln!("Coba port lain: open-file --port {}", args.port + 1);
			std::process::exit(1);
		}
	};

	app.require_token.store(args.require_token, std::sync::atomic::Ordering::Relaxed);
	app.port.store(args.port, std::sync::atomic::Ordering::Relaxed);

	let polos = format!("http://localhost:{}/", args.port);
	let bertoken = format!("{polos}?token={}", app.token);
	println!("\nopen-file berjalan di {polos}");
	println!("UI dibaca dari {}", args.ui_dir.display());
	if !args.ui_dir.is_dir() {
		println!("  (folder itu belum ada — jalankan `bun run build` di ui/)");
	}
	let masuk = if args.require_token {
		println!("\nBuka sekali per browser, lalu bookmark halaman yang muncul:\n  {bertoken}\n");
		println!("Tokennya seperti kata sandi: jangan dibagikan. Ctrl+C untuk berhenti.\n");
		bertoken
	} else {
		println!("\nBuka di browser mesin ini, tanpa token:\n  {polos}\n");
		println!("Ctrl+C untuk berhenti.\n");
		polos
	};

	if args.open {
		buka_browser(&masuk);
	}

	let server = axum::serve(listener, app::router(Arc::clone(&app)));
	if let Err(e) = server.with_graceful_shutdown(tunggu_ctrl_c()).await {
		eprintln!("Server berhenti: {e}");
		std::process::exit(1);
	}
	println!("Berhenti.");
}

async fn tunggu_ctrl_c() {
	let _ = tokio::signal::ctrl_c().await;
	println!("\nMenutup...");
}

fn buka_browser(url: &str) {
	#[cfg(windows)]
	let hasil = std::process::Command::new("cmd").args(["/c", "start", "", url]).spawn();
	#[cfg(target_os = "macos")]
	let hasil = std::process::Command::new("open").arg(url).spawn();
	#[cfg(all(unix, not(target_os = "macos")))]
	let hasil = std::process::Command::new("xdg-open").arg(url).spawn();

	if let Err(e) = hasil {
		eprintln!("Tidak bisa membuka browser ({e}); salin tautannya sendiri.");
	}
}
