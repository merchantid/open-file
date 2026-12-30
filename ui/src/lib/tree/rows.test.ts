import { describe, expect, it } from 'vitest';
import { buildRows, move, type Row } from './rows';
import type { DirEntry, Root } from '$lib/rpc';

const root = (id: string, path: string, name: string): Root => ({
	id, path, name, collapsed: false, pinned: false, order: 0
});
const entry = (path: string, name: string, isDir = false): DirEntry => ({
	path, name, isDir, size: 0, mtimeMs: 0, hidden: false, symlink: false
});

describe('baris pohon', () => {
	it('root tertutup tidak memunculkan anak', () => {
		const rows = buildRows(
			[root('a', 'C:\\p', 'p')],
			{ 'C:\\p': [entry('C:\\p\\a.md', 'a.md')] },
			{}
		);
		expect(rows.map((r) => r.name)).toEqual(['p']);
	});

	it('folder terbuka bersarang menambah kedalaman', () => {
		const rows = buildRows(
			[root('a', 'C:\\p', 'p')],
			{
				'C:\\p': [entry('C:\\p\\src', 'src', true), entry('C:\\p\\a.md', 'a.md')],
				'C:\\p\\src': [entry('C:\\p\\src\\b.md', 'b.md')]
			},
			{ 'C:\\p': true, 'C:\\p\\src': true }
		);
		expect(rows.map((r) => [r.name, r.depth])).toEqual([
			['p', 0],
			['src', 1],
			['b.md', 2],
			['a.md', 1]
		]);
	});

	it('dua root berdampingan', () => {
		const rows = buildRows([root('a', 'C:\\x', 'x'), root('b', 'C:\\y', 'y')], {}, {});
		expect(rows.map((r) => r.name)).toEqual(['x', 'y']);
		expect(rows.every((r) => r.kind === 'root')).toBe(true);
	});

	it('folder yang dibuka sebagai root sekaligus terlihat di dalam root lain punya kunci beda', () => {
		// Kunci yang sama dua kali membuat Svelte melempar each_key_duplicate dan panelnya kosong.
		const rows = buildRows(
			[root('a', 'C:\\p', 'p'), root('b', 'C:\\p\\src', 'src')],
			{ 'C:\\p': [entry('C:\\p\\src', 'src', true)] },
			{ 'C:\\p': true }
		);
		expect(rows.map((r) => r.path)).toEqual(['C:\\p', 'C:\\p\\src', 'C:\\p\\src']);
		expect(new Set(rows.map((r) => r.key)).size).toBe(rows.length);
	});

	it('folder yang terbuka tapi isinya belum terbaca tidak menambah baris', () => {
		const rows = buildRows([root('a', 'C:\\p', 'p')], {}, { 'C:\\p': true });
		expect(rows).toHaveLength(1);
	});
});

describe('tombol panah', () => {
	const rows: Row[] = [
		{ kind: 'root', path: 'C:\\p', key: 'a:p', name: 'p', isDir: true, depth: 0, open: true },
		{ kind: 'entry', path: 'C:\\p\\src', key: 'a:src', name: 'src', isDir: true, depth: 1, open: true },
		{ kind: 'entry', path: 'C:\\p\\src\\b.md', key: 'a:b', name: 'b.md', isDir: false, depth: 2, open: false },
		{ kind: 'entry', path: 'C:\\p\\a.md', key: 'a:a', name: 'a.md', isDir: false, depth: 1, open: false }
	];

	it('naik turun berhenti di ujung', () => {
		expect(move(rows, 0, 'ArrowUp')).toBe(0);
		expect(move(rows, 3, 'ArrowDown')).toBe(3);
		expect(move(rows, 1, 'ArrowDown')).toBe(2);
	});

	it('Home dan End', () => {
		expect(move(rows, 2, 'Home')).toBe(0);
		expect(move(rows, 0, 'End')).toBe(3);
	});

	it('panah kiri melompat ke folder induk', () => {
		expect(move(rows, 2, 'ArrowLeft')).toBe(1);
		expect(move(rows, 3, 'ArrowLeft')).toBe(0);
	});

	it('panah kiri pada folder terbuka diserahkan ke pemanggil untuk ditutup', () => {
		expect(move(rows, 1, 'ArrowLeft')).toBe(null);
	});

	it('daftar kosong tidak bergerak ke mana-mana', () => {
		expect(move([], 0, 'ArrowDown')).toBe(null);
	});
});
