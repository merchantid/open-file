import { describe, expect, it } from 'vitest';
import { lebihBaru, slugRepo } from './version';

describe('lebihBaru', () => {
	it('membandingkan angka, bukan teks', () => {
		// Jebakan yang membuat tombol "Cek pembaruan" diam-diam berhenti bekerja.
		expect(lebihBaru('0.9.0', '0.10.0')).toBe(true);
		expect(lebihBaru('0.10.0', '0.9.0')).toBe(false);
	});

	it('menerima awalan v dan bagian yang hilang', () => {
		expect(lebihBaru('0.1.1', 'v0.1.2')).toBe(true);
		expect(lebihBaru('0.1', '0.1.0')).toBe(false);
		expect(lebihBaru('1', '1.0.1')).toBe(true);
	});

	it('versi yang sama bukan pembaruan', () => {
		expect(lebihBaru('0.1.1', '0.1.1')).toBe(false);
		expect(lebihBaru('0.1.1', '0.1.1-rc1')).toBe(false);
	});
});

describe('slugRepo', () => {
	it('mengambil pemilik dan nama dari URL repo', () => {
		expect(slugRepo('https://github.com/merchantid/open-file')).toBe('merchantid/open-file');
		expect(slugRepo('https://github.com/merchantid/open-file.git')).toBe('merchantid/open-file');
	});
});
