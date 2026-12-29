// Tampilan editor mengikuti PyCharm 2026.1 "Islands": pulau editor putih (atau gelap), nomor
// baris rata kanan dan redup, garis rambut antara gutter dan teks, baris kursor bertint.
//
// Ini ditulis ulang, bukan disalin dari `openidea/src/editor/core/cm/theme.ts`: yang di sana
// 544 baris dan terikat pada fitur yang tidak ada di sini — rainbow bracket, bilah VCS, panduan
// indentasi, penanda LSP. Warnanya tetap sama karena sumbernya sama: variabel `--syn-*` dan
// `--bg-editor-*` di tokens.css. Jadi editor ini sewarna dengan OpenIDEA tanpa membawa
// perkakasnya.
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { tags as t } from '@lezer/highlight';

const look = EditorView.theme({
	'&': {
		height: '100%',
		backgroundColor: 'var(--bg-editor)',
		color: 'var(--fg-editor, var(--fg))',
		fontSize: 'var(--fs-code)'
	},
	'&.cm-focused': { outline: 'none' },
	'.cm-scroller': {
		fontFamily: 'var(--font-mono)',
		lineHeight: 'var(--lh-code)',
		// Ruang kosong di bawah baris terakhir, supaya baris terakhir tidak menempel ke dasar.
		paddingBottom: 'calc(6 * var(--lh-code))'
	},
	'.cm-content': {
		padding: '8px 0',
		caretColor: 'var(--fg-caret, var(--fg-strong))'
	},

	// Gutter: nomor baris rata kanan dan redup, dengan garis rambut pemisah.
	'.cm-gutters': {
		backgroundColor: 'var(--bg-editor-gutter, var(--bg-editor))',
		color: 'var(--fg-line-number)',
		border: 'none',
		borderRight: '1px solid var(--border)',
		paddingRight: '2px'
	},
	'.cm-lineNumbers .cm-gutterElement': { padding: '0 6px 0 12px', minWidth: '36px' },
	'.cm-activeLineGutter': {
		backgroundColor: 'var(--bg-current-line)',
		color: 'var(--fg-line-number-current)'
	},
	'.cm-activeLine': { backgroundColor: 'var(--bg-current-line)' },
	// Sorotan baris kursor digambar di dalam `.cm-content`, sedangkan seleksi digambar di
	// lapisan di belakangnya — jadi di baris tempat kursor berada, seleksi tertutup rapat dan
	// orang tidak bisa melihat apa yang sedang ia blok. Baris kursor mengalah saat ada seleksi,
	// seperti di IDEA: yang sedang dipilih selalu lebih penting daripada "Anda sedang di sini".
	'&.ada-seleksi .cm-activeLine': { backgroundColor: 'transparent' },

	// Seleksi: `::selection` saja tidak cukup — CodeMirror menggambar lapisannya sendiri.
	'.cm-selectionBackground, &.cm-focused .cm-selectionBackground, ::selection': {
		backgroundColor: 'var(--bg-editor-selection) !important'
	},
	'&:not(.cm-focused) .cm-selectionBackground': {
		backgroundColor: 'var(--bg-editor-selection-inactive) !important'
	},
	'.cm-cursor, .cm-dropCursor': {
		borderLeftColor: 'var(--fg-caret, var(--fg-strong))',
		borderLeftWidth: '2px'
	},

	// Kurung berpasangan, seperti penanda brace di IDEA.
	'.cm-matchingBracket, &.cm-focused .cm-matchingBracket': {
		backgroundColor: 'var(--bg-matched-brace, color-mix(in srgb, var(--accent) 24%, transparent))',
		outline: 'none'
	},
	'.cm-nonmatchingBracket': { color: 'var(--error, #d8504a)' },

	// Cari di berkas (Ctrl+F) memakai warna sorot pencarian yang sama dengan OpenIDEA.
	'.cm-searchMatch': {
		backgroundColor: 'var(--bg-search-match, color-mix(in srgb, var(--warning) 30%, transparent))'
	},
	'.cm-searchMatch.cm-searchMatch-selected': {
		backgroundColor: 'var(--bg-search-match-current, color-mix(in srgb, var(--warning) 48%, transparent))'
	},
	'.cm-panels': {
		backgroundColor: 'var(--bg-elev)',
		color: 'var(--fg)',
		borderColor: 'var(--border)'
	},
	// Panel cari (Ctrl+F) dibuat CodeMirror sebagai DOM biasa, jadi tidak bisa memakai komponen
	// shadcn-svelte yang ada di `$lib/components/ui`. Tampilannya ditiru di sini lewat token
	// shadcn yang sudah dipetakan di `styles/shadcn.css`: tinggi 32px, sudut `--radius`, garis
	// `--input`, cincin fokus `--ring`. Gradien tombol bawaan CodeMirror dimatikan — gradien
	// terang itulah yang membuat teks tombol nyaris hilang di tema gelap.
	'.cm-panel.cm-search': {
		padding: '8px 10px 10px',
		fontSize: 'var(--fs-ui)',
		fontFamily: 'var(--font-ui, inherit)',
		// Tetap aliran baris biasa: pemisah baris Find/Replace di panel ini adalah `<br>`, dan
		// `<br>` tidak membentuk kotak di dalam flex — barisnya akan menyatu kalau dipaksa flex.
		'& input, & button, & label': { margin: '0 6px 6px 0', verticalAlign: 'middle' },
		'& br': { lineHeight: '0' }
	},
	'.cm-panel.cm-search .cm-textfield': {
		height: '32px',
		minWidth: '220px',
		padding: '0 10px',
		font: 'inherit',
		color: 'var(--fg-strong)',
		backgroundColor: 'var(--bg-input)',
		border: '1px solid var(--input)',
		borderRadius: 'var(--radius)',
		outline: 'none',
		transition: 'border-color .12s, box-shadow .12s'
	},
	'.cm-panel.cm-search .cm-textfield:focus': {
		borderColor: 'var(--ring)',
		boxShadow: '0 0 0 3px color-mix(in srgb, var(--ring) 40%, transparent)'
	},
	'.cm-panel.cm-search .cm-button': {
		height: '32px',
		padding: '0 12px',
		font: 'inherit',
		fontWeight: '500',
		color: 'var(--fg-strong)',
		backgroundColor: 'transparent',
		backgroundImage: 'none',
		border: '1px solid var(--input)',
		borderRadius: 'var(--radius)',
		cursor: 'pointer',
		transition: 'background-color .12s'
	},
	'.cm-panel.cm-search .cm-button:hover': { backgroundColor: 'var(--muted)' },
	'.cm-panel.cm-search .cm-button:active': {
		backgroundImage: 'none',
		transform: 'translateY(1px)'
	},
	'.cm-panel.cm-search label': {
		display: 'inline-flex',
		alignItems: 'center',
		gap: '6px',
		fontSize: 'var(--fs-ui)',
		color: 'var(--muted-foreground)',
		cursor: 'pointer'
	},
	'.cm-panel.cm-search input[type=checkbox]': {
		appearance: 'none',
		width: '16px',
		height: '16px',
		margin: '0',
		border: '1px solid var(--input)',
		borderRadius: '4px',
		backgroundColor: 'transparent',
		cursor: 'pointer'
	},
	'.cm-panel.cm-search input[type=checkbox]:checked': {
		backgroundColor: 'var(--primary)',
		borderColor: 'var(--primary)',
		backgroundImage:
			"url('data:image/svg+xml,<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"white\" stroke-width=\"3\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M20 6 9 17l-5-5\"/></svg>')",
		backgroundSize: '12px',
		backgroundPosition: 'center',
		backgroundRepeat: 'no-repeat'
	},
	'.cm-panel.cm-search input[type=checkbox]:focus-visible': {
		outline: 'none',
		boxShadow: '0 0 0 3px color-mix(in srgb, var(--ring) 40%, transparent)'
	},
	'.cm-panel.cm-search [name=close]': {
		top: '8px',
		right: '8px',
		width: '24px',
		height: '24px',
		fontSize: '16px',
		lineHeight: '1',
		color: 'var(--muted-foreground)',
		backgroundColor: 'transparent',
		borderRadius: 'var(--radius-sm, 4px)',
		cursor: 'pointer'
	},
	'.cm-panel.cm-search [name=close]:hover': {
		backgroundColor: 'var(--muted)',
		color: 'var(--fg-strong)'
	},

	// Pelengkapan otomatis mengikuti permukaan popup.
	'.cm-tooltip': {
		backgroundColor: 'var(--bg-popup)',
		border: '1px solid var(--border-popup)',
		borderRadius: 'var(--radius-popup)',
		color: 'var(--fg)'
	},
	'.cm-tooltip-autocomplete > ul > li[aria-selected]': {
		backgroundColor: 'var(--bg-selected)',
		color: 'var(--fg-strong)'
	}
});

/** Warna sintaks dari `--syn-*`. Nama tokennya sama dengan kelas `.tok-*` di global.css
 *  OpenIDEA, jadi kode di editor dan kode di pratinjau berwarna sama. */
const syntax = HighlightStyle.define([
	{ tag: [t.keyword, t.modifier, t.controlKeyword, t.operatorKeyword], color: 'var(--syn-keyword)' },
	{ tag: [t.string, t.special(t.string)], color: 'var(--syn-string)' },
	{ tag: [t.number, t.bool, t.atom], color: 'var(--syn-number)' },
	{ tag: [t.typeName, t.className, t.namespace], color: 'var(--syn-type)' },
	{ tag: t.comment, color: 'var(--syn-comment)', fontStyle: 'var(--syn-comment-style, normal)' },
	{ tag: [t.docComment], color: 'var(--syn-doc-comment)' },
	{ tag: [t.meta, t.macroName], color: 'var(--syn-annotation)' },
	{ tag: t.propertyName, color: 'var(--syn-property)' },
	{ tag: t.definition(t.variableName), color: 'var(--syn-function)' },
	{ tag: t.function(t.variableName), color: 'var(--syn-function)' },
	{ tag: [t.punctuation, t.operator, t.separator], color: 'var(--syn-punct)' },
	{ tag: t.invalid, color: 'var(--error, #d8504a)' },

	// Markdown: ini editor berkas teks, dan markdown yang paling sering dibuka.
	{ tag: t.heading, color: 'var(--syn-keyword)', fontWeight: '600' },
	{ tag: t.strong, fontWeight: '600' },
	{ tag: t.emphasis, fontStyle: 'italic' },
	{ tag: t.strikethrough, textDecoration: 'line-through' },
	{ tag: t.link, color: 'var(--accent)', textDecoration: 'underline' },
	{ tag: t.url, color: 'var(--syn-string)' },
	{ tag: t.monospace, color: 'var(--syn-string)' },
	{ tag: t.quote, color: 'var(--fg-secondary)', fontStyle: 'italic' },
	{ tag: t.list, color: 'var(--syn-punct)' }
]);

/** Menandai editor yang seleksinya tidak kosong, supaya CSS di atas bisa menyurutkan sorotan
 *  baris kursor. Dihitung dari `selection` saja — tidak ada plugin dan tidak ada dekorasi. */
const tandaSeleksi = EditorView.editorAttributes.compute(['selection'], (state) =>
	({ class: state.selection.ranges.some((r) => !r.empty) ? 'ada-seleksi' : '' })
);

export const openIdeaLook: Extension = [look, syntaxHighlighting(syntax), tandaSeleksi];
