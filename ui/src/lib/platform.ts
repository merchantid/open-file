// Yang berbeda antara Windows dan macOS, dikumpulkan di satu tempat supaya tidak ada
// `navigator.userAgent` yang berserak di komponen.
//
// Tulisan pintasan di layar: tombolnya sendiri sudah lintas platform sejak awal —
// `routes/+page.svelte` membaca `e.ctrlKey || e.metaKey`, jadi ⌘ memang sudah berfungsi di Mac;
// yang diterjemahkan di sini cuma labelnya.
//
// Pintasan ditulis dalam satu bentuk saja di seluruh UI (`Ctrl+Shift+F`), lalu dibaca lewat
// `shortcut()`. Dua bentuk yang ditulis tangan berdampingan selalu berakhir tidak cocok.

import { browser } from '$app/environment';

/** Sengaja tidak memakai `isMac` punya `components/edra/`: folder itu pustaka yang disalin
 *  masuk, dan mengimpor darinya membuat shell ikut terbawa kalau ia disegarkan dari hulu. */
export const isMac =
	browser &&
	(navigator.userAgent.includes('Macintosh') || navigator.userAgent.includes('Mac OS X'));

const LAMBANG: Record<string, string> = { Ctrl: '⌘', Alt: '⌥', Shift: '⇧', Meta: '⌘' };

/** Urutan baku Apple untuk tombol pengubah; tombolnya sendiri selalu paling kanan. */
const URUTAN = ['⌃', '⌥', '⇧', '⌘'];

/** `Ctrl+Shift+F` -> `⇧⌘F`. Bentuk mac tanpa `+`, pengubahnya diurutkan, dan `Ctrl` jadi ⌘
 *  karena di app ini Ctrl memang tombol pengubah utamanya, bukan Control yang sebenarnya. */
export function macShortcut(keys: string): string {
	const bagian = keys.split('+');
	const tombol = bagian.pop() ?? '';
	const ubah = bagian
		.map((b) => LAMBANG[b] ?? b)
		.sort((a, b) => URUTAN.indexOf(a) - URUTAN.indexOf(b));
	return ubah.join('') + tombol;
}

export function shortcut(keys: string): string {
	return isMac ? macShortcut(keys) : keys;
}

/** Nama tempat sampah sistem. Crate `trash` di server memang memakai keduanya; yang salah
 *  cuma tulisannya, dan orang perlu tahu di mana berkasnya bisa dicari lagi. */
export const namaTempatSampah = isMac ? 'Trash' : 'Recycle Bin';
