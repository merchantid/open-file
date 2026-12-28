// Tiga penyesuaian yang membedakan "editor dokumen" dari "editor berkas markdown".
//
// Edra disetel untuk v-auto, yang menyimpan markdown ke basis data: kalau hasil tulisnya
// sedikit berbeda dari yang dibaca, tidak ada yang melihat. Di sini berkasnya ada di disk,
// dipakai git, dan dibuka orang lain dengan editor lain — jadi satu kali simpan tidak boleh
// mengubah apa pun selain yang memang diketik.
//
// Semuanya dikirim sebagai override lewat daftar ekstensi `initEditor`: nama yang sama
// menggantikan bawaannya, jadi tidak ada satu baris pun di dalam `components/edra` yang
// perlu disunting dan berkas di sana tetap bisa dibandingkan dengan sumbernya.
import { Extension } from '@tiptap/core';
import type { Node as PmNode } from '@tiptap/pm/model';
import { Markdown } from 'tiptap-markdown';

/** Bentuk `MarkdownSerializerState` sejauh yang dipakai di sini. */
interface SerializerState {
	write: (content: string) => void;
	closeBlock: (node: PmNode) => void;
}

/** Penulis markdown, dengan dua setelan Edra yang dibalik.
 *
 *  `breaks: false` — ini yang paling penting. Dengan `true`, tiap baris di dalam satu paragraf
 *  jadi hard break, dan `tiptap-markdown` menulis hard break sebagai `\` di ujung baris. Satu
 *  kali simpan pada berkas yang paragrafnya dibungkus manual akan menebar garis miring
 *  terbalik di sepanjang berkas. Harganya: paragraf yang dibungkus manual keluar sebagai satu
 *  baris panjang begitu paragraf itu diubah.
 *
 *  `linkify: false` — URL telanjang di dalam teks tidak diam-diam dijadikan tautan. Di dokumen
 *  itu ramah; di berkas berarti `https://contoh.id` berubah bentuk tanpa diminta. */
export const MarkdownBerkas = Markdown.configure({
	html: true,
	tightLists: true,
	tightListClass: 'tight',
	bulletListMarker: '-',
	linkify: false,
	breaks: false,
	transformPastedText: true,
	transformCopiedText: false
});

/** Penanda "daftar rapat" untuk daftar tugas.
 *
 *  `tiptap-markdown` memasangnya lewat atribut global, tapi hanya untuk `bulletList` dan
 *  `orderedList`. Tanpa penanda itu, setiap `- [ ]` ditulis berjarak satu baris kosong dari
 *  tetangganya — berkas yang cuma dibuka lalu disimpan terlihat berubah di seluruh daftar
 *  tugasnya. Tebakannya sama dengan yang dipakai `tiptap-markdown`: daftar yang hasil
 *  uraiannya tidak memuat `<p>` adalah daftar rapat. */
export const TaskListRapat = Extension.create({
	name: 'taskListRapat',
	addGlobalAttributes() {
		return [
			{
				types: ['taskList'],
				attributes: {
					tight: {
						default: true,
						parseHTML: (el) => el.getAttribute('data-tight') === 'true' || !el.querySelector('p'),
						renderHTML: (attrs) => ({ 'data-tight': attrs.tight ? 'true' : null })
					}
				}
			}
		];
	}
});

/** Gambar sebagai blok, ditulis sebagai blok.
 *
 *  Penulis markdown bawaan prosemirror-markdown memperlakukan gambar sebagai isi baris, jadi
 *  ia menulis `![a](b)` tanpa menutup bloknya. Untuk node gambar milik Edra — yang memang node
 *  blok, lengkap dengan gagang ubah-ukuran — hasilnya apa pun yang mengikutinya menempel:
 *  `![a](b)---`. Yang kurang hanya penutup bloknya. */
export function gambarBlok<T extends { extend: (config: object) => T }>(image: T): T {
	return image.extend({
		addStorage(this: { parent?: () => Record<string, unknown> }) {
			return {
				...this.parent?.(),
				markdown: {
					serialize(state: SerializerState, node: PmNode) {
						const alt = String(node.attrs.alt ?? '').replace(/([[\]])/g, '\\$1');
						const judul = node.attrs.title ? ` "${String(node.attrs.title).replace(/"/g, '\\"')}"` : '';
						state.write(`![${alt}](${String(node.attrs.src ?? '')}${judul})`);
						state.closeBlock(node);
					},
					parse: {}
				}
			};
		}
	});
}
