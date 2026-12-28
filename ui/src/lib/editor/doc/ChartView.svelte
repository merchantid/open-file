<script lang="ts">
	import { NodeViewWrapper } from 'svelte-tiptap';
	import type { NodeViewProps } from '@tiptap/core';
	import { parseChart } from './nodes';

	// Diagram ala Claude Docs: satu panel per seri (skala sendiri), angka di atas batang, label periode di bawah panel terakhir.
	const { node, selected, editor, updateAttributes }: NodeViewProps = $props();
	const chart = $derived(parseChart(node.attrs.src));
	const editable = editor.isEditable;

	// Ubah isi JSON (judul, lebar, …) — tetap rapi berindentasi kalau aslinya begitu.
	function patch(mut: (d: Record<string, any>) => void) {
		const src: string = node.attrs.src;
		const d = JSON.parse(src);
		mut(d);
		const next = src.includes('\n') ? JSON.stringify(d, null, 2) : JSON.stringify(d);
		if (next !== src) updateAttributes({ src: next });
	}

	// Teks di diagram bisa diedit langsung (seperti Claude): Enter/klik luar = simpan, Esc = batal.
	function textKey(e: KeyboardEvent) {
		const el = e.currentTarget as HTMLElement;
		// Chrome memilih seluruh dokumen (editor induk) untuk ⌘A → batasi ke teks ini saja.
		if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'a') {
			e.preventDefault();
			getSelection()?.selectAllChildren(el);
			return;
		}
		if (e.key === 'Enter') {
			e.preventDefault();
			el.blur();
		} else if (e.key === 'Escape') {
			el.textContent = el.dataset.orig ?? '';
			el.blur();
		}
	}
	const textFocus = (e: FocusEvent) => {
		const el = e.currentTarget as HTMLElement;
		el.dataset.orig = el.textContent ?? '';
	};
	const commit = (set: (d: Record<string, any>, v: string) => void) => (e: FocusEvent) => {
		const v = ((e.currentTarget as HTMLElement).textContent ?? '').trim();
		patch((d) => set(d, v));
	};

	// Lebar diagram: pil di tepi kanan saat dipilih, disimpan sebagai "width" (px) di JSON.
	let box = $state<HTMLElement>();
	let live = $state<number | null>(null);
	const width = $derived(live ?? chart?.width ?? null);
	function startResize(e: PointerEvent) {
		e.preventDefault();
		const el = e.currentTarget as HTMLElement;
		el.setPointerCapture(e.pointerId);
		const x0 = e.clientX;
		const w0 = box!.offsetWidth;
		const max = box!.parentElement!.clientWidth;
		const move = (ev: PointerEvent) => (live = Math.round(Math.min(max, Math.max(280, w0 + ev.clientX - x0))));
		const up = () => {
			el.removeEventListener('pointermove', move);
			el.removeEventListener('pointerup', up);
			const w = live;
			live = null;
			if (w != null) patch((d) => (w >= max - 2 ? delete d.width : (d.width = w)));
		};
		el.addEventListener('pointermove', move);
		el.addEventListener('pointerup', up);
	}
	const COLORS = ['var(--doc-c0)', 'var(--doc-c1)', '#d97757', '#5b8c6b', '#8a6bb8'];
	const fmt = (v: number) => v.toLocaleString('id-ID', { maximumFractionDigits: 2 });

	let w = $state(600);
	let showData = $state(false);
	// Claude: panel pertama ±150px, panel berikutnya ±90px.
	const panelH = (i: number) => (i === 0 ? 150 : 90);
	const padX = 0;
	const n = $derived(chart?.labels.length || 1);
	const band = $derived((w - padX * 2) / n);
	const barW = $derived(Math.min(56, band * 0.48));
</script>

{#snippet txt(cls: string, value: string, set: (d: Record<string, any>, v: string) => void)}
	<div class={cls} contenteditable={editable ? 'plaintext-only' : 'false'} role="textbox" tabindex="-1" spellcheck="false" onfocus={textFocus} onkeydown={textKey} onblur={commit(set)}>{value}</div>
{/snippet}

<NodeViewWrapper class="doc-chart {selected ? 'is-selected' : ''}" data-drag-handle contenteditable="false">
	{#if !chart}
		<pre class="doc-chart-bad">Data diagram tidak sah</pre>
	{:else}
		<div class="doc-chart-box" bind:this={box} style={width ? `width:${width}px` : ''}>
		<figure bind:clientWidth={w}>
			{#if chart.title}{@render txt('doc-chart-title', chart.title, (d, v) => (d.title = v))}{/if}
			{#if chart.subtitle}{@render txt('doc-chart-sub', chart.subtitle, (d, v) => (d.subtitle = v))}{/if}
			{#each chart.series as s, si (si)}
				{@const max = Math.max(1e-9, ...s.data.map((v) => Math.abs(v)))}
				{@const last = si === chart.series.length - 1}
				{@const PANEL = panelH(si)}
				{@render txt('doc-chart-series', s.name, (d, v) => (d.series[si].name = v))}
				<svg width={w} height={PANEL + (last ? 26 : 6)} role="img" aria-label={s.name}>
					{#if (chart.kind ?? 'bar') === 'line'}
						<polyline
							fill="none"
							style="stroke: {COLORS[si % COLORS.length]}"
							stroke-width="2"
							points={s.data.map((v, i) => `${padX + band * i + band / 2},${PANEL - (v / max) * (PANEL - 22)}`).join(' ')}
						/>
						{#each s.data as v, i (i)}
							<circle cx={padX + band * i + band / 2} cy={PANEL - (v / max) * (PANEL - 22)} r="3" style="fill: {COLORS[si % COLORS.length]}" />
							<text x={padX + band * i + band / 2} y={PANEL - (v / max) * (PANEL - 22) - 8} text-anchor="middle" class="doc-chart-val">{fmt(v)}</text>
						{/each}
					{:else}
						{#each s.data as v, i (i)}
							{@const h = (Math.max(0, v) / max) * (PANEL - 22)}
							<rect x={padX + band * i + (band - barW) / 2} y={PANEL - h} width={barW} height={h} style="fill: {COLORS[si % COLORS.length]}" />
							<text x={padX + band * i + band / 2} y={PANEL - h - 6} text-anchor="middle" class="doc-chart-val">{fmt(v)}</text>
						{/each}
					{/if}
					<line x1="0" x2={w} y1={PANEL + 0.5} y2={PANEL + 0.5} class="doc-chart-axis" />
					{#if last}
						{#each chart.labels as l, i (i)}
							<text x={padX + band * i + band / 2} y={PANEL + 18} text-anchor="middle" class="doc-chart-lab">{l}</text>
						{/each}
					{/if}
				</svg>
			{/each}
			{#if chart.note}{@render txt('doc-chart-note', chart.note, (d, v) => (d.note = v))}{/if}
			<button type="button" class="doc-chart-data" onclick={() => (showData = !showData)} aria-label="Lihat data untuk {chart.title ?? 'diagram'}">{showData ? 'Sembunyikan data' : 'Lihat data'}</button>
			{#if showData}
				<table>
					<thead><tr><th></th>{#each chart.series as s, si (si)}<th>{s.name}</th>{/each}</tr></thead>
					<tbody>
						{#each chart.labels as l, i (i)}
							<tr><td>{l}</td>{#each chart.series as s, si (si)}<td>{fmt(s.data[i] ?? 0)}</td>{/each}</tr>
						{/each}
					</tbody>
				</table>
			{/if}
		</figure>
		{#if selected && editable}
			<button type="button" class="doc-chart-grip" draggable="false" aria-label="Ubah ukuran diagram" title="Ubah ukuran diagram" onpointerdown={startResize}></button>
		{/if}
		</div>
	{/if}
</NodeViewWrapper>
