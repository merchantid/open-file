// Riwayat mundur/maju satu jendela: apa saja yang pernah dilihat di sini, berurutan, seperti
// riwayat satu tab browser. Dipisah dari store supaya aturan "yang di depan dibuang" bisa diuji
// tanpa menyalakan seluruh aplikasi.
import { samePath } from './paths';

/** Satu persinggahan. `isDir` dibawa karena membukanya lagi berbeda caranya: folder jadi kolom,
 *  berkas jadi teks — dan jalurnya saja tidak memberitahu yang mana. */
export interface Jejak {
	path: string;
	isDir: boolean;
}

/** Mencatat persinggahan baru. Yang ada di depan posisi sekarang dibuang, persis seperti membuka
 *  tautan setelah menekan tombol mundur di browser. Tempat yang sama berturut-turut tidak dicatat
 *  dua kali — itu pula yang membuat tombol mundur tidak berputar di tempat. */
export function catat(
	riwayat: Jejak[],
	at: number,
	jejak: Jejak,
	maks = 50
): { riwayat: Jejak[]; at: number } {
	const kini = riwayat[at];
	if (kini && samePath(kini.path, jejak.path)) return { riwayat, at };
	const baru = [...riwayat.slice(0, at + 1), jejak].slice(-maks);
	return { riwayat: baru, at: baru.length - 1 };
}
