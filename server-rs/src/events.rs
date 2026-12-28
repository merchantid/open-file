//! Aliran kejadian ke UI: satu `GET /api/events` per tab, dengan Server-Sent Events.
//!
//! SSE, bukan WebSocket, karena arusnya satu arah — server memberi tahu, UI tidak menjawab.
//! Perintah tetap lewat `POST /api/rpc`. Satu arah berarti tidak ada keadaan sambungan yang
//! perlu dijaga: tab yang terputus tinggal menyambung lagi, dan browser melakukannya sendiri.
use crate::app::App;
use crate::services::watcher::relevant;
use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio_stream::{Stream, StreamExt};

pub async fn stream(
	State(app): State<Arc<App>>,
) -> Sse<impl Stream<Item = std::result::Result<Event, Infallible>>> {
	let rx = app.events.subscribe();
	let roots = app.root_paths();

	let s = tokio_stream::wrappers::BroadcastStream::new(rx).filter_map(move |msg| match msg {
		Ok(change) => {
			// Perubahan di folder yang sudah ditutup tidak perlu diketahui tab mana pun.
			if !relevant(&change, &roots) {
				return None;
			}
			Event::default().event("fileChanged").json_data(&change).ok().map(Ok)
		}
		// Tab yang tertinggal jauh: beri tahu agar ia memuat ulang daftarnya sendiri, daripada
		// menebak-nebak kejadian mana yang hilang.
		Err(tokio_stream::wrappers::errors::BroadcastStreamRecvError::Lagged(n)) => {
			Some(Ok(Event::default().event("missed").data(n.to_string())))
		}
	});

	// Denyut berkala supaya proxy dan Windows tidak menutup sambungan yang diam.
	Sse::new(s).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("ping"))
}
