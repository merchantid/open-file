// Membandingkan dua nomor versi. Dipakai halaman About untuk memutuskan apakah rilis terakhir
// di GitHub lebih baru daripada yang sedang jalan.
//
// Perbandingan teks biasa salah di tempat yang paling tidak kelihatan: `'0.10.0' > '0.9.0'`
// bernilai false karena `'1' < '9'`. Jadi angkanya dibandingkan sebagai angka, bagian demi
// bagian. Akhiran pra-rilis (`0.2.0-rc1`) dibuang: kalau nomornya sama, rilis itu dianggap
// sama saja — orang yang menjalankan rc sudah tahu apa yang dipakainya.

function bagian(v: string): number[] {
	return v
		.trim()
		.replace(/^v/i, '')
		.split('-')[0]
		.split('.')
		.map((n) => Number.parseInt(n, 10) || 0);
}

/** `baru` benar-benar lebih tinggi daripada `ada`. */
export function lebihBaru(ada: string, baru: string): boolean {
	const a = bagian(ada);
	const b = bagian(baru);
	for (let i = 0; i < Math.max(a.length, b.length); i++) {
		const x = a[i] ?? 0;
		const y = b[i] ?? 0;
		if (x !== y) return y > x;
	}
	return false;
}

/** `https://github.com/orang/repo` -> `orang/repo`, untuk alamat API GitHub. */
export function slugRepo(url: string): string {
	return url.replace(/^https?:\/\/[^/]+\//i, '').replace(/\.git$/i, '').replace(/\/+$/, '');
}
