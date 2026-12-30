// Pohon dirender sebagai daftar datar, bukan komponen bersarang. Dua alasan: tombol panah
// butuh urutan baris yang pasti, dan satu folder dengan ribuan berkas tidak membuat ribuan
// komponen bersarang yang harus dirender ulang setiap kali satu nama berubah.
import type { DirEntry, Root } from '$lib/rpc';

export interface Row {
	kind: 'root' | 'entry';
	path: string;
	/** Kunci `{#each}`. Bukan path: satu folder bisa muncul dua kali kalau ia dibuka sebagai
	 *  root sekaligus terlihat di dalam root lain yang memuatnya. */
	key: string;
	name: string;
	isDir: boolean;
	depth: number;
	/** Folder ini sedang terbuka. Tidak berarti apa-apa untuk berkas. */
	open: boolean;
	rootId?: string;
	pinned?: boolean;
	hidden?: boolean;
	symlink?: boolean;
}

/** Susun baris yang terlihat sekarang, dari daftar root dan isi folder yang sudah dibaca. */
export function buildRows(
	roots: Root[],
	children: Record<string, DirEntry[]>,
	expanded: Record<string, boolean>
): Row[] {
	const out: Row[] = [];

	const turun = (rootId: string, dir: string, depth: number) => {
		for (const e of children[dir] ?? []) {
			out.push({
				kind: 'entry',
				path: e.path,
				key: `${rootId}:${e.path}`,
				name: e.name,
				isDir: e.isDir,
				depth,
				open: e.isDir && !!expanded[e.path],
				hidden: e.hidden,
				symlink: e.symlink
			});
			if (e.isDir && expanded[e.path]) turun(rootId, e.path, depth + 1);
		}
	};

	for (const r of roots) {
		const open = !!expanded[r.path];
		out.push({
			kind: 'root',
			path: r.path,
			key: `${r.id}:${r.path}`,
			name: r.name,
			isDir: true,
			depth: 0,
			open,
			rootId: r.id,
			pinned: r.pinned
		});
		if (open) turun(r.id, r.path, 1);
	}
	return out;
}

/** Baris mana yang harus disorot setelah sebuah tombol panah. Mengembalikan indeks baru, atau
 *  `null` kalau tombol itu bukan urusan daftar (misalnya panah kanan pada berkas). */
export function move(rows: Row[], at: number, key: string): number | null {
	if (rows.length === 0) return null;
	switch (key) {
		case 'ArrowDown':
			return Math.min(at + 1, rows.length - 1);
		case 'ArrowUp':
			return Math.max(at - 1, 0);
		case 'Home':
			return 0;
		case 'End':
			return rows.length - 1;
		case 'ArrowLeft': {
			const row = rows[at];
			if (!row) return null;
			// Folder terbuka menutup di tempat; yang lain melompat ke induknya.
			if (row.isDir && row.open) return null;
			for (let i = at - 1; i >= 0; i--) {
				if (rows[i].depth < row.depth) return i;
			}
			return null;
		}
		default:
			return null;
	}
}
