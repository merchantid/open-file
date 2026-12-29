// Daftar halaman Settings, dipakai pohon di sisi kiri dan remah-remah di kepala halaman.
//
// Bentuknya meniru PageSpec di OpenIDEA: tiap halaman punya judul, kata kunci untuk pencarian,
// dan — khusus di sini — daftar kunci pengaturan yang dimilikinya. Dari daftar kunci itulah
// dialognya tahu halaman mana yang isinya belum disimpan dan apa yang harus dikembalikan
// tombol Reset.

import type { Settings } from '$lib/rpc';

export type KunciSetting = keyof Settings;

export interface Halaman {
	id: string;
	judul: string;
	/** Kunci pengaturan yang diatur halaman ini. Halaman grup tidak punya. */
	kunci?: KunciSetting[];
	/** Label opsi dan sinonimnya, supaya pencarian menemukan halamannya. */
	kata?: string[];
	/** Kalimat pembuka halaman grup. */
	ringkas?: string;
	anak?: Halaman[];
}

export const HALAMAN: Halaman[] = [
	{
		id: 'appearance-behavior',
		judul: 'Appearance & Behavior',
		ringkas: 'Tema, ukuran huruf antarmuka, dan hal-hal lain yang mengatur tampilan jendela.',
		anak: [
			{
				id: 'appearance',
				judul: 'Appearance',
				kunci: ['theme', 'fontSize', 'reduceMotion'],
				kata: ['Theme', 'UI font size', 'Reduce motion', 'dark', 'light', 'gelap', 'terang', 'animasi']
			}
		]
	},
	{
		id: 'editor',
		judul: 'Editor',
		ringkas: 'Pengaturan editor teks dan editor markdown.',
		anak: [
			{
				id: 'editor-general',
				judul: 'General',
				kunci: ['editorFontSize', 'wordWrap', 'lineNumbers'],
				kata: ['Editor font size', 'Word wrap', 'Line numbers', 'nomor baris', 'bungkus baris']
			},
			{
				id: 'editor-markdown',
				judul: 'Markdown',
				kunci: ['markdownMode'],
				kata: ['Markdown opens as', 'Code', 'Builder', 'WYSIWYG', 'dokumen']
			}
		]
	},
	{
		id: 'files',
		judul: 'Files',
		kunci: ['showHidden'],
		kata: ['Show hidden files', 'berkas tersembunyi', 'dotfile', 'gitignore']
	},
	{
		id: 'about',
		judul: 'About',
		kata: ['About', 'Version', 'versi', 'Check for updates', 'Cek pembaruan', 'rilis', 'release', 'lisensi', 'license']
	}
];

/** Semua halaman, induk lebih dulu, seperti urutan tampilnya di pohon. */
export function ratakan(daftar: Halaman[]): Halaman[] {
	const hasil: Halaman[] = [];
	for (const h of daftar) {
		hasil.push(h);
		if (h.anak) hasil.push(...ratakan(h.anak));
	}
	return hasil;
}

export function cariHalaman(id: string): Halaman | undefined {
	return ratakan(HALAMAN).find((h) => h.id === id);
}

/** Jalur dari akar sampai halaman `id`, untuk remah-remah di kepala halaman. */
export function jalur(id: string, daftar: Halaman[] = HALAMAN): Halaman[] {
	for (const h of daftar) {
		if (h.id === id) return [h];
		if (h.anak) {
			const bawah = jalur(id, h.anak);
			if (bawah.length) return [h, ...bawah];
		}
	}
	return [];
}

/** Apakah halamannya sendiri yang cocok, bukan cuma induk dari yang cocok. */
export function cocokHalaman(h: Halaman, cari: string): boolean {
	const q = cari.trim().toLowerCase();
	if (!q) return false;
	const teks = [h.judul, ...(h.kata ?? [])].join(' ').toLowerCase();
	return teks.includes(q);
}

/**
 * Pohon yang sudah disaring: halaman induk ikut tampil kalau salah satu anaknya cocok, dan
 * kalau induknya sendiri yang cocok semua anaknya ikut terbawa — persis filterPageTree di sana.
 */
export function saring(daftar: Halaman[], cari: string): Halaman[] {
	const q = cari.trim().toLowerCase();
	if (!q) return daftar;
	const hasil: Halaman[] = [];
	for (const h of daftar) {
		if (cocokHalaman(h, q)) {
			hasil.push(h);
			continue;
		}
		const anak = h.anak ? saring(h.anak, q) : [];
		if (anak.length) hasil.push({ ...h, anak });
	}
	return hasil;
}

export interface Potongan {
	teks: string;
	cocok: boolean;
}

/** Memecah label jadi bagian yang cocok dan tidak, supaya yang cocok bisa disorot. */
export function potong(label: string, cari: string): Potongan[] {
	const q = cari.trim().toLowerCase();
	if (!q) return [{ teks: label, cocok: false }];
	const rendah = label.toLowerCase();
	const hasil: Potongan[] = [];
	let i = 0;
	for (;;) {
		const ketemu = rendah.indexOf(q, i);
		if (ketemu < 0) break;
		if (ketemu > i) hasil.push({ teks: label.slice(i, ketemu), cocok: false });
		hasil.push({ teks: label.slice(ketemu, ketemu + q.length), cocok: true });
		i = ketemu + q.length;
	}
	if (hasil.length === 0) return [{ teks: label, cocok: false }];
	if (i < label.length) hasil.push({ teks: label.slice(i), cocok: false });
	return hasil;
}

/** Yang dibagikan lewat context ke Row/Toggle/Mark: teks yang sedang dicari. */
export interface Pencarian {
	readonly q: string;
	cocok(label: string): boolean;
}

export const KUNCI_CARI = Symbol('settings-cari');
