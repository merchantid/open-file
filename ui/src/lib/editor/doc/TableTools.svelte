<script lang="ts">
	// Kontrol tabel ala Claude Docs: pil kolom (atas) dan baris (kiri) yang membuka menu,
	// tombol + di kanan baris judul (kolom baru) dan di bawah tabel (baris baru).
	import { onDestroy } from 'svelte';
	import type { Editor } from '@tiptap/core';
	import { CellSelection } from '@tiptap/pm/tables';

	let { editor, host }: { editor: Editor; host: HTMLElement } = $props();

	type Box = { l: number; t: number; w: number; h: number };
	let table = $state<HTMLTableElement | null>(null);
	let cell = $state<HTMLTableCellElement | null>(null);
	let menu = $state<null | { kind: 'col' | 'row'; cell: HTMLTableCellElement }>(null);

	function box(el: Element): Box {
		const a = el.getBoundingClientRect();
		const b = host.getBoundingClientRect();
		return { l: a.left - b.left, t: a.top - b.top, w: a.width, h: a.height };
	}

	// Dihitung ulang tiap pointer bergerak (state berubah) — cukup untuk dokumen biasa.
	let tb = $derived(table ? box(table) : null);
	let cb = $derived(cell ? box(cell) : null);
	let head = $derived(table?.rows[0] ? box(table.rows[0]) : null);
	let sel = $derived.by(() => {
		if (!menu || !table) return null;
		const c = box(menu.cell);
		return menu.kind === 'col' ? { l: c.l, t: tb!.t, w: c.w, h: tb!.h } : { l: tb!.l, t: c.t, w: tb!.w, h: c.h };
	});

	function onMove(e: PointerEvent) {
		if (menu || sizing || !editor.isEditable) return;
		const t = e.target as Element;
		if (t.closest('.doc-tt')) return;
		const c = t.closest('td, th') as HTMLTableCellElement | null;
		if (c && host.contains(c)) {
			cell = c;
			table = c.closest('table');
			return;
		}
		if (table) {
			const r = table.getBoundingClientRect();
			const near = e.clientX > r.left - 24 && e.clientX < r.right + 40 && e.clientY > r.top - 20 && e.clientY < r.bottom + 32;
			if (!near) table = cell = null;
		}
	}
	function onLeave() {
		if (!menu) table = cell = null;
	}

	// Posisi dokumen sel → pilih seluruh kolom/baris (CellSelection), sama seperti klik pil di Claude.
	function cellPos(c: HTMLTableCellElement): number | null {
		const rp = editor.state.doc.resolve(editor.view.posAtDOM(c, 0));
		for (let d = rp.depth; d > 0; d--) {
			const role = rp.node(d).type.spec.tableRole;
			if (role === 'cell' || role === 'header_cell') return rp.before(d);
		}
		return null;
	}
	function select(kind: 'col' | 'row', c: HTMLTableCellElement) {
		const pos = cellPos(c);
		if (pos == null) return false;
		const rc = editor.state.doc.resolve(pos);
		const s = kind === 'col' ? CellSelection.colSelection(rc) : CellSelection.rowSelection(rc);
		editor.view.dispatch(editor.state.tr.setSelection(s));
		editor.view.focus();
		return true;
	}
	function openMenu(kind: 'col' | 'row') {
		if (cell && select(kind, cell)) menu = { kind, cell };
	}
	function run(fn: (c: ReturnType<Editor['chain']>) => ReturnType<Editor['chain']>) {
		fn(editor.chain().focus()).run();
		menu = null;
		table = cell = null;
	}
	function addAtEnd(kind: 'col' | 'row') {
		if (!table) return;
		const rows = table.rows;
		const target = kind === 'col' ? rows[0].cells[rows[0].cells.length - 1] : rows[rows.length - 1].cells[0];
		const pos = target && cellPos(target);
		if (pos == null) return;
		const c = editor.chain().focus().setTextSelection(pos + 2);
		(kind === 'col' ? c.addColumnAfter() : c.addRowAfter()).run();
	}

	// ── lebar ──
	// Tabel markdown awalnya tanpa lebar (selebar kolom teks). Sebelum digeser, lebar tiap kolom
	// dibekukan dari tampilan sekarang supaya geseran satu kolom tidak membuat kolom lain melompat.
	function tableAt(c: HTMLTableCellElement) {
		const pos = cellPos(c);
		if (pos == null) return null;
		const rp = editor.state.doc.resolve(pos);
		for (let d = rp.depth; d > 0; d--) if (rp.node(d).type.spec.tableRole === 'table') return { pos: rp.before(d), node: rp.node(d) };
		return null;
	}
	function setWidths(t: HTMLTableElement, widths: number[] | null) {
		const at = t.rows[0]?.cells[0] && tableAt(t.rows[0].cells[0]);
		if (!at) return;
		const tr = editor.state.tr;
		at.node.forEach((row, rowOff) => {
			row.forEach((c, cellOff, j) => {
				const colwidth = widths ? [widths[j] ?? widths[widths.length - 1]] : null;
				tr.setNodeMarkup(at.pos + 1 + rowOff + 1 + cellOff, undefined, { ...c.attrs, colwidth });
			});
		});
		editor.view.dispatch(tr);
	}
	const rendered = (t: HTMLTableElement) => [...t.rows[0].cells].map((c) => Math.round(c.getBoundingClientRect().width));
	const frozen = (t: HTMLTableElement) => [...t.rows[0].cells].every((c) => c.getAttribute('colwidth'));

	// Geser garis kolom (plugin columnResizing prosemirror-tables) — bekukan dulu sebelum plugin mulai.
	function onDownCapture(e: PointerEvent) {
		if (!editor.view.dom.classList.contains('resize-cursor')) return;
		const t = (e.target as Element).closest('table');
		if (t && !frozen(t)) setWidths(t, rendered(t));
	}

	// Pil kanan "Ubah ukuran tabel": semua kolom diskalakan sebanding.
	let sizing = $state(false);
	function startTableResize(e: PointerEvent) {
		if (!table) return;
		e.preventDefault();
		const t = table;
		const el = e.currentTarget as HTMLElement;
		el.setPointerCapture(e.pointerId);
		const w0 = rendered(t);
		const total0 = w0.reduce((a, b) => a + b, 0);
		const max = t.parentElement!.clientWidth;
		const min = w0.length * 60;
		const x0 = e.clientX;
		let next = w0;
		sizing = true;
		t.classList.add('doc-sizing');
		const cols = () => [...(t.querySelector('colgroup')?.children ?? [])] as HTMLElement[];
		const move = (ev: PointerEvent) => {
			const total = Math.min(max, Math.max(min, total0 + ev.clientX - x0));
			next = w0.map((w) => Math.round((w * total) / total0));
			cols().forEach((c, i) => (c.style.width = next[i] + 'px'));
			t.style.width = next.reduce((a, b) => a + b, 0) + 'px';
			t.style.minWidth = '';
		};
		const up = () => {
			el.removeEventListener('pointermove', move);
			el.removeEventListener('pointerup', up);
			t.classList.remove('doc-sizing');
			sizing = false;
			// Kembali selebar kolom teks = tanpa lebar (markdown tetap polos).
			setWidths(t, next.reduce((a, b) => a + b, 0) >= max - 2 ? null : next);
		};
		el.addEventListener('pointermove', move);
		el.addEventListener('pointerup', up);
	}

	function onKey(e: KeyboardEvent) {
		if (e.key === 'Escape' && menu) {
			menu = null;
			e.stopPropagation();
		}
	}
	function onDown(e: PointerEvent) {
		if (menu && !(e.target as Element).closest('.doc-tt')) menu = null;
	}

	$effect(() => {
		host.addEventListener('pointermove', onMove);
		host.addEventListener('pointerleave', onLeave);
		host.addEventListener('pointerdown', onDownCapture, true);
		window.addEventListener('pointerdown', onDown, true);
		window.addEventListener('keydown', onKey, true);
		return () => {
			host.removeEventListener('pointermove', onMove);
			host.removeEventListener('pointerleave', onLeave);
			host.removeEventListener('pointerdown', onDownCapture, true);
			window.removeEventListener('pointerdown', onDown, true);
			window.removeEventListener('keydown', onKey, true);
		};
	});
	// Isi dokumen berubah (ketik, undo) → posisi lama tidak berlaku.
	const reset = ({ transaction }: { transaction: { docChanged: boolean } }) => {
		if (transaction.docChanged) menu = table = cell = null;
	};
	editor.on('transaction', reset);
	onDestroy(() => editor.off('transaction', reset));

	const items = {
		col: [
			{ label: 'Sisipkan kolom di kiri', icon: 'colL', act: () => run((c) => c.addColumnBefore()) },
			{ label: 'Sisipkan kolom di kanan', icon: 'colR', act: () => run((c) => c.addColumnAfter()) },
			{ label: 'Hapus kolom', icon: 'colX', act: () => run((c) => c.deleteColumn()), danger: true }
		],
		row: [
			{ label: 'Sisipkan baris di atas', icon: 'rowU', act: () => run((c) => c.addRowBefore()) },
			{ label: 'Sisipkan baris di bawah', icon: 'rowD', act: () => run((c) => c.addRowAfter()) },
			{ label: 'Hapus baris', icon: 'rowX', act: () => run((c) => c.deleteRow()), danger: true }
		]
	};
</script>

{#snippet icon(name: string)}
	<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" aria-hidden="true">
		{#if name === 'rowU'}<rect x="2" y="7" width="12" height="7" rx="1.5" /><path d="M2 10.5h12M8 1.5v4M6 3.5h4" />
		{:else if name === 'rowD'}<rect x="2" y="2" width="12" height="7" rx="1.5" /><path d="M2 5.5h12M8 10.5v4M6 12.5h4" />
		{:else if name === 'rowX'}<rect x="2" y="2" width="12" height="7" rx="1.5" /><path d="M2 5.5h12M6.5 11l3 3M9.5 11l-3 3" />
		{:else if name === 'colL'}<rect x="7" y="2" width="7" height="12" rx="1.5" /><path d="M10.5 2v12M1.5 8h4M3.5 6v4" />
		{:else if name === 'colR'}<rect x="2" y="2" width="7" height="12" rx="1.5" /><path d="M5.5 2v12M10.5 8h4M12.5 6v4" />
		{:else}<rect x="2" y="2" width="7" height="12" rx="1.5" /><path d="M5.5 2v12M11 6.5l3 3M14 6.5l-3 3" />{/if}
	</svg>
{/snippet}

{#if tb && cb && head}
	{#if sel}<div class="doc-tt doc-tt-sel" style="left:{sel.l}px;top:{sel.t}px;width:{sel.w}px;height:{sel.h}px"></div>{/if}
	<button
		class="doc-tt doc-tt-pill col"
		class:on={menu?.kind === 'col'}
		style="left:{cb.l + cb.w / 2 - 9}px;top:{tb.t - 5.5}px"
		aria-label="Opsi kolom"
		onclick={() => (menu?.kind === 'col' ? (menu = null) : openMenu('col'))}
	><i></i><i></i><i></i></button>
	<button
		class="doc-tt doc-tt-pill row"
		class:on={menu?.kind === 'row'}
		style="left:{tb.l - 5.5}px;top:{cb.t + cb.h / 2 - 9}px"
		aria-label="Opsi baris"
		onclick={() => (menu?.kind === 'row' ? (menu = null) : openMenu('row'))}
	><i></i><i></i><i></i></button>
	{#if !menu}
		<button
			class="doc-tt doc-tt-size"
			style="left:{tb.l + tb.w - 3.5}px;top:{tb.t + tb.h / 2 - 17}px"
			aria-label="Ubah ukuran tabel"
			data-tip="Ubah ukuran tabel"
			onpointerdown={startTableResize}
		></button>
		<button class="doc-tt doc-tt-add" style="left:{tb.l + tb.w + 12}px;top:{head.t + head.h / 2 - 9.5}px" aria-label="Tambah kolom" title="Tambah kolom" onclick={() => addAtEnd('col')}>
			<svg viewBox="0 0 10 10" width="10" height="10"><path d="M5 1v8M1 5h8" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" /></svg>
		</button>
		<button class="doc-tt doc-tt-add" style="left:{tb.l + 3}px;top:{tb.t + tb.h + 9}px" aria-label="Tambah baris" title="Tambah baris" onclick={() => addAtEnd('row')}>
			<svg viewBox="0 0 10 10" width="10" height="10"><path d="M5 1v8M1 5h8" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" /></svg>
		</button>
	{/if}
	{#if menu}
		{@const anchor = menu.kind === 'col' ? { l: cb.l + cb.w / 2 - 14, t: tb.t + 13.5 } : { l: tb.l - 5.5, t: cb.t + cb.h / 2 + 19 }}
		<div class="doc-tt doc-tt-menu" role="menu" style="left:{anchor.l}px;top:{anchor.t}px">
			{#each items[menu.kind] as it (it.label)}
				{#if it.danger}<div class="doc-tt-sep"></div>{/if}
				<button role="menuitem" class:danger={it.danger} onclick={it.act}>{@render icon(it.icon)}{it.label}</button>
			{/each}
		</div>
	{/if}
{/if}
