// Dua hal yang harus dijaga saat markdown dibawa ke editor builder dan kembali lagi.
//
// Pertama frontmatter. Berkas catatan sering dibuka dengan blok YAML di antara dua `---`.
// Tiptap tidak mengenalnya: yang dilihatnya adalah garis horizontal, lalu beberapa baris teks
// biasa, lalu garis lagi. Disimpan kembali, blok itu sudah bukan frontmatter — dan generator
// situs yang membacanya kehilangan judul, tanggal, serta tag berkas itu. Jadi blok itu
// dipotong sebelum diurai dan ditempel lagi apa adanya saat ditulis.
//
// Kedua baris akhir. `getMarkdown()` memberi teks tanpa baris baru di ujung; sebagian besar
// berkas di disk punya satu. Selisih sekecil itu membuat setiap berkas yang dibuka di builder
// langsung terlihat "berubah" padahal belum disentuh.

export interface Terpisah {
	/** Blok frontmatter apa adanya, lengkap dengan `---` dan baris barunya. Kosong kalau tidak ada. */
	front: string;
	/** Sisa berkasnya, yang boleh diurai jadi dokumen. */
	body: string;
}

/** Potong blok frontmatter di awal berkas, kalau ada.
 *
 *  Hanya blok yang benar-benar dimulai di baris pertama yang dihitung — `---` di tengah berkas
 *  adalah garis horizontal, dan memperlakukannya sebagai frontmatter akan memakan isi tulisan. */
export function splitFrontmatter(text: string): Terpisah {
	const lines = text.split('\n');
	if (lines[0]?.trimEnd() !== '---') return { front: '', body: text };
	for (let i = 1; i < lines.length; i++) {
		const l = lines[i].trimEnd();
		if (l === '---' || l === '...') {
			// Baris kosong sesudah penutupnya ikut dipotong. Tiptap membuang baris kosong di
			// awal dokumen, jadi kalau tidak diamankan di sini, berkas yang rapi berubah jadi
			// `---` yang menempel ke judulnya begitu disimpan sekali.
			let akhir = i + 1;
			while (akhir < lines.length && lines[akhir].trim() === '') akhir++;
			const front = lines.slice(0, akhir).join('\n');
			// Baris barunya ikut ke `front` supaya penggabungan nanti cukup tempel-menempel.
			return { front: front + '\n', body: lines.slice(akhir).join('\n') };
		}
	}
	// Tanda buka tanpa tanda tutup: itu bukan frontmatter, biarkan diurai sebagai garis.
	return { front: '', body: text };
}

/** Satukan lagi, dan kembalikan baris akhir seperti sedia kala.
 *
 *  `asli` dipakai untuk satu hal saja: menentukan apakah berkasnya memang berakhir dengan baris
 *  baru. Kalau ya, hasilnya juga — jadi menyimpan berkas yang tidak diubah apa-apa tidak
 *  menambah atau menghapus satu bita pun di ujungnya. */
export function joinFrontmatter(front: string, body: string, asli: string): string {
	let out = front + body;
	const berakhirBaris = asli.endsWith('\n');
	if (berakhirBaris && !out.endsWith('\n')) out += '\n';
	else if (!berakhirBaris && out.endsWith('\n')) out = out.replace(/\n+$/, '');
	return out;
}

/** Berkas yang pantas dibuka di mode builder. Mode itu mengurai isinya sebagai markdown, jadi
 *  menawarkannya untuk `.rs` atau `.json` hanya akan merusak berkas. */
export function isMarkdown(name: string): boolean {
	return /\.(md|markdown|mdx)$/i.test(name);
}
