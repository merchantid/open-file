<!-- Buka folder. Satu-satunya tempat UI boleh melihat folder di luar yang sudah dibuka —
     lihat `server-rs/src/services/places.rs`, yang menjelaskan kenapa pengecualian itu ada. -->
<script lang="ts">
	import Button from '$lib/ui/Button.svelte';
	import Dialog from '$lib/ui/Dialog.svelte';
	import Icon from '$lib/ui/Icon.svelte';
	import Input from '$lib/ui/Input.svelte';
	import { call, type Suggestion } from '$lib/rpc';
	import { app } from '$lib/store.svelte';

	let { onclose }: { onclose: () => void } = $props();

	let input = $state('');
	// Contoh di kotak yang kosong. Diambil dari folder rumah yang dikirim server, jadi bentuknya
	// ikut sistem yang sedang dipakai — `C:\\…` hanya benar di Windows.
	let rumah = $state('');
	let saran = $state<Suggestion[]>([]);
	let tempat = $state<Suggestion[]>([]);
	let at = $state(-1);
	let timer: ReturnType<typeof setTimeout> | undefined;
	let nomor = 0;

	$effect(() => {
		void (async () => {
			try {
				const p = await call('listPlaces');
				tempat = p.places;
				rumah = p.home;
				input = p.home;
				lengkapi();
			} catch {
				/* store yang melaporkan */
			}
		})();
	});

	function lengkapi() {
		clearTimeout(timer);
		const nilai = input;
		timer = setTimeout(async () => {
			const saya = ++nomor;
			try {
				const hasil = await call('completePath', { input: nilai });
				if (saya === nomor) {
					saran = hasil.dirs;
					at = -1;
				}
			} catch {
				if (saya === nomor) saran = [];
			}
		}, 100);
	}

	async function buka(path: string) {
		if (!path.trim()) return;
		onclose();
		await app.addRoot(path.trim());
	}

	function keydown(e: KeyboardEvent) {
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			at = Math.min(at + 1, saran.length - 1);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			at = Math.max(at - 1, -1);
		} else if (e.key === 'Tab' && saran[at]) {
			// Tab melengkapi tanpa membuka, supaya bisa turun lagi satu tingkat.
			e.preventDefault();
			input = saran[at].path;
			lengkapi();
		} else if (e.key === 'Enter') {
			e.preventDefault();
			void buka(saran[at]?.path ?? input);
		}
	}
</script>

<Dialog title="Open folder" {onclose} width="560px">
	<p class="bantu muted">
		Ketik lokasi foldernya, atau pilih dari daftar di bawah. Folder ini cuma diingat — tidak ada
		berkas apa pun yang ditulis ke dalamnya.
	</p>

	<Input bind:value={input} oninput={lengkapi} onkeydown={keydown} mono placeholder={rumah} />

	{#if tempat.length > 0}
		<div class="tempat">
			{#each tempat as p (p.path)}
				<button
					class="pil"
					onclick={() => {
						input = p.path;
						lengkapi();
					}}
					title={p.path}
				>
					{p.name}
				</button>
			{/each}
		</div>
	{/if}

	{#if saran.length > 0}
		<ul class="saran" role="listbox" aria-label="Subfolder">
			{#each saran as s, i (s.path)}
				<!-- Tombol papan tik ada di kotak isian: daftar ini digerakkan dari sana, bukan difokus sendiri. -->
				<!-- svelte-ignore a11y_click_events_have_key_events -->
				<li
					class="row"
					role="option"
					aria-selected={i === at}
					tabindex="-1"
					title={s.path}
					onmouseenter={() => (at = i)}
					onclick={() => {
						input = s.path;
						lengkapi();
					}}
					ondblclick={() => buka(s.path)}
				>
					<Icon name="folder" />
					<span class="ellipsis">{s.name}</span>
				</li>
			{/each}
		</ul>
	{:else}
		<p class="bantu muted">Tidak ada subfolder di sini.</p>
	{/if}

	{#snippet footer()}
		<Button onclick={onclose}>Cancel</Button>
		<Button kind="primary" onclick={() => buka(saran[at]?.path ?? input)}>Open</Button>
	{/snippet}
</Dialog>

<style>
	.bantu {
		margin: 0 0 var(--space-2);
		font-size: var(--fs-small);
		line-height: 1.45;
	}
	:global(.panel) .bantu + :global(input) {
		width: 100%;
	}
	.tempat {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
		margin: var(--space-2) 0;
	}
	.pil {
		height: var(--h-control);
		padding: 0 10px;
		border-radius: var(--radius-control);
		background: var(--bg-button);
		box-shadow: inset 0 0 0 1px var(--border-button);
		font-size: var(--fs-small);
		color: var(--fg);
	}
	.pil:hover {
		background: var(--bg-hover);
	}
	.saran {
		list-style: none;
		margin: var(--space-2) 0 0;
		padding: var(--space-1);
		max-height: 260px;
		overflow: auto;
		border-radius: var(--radius-small);
		background: var(--bg-input);
	}
</style>
