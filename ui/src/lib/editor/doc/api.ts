// Versi open-file dari `agent/doc/api.ts` milik v-auto-frontend.
//
// Di sana dokumen hidup di belakang REST API dengan nomor versi dan riwayat; di sini yang ada
// hanyalah berkas di disk. Jadi yang tersisa dari berkas aslinya adalah `downloadText` — yang
// memang tidak menyentuh jaringan sama sekali — plus dua hal yang menggantikan API-nya:
// penerjemah path gambar, dan nama berkas untuk diunduh.
import { dirname, join } from '$lib/paths';

/** Folder berkas yang sedang dibuka, dipakai menerjemahkan path gambar relatif.
 *
 *  Satu nilai untuk seluruh modul, bukan satu per editor: `EditorArea` hanya memasang satu
 *  dokumen pada satu waktu, dan node view gambar tidak punya jalan lain untuk tahu berkas mana
 *  yang sedang terbuka. */
let dirDokumen = '';

export function setDirDokumen(path: string) {
	dirDokumen = dirname(path);
}

/** `src` di berkas markdown jadi URL yang bisa dibuka browser.
 *
 *  `![](gambar/a.png)` menunjuk ke folder berkasnya, bukan ke server UI, jadi path relatif
 *  dilewatkan `/api/raw` — di sana server memeriksa apakah ia masih di dalam folder yang
 *  memang Anda buka sebelum mengirim isinya. */
export function urlGambar(src: string | null | undefined): string {
	if (!src) return '';
	if (/^(https?:|data:|blob:|\/\/|\/api\/raw)/i.test(src)) return src;
	let rel = src;
	try {
		rel = decodeURI(src);
	} catch {
		// Bukan URL yang sah; pakai apa adanya, biar server yang menolak.
	}
	const mutlak = /^([a-zA-Z]:[\\/]|[\\/])/.test(rel) || !dirDokumen ? rel : join(dirDokumen, rel);
	return `/api/raw?path=${encodeURIComponent(mutlak)}`;
}

export function downloadText(text: string, name: string, type = 'text/markdown') {
	const url = URL.createObjectURL(new Blob([text], { type }));
	const a = Object.assign(document.createElement('a'), { href: url, download: name });
	a.click();
	setTimeout(() => URL.revokeObjectURL(url), 1000);
}
