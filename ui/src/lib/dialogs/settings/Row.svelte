<!-- Satu baris opsi: label di kolom kiri, kontrolnya di kanan, petunjuk kecil di bawahnya. -->
<script lang="ts">
	import { getContext, type Snippet } from 'svelte';
	import Mark from './Mark.svelte';
	import { KUNCI_CARI, type Pencarian } from './pages';

	let {
		label,
		hint,
		id,
		children
	}: { label: string; hint?: string | Snippet; id?: string; children: Snippet } = $props();

	const cari = getContext<Pencarian>(KUNCI_CARI);
	const cocok = $derived(cari.cocok(label));
</script>

<div class={['st-row', { 'st-matched': cocok }]} data-search-match={cocok ? '' : undefined}>
	<label class="st-label" for={id}><Mark text={label} /></label>
	<div class="st-control">{@render children()}</div>
	{#if hint}
		<div class="st-hint">
			{#if typeof hint === 'string'}{hint}{:else}{@render hint()}{/if}
		</div>
	{/if}
</div>
