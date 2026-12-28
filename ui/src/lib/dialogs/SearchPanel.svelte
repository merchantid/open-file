<!-- Cari isi berkas di bawah satu folder. Harfiah dan tidak peduli huruf besar-kecil, bukan
     regex: satu pola salah ketik tidak boleh membuat server menggiling seluruh folder. -->
<script lang="ts">
	import Icon from '$lib/ui/Icon.svelte';
	import Input from '$lib/ui/Input.svelte';
	import { call, type TextHit } from '$lib/rpc';
	import { app } from '$lib/store.svelte';

	let query = $state('');
	let dir = $state('');
	let hits = $state<TextHit[]>([]);
	let truncated = $state(false);
	let mencari = $state(false);
	let sudah = $state(false);
	let timer: ReturnType<typeof setTimeout> | undefined;
	let nomor = 0;

	// Cari di root pertama kalau belum dipilih, supaya kotaknya tidak pernah kosong percuma.
	$effect(() => {
		if (!dir && app.roots.length > 0) dir = app.roots[0].path;
	});

	function ketik() {
		clearTimeout(timer);
		const q = query;
		const d = dir;
		if (!q.trim() || !d) {
			hits = [];
			sudah = false;
			return;
		}
		mencari = true;
		// 250 ms, lebih lama daripada Ctrl+P: ini membaca isi berkas, bukan hanya namanya.
		timer = setTimeout(async () => {
			const saya = ++nomor;
			try {
				const hasil = await call('searchUnder', { dir: d, query: q, limit: 200 });
				if (saya !== nomor) return;
				hits = hasil.hits;
				truncated = hasil.truncated;
				sudah = true;
			} catch {
				if (saya === nomor) hits = [];
			} finally {
				if (saya === nomor) mencari = false;
			}
		}, 250);
	}

	async function buka(h: TextHit) {
		await app.openFile(h.path);
		await app.revealPath(h.path);
	}
</script>

<div class="atas">
	<div class="field">
		<Icon name="search" />
		<Input bind:value={query} oninput={ketik} placeholder="Search text…" />
	</div>
	<select bind:value={dir} onchange={ketik} aria-label="Folder to search">
		{#each app.roots as r (r.id)}
			<option value={r.path}>{r.name}</option>
		{/each}
	</select>
</div>

{#if mencari}
	<p class="kabar muted">Searching…</p>
{:else if hits.length > 0}
	<ul class="hasil">
		{#each hits as h, i (h.path + ':' + h.line + ':' + i)}
			<li>
				<button class="row hasilRow" title={h.path} onclick={() => buka(h)}>
				<span class="tempat ellipsis muted">{h.rel}:{h.line}</span>
				<span class="teks ellipsis">
					{h.text.slice(0, h.from)}<b class="hit">{h.text.slice(h.from, h.to)}</b>{h.text.slice(h.to)}
				</span>
				</button>
			</li>
		{/each}
	</ul>
	{#if truncated}
		<p class="kabar muted">Dipotong di {hits.length} hasil. Ketik lebih spesifik.</p>
	{/if}
{:else if sudah}
	<p class="kabar muted">Tidak ditemukan.</p>
{:else if app.roots.length === 0}
	<p class="kabar muted">Buka folder dulu.</p>
{/if}

<style>
	.atas {
		display: flex;
		flex-direction: column;
		gap: var(--space-1-5);
		padding: var(--space-2) var(--space-1-5);
	}
	.field {
		display: flex;
		align-items: center;
		gap: var(--space-1-5);
	}
	.field :global(input) {
		flex: 1;
	}
	select {
		height: var(--h-field);
		border: 0;
		border-radius: var(--radius-control);
		background: var(--bg-field, var(--bg-button));
		box-shadow: inset 0 0 0 1px var(--border-button);
		color: var(--fg-strong);
		font: inherit;
		padding: 0 6px;
	}
	.hasil {
		list-style: none;
		margin: 0;
		padding: 0 0 var(--space-2);
	}
	.hasilRow {
		width: 100%;
		text-align: left;
	}
	.row {
		height: auto;
		min-height: var(--h-row);
		flex-direction: column;
		align-items: flex-start;
		gap: 0;
		padding: var(--space-1) var(--space-1-5);
	}
	.tempat {
		max-width: 100%;
		font-size: var(--fs-tiny);
	}
	.teks {
		max-width: 100%;
		font-family: var(--font-mono);
		font-size: var(--fs-tiny);
		white-space: pre;
	}
	.hit {
		background: var(--bg-search-match, color-mix(in srgb, var(--warning) 34%, transparent));
		color: var(--fg-strong);
	}
	.kabar {
		margin: 0;
		padding: var(--space-2) var(--space-1-5);
		font-size: var(--fs-small);
	}
</style>
