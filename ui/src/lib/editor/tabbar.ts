/** Tab yang tidak muat di bilahnya: tergulir keluar di kiri atau di kanan. Dipisah dari
 *  komponennya supaya bisa diuji tanpa tata letak sungguhan — yang diukur hanya angka. */
export function diLuar(
	kotak: { kiri: number; lebar: number }[],
	scroll: number,
	lebar: number
): number[] {
	// Satu piksel kelonggaran: lebar hasil pengukuran jarang bulat.
	return kotak.flatMap((k, i) =>
		k.kiri < scroll - 1 || k.kiri + k.lebar > scroll + lebar + 1 ? [i] : []
	);
}

/** Jenis data seret-jatuh untuk tab. Hanya seretan dengan jenis ini yang diterima bilah tab —
 *  teks dari luar jendela tidak ikut dianggap tab. */
export const JENIS_TAB = 'application/x-open-file-tab';

/** Urutan jalur sesudah satu tab dijatuhkan tepat sebelum `sebelum`; `null` berarti paling
 *  kanan. Jalur yang belum ada di daftar ikut masuk — itulah pindah antarpanel. */
export function susunUlang(paths: string[], path: string, sebelum: string | null): string[] {
	const lain = paths.filter((p) => p !== path);
	const i = sebelum === null ? lain.length : lain.indexOf(sebelum);
	return i < 0 ? [...lain, path] : [...lain.slice(0, i), path, ...lain.slice(i)];
}
