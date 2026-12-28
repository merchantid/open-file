import { describe, expect, it } from 'vitest';
import { isMarkdown, joinFrontmatter, splitFrontmatter } from './markdown';

describe('splitFrontmatter', () => {
	it('memotong blok YAML di awal berkas', () => {
		const { front, body } = splitFrontmatter('---\ntitle: Satu\n---\n\n# Judul\n');
		expect(front, 'baris kosong sesudah penutup ikut dipotong').toBe('---\ntitle: Satu\n---\n\n');
		expect(body).toBe('# Judul\n');
	});

	it('blok kosong tetap terbaca', () => {
		expect(splitFrontmatter('---\n---\nisi').front).toBe('---\n---\n');
	});

	it('`---` di tengah berkas bukan frontmatter', () => {
		const text = '# Judul\n\n---\n\nlanjut';
		expect(splitFrontmatter(text)).toEqual({ front: '', body: text });
	});

	it('tanda buka tanpa penutup dibiarkan apa adanya', () => {
		const text = '---\ntitle: Satu\n\n# Judul';
		expect(splitFrontmatter(text)).toEqual({ front: '', body: text });
	});

	it('berkas tanpa frontmatter tidak disentuh', () => {
		expect(splitFrontmatter('# Judul\n').body).toBe('# Judul\n');
	});
});

describe('joinFrontmatter', () => {
	it('mengembalikan baris akhir kalau aslinya punya', () => {
		expect(joinFrontmatter('', '# Judul', '# Judul\n')).toBe('# Judul\n');
	});

	it('tidak menambah baris akhir kalau aslinya tidak punya', () => {
		expect(joinFrontmatter('', '# Judul\n', '# Judul')).toBe('# Judul');
	});

	it('berkas tanpa perubahan kembali persis seperti semula', () => {
		const asli = '---\na: 1\n---\n\nisi\n';
		const { front, body } = splitFrontmatter(asli);
		// `body` di sini mewakili apa yang keluar dari editor: tanpa baris akhir.
		expect(joinFrontmatter(front, body.trimEnd(), asli)).toBe(asli);
	});
});

describe('isMarkdown', () => {
	it('hanya akhiran markdown', () => {
		expect(isMarkdown('catatan.md')).toBe(true);
		expect(isMarkdown('CATATAN.MARKDOWN')).toBe(true);
		expect(isMarkdown('a.mdx')).toBe(true);
		expect(isMarkdown('main.rs')).toBe(false);
		expect(isMarkdown('README')).toBe(false);
	});
});
