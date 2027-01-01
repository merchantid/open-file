// Padanan TypeScript dari `server-rs/src/models.rs`. Ditulis tangan, bukan digenerate: satu
// berkas sepanjang ini lebih mudah dibaca daripada satu generator, dan daftar perintahnya
// jarang berubah. Kalau Rust-nya berubah, berkas ini harus ikut — tidak ada yang mengingatkan.

export interface Root {
	id: string;
	path: string;
	name: string;
	collapsed: boolean;
	pinned: boolean;
	order: number;
}

export interface DirEntry {
	path: string;
	name: string;
	isDir: boolean;
	size: number;
	mtimeMs: number;
	hidden: boolean;
	symlink: boolean;
}

export interface Stat {
	size: number;
	mtimeMs: number;
	readOnly: boolean;
}

export interface FileDoc {
	path: string;
	name: string;
	content: string;
	stat: Stat;
}

export interface FileInfo {
	path: string;
	name: string;
	isDir: boolean;
	size: number;
	mtimeMs: number;
	createdMs: number;
	readOnly: boolean;
}

export interface QuickOpenHit {
	path: string;
	name: string;
	rel: string;
	rootId: string;
	score: number;
	/** Indeks karakter di `name` yang cocok, untuk disorot. */
	positions: number[];
	isDir: boolean;
}

export interface TextHit {
	path: string;
	name: string;
	rel: string;
	line: number;
	text: string;
	from: number;
	to: number;
}

export interface Settings {
	theme: string;
	fontSize: number;
	editorFontSize: number;
	showHidden: boolean;
	wordWrap: boolean;
	lineNumbers: boolean;
	reduceMotion: boolean;
	/** Mode awal saat berkas markdown dibuka: `code` atau `builder`. */
	markdownMode: string;
}

export interface Suggestion {
	path: string;
	name: string;
}

/** Satu level rantai folder, sebagai satu kolom yang bisa ditelusuri. */
export interface Column {
	dir: string;
	dirs: Suggestion[];
	files: Suggestion[];
	truncated: boolean;
}

export interface FileChange {
	kind: 'create' | 'modify' | 'remove';
	path: string;
	name: string;
	dir: string;
}

/** Perintah yang ada, dengan bentuk parameter dan balasannya. Nama yang tidak ada di sini
 *  tidak ada di server — `dispatch` di `rpc.rs` adalah daftar yang sama. */
export interface Api {
	listRoots: { params: void; result: Root[] };
	addRoot: { params: { path: string }; result: Root };
	removeRoot: { params: { id: string }; result: Root[] };
	setRootCollapsed: { params: { id: string; value: boolean }; result: null };
	setRootPinned: { params: { id: string; value: boolean }; result: Root[] };

	listDir: { params: { path: string; hidden?: boolean }; result: DirEntry[] };
	readFile: { params: { path: string }; result: FileDoc };
	writeFile: {
		params: { path: string; content: string; expectedMtimeMs?: number };
		result: { stat: Stat; conflict: boolean };
	};
	createFile: { params: { dir: string; name: string; content?: string }; result: FileDoc };
	createFolder: { params: { dir: string; name: string }; result: { path: string } };
	renameFile: { params: { path: string; name: string }; result: { path: string } };
	renameFolder: { params: { path: string; name: string }; result: { path: string } };
	moveEntry: { params: { path: string; dir: string; copy?: boolean }; result: { path: string } };
	deleteFile: { params: { path: string }; result: { trashed: boolean } };
	deleteForever: { params: { path: string }; result: { deleted: boolean } };
	pathExists: { params: { path: string }; result: boolean };
	fileInfo: { params: { path: string }; result: FileInfo };

	quickOpen: {
		params: { query: string; limit?: number };
		result: { hits: QuickOpenHit[]; truncated: boolean; scanned: number };
	};
	filterTree: {
		params: { query: string; limit?: number };
		result: { paths: string[]; dirs: string[]; truncated: boolean };
	};
	searchUnder: {
		params: { dir: string; query: string; limit?: number };
		result: { hits: TextHit[]; truncated: boolean; scanned: number };
	};

	completePath: {
		params: { input: string };
		result: { base: string; dirs: Suggestion[]; files: Suggestion[]; truncated: boolean };
	};
	/** Path yang sama, tapi sebagai seluruh rantai folder menuju ke sana — satu kolom per
	 *  level, cara Finder menelusuri. Kolom terakhir yang disaring oleh yang diketik. */
	pathColumns: {
		params: { input: string };
		result: { base: string; columns: Column[] };
	};
	/** Tempat awal yang selalu sama (rumah, Desktop, …) dan riwayat folder yang pernah
	 *  dibuka — termasuk yang sudah ditutup lagi, terbaru di depan. */
	listPlaces: {
		params: void;
		result: { home: string; places: Suggestion[]; recents: Suggestion[] };
	};

	/** Versi server (dari Cargo.toml), alamat repo-nya, dan apakah salinan ini bisa menukar
	 *  dirinya sendiri (bundel macOS saja) — untuk halaman About. */
	about: { params: void; result: { version: string; repo: string; canInstall: boolean } };

	/** Pasang rilis baru: berkas-berkas rilis dikirim apa adanya, server yang memilih mana
	 *  yang cocok. Jawabannya datang sebelum aplikasinya ditukar; beberapa detik kemudian
	 *  server ini mati dan yang baru naik di port yang sama. */
	installUpdate: { params: { assets: { name: string; url: string }[] }; result: { restarting: boolean } };

	getSettings: { params: void; result: Settings };
	saveSettings: { params: { patch: Partial<Settings> }; result: Settings };
}

export type Method = keyof Api;

/** Galat dari server, dengan kode statusnya. `status === 403` berarti path di luar folder
 *  yang dibuka; `401` berarti tokennya tidak berlaku lagi. */
export class RpcError extends Error {
	constructor(
		message: string,
		readonly status: number,
		readonly method: string
	) {
		super(message);
		this.name = 'RpcError';
	}
}

/** Satu permintaan ke server. Semua perintah lewat satu pintu, jadi hanya ada satu tempat
 *  yang perlu tahu soal JSON, galat, dan token kedaluwarsa. */
export async function call<M extends Method>(
	method: M,
	params?: Api[M]['params']
): Promise<Api[M]['result']> {
	let res: Response;
	try {
		res = await fetch('/api/rpc', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ method, params: params ?? null })
		});
	} catch {
		// `fetch` hanya gagal begini kalau servernya mati atau jaringannya putus.
		throw new RpcError('Server tidak menjawab. Masih berjalan?', 0, method);
	}

	let body: { result?: unknown; error?: string };
	try {
		body = await res.json();
	} catch {
		throw new RpcError(`Balasan tidak terbaca (HTTP ${res.status})`, res.status, method);
	}

	if (!res.ok || body.error) {
		throw new RpcError(body.error ?? `HTTP ${res.status}`, res.status, method);
	}
	return body.result as Api[M]['result'];
}

/** Dengarkan perubahan berkas dari server.
 *
 *  `missed` berarti tab ini tertinggal terlalu jauh dan sebagian kejadian hilang; satu-satunya
 *  jawaban yang jujur adalah memuat ulang daftar, bukan berpura-pura tahu. Browser menyambung
 *  ulang sendiri kalau koneksinya putus, jadi tidak ada logika sambung-ulang di sini. */
export function watchFiles(handlers: {
	onChange: (c: FileChange) => void;
	onMissed?: () => void;
	onStatus?: (connected: boolean) => void;
}): () => void {
	const src = new EventSource('/api/events');

	src.addEventListener('fileChanged', (e) => {
		try {
			handlers.onChange(JSON.parse((e as MessageEvent).data) as FileChange);
		} catch {
			// Satu pesan rusak tidak boleh mematikan aliran.
		}
	});
	src.addEventListener('missed', () => handlers.onMissed?.());
	src.addEventListener('open', () => handlers.onStatus?.(true));
	src.addEventListener('error', () => handlers.onStatus?.(false));

	return () => src.close();
}
