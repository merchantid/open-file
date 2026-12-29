/**
 * Menyiapkan SVG ikon untuk ditanam langsung di halaman, dengan cara yang sama seperti
 * `openidea/src/ui/icons.tsx`:
 *
 * - Ikon satu warna (hanya abu-abu baku #6C707E terang / #CED0D6 gelap) ditulis ulang ke
 *   `currentColor` dan digambar sekali, jadi ikut warna teks dan `--icon-color`.
 * - Ikon berwarna (jenis berkas, folder, status) memakai paletnya sendiri; varian terang
 *   dan `_dark` ditanam berdua dan CSS memilih yang cocok dengan `data-theme`.
 * - `size >= 18` memakai varian `@20x20` kalau ada (tombol stripe dan bilah judul).
 * - Id di dalam SVG (clip path) diberi awalan unik per ikon yang tampil.
 */
import { IKON, type NamaIkon } from './iconNames';

const MENTAH = import.meta.glob('./icons/**/*.svg', {
	query: '?raw',
	import: 'default',
	eager: true
}) as Record<string, string>;

/** Ikon yang tidak ada di OpenIDEA, digambar dengan kaidah yang sama (kisi 16, garis 1). */
const SISIPAN: Record<string, string> = {
	/** Muat ulang bergaya bilah alamat: satu panah melingkar, bukan dua panah berputar seperti
	 *  `general/refresh` milik expui — di bilah alamat yang dimaksud "baca lagi", bukan "sinkron". */
	'sisipan/reload':
		'<path d="M14 8A6 6 0 1 1 8 2c1.68 0 3.29.67 4.49 1.83L14 5.33M14 2v3.33h-3.33" ' +
		'stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"/>',
	/** Salin: expui tidak menyertakan ikon ini (IDEA memakainya dari menu saja). */
	'sisipan/copy':
		'<path d="M6.5 6.5h6v6h-6z" stroke="currentColor" stroke-linejoin="round"/>' +
		'<path d="M9.5 6.5v-3h-6v6h3" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"/>',
	'sisipan/quote':
		'<path d="M3 3v10M6.5 4.5H13M6.5 8H13M6.5 11.5H11" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"/>'
};

const MONO_TERANG = '#6c707e';
const MONO_GELAP = '#ced0d6';
const WARNA = /#[0-9a-f]{3,8}\b/gi;

export interface IkonSiap {
	viewBox: string;
	/** Isi SVG; id elemen berawalan `__ID__` kalau `adaId`. */
	html: string;
	adaId: boolean;
	mono: boolean;
}

function mentah(jalur: string): string | undefined {
	return MENTAH[`./icons/${jalur.startsWith('openidea/') ? jalur : `expui/${jalur}`}.svg`];
}

function urai(svg: string): { viewBox: string; isi: string } {
	const buka = svg.indexOf('<svg');
	const awal = svg.indexOf('>', buka) + 1;
	const akhir = svg.lastIndexOf('</svg>');
	const tag = svg.slice(buka, awal);
	const l = /\bwidth="([\d.]+)"/.exec(tag)?.[1] ?? '16';
	const t = /\bheight="([\d.]+)"/.exec(tag)?.[1] ?? l;
	const viewBox = /\bviewBox="([^"]+)"/.exec(tag)?.[1] ?? `0 0 ${l} ${t}`;
	const isi = svg
		.slice(awal, akhir)
		.replace(/<!--[\s\S]*?-->/g, '')
		.replace(/<(title|metadata)\b[\s\S]*?<\/\1>/g, '')
		.replace(/>\s+</g, '><')
		.replace(/\bid="([^"]+)"/g, 'id="__ID__$1"')
		.replace(/url\(#([^)]+)\)/g, 'url(#__ID__$1)')
		.replace(/href="#([^"]+)"/g, 'href="#__ID__$1"')
		.trim();
	return { viewBox, isi };
}

const warna = (s: string) => new Set((s.match(WARNA) ?? []).map((c) => c.toLowerCase()));
const hanya = (set: Set<string>, c: string) => set.size > 0 && [...set].every((x) => x === c);

const siap = new Map<string, IkonSiap | null>();

/** Ikon siap tanam untuk satu nama, atau null kalau berkasnya tidak ada. */
export function siapkan(nama: NamaIkon, besar: boolean): IkonSiap | null {
	const jalur = IKON[nama];
	const kunci = `${jalur}|${besar ? 20 : 16}`;
	let hasil = siap.get(kunci);
	if (hasil !== undefined) return hasil;

	hasil = null;
	const sisipan = SISIPAN[jalur];
	if (sisipan) {
		hasil = { viewBox: '0 0 16 16', html: sisipan, adaId: false, mono: true };
	} else {
		const dasar = besar && mentah(`${jalur}@20x20`) ? `${jalur}@20x20` : jalur;
		const sumberTerang = mentah(dasar);
		if (sumberTerang) {
			const terang = urai(sumberTerang);
			const sumberGelap = mentah(`${dasar}_dark`);
			const gelap = sumberGelap ? urai(sumberGelap) : undefined;
			let html: string;
			let mono = false;
			if (hanya(warna(terang.isi), MONO_TERANG) && (!gelap || hanya(warna(gelap.isi), MONO_GELAP))) {
				html = terang.isi.replace(WARNA, 'currentColor');
				mono = true;
			} else if (!gelap) {
				html = terang.isi;
			} else {
				html =
					`<g class="ikon-terang">${terang.isi.replace(/__ID__/g, '__ID__l')}</g>` +
					`<g class="ikon-gelap">${gelap.isi.replace(/__ID__/g, '__ID__d')}</g>`;
			}
			hasil = { viewBox: terang.viewBox, html, adaId: html.includes('__ID__'), mono };
		}
	}
	siap.set(kunci, hasil);
	return hasil;
}
