// Yang dipakai bersama oleh dua tempat yang menampilkan rantai kolom: dialog "Open file or
// folder" dan panel folder di area editor. Keduanya membaca jawaban `pathColumns` yang sama,
// jadi bentuk barisnya pun sama.

import type { Column, Suggestion } from '$lib/rpc';

/** Folder dan berkas dalam satu daftar supaya papan tik cuma punya satu kursor. `dir` yang
 *  membedakan apa yang terjadi saat dibuka. */
export type Entri = Suggestion & { dir: boolean };

/** Isi satu kolom sebagai satu daftar: folder dulu, baru berkas — urutan yang sama dengan pohonnya. */
export function entri(k: Column | undefined): Entri[] {
	if (!k) return [];
	return [
		...k.dirs.map((d) => ({ ...d, dir: true })),
		...k.files.map((f) => ({ ...f, dir: false }))
	];
}
