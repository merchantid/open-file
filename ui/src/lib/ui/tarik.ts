// Menarik tepi untuk mengubah lebar — dipakai gagang panel kiri dan gagang kolom folder.
// Keduanya pertanyaan yang sama: mulai dari lebar berapa, sejauh mana pointer bergerak, dan
// berapa batasnya.

export interface Tarik {
	/** Lebar saat tombol ditekan. */
	dari: number;
	min: number;
	max: number;
	/** `-1` kalau menarik ke kiri yang melebarkan (tepi kiri panel kanan). */
	arah?: 1 | -1;
	/** Dipanggil tiap gerakan. */
	set: (px: number) => void;
	/** Dipanggil sekali saat lepas — tempat mencatat ke localStorage, bukan tiap piksel. */
	simpan?: (px: number) => void;
}

export function lebarBaru(t: Tarik, geser: number): number {
	return Math.min(t.max, Math.max(t.min, t.dari + geser * (t.arah ?? 1)));
}

/** Pasang di `onpointerdown` sebuah gagang. Pendengarnya di window, supaya pointer yang
 *  melesat keluar dari gagang selebar beberapa piksel tidak membatalkan tarikan. */
export function tarik(e: PointerEvent, t: Tarik) {
	e.preventDefault();
	const x0 = e.clientX;
	let akhir = t.dari;
	const gerak = (ev: PointerEvent) => {
		akhir = lebarBaru(t, ev.clientX - x0);
		t.set(akhir);
	};
	const lepas = () => {
		t.simpan?.(akhir);
		window.removeEventListener('pointermove', gerak);
		window.removeEventListener('pointerup', lepas);
	};
	window.addEventListener('pointermove', gerak);
	window.addEventListener('pointerup', lepas);
}
