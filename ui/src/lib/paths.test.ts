import { describe, expect, it } from 'vitest';
import {
	ancestors, basename, dirname, extname, humanSize, inside, join, looksEditable, relative, samePath
} from './paths';

describe('path Windows', () => {
	it('nama dasar dan induk', () => {
		expect(basename(String.raw`C:\a\b\catatan.md`)).toBe('catatan.md');
		expect(dirname(String.raw`C:\a\b\catatan.md`)).toBe(String.raw`C:\a\b`);
		expect(dirname(String.raw`C:\a`)).toBe('C:\\');
	});

	it('juga menerima garis miring maju', () => {
		expect(basename('/home/saya/catatan.md')).toBe('catatan.md');
		expect(dirname('/home/saya/catatan.md')).toBe('/home/saya');
	});

	it('akhiran, dan berkas berawalan titik bukan akhiran', () => {
		expect(extname('a.MD')).toBe('md');
		expect(extname('.gitignore')).toBe('');
		expect(extname('tanpa')).toBe('');
	});

	it('menggabung tanpa mencampur pemisah', () => {
		expect(join(String.raw`C:\a`, 'b.md')).toBe(String.raw`C:\a\b.md`);
		expect(join('C:\\a\\', 'b.md')).toBe(String.raw`C:\a\b.md`);
		expect(join('/a', 'b.md')).toBe('/a/b.md');
	});

	it('di dalam folder, dengan pemisah yang ikut path-nya', () => {
		expect(inside(String.raw`C:\p\situs\a.md`, String.raw`C:\p\situs`)).toBe(true);
		// Pemisahnya `/` di sini; `dir + '\\'` akan menjawab false dan penjaganya tidak menyala.
		expect(inside('/p/situs/a.md', '/p/situs')).toBe(true);
		expect(inside('C:\\a', 'C:\\')).toBe(true);
		// Diri sendiri bukan "di dalam", dan nama yang kebetulan berawalan sama juga bukan.
		expect(inside('/p/situs', '/p/situs')).toBe(false);
		expect(inside('/p/situs-lain/a.md', '/p/situs')).toBe(false);
	});

	it('rantai folder induk sampai root', () => {
		expect(ancestors(String.raw`C:\p\situs\src\lib\a.md`, String.raw`C:\p\situs`)).toEqual([
			String.raw`C:\p\situs`,
			String.raw`C:\p\situs\src`,
			String.raw`C:\p\situs\src\lib`
		]);
	});

	it('berkas tepat di root tidak punya induk di bawahnya', () => {
		expect(ancestors(String.raw`C:\p\situs\a.md`, String.raw`C:\p\situs`)).toEqual([
			String.raw`C:\p\situs`
		]);
	});

	it('path relatif memakai garis miring maju', () => {
		expect(relative(String.raw`C:\p\s\src\a.md`, String.raw`C:\p\s`)).toBe('src/a.md');
		expect(relative(String.raw`C:\P\S\src\a.md`, String.raw`C:\p\s`)).toBe('src/a.md');
	});

	it('membandingkan tanpa peduli huruf besar-kecil', () => {
		expect(samePath(String.raw`C:\A\B`, String.raw`c:\a\b`)).toBe(true);
		expect(samePath(String.raw`C:\A\B`, String.raw`C:\A\C`)).toBe(false);
	});

	it('ukuran yang terbaca orang', () => {
		expect(humanSize(512)).toBe('512 B');
		expect(humanSize(2048)).toBe('2 KB');
		expect(humanSize(1024 * 1024 * 3.4)).toBe('3,4 MB');
	});

	it('menebak berkas yang bisa dibuka', () => {
		expect(looksEditable('catatan.md')).toBe(true);
		expect(looksEditable('main.rs')).toBe(true);
		expect(looksEditable('.gitignore')).toBe(true);
		expect(looksEditable('README')).toBe(true);
		expect(looksEditable('gambar.png')).toBe(false);
		expect(looksEditable('arsip.zip')).toBe(false);
	});
});
