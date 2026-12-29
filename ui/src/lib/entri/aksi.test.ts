import { describe, expect, it } from 'vitest';
import { bisaTempel, targetDir } from './aksi';

describe('targetDir', () => {
	it('folder jadi tujuannya sendiri, berkas menunjuk induknya', () => {
		expect(targetDir({ path: '/a/b', name: 'b', isDir: true })).toBe('/a/b');
		expect(targetDir({ path: '/a/b/c.md', name: 'c.md', isDir: false })).toBe('/a/b');
	});
});

describe('bisaTempel', () => {
	const folder = { path: '/a/b', isDir: true, cut: false };

	it('papan klip kosong tidak bisa ditempel', () => {
		expect(bisaTempel(null, '/a')).toBe(false);
	});

	it('folder tidak bisa ditempel ke dalam dirinya sendiri', () => {
		expect(bisaTempel(folder, '/a/b')).toBe(false);
		expect(bisaTempel(folder, '/a/b/c')).toBe(false);
		expect(bisaTempel(folder, '/a')).toBe(true);
	});

	it('memotong lalu menempel di tempat asalnya tidak ada gunanya', () => {
		expect(bisaTempel({ path: '/a/b/c.md', isDir: false, cut: true }, '/a/b')).toBe(false);
		expect(bisaTempel({ path: '/a/b/c.md', isDir: false, cut: false }, '/a/b')).toBe(true);
	});
});
