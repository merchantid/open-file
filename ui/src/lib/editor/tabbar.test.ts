import { describe, expect, it } from 'vitest';
import { diLuar, susunUlang } from './tabbar';

describe('diLuar', () => {
	const kotak = [
		{ kiri: 0, lebar: 100 },
		{ kiri: 100, lebar: 100 },
		{ kiri: 200, lebar: 100 }
	];

	it('semua muat: tidak ada yang tersembunyi', () => {
		expect(diLuar(kotak, 0, 300)).toEqual([]);
	});

	it('yang melewati tepi kanan ikut terhitung', () => {
		expect(diLuar(kotak, 0, 250)).toEqual([2]);
	});

	it('yang tergulir ke kiri juga tersembunyi', () => {
		expect(diLuar(kotak, 100, 200)).toEqual([0]);
	});
});

describe('susunUlang', () => {
	const paths = ['a', 'b', 'c'];

	it('menggeser ke kiri', () => {
		expect(susunUlang(paths, 'c', 'b')).toEqual(['a', 'c', 'b']);
	});

	it('menggeser ke kanan', () => {
		expect(susunUlang(paths, 'a', 'c')).toEqual(['b', 'a', 'c']);
	});

	it('dijatuhkan di ujung', () => {
		expect(susunUlang(paths, 'a', null)).toEqual(['b', 'c', 'a']);
	});

	it('tab dari panel lain ikut masuk', () => {
		expect(susunUlang(paths, 'd', 'b')).toEqual(['a', 'd', 'b', 'c']);
	});

	it('dijatuhkan di tempatnya sendiri tidak mengubah apa-apa', () => {
		expect(susunUlang(paths, 'b', 'c')).toEqual(paths);
	});
});
