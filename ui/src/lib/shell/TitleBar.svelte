<!-- Bilah judul OpenIDEA. Satu baris, bukan dua: tombol menu utama, lencana project, lalu
     tombol-tombol di kanan. IDEA tidak punya bilah alat terpisah di bawah ini — isinya memang
     ada di sini. Tanpa tombol jendela: ini berjalan di tab browser, bingkainya punya browser. -->
<script lang="ts">
	import { shortcut } from '$lib/platform';
	import FileIcon from '$lib/ui/FileIcon.svelte';
	import Icon from '$lib/ui/Icon.svelte';
	// Ikon butir menu: Lucide, sama seperti dropdown lain. Ukuran dan warnanya diatur di Menu.svelte.
	import Copy from '@lucide/svelte/icons/copy';
	import Crosshair from '@lucide/svelte/icons/crosshair';
	import FileSearch from '@lucide/svelte/icons/file-search';
	import Folder from '@lucide/svelte/icons/folder';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import RefreshCw from '@lucide/svelte/icons/refresh-cw';
	import RotateCw from '@lucide/svelte/icons/rotate-cw';
	import Save from '@lucide/svelte/icons/save';
	import Search from '@lucide/svelte/icons/search';
	import Settings from '@lucide/svelte/icons/settings';
	import X from '@lucide/svelte/icons/x';
	import Kbd from '$lib/ui/Kbd.svelte';
	import Menu from '$lib/ui/Menu.svelte';
	import Tip from '$lib/ui/Tip.svelte';
	import { app, type Tab } from '$lib/store.svelte';

	interface Props {
		onsettings: () => void;
		onaddfolder: () => void;
		onquickopen: () => void;
		onsearch: () => void;
	}
	let { onsettings, onaddfolder, onquickopen, onsearch }: Props = $props();

	let menuUtama = $state<DOMRect | null>(null);
	let menuProject = $state<DOMRect | null>(null);
	let menuBerkas = $state<DOMRect | null>(null);

	// ---- bilah alamat: mundur, maju, muat ulang, jalur, aksi lain ----

	/** Yang tertulis di kotak jalur. Dilepas (null) selama tidak disunting, supaya ia selalu
	 *  ikut berkas yang aktif — begitu diketik, ketikannya yang menang sampai Enter atau Esc. */
	let ketikan = $state<string | null>(null);
	const jalur = $derived(ketikan ?? app.active?.path ?? '');

	async function bukaJalur() {
		const isi = ketikan?.trim();
		ketikan = null;
		if (isi) await app.openPath(isi);
	}

	async function salinJalur(path: string) {
		try {
			await navigator.clipboard.writeText(path);
			app.say('Jalur disalin');
		} catch {
			// Papan klip bisa ditolak browser (halaman tidak difokus, izin dicabut).
			app.say('Jalur tidak bisa disalin — papan klip ditolak browser.', 'error');
		}
	}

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

	{#if app.active}
		<!-- Bilah alamat berkas yang sedang dibuka: mundur dan maju menyusuri berkas yang pernah
		     dilihat di jendela ini, bukan riwayat browser. -->
		<div class="alamat">
			<Tip teks="Back">
				{#snippet children({ props })}
					<button {...props} class="nav" disabled={!app.bisaMundur} onclick={() => app.mundur()} aria-label="Back">
						<Icon name="arrowLeft" />
					</button>
				{/snippet}
			</Tip>
			<Tip teks="Forward">
				{#snippet children({ props })}
					<button {...props} class="nav" disabled={!app.bisaMaju} onclick={() => app.maju()} aria-label="Forward">
						<Icon name="arrowRight" />
					</button>
				{/snippet}
			</Tip>
			<Tip teks="Reload from disk">
				{#snippet children({ props })}
					<button {...props} class="nav" onclick={() => app.reloadActive()} aria-label="Reload from disk">
						<RotateCw />
					</button>
				{/snippet}
			</Tip>

			<!-- Kapsul jalur: ikon berkasnya di kiri seperti lencana di bilah alamat browser,
			     lalu jalurnya, lalu dua tombol yang paling sering dipakai untuknya. -->
			<div class="pil">
				{#if app.active.isDir}
					<Icon name="folder" />
				{:else}
					<FileIcon nama={app.active.name} />
				{/if}
				<input
					class="kotak"
					value={jalur}
					spellcheck="false"
					autocomplete="off"
					aria-label="Path"
					oninput={(e) => (ketikan = e.currentTarget.value)}
					onfocus={(e) => e.currentTarget.select()}
					onblur={() => (ketikan = null)}
					onkeydown={(e) => {
						if (e.key === 'Enter') {
							e.preventDefault();
							void bukaJalur();
							e.currentTarget.blur();
						} else if (e.key === 'Escape') {
							e.preventDefault();
							ketikan = null;
							e.currentTarget.blur();
						}
					}}
				/>
				<Tip teks="Copy path">
					{#snippet children({ props })}
						<button
							{...props}
							class="bulat"
							onclick={() => app.active && salinJalur(app.active.path)}
							aria-label="Copy path"
						>
							<Icon name="copy" />
						</button>
					{/snippet}
				</Tip>
				<Tip teks="More actions">
					{#snippet children({ props })}
						<button
							{...props}
							class="bulat"
							onclick={(e) => {
								e.stopPropagation();
								menuBerkas = menuBerkas ? null : e.currentTarget.getBoundingClientRect();
							}}
							aria-haspopup="menu"
							aria-expanded={!!menuBerkas}
							aria-label="More actions"
						>
							<Icon name="more" />
						</button>
					{/snippet}
				</Tip>
			</div>
		</div>

		<span class="drag"></span>
	{/if}

	{#if app.active && !app.active.isDir}
		<button class="widget" disabled={!bisaSimpan} onclick={() => app.save()} title={`Save (${shortcut('Ctrl+S')})`}>
			<span class="widgetText">Save</span>
		</button>
		<span class="sep"></span>
	{/if}

	<div class="tools">
		<button class="tool" onclick={onaddfolder} title={`Open folder (${shortcut('Ctrl+O')})`} aria-label="Open folder">
			<Icon name="plus" size={20} />
		</button>
		<button class="tool" onclick={onquickopen} title={`Find file (${shortcut('Ctrl+P')})`} aria-label="Find file">
			<Icon name="search" size={20} />
		</button>
		<button class="tool" onclick={onsettings} title="Settings" aria-label="Settings">
			<Icon name="settings" size={20} />
		</button>
	</div>
</div>

{#if menuBerkas && app.active}
	{@render aksiBerkas(app.active, menuBerkas)}
{/if}

{#snippet aksiBerkas(t: Tab, anchor: DOMRect)}
	<Menu {anchor} align="right" onclose={() => (menuBerkas = null)}>
		{#if !t.isDir}
			<button role="menuitem" disabled={!bisaSimpan} onclick={() => app.save(t.path)}>
				<Save /><span>Save</span><Kbd keys="Ctrl+S" />
			</button>
		{/if}
		<button role="menuitem" onclick={() => app.reloadActive()}>
			<RefreshCw /><span>Reload from disk</span>
		</button>
		<hr />
		<button role="menuitem" onclick={() => navigator.clipboard.writeText(t.path)}>
			<Copy /><span>Copy path</span>
		</button>
		<button role="menuitem" onclick={() => app.revealPath(t.path)}>
			<Crosshair /><span>Select in Project</span>
		</button>
		<hr />
		<button role="menuitem" onclick={() => app.closeTab(t.path)}>
			<X /><span>Close</span><Kbd keys="Ctrl+W" />
		</button>
	</Menu>
{/snippet}

{#if menuUtama}
	<Menu anchor={menuUtama} onclose={() => (menuUtama = null)}>
		<button role="menuitem" onclick={onaddfolder}>
			<FolderOpen /><span>Open folder…</span><Kbd keys="Ctrl+O" />
		</button>
		<button role="menuitem" onclick={onquickopen}>
			<FileSearch /><span>Find file…</span><Kbd keys="Ctrl+P" />
		</button>
		<button role="menuitem" onclick={onsearch}>
			<Search /><span>Search in files…</span><Kbd keys="Ctrl+Shift+F" />
		</button>
		<hr />
		<button role="menuitem" disabled={!bisaSimpan} onclick={() => app.save()}>
			<Save /><span>Save</span><Kbd keys="Ctrl+S" />
		</button>
		<button role="menuitem" onclick={() => app.refreshOpenDirs()}>
			<RefreshCw /><span>Reload from disk</span>
		</button>
		<hr />
		<button role="menuitem" onclick={onsettings}>
			<Settings /><span>Settings…</span>
		</button>
	</Menu>
{/if}

{#if menuProject}
	<Menu anchor={menuProject} onclose={() => (menuProject = null)}>
		{#each app.roots as r (r.id)}
			<button role="menuitem" onclick={() => app.revealPath(r.path)} title={r.path}>
				<Folder /><span>{r.name}</span>
			</button>
		{/each}
		<hr />
		<button role="menuitem" onclick={onaddfolder}>
			<FolderOpen /><span>Open folder…</span><Kbd keys="Ctrl+O" />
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
		/* Hover bilah alat IDEA (9% putih) hampir tak terlihat di bilah judul yang sudah gelap.
		   Tombol di sini sekecil tombol bilah alamat browser dan harus terasa disentuh, jadi
		   satu tingkat lebih pekat — token yang sudah ada, supaya tema terang ikut benar. */
		--bg-toolbar-hover: var(--bg-toolbar-pressed);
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
		min-width: 12px;
	}
	/* Bilah alamat, susunannya seperti bilah alamat browser: tombol-tombolnya telanjang dan
	   bulat di luar, lalu satu kapsul penuh berisi ikon berkas, jalurnya, dan dua tombol. */
	.alamat {
		flex: 1 1 auto;
		display: flex;
		align-items: center;
		gap: var(--space-0-5);
		min-width: 260px;
		max-width: 760px;
	}
	.nav {
		flex: none;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: var(--h-control);
		height: var(--h-control);
		border-radius: 50%;
		color: var(--fg-secondary);
	}
	/* Satu panah melingkar ala bilah alamat, bukan dua panah "sinkron": di sini yang dimaksud
	   "baca lagi berkas ini", bukan "samakan dengan sesuatu". */
	.nav :global(.lucide) {
		width: 16px;
		height: 16px;
		stroke-width: 1.5;
	}
	.nav:hover:not(:disabled) {
		background: var(--bg-toolbar-hover);
	}
	.nav:disabled {
		color: var(--fg-subtle);
		cursor: default;
	}
	.pil {
		flex: 1;
		display: flex;
		align-items: center;
		gap: var(--space-1);
		min-width: 0;
		height: var(--h-control);
		margin-left: var(--space-1);
		padding: 0 3px 0 10px;
		border-radius: 999px;
		background: var(--bg-field);
	}
	.pil:focus-within {
		box-shadow: inset 0 0 0 1px var(--focus-ring);
	}
	.kotak {
		flex: 1;
		min-width: 0;
		height: 100%;
		border: 0;
		background: transparent;
		color: var(--fg-secondary);
		font-family: var(--font-mono);
		font-size: var(--fs-small);
		text-overflow: ellipsis;
	}
	.kotak:focus {
		outline: none;
		color: var(--fg-strong);
	}
	.bulat {
		flex: none;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: calc(var(--h-control) - 4px);
		height: calc(var(--h-control) - 4px);
		border-radius: 50%;
		color: var(--fg-secondary);
	}
	.bulat:hover,
	.bulat[aria-expanded='true'] {
		background: var(--bg-toolbar-hover);
		color: var(--fg-strong);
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
