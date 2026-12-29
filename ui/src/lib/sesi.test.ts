import { describe, expect, it } from 'vitest';
import { saring, SESI_KOSONG, type Sesi } from './sesi';

const sesi = (s: Partial<Sesi>): Sesi => ({ ...SESI_KOSONG, ...s });

describe('saring', () => {
	const akar = ['/a'];

	it('membuang tab di luar folder yang dibuka', () => {
		const hasil = saring(
			sesi({ tabs: [{ path: '/a/satu.md' }, { path: '/b/dua.md' }] }),
			akar
		);
		expect(hasil.tabs.map((t) => t.path)).toEqual(['/a/satu.md']);
	});

	it('panel ikut kehilangan jalur tabnya, dan yang jadi kosong dibuang', () => {
		const hasil = saring(
			sesi({
				tabs: [{ path: '/a/satu.md' }],
				panes: [
					{ paths: ['/a/satu.md', '/b/dua.md'], active: '/b/dua.md' },
					{ paths: ['/b/dua.md'], active: '/b/dua.md' }
				],
				fokus: 1
			}),
			akar
		);
		expect(hasil.panes).toEqual([{ paths: ['/a/satu.md'], active: '/a/satu.md' }]);
		expect(hasil.fokus).toBe(0);
	});

	it('folder terbentang dan baris terpilih ikut disaring', () => {
		const hasil = saring(sesi({ expanded: ['/a/src', '/c'], selected: '/c/x.md' }), akar);
		expect(hasil.expanded).toEqual(['/a/src']);
		expect(hasil.selected).toBeNull();
	});

	it('folder yang jadi root itu sendiri tetap tinggal', () => {
		const hasil = saring(sesi({ expanded: ['/a'], tabs: [{ path: '/a', isDir: true }] }), akar);
		expect(hasil.expanded).toEqual(['/a']);
		expect(hasil.tabs).toHaveLength(1);
	});
});
