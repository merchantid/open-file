<!-- Baris kotak centang ala IDEA: labelnya di sebelah kanan kotak, bukan di kolom label. -->
<script lang="ts">
	import { getContext, type Snippet } from 'svelte';
	import { Checkbox } from '$lib/components/ui/checkbox';
	import Mark from './Mark.svelte';
	import { KUNCI_CARI, type Pencarian } from './pages';

	let {
		label,
		checked,
		onchange,
		hint,
		id
	}: {
		label: string;
		checked: boolean;
		onchange: (nilai: boolean) => void;
		hint?: string | Snippet;
		id: string;
	} = $props();

	const cari = getContext<Pencarian>(KUNCI_CARI);
	const cocok = $derived(cari.cocok(label));
</script>

<div
	class={['st-row', 'st-toggle-row', { 'st-matched': cocok }]}
	data-search-match={cocok ? '' : undefined}
>
	<div class="st-check">
		<Checkbox
			{id}
			{checked}
			onCheckedChange={(nilai) => onchange(nilai === true)}
			class="rounded-[var(--radius-small)]"
		/>
		<label for={id}><Mark text={label} /></label>
	</div>
	{#if hint}
		<div class="st-hint st-toggle-hint">
			{#if typeof hint === 'string'}{hint}{:else}{@render hint()}{/if}
		</div>
	{/if}
</div>
