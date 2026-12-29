import { describe, expect, it } from 'vitest';
import { catat, type Jejak } from './riwayat';

const f = (path: string): Jejak => ({ path, isDir: false });

describe('catat', () => {
	it('membuang yang di depan posisi sekarang', () => {
		const awal = { riwayat: [f('/a'), f('/b'), f('/c')], at: 0 };
		const { riwayat, at } = catat(awal.riwayat, awal.at, f('/d'));
		expect(riwayat.map((j) => j.path)).toEqual(['/a', '/d']);
		expect(at).toBe(1);
	});

	it('tidak mencatat tempat yang sama dua kali berturut-turut', () => {
		const awal = [f('/a'), f('/b')];
		expect(catat(awal, 1, f('/b'))).toEqual({ riwayat: awal, at: 1 });
	});

	it('menjaga panjangnya, posisi ikut bergeser', () => {
		const panjang = Array.from({ length: 3 }, (_, i) => f(`/${i}`));
		const { riwayat, at } = catat(panjang, 2, f('/baru'), 3);
		expect(riwayat.map((j) => j.path)).toEqual(['/1', '/2', '/baru']);
		expect(at).toBe(2);
	});
});
