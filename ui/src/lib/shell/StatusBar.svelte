<!-- Bilah status: duduk di atas warna bingkai tanpa garis pemisah, seperti di Islands.
     Kirinya jejak navigasi — di IDEA itulah tempat bawaannya. -->
<script lang="ts">
	import { shortcut } from '$lib/platform';
	import { app } from '$lib/store.svelte';
	import { humanSize } from '$lib/paths';
	import Breadcrumbs from './Breadcrumbs.svelte';

	let { cursor }: { cursor: { line: number; col: number } | null } = $props();

	const t = $derived(app.active);

	/** Ukuran seperti di disk: editor memegang \n, berkas CRLF memakai satu bita lebih per baris. */
	const bita = $derived.by(() => {
		if (!t) return 0;
		const isi = new TextEncoder().encode(t.content).length;
		if (t.eol !== '\r\n') return isi;
		let baris = 0;
		for (let i = 0; i < t.content.length; i++) if (t.content.charCodeAt(i) === 10) baris++;
		return isi + baris;
	});
</script>

<div class="bar">
	{#if app.notice}
		<span class={['item', 'shrink', { bad: app.notice.kind === 'error' }]}>{app.notice.text}</span>
	{:else if t}
		<Breadcrumbs />
	{:else if !app.ready}
		<!-- Selama sesinya dipulihkan, "belum ada folder" belum tentu benar — jangan diucapkan. -->
		<span class="item shrink muted">Memuat…</span>
	{:else}
		<span class="item shrink muted">
			{app.roots.length
				? `Pilih berkas di panel Project, atau tekan ${shortcut('Ctrl+P')}`
				: 'Belum ada folder yang dibuka'}
		</span>
	{/if}

	<span class="spacer"></span>

	{#if !app.connected}
		<span class="item bad" title="Server tidak terhubung; perubahan dari luar tidak terlihat">
			Disconnected
		</span>
	{/if}
	{#if t?.isDir}
		<!-- Tab folder tidak punya ukuran, kursor, atau keadaan simpan; yang berguna di sini
		     justru berapa isinya. -->
	{:else if t}
		{#if t.conflict}
			<span class="item bad">Changed on disk</span>
		{/if}
		{#if t.readOnly}
			<span class="item">Read-only</span>
		{/if}
		{#if app.isDirty(t)}
			<span class="item">Unsaved</span>
		{/if}
		{#if cursor}
			<span class="item">{cursor.line}:{cursor.col}</span>
		{/if}
		<span class="item">{humanSize(bita)}</span>
	{/if}
	{#if app.ready}
		<span class="item">{app.roots.length} {app.roots.length === 1 ? 'folder' : 'folders'}</span>
	{/if}
</div>

<style>
	.bar {
		height: var(--h-statusbar);
		flex: none;
		display: flex;
		align-items: center;
		gap: var(--space-1);
		padding: 0 10px var(--island-edge) 10px;
		font-family: var(--font-ui);
		font-size: var(--fs-chrome);
		color: var(--fg-muted);
		white-space: nowrap;
		overflow: hidden;
	}
	.item {
		flex: none;
		display: flex;
		align-items: center;
		min-width: 0;
		padding: 0 4px;
	}
	.shrink {
		flex: 0 1 auto;
		overflow: hidden;
	}
	.bad {
		color: var(--error, #d8504a);
	}
</style>
