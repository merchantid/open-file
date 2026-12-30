<!-- Satu isian teks dengan OK/Batal. Dipakai untuk "berkas baru" dan "ganti nama". -->
<script lang="ts">
	import Button from '$lib/ui/Button.svelte';
	import Dialog from '$lib/ui/Dialog.svelte';
	import Input from '$lib/ui/Input.svelte';

	interface Props {
		title: string;
		label: string;
		value: string;
		ok: string;
		onresolve: (value: string | null) => void;
	}
	let { title, label, value, ok, onresolve }: Props = $props();

	// Dialog ini dibuat ulang tiap kali dibuka, jadi menangkap nilai awal memang yang dimaksud.
	// svelte-ignore state_referenced_locally
	let nilai = $state(value);
	let field = $state<HTMLInputElement>();

	// Hanya membaca `value` (nilai awal yang tak berubah), bukan `nilai`: kalau efek ini ikut
	// berubah tiap ketikan, ia menyorot ulang isian setelah tiap huruf dan huruf berikutnya
	// menimpanya — hanya satu huruf yang pernah masuk.
	$effect(() => {
		if (!field) return;
		field.focus();
		// Pilih nama tanpa akhirannya, supaya mengetik langsung mengganti bagian yang biasanya
		// memang diganti — `catatan` pada `catatan.md`.
		const titik = value.lastIndexOf('.');
		field.setSelectionRange(0, titik > 0 ? titik : value.length);
	});
</script>

<Dialog {title} onclose={() => onresolve(null)} width="420px">
	<p class="label muted">{label}</p>
	<Input
		bind:element={field}
		bind:value={nilai}
		onkeydown={(e) => {
			if (e.key === 'Enter') {
				e.preventDefault();
				onresolve(nilai.trim() || null);
			}
		}}
	/>

	{#snippet footer()}
		<Button onclick={() => onresolve(null)}>Cancel</Button>
		<Button kind="primary" disabled={!nilai.trim()} onclick={() => onresolve(nilai.trim() || null)}>
			{ok}
		</Button>
	{/snippet}
</Dialog>

<style>
	.label {
		margin: 0 0 var(--space-1-5);
		font-size: var(--fs-small);
	}
	:global(.panel) .label + :global(input) {
		width: 100%;
	}
</style>
