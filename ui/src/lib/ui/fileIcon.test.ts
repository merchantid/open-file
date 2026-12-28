import { describe, expect, it } from 'vitest';
import { namaIkonBerkas } from './fileIcon';
import { IKON, type NamaIkon } from './iconNames';
import { siapkan } from './icons';

describe('ikon berkas', () => {
	it('memilih dari akhiran, tidak peduli huruf besar-kecil', () => {
		expect(namaIkonBerkas('catatan.md')).toBe('file-md');
		expect(namaIkonBerkas('CATATAN.MD')).toBe('file-md');
		expect(namaIkonBerkas('main.rs')).toBe('file-rust');
		expect(namaIkonBerkas('Toko.svelte')).toBe('file-svelte');
		expect(namaIkonBerkas('gaya.scss')).toBe('file-scss');
		expect(namaIkonBerkas('titik.png')).toBe('file-image');
	});

	it('nama persis menang atas akhiran', () => {
		expect(namaIkonBerkas('package.json')).toBe('file-npm');
		expect(namaIkonBerkas('package-lock.json')).toBe('file-lock');
		expect(namaIkonBerkas('Cargo.toml')).toBe('file-cargo');
		expect(namaIkonBerkas('Cargo.lock')).toBe('file-cargo-lock');
		expect(namaIkonBerkas('pnpm-lock.yaml')).toBe('file-lock');
	});

	it('berkas berawalan titik dibaca sebagai nama, bukan akhiran', () => {
		expect(namaIkonBerkas('.gitignore')).toBe('file-ignored');
		expect(namaIkonBerkas('.editorconfig')).toBe('file-config');
		expect(namaIkonBerkas('.env')).toBe('file-dotenv');
		expect(namaIkonBerkas('.env.local')).toBe('file-dotenv');
	});

	it('tanpa akhiran dianggap teks, seperti OpenIDEA', () => {
		expect(namaIkonBerkas('LICENSE')).toBe('file-license');
		expect(namaIkonBerkas('NOTICE')).toBe('file-text');
		expect(namaIkonBerkas('README')).toBe('file-readme');
		expect(namaIkonBerkas('Makefile')).toBe('file-makefile');
		expect(namaIkonBerkas('catatan')).toBe('file-text');
	});

	it('pola nama dan akhiran dua bagian', () => {
		expect(namaIkonBerkas('vite.config.ts')).toBe('file-config');
		expect(namaIkonBerkas('tsconfig.json')).toBe('file-config');
		expect(namaIkonBerkas('build.gradle.kts')).toBe('file-gradle-kts');
		expect(namaIkonBerkas('docker-compose.yml')).toBe('file-docker');
		expect(namaIkonBerkas('nginx.conf.j2')).toBe('file-config');
		expect(namaIkonBerkas('toko_test.go')).toBe('file-go-test');
	});

	it('yang tidak dikenal jatuh ke ikon tak dikenal', () => {
		expect(namaIkonBerkas('main.go')).toBe('file-go');
		expect(namaIkonBerkas('kontrak.sol')).toBe('file-code');
		expect(namaIkonBerkas('data.xyz')).toBe('file-unknown');
	});
});

describe('berkas ikon', () => {
	it('setiap nama punya SVG-nya', () => {
		const hilang = (Object.keys(IKON) as NamaIkon[]).filter((n) => !siapkan(n, false)?.html);
		expect(hilang).toEqual([]);
	});

	it('ikon satu warna ikut currentColor, ikon berwarna membawa dua varian', () => {
		const cari = siapkan('search', false)!;
		expect(cari.mono).toBe(true);
		expect(cari.html).toContain('currentColor');
		expect(cari.html).not.toMatch(/#6c707e/i);

		const folder = siapkan('folder', false)!;
		expect(folder.mono).toBe(false);
		expect(folder.html).toContain('ikon-terang');
		expect(folder.html).toContain('ikon-gelap');
	});

	it('ukuran besar memakai varian 20x20 kalau ada', () => {
		expect(siapkan('settings', true)!.viewBox).toBe('0 0 20 20');
		expect(siapkan('settings', false)!.viewBox).toBe('0 0 16 16');
		expect(siapkan('menu', true)!.viewBox).toBe('0 0 16 16');
	});
});
