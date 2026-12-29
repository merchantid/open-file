<!-- Bilah judul OpenIDEA. Satu baris, bukan dua: tombol menu utama, lencana project, lalu
     tombol-tombol di kanan. IDEA tidak punya bilah alat terpisah di bawah ini — isinya memang
     ada di sini. Tanpa tombol jendela: ini berjalan di tab browser, bingkainya punya browser. -->
<script lang="ts">
	import { shortcut } from '$lib/platform';
	import Icon from '$lib/ui/Icon.svelte';
	import Kbd from '$lib/ui/Kbd.svelte';
	import Menu from '$lib/ui/Menu.svelte';
	import { app } from '$lib/store.svelte';

	interface Props {
		onsettings: () => void;
		onaddfolder: () => void;
		onquickopen: () => void;
		onsearch: () => void;
	}
	let { onsettings, onaddfolder, onquickopen, onsearch }: Props = $props();

	let menuUtama = $state<DOMRect | null>(null);
	let menuProject = $state<DOMRect | null>(null);

	const judul = $derived(app.active ? `${app.active.name} — Open File` : 'Open File');
	const utama = $derived(app.roots.find((r) => r.pinned) ?? app.roots[0]);
	const bisaSimpan = $derived(!!app.active && app.isDirty(app.active));

	$effect(() => {
		document.title = judul;
	});

	/** Inisial lencana, seperti IDEA: huruf pertama kata pertama dan kata terakhir. */
	function inisial(nama: string) {
		const kata = nama.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
		if (kata.length === 0) return '?';
		if (kata.length === 1) return kata[0][0].toUpperCase();
		return (kata[0][0] + kata[kata.length - 1][0]).toUpperCase();
	}

	/** 1..9 dari palet project IDEA, diambil dari jalurnya supaya satu folder selalu
	 *  mendapat warna yang sama di tiap sesi. */
	function nomorWarna(jalan: string) {
		let h = 0;
		for (let i = 0; i < jalan.length; i++) h = (h * 31 + jalan.charCodeAt(i)) >>> 0;
		return (h % 9) + 1;
	}

	function buka(e: MouseEvent, mana: 'utama' | 'project') {
		// Klik ini tidak boleh sampai ke window: di sana ia justru akan menutup menunya lagi.
		e.stopPropagation();
		const kotak = (e.currentTarget as HTMLElement).getBoundingClientRect();
		if (mana === 'utama') menuUtama = menuUtama ? null : kotak;
		else menuProject = menuProject ? null : kotak;
	}
</script>

<div class="bar">
	<button
		class="menuButton"
		onclick={(e) => buka(e, 'utama')}
		aria-haspopup="menu"
		aria-expanded={!!menuUtama}
		title="Main menu"
		aria-label="Main menu"
	>
		<Icon name="menu" size={20} />
	</button>

	{#if utama}
		<button
			class="widget"
			style:--project-color="var(--project-color-{nomorWarna(utama.path)})"
			style:--project-color-end="var(--project-color-{nomorWarna(utama.path)}-end)"
			onclick={(e) => buka(e, 'project')}
			aria-haspopup="menu"
			aria-expanded={!!menuProject}
			title={utama.path}
		>
			<span class="avatar">{inisial(utama.name)}</span>
			<span class="widgetText">{utama.name}</span>
			<Icon name="chevronDown" size={12} />
		</button>
	{:else}
		<button class="widget" onclick={onaddfolder}>
			<Icon name="plus" size={14} />
			<span class="widgetText">Open folder</span>
		</button>
	{/if}

	<!-- Sisa ruang. Di IDEA bagian ini yang dipakai untuk menyeret jendela. -->
	<span class="drag"></span>

	{#if app.active && !app.active.isDir}
		<button class="widget" disabled={!bisaSimpan} onclick={() => app.save()} title={`Save (${shortcut('Ctrl+S')})`}>
			<Icon name="save" size={14} />
			<span class="widgetText">Save</span>
		</button>
		<span class="sep"></span>
	{/if}

	<div class="tools">
		<button class="tool" onclick={onquickopen} title={`Find file (${shortcut('Ctrl+P')})`} aria-label="Find file">
			<Icon name="search" size={20} />
		</button>
		<button class="tool" onclick={onsettings} title="Settings" aria-label="Settings">
			<Icon name="settings" size={20} />
		</button>
	</div>
</div>

{#if menuUtama}
	<Menu anchor={menuUtama} onclose={() => (menuUtama = null)}>
		<button role="menuitem" onclick={onaddfolder}>
			<span>Open folder…</span><Kbd keys="Ctrl+O" />
		</button>
		<button role="menuitem" onclick={onquickopen}>
			<span>Find file…</span><Kbd keys="Ctrl+P" />
		</button>
		<button role="menuitem" onclick={onsearch}>
			<span>Search in files…</span><Kbd keys="Ctrl+Shift+F" />
		</button>
		<hr />
		<button role="menuitem" disabled={!bisaSimpan} onclick={() => app.save()}>
			<span>Save</span><Kbd keys="Ctrl+S" />
		</button>
		<button role="menuitem" onclick={() => app.refreshOpenDirs()}>
			<span>Reload from disk</span>
		</button>
		<hr />
		<button role="menuitem" onclick={onsettings}>
			<span>Settings…</span>
		</button>
	</Menu>
{/if}

{#if menuProject}
	<Menu anchor={menuProject} onclose={() => (menuProject = null)}>
		{#each app.roots as r (r.id)}
			<button role="menuitem" onclick={() => app.revealPath(r.path)} title={r.path}>
				<span>{r.name}</span>
			</button>
		{/each}
		<hr />
		<button role="menuitem" onclick={onaddfolder}>
			<span>Open folder…</span><Kbd keys="Ctrl+O" />
		</button>
	</Menu>
{/if}

<style>
	.bar {
		height: var(--h-titlebar);
		flex: none;
		display: flex;
		align-items: center;
		gap: var(--toolbar-item-gap);
		padding: var(--titlebar-pad-top) 8px 0 var(--stripe-outer-padding);
		white-space: nowrap;
		user-select: none;
		color: var(--fg-strong);
		font-size: var(--fs-chrome);
	}
	/* Tombol menu memimpin stripe di bawahnya, jadi ukurannya ukuran stripe — keduanya
	   berbagi satu garis tengah. */
	.menuButton {
		flex: none;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: var(--stripe-icon-button);
		height: var(--stripe-icon-button);
		border-radius: var(--radius-popup);
		color: var(--fg-secondary);
	}
	.menuButton:hover,
	.menuButton[aria-expanded='true'] {
		background: var(--bg-toolbar-hover);
	}
	/* Widget bilah alat: kapsul datar, baru berwarna saat disentuh — seperti di IDEA. */
	.widget {
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: var(--space-1-5);
		max-width: 260px;
		height: var(--h-control);
		padding: 0 6px;
		border-radius: var(--radius-toolbar-button);
		background: transparent;
		color: var(--fg-strong);
		font-size: var(--fs-chrome);
	}
	.widget:hover:not(:disabled),
	.widget[aria-expanded='true'] {
		background: var(--bg-toolbar-hover);
	}
	.widget:disabled {
		color: var(--fg-subtle);
		cursor: default;
	}
	.widgetText {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.avatar {
		flex: none;
		width: 20px;
		height: 20px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		border-radius: var(--radius-small);
		background: linear-gradient(135deg, var(--project-color), var(--project-color-end));
		color: #fff;
		font-family: var(--font-mono);
		font-size: var(--fs-ui);
		font-weight: 400;
	}
	.drag {
		flex: 1;
		align-self: stretch;
		min-width: 24px;
	}
	.sep {
		flex: none;
		height: 16px;
		margin: 0 var(--space-1);
		border-left: 1px solid var(--border-strong);
	}
	.tools {
		display: flex;
		align-items: center;
		gap: var(--toolbar-item-gap);
	}
	.tool {
		flex: none;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: var(--titlebar-tool-button);
		height: var(--titlebar-tool-button);
		border-radius: var(--radius-toolbar-button);
		color: var(--fg-secondary);
	}
	.tool:hover {
		background: var(--bg-toolbar-hover);
	}
</style>
