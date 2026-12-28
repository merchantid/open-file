<!-- Ctrl+P: cari berkas di semua folder yang dibuka sekaligus. Inilah gunanya "banyak folder
     tanpa vault" — catatan klien, docs sebuah repo, dan jurnal tahun lalu bisa ditemukan
     bersamaan tanpa pernah dipindahkan ke satu tempat. -->
<script lang="ts">
	import HighlightedText from '$lib/ui/HighlightedText.svelte';
	import Icon from '$lib/ui/Icon.svelte';
	import FileIcon from '$lib/ui/FileIcon.svelte';
	import Input from '$lib/ui/Input.svelte';
	import Kbd from '$lib/ui/Kbd.svelte';
	import { call, type QuickOpenHit } from '$lib/rpc';
	import { app } from '$lib/store.svelte';

	let { onclose }: { onclose: () => void } = $props();

	let query = $state('');
	let hits = $state<QuickOpenHit[]>([]);
	let truncated = $state(false);
	let at = $state(0);
	let mencari = $state(false);
	let field = $state<HTMLInputElement>();

	/** Nomor permintaan: balasan yang datang telat untuk kata yang sudah berubah dibuang,
	 *  supaya daftar tidak melompat mundur ke hasil lama. */
	let nomor = 0;
	let timer: ReturnType<typeof setTimeout> | undefined;

	$effect(() => {
		field?.focus();
	});

	function ketik() {
		clearTimeout(timer);
		const q = query;
		if (!q.trim()) {
			hits = [];
			truncated = false;
			mencari = false;
			return;
		}
		mencari = true;
		// 120 ms: cukup untuk tidak memindai disk pada tiap huruf, cukup cepat untuk terasa hidup.
		timer = setTimeout(async () => {
			const saya = ++nomor;
			try {
				const hasil = await call('quickOpen', { query: q, limit: 60 });
				if (saya !== nomor) return;
				hits = hasil.hits;
				truncated = hasil.truncated;
				at = 0;
			} catch {
				if (saya === nomor) hits = [];
			} finally {
				if (saya === nomor) mencari = false;
			}
		}, 120);
	}

	async function pilih(h: QuickOpenHit | undefined) {
		if (!h) return;
		onclose();
		if (h.isDir) await app.revealPath(h.path);
		else {
			await app.openFile(h.path);
			await app.revealPath(h.path);
		}
	}

	function keydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.preventDefault();
			onclose();
		} else if (e.key === 'ArrowDown') {
			e.preventDefault();
			at = Math.min(at + 1, hits.length - 1);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			at = Math.max(at - 1, 0);
		} else if (e.key === 'Enter') {
			e.preventDefault();
			void pilih(hits[at]);
		}
	}

	function rootName(id: string) {
		return app.roots.find((r) => r.id === id)?.name ?? '';
	}
</script>

<div class="backdrop" role="presentation" onmousedown={(e) => e.target === e.currentTarget && onclose()}>
	<div class="panel" role="dialog" aria-modal="true" aria-label="Find file">
		<div class="field">
			<Icon name="search" />
			<Input bind:element={field} bind:value={query} oninput={ketik} onkeydown={keydown} placeholder="File name…" />
		</div>

		{#if hits.length > 0}
			<ul class="hasil" role="listbox" aria-label="Results">
				{#each hits as h, i (h.path)}
					<!-- Tombol papan tik ada di kotak isian di atasnya, bukan di tiap baris. -->
					<!-- svelte-ignore a11y_click_events_have_key_events -->
					<li
						class="row"
						role="option"
						aria-selected={i === at}
						tabindex="-1"
						title={h.path}
						onmouseenter={() => (at = i)}
						onclick={() => pilih(h)}
					>
						{#if h.isDir}<Icon name="folder" />{:else}<FileIcon nama={h.name} />{/if}
						<span class="nama"><HighlightedText text={h.name} positions={h.positions} /></span>
						<span class="jalan ellipsis muted">{rootName(h.rootId)} · {h.rel}</span>
					</li>
				{/each}
			</ul>
			{#if truncated}
				<p class="kaki muted">Hasilnya dipotong. Ketik lebih spesifik.</p>
			{/if}
		{:else if query.trim() && !mencari}
			<p class="kaki muted">Tidak ada yang cocok.</p>
		{:else if !query.trim()}
			<p class="kaki muted">
				Mengetik huruf berjauhan tetap cocok — <b>lprn</b> menemukan <b>laporan</b>.
				<Kbd keys="Esc" /> untuk menutup.
			</p>
		{/if}
	</div>
</div>

<style>
	.backdrop {
		position: fixed;
		inset: 0;
		z-index: var(--z-popup);
		display: flex;
		/* `flex-start`: tanpa ini panel merentang setinggi backdrop dan menyisakan ruang kosong
		   sampai 64vh walau hasilnya cuma satu baris. */
		align-items: flex-start;
		justify-content: center;
		padding-top: 11vh;
		background: color-mix(in srgb, var(--bg-backdrop) 40%, transparent);
	}
	.panel {
		display: flex;
		flex-direction: column;
		width: min(640px, calc(100vw - 32px));
		max-height: 64vh;
		border-radius: var(--radius-popup-large);
		background: var(--bg-popup);
		box-shadow:
			0 0 0 1px var(--border-popup),
			0 16px 56px #0006;
		overflow: hidden;
	}
	.field {
		flex: none;
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-3);
	}
	.field :global(input) {
		flex: 1;
		height: var(--h-field);
		background: transparent;
		box-shadow: none;
		font-size: var(--fs-input-large);
	}
	.field :global(input:focus) {
		box-shadow: none;
	}
	.hasil {
		/* `0 1 auto`, bukan `1`: panel menyusut ke tinggi hasilnya, tidak menyisakan ruang kosong
		   sampai 64vh ketika hanya ada satu baris. */
		flex: 0 1 auto;
		min-height: 0;
		overflow: auto;
		list-style: none;
		margin: 0;
		padding: var(--space-1);
		border-top: 1px solid var(--border-popup);
	}
	.row {
		height: var(--h-list-row);
	}
	.nama {
		flex: none;
		max-width: 46%;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.jalan {
		flex: 1;
		text-align: right;
		font-size: var(--fs-small);
	}
	.row[aria-selected='true'] .jalan {
		color: var(--fg-strong);
	}
	.kaki {
		flex: none;
		margin: 0;
		padding: var(--space-2) var(--space-3);
		border-top: 1px solid var(--border-popup);
		font-size: var(--fs-small);
	}
</style>
