<!-- Isian angka (Input shadcn-svelte) dengan satuannya di sebelah kanan, seperti "px" di IDEA. -->
<script lang="ts">
	import { Input } from '$lib/components/ui/input';

	let {
		id,
		value,
		min,
		max,
		unit,
		onchange
	}: {
		id: string;
		value: number;
		min: number;
		max: number;
		unit?: string;
		onchange: (nilai: number) => void;
	} = $props();

	// Angka di luar rentang dijepit, lalu ditulis balik ke kotaknya: tanpa itu kotak tetap
	// menampilkan angka yang ditolak, karena nilai propnya memang tidak berubah.
	function ubah(el: HTMLInputElement) {
		const n = Math.round(Number(el.value));
		const aman = Number.isFinite(n) && el.value.trim() ? Math.min(max, Math.max(min, n)) : value;
		el.value = String(aman);
		if (aman !== value) onchange(aman);
	}
</script>

<Input
	{id}
	type="number"
	{min}
	{max}
	{value}
	class="st-number"
	onchange={(e) => ubah(e.currentTarget)}
/>
{#if unit}<span class="st-unit">{unit}</span>{/if}

<style>
	.st-unit {
		color: var(--fg-subtle);
	}
</style>
