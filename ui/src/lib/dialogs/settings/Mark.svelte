<!-- Label dengan bagian yang cocok dengan kotak cari disorot, seperti SearchLabel di OpenIDEA. -->
<script lang="ts">
	import { getContext } from 'svelte';
	import { KUNCI_CARI, potong, type Pencarian } from './pages';

	let { text }: { text: string } = $props();

	const cari = getContext<Pencarian>(KUNCI_CARI);
	const bagian = $derived(potong(text, cari.q));
</script>

{#each bagian as b, i (i)}{#if b.cocok}<mark class="st-mark">{b.teks}</mark>{:else}{b.teks}{/if}{/each}
