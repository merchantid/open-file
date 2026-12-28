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
	'.cm-panel input, .cm-panel button': {
		font: 'inherit',
		color: 'var(--fg-strong)',
		backgroundColor: 'var(--bg-input)',
		border: '1px solid var(--border-button)',
		borderRadius: 'var(--radius-control)'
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

export const openIdeaLook: Extension = [look, syntaxHighlighting(syntax)];
