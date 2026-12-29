// Keadaan jendela yang diingat browser ini sendiri: tab mana yang terbuka, bagaimana panelnya
// terbagi, folder mana yang terbentang. Ia hiasan, bukan isi — berkasnya tetap dibaca dari disk
// saat dipulihkan, dan sesi yang rusak atau basi cukup dibuang tanpa mengganggu apa pun.
import { inside, samePath } from './paths';
import type { EditorMode } from './store.svelte';

const KUNCI = 'open-file.sesi';

export interface SesiTab {
	path: string;
	isDir?: boolean;
	pinned?: boolean;
	mode?: EditorMode;
}

export interface Sesi {
	tabs: SesiTab[];
	/** Panel editor, berurutan; `id`-nya tidak ikut disimpan karena dibuat ulang saat dipulihkan. */
	panes: { paths: string[]; active: string | null }[];
	splitDir: 'row' | 'column';
	/** Indeks panel yang terakhir dipakai. */
	fokus: number;
	expanded: string[];
	selected: string | null;
	panelOpen: boolean;
	panelTab: 'project' | 'search';
}

export const SESI_KOSONG: Sesi = {
	tabs: [],
	panes: [],
	splitDir: 'row',
	fokus: 0,
	expanded: [],
	selected: null,
	panelOpen: true,
	panelTab: 'project'
};

export function bacaSesi(): Sesi {
	try {
		const simpan = JSON.parse(localStorage.getItem(KUNCI) ?? '{}') as Partial<Sesi>;
		return { ...SESI_KOSONG, ...simpan };
	} catch {
		return SESI_KOSONG;
	}
}

export function tulisSesi(s: Sesi) {
	try {
		localStorage.setItem(KUNCI, JSON.stringify(s));
	} catch {
		// Penyimpanan penuh atau dimatikan: sesinya hanya tidak diingat, bukan alasan mengeluh.
	}
}

/** Buang apa pun yang sudah tidak punya tempat: jalur di luar folder yang sedang dibuka, dan
 *  panel yang karenanya jadi kosong. Folder bisa ditutup di antara dua kunjungan, dan memulihkan
 *  tab dari folder yang tidak dibuka akan membuka berkas yang tidak boleh terbaca. */
export function saring(s: Sesi, akar: string[]): Sesi {
	const diRoot = (p: string) => akar.some((r) => samePath(p, r) || inside(p, r));
	const tabs = s.tabs.filter((t) => diRoot(t.path));
	const hidup = (p: string) => tabs.some((t) => samePath(t.path, p));
	const panes = s.panes
		.map((p) => {
			const paths = p.paths.filter(hidup);
			return { paths, active: p.active && paths.includes(p.active) ? p.active : (paths[0] ?? null) };
		})
		.filter((p) => p.paths.length > 0);
	return {
		...s,
		tabs,
		panes,
		fokus: Math.min(Math.max(s.fokus, 0), Math.max(panes.length - 1, 0)),
		expanded: s.expanded.filter(diRoot),
		selected: s.selected && diRoot(s.selected) ? s.selected : null
	};
}
