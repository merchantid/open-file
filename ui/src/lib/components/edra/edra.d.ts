// Tambahan tipe untuk kode Edra yang disalin apa adanya dari v-auto-frontend.
//
// Di sana Tiptap masih 3.0.2-beta, yang `Storage`-nya berupa indeks bebas. Sejak 3.3x tipe itu
// diperketat: ekstensi harus mendaftarkan laci penyimpanannya. Daripada menyunting berkas
// salinan di belasan tempat — dan membuatnya sulit dibandingkan lagi dengan sumbernya —
// lacinya dideklarasikan di sini.
import '@tiptap/core';

declare module '@tiptap/core' {
	interface Storage {
		/** `extensions/FindAndReplace.ts` */
		searchAndReplace: {
			searchTerm: string;
			replaceTerm: string;
			results: { from: number; to: number }[];
			lastSearchTerm: string;
			caseSensitive: boolean;
			lastCaseSensitive: boolean;
			resultIndex: number;
			lastResultIndex: number;
			[key: string]: unknown;
		};
		/** `extensions/slash-command/slashcommand.ts` */
		slashCommand: {
			rect: { width: number; height: number; left: number; top: number; right: number; bottom: number };
		};
		/** `tiptap-markdown`, yang tidak membawa tipe untuk laci ini. */
		markdown: {
			getMarkdown: () => string;
			options: Record<string, unknown>;
			[key: string]: unknown;
		};
	}
}

// `__serializeForClipboard` tidak pernah ada di tipe publik ProseMirror — ia memang fungsi
// internal, dan `extensions/drag-handle/ClipboardSerializer.ts` memakainya dengan sadar
// (lengkap dengan jalur cadangan kalau namanya hilang). Dideklarasikan supaya pemakaian yang
// sudah berpagar itu tidak menggagalkan pemeriksaan tipe seluruh proyek.
declare module '@tiptap/pm/view' {
	export function __serializeForClipboard(
		view: import('@tiptap/pm/view').EditorView,
		slice: import('@tiptap/pm/model').Slice
	): { dom: HTMLElement; text: string };
}
