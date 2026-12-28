<!-- CodeMirror 6, bukan editor WYSIWYG. Markdown diedit sebagai teks: itu yang membuat
     "berkas di disk" dan "yang Anda lihat" tidak pernah berbeda, dan yang membuat aplikasi ini
     tetap ringan. OpenIDEA juga memakai CodeMirror, jadi tampilannya sekalian cocok. -->
<script lang="ts">
	import { autocompletion, closeBrackets, closeBracketsKeymap } from '@codemirror/autocomplete';
	import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
	import { bracketMatching, indentOnInput, indentUnit, foldGutter, foldKeymap } from '@codemirror/language';
	import { languages } from '@codemirror/language-data';
	import { highlightSelectionMatches, search, searchKeymap } from '@codemirror/search';
	import { Compartment, EditorState, Transaction, type Extension } from '@codemirror/state';
	import {
		EditorView, drawSelection, highlightActiveLine, highlightActiveLineGutter,
		keymap, lineNumbers, rectangularSelection
	} from '@codemirror/view';
	import { untrack } from 'svelte';
	import { openIdeaLook } from './theme';
	import { extname } from '$lib/paths';

	interface Props {
		path: string;
		content: string;
		readOnly: boolean;
		wordWrap: boolean;
		showLineNumbers: boolean;
		fontSize: number;
		onchange: (text: string) => void;
		oncursor: (pos: { line: number; col: number }) => void;
		onsave: () => void;
	}
	let {
		path, content, readOnly, wordWrap, showLineNumbers, fontSize, onchange, oncursor, onsave
	}: Props = $props();

	let host = $state<HTMLDivElement>();
	let view: EditorView | null = null;

	const langC = new Compartment();
	const wrapC = new Compartment();
	const numbersC = new Compartment();
	const roC = new Compartment();

	/** Berkas mana yang sedang ada di editor, supaya `content` yang berubah dari luar bisa
	 *  dibedakan dari pergantian tab. */
	let loadedPath = '';

	function base(): Extension[] {
		return [
			history(),
			drawSelection(),
			rectangularSelection(),
			highlightActiveLine(),
			highlightActiveLineGutter(),
			highlightSelectionMatches(),
			bracketMatching(),
			closeBrackets(),
			indentOnInput(),
			indentUnit.of('\t'),
			autocompletion(),
			search({ top: true }),
			foldGutter(),
			EditorState.allowMultipleSelections.of(true),
			keymap.of([
				// Ctrl+S ditangkap di sini juga, bukan hanya di window: saat fokus ada di editor,
				// browser akan membuka dialog "Simpan halaman" kalau tidak dicegat.
				{ key: 'Mod-s', run: () => (onsave(), true), preventDefault: true },
				...closeBracketsKeymap,
				...defaultKeymap,
				...searchKeymap,
				...historyKeymap,
				...foldKeymap,
				indentWithTab
			]),
			openIdeaLook,
			langC.of([]),
			wrapC.of(wordWrap ? EditorView.lineWrapping : []),
			numbersC.of(showLineNumbers ? lineNumbers() : []),
			roC.of(EditorState.readOnly.of(readOnly)),
			EditorView.updateListener.of((u) => {
				if (u.docChanged) onchange(u.state.doc.toString());
				if (u.selectionSet || u.docChanged) {
					const head = u.state.selection.main.head;
					const line = u.state.doc.lineAt(head);
					oncursor({ line: line.number, col: head - line.from + 1 });
				}
			})
		];
	}

	/** Bahasa dimuat sesuai akhiran berkas, satu per satu lewat `language-data` — jadi membuka
	 *  satu berkas Markdown tidak ikut menarik parser Java, SQL, dan lainnya ke dalam bundel. */
	async function setLanguage(p: string) {
		const ext = extname(p);
		const desc = languages.find((l) => l.extensions.includes(ext));
		if (!desc || !view) {
			view?.dispatch({ effects: langC.reconfigure([]) });
			return;
		}
		const support = await desc.load();
		// Tab mungkin sudah berganti selagi parser-nya dimuat.
		if (view && loadedPath === p) view.dispatch({ effects: langC.reconfigure(support) });
	}

	// Dibuat sekali per berkas. Seluruh isinya di-`untrack`: tanpa itu, `content` yang berubah
	// tiap ketukan tombol akan membuat efek ini berjalan lagi dan menyusun ulang editornya —
	// kursor balik ke awal, riwayat undo hilang, dan tiap huruf membayar harga pembuatan editor.
	$effect(() => {
		const el = host;
		if (!el) return;
		return untrack(() => {
			view = new EditorView({ parent: el, state: EditorState.create({ doc: content, extensions: base() }) });
			loadedPath = path;
			void setLanguage(path);
			// Posisi awal dilaporkan sendiri: `updateListener` baru berbunyi setelah ada perubahan,
			// jadi tanpa ini bilah status kosong sampai orang mengetik atau mengklik.
			oncursor({ line: 1, col: 1 });
			view.focus();
			return () => {
				view?.destroy();
				view = null;
			};
		});
	});

	// Ganti tab, atau berkas dimuat ulang dari disk: ganti seluruh isi dokumen.
	$effect(() => {
		const p = path;
		const c = content;
		if (!view) return;
		const gantiBerkas = p !== loadedPath;
		if (!gantiBerkas && c === view.state.doc.toString()) return;

		if (gantiBerkas) {
			view.dispatch({
				changes: { from: 0, to: view.state.doc.length, insert: c },
				selection: { anchor: 0 },
				scrollIntoView: true
			});
		} else {
			// Berkas yang sama berubah dari luar — dimuat ulang dari disk, atau diketik di panel
			// lain yang membuka berkas ini juga. Hanya bagian yang berbeda yang diganti, supaya
			// kursor dan gulungan panel ini tidak ikut melompat tiap ketukan di panel sebelah.
			const lama = view.state.doc.toString();
			let awal = 0;
			const batas = Math.min(lama.length, c.length);
			while (awal < batas && lama.charCodeAt(awal) === c.charCodeAt(awal)) awal++;
			let ekorLama = lama.length;
			let ekorBaru = c.length;
			while (
				ekorLama > awal &&
				ekorBaru > awal &&
				lama.charCodeAt(ekorLama - 1) === c.charCodeAt(ekorBaru - 1)
			) {
				ekorLama--;
				ekorBaru--;
			}
			view.dispatch({
				changes: { from: awal, to: ekorLama, insert: c.slice(awal, ekorBaru) },
				// Bukan ketikan di panel ini, jadi tidak masuk riwayat undo-nya.
				annotations: Transaction.addToHistory.of(false)
			});
		}
		if (gantiBerkas) {
			loadedPath = p;
			void setLanguage(p);
			oncursor({ line: 1, col: 1 });
			view.focus();
		}
	});

	$effect(() => {
		view?.dispatch({ effects: wrapC.reconfigure(wordWrap ? EditorView.lineWrapping : []) });
	});
	$effect(() => {
		view?.dispatch({ effects: numbersC.reconfigure(showLineNumbers ? lineNumbers() : []) });
	});
	$effect(() => {
		view?.dispatch({ effects: roC.reconfigure(EditorState.readOnly.of(readOnly)) });
	});

	export function focus() {
		view?.focus();
	}
</script>

<div class="host" bind:this={host} style:--fs-code="{fontSize}px" style:--lh-code="{Math.round(fontSize * 1.65)}px"></div>

<style>
	.host {
		flex: 1;
		min-height: 0;
		min-width: 0;
		overflow: hidden;
		background: var(--bg-editor);
	}
	.host :global(.cm-editor) {
		height: 100%;
	}
</style>
