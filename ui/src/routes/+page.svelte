<!-- Kerangka jendela, susunan "Islands": bingkai berwarna --bg-frame dengan pulau-pulau
     mengambang di atasnya.

       TitleBar                                    (menu utama, lencana project, tombol kanan)
       [stripe] [ ToolWindow: Project | EditorArea ]
       StatusBar                                   (jejak navigasi, lalu posisi kursor dsb.)
-->
<script lang="ts">
	import { untrack } from 'svelte';
	import { shortcut } from '$lib/platform';
	import AddFolderDialog from '$lib/dialogs/AddFolderDialog.svelte';
	import Confirm from '$lib/dialogs/Confirm.svelte';
	import Prompt from '$lib/dialogs/Prompt.svelte';
	import QuickOpen from '$lib/dialogs/QuickOpen.svelte';
	import SearchPanel from '$lib/dialogs/SearchPanel.svelte';
	import Settings from '$lib/dialogs/Settings.svelte';
	import EditorArea from '$lib/editor/EditorArea.svelte';
	import StatusBar from '$lib/shell/StatusBar.svelte';
	import Stripe from '$lib/shell/Stripe.svelte';
	import TitleBar from '$lib/shell/TitleBar.svelte';
	import ToolWindow from '$lib/shell/ToolWindow.svelte';
	import Menu from '$lib/ui/Menu.svelte';
	import Icon from '$lib/ui/Icon.svelte';
	import ProjectTree from '$lib/tree/ProjectTree.svelte';
	import { app } from '$lib/store.svelte';
	import { bacaSesi } from '$lib/sesi';
	import { tarik } from '$lib/ui/tarik';
	import FolderTree from '@lucide/svelte/icons/folder-tree';
	import RotateCw from '@lucide/svelte/icons/rotate-cw';
	import Search from '@lucide/svelte/icons/search';
	import * as Tooltip from '$lib/components/ui/tooltip/index.js';

	let panelOpen = $state(true);
	let panelTab = $state<'project' | 'search'>('project');
	let panelWidth = $state(260);
	let cursor = $state<{ line: number; col: number } | null>(null);
	let menuPanel = $state<DOMRect | null>(null);

	let quickOpen = $state(false);
	let addFolder = $state(false);
	let settings = $state(false);
	let prompt = $state<{ title: string; label: string; value: string; ok: string; resolve: (v: string | null) => void } | null>(null);
	let confirm = $state<{ title: string; body: string; ok: string; resolve: (v: boolean) => void } | null>(null);

	// Lebar panel diingat di browser ini, bukan di server: ia milik jendela, bukan milik project.
	const LEBAR_KEY = 'open-file.panelWidth';

	$effect(() => {
		const simpan = localStorage.getItem(LEBAR_KEY);
		if (simpan) panelWidth = Math.min(560, Math.max(180, Number(simpan) || 260));
		const sesi = bacaSesi();
		panelOpen = sesi.panelOpen;
		panelTab = sesi.panelTab;
		void app.start();
	});

	// Satu tempat yang mencatat sesi: apa pun yang dibaca di dalamnya — tab, panel, folder yang
	// terbentang — ikut tercatat begitu berubah.
	$effect(() => {
		app.simpanSesi({ panelOpen, panelTab });
	});

	// Riwayat tombol mundur/maju. Di sini, bukan di tiap pemanggil: berkas yang dilihat berganti
	// lewat klik tab, pohon, kolom folder, tab yang ditutup, dan sesi yang dipulihkan — semuanya
	// berujung di `activePath`. `untrack` menjaga effect ini hanya bangun karena jalurnya berubah,
	// bukan karena catatan yang baru saja ditulisnya sendiri.
	$effect(() => {
		const path = app.activePath;
		untrack(() => app.catatRiwayat(path));
	});

	/** Tarik tepi panel. Dicatat ke localStorage hanya saat lepas, bukan tiap piksel. */
	function dragStart(e: PointerEvent) {
		tarik(e, {
			dari: panelWidth,
			min: 180,
			max: 560,
			set: (px) => (panelWidth = px),
			simpan: (px) => localStorage.setItem(LEBAR_KEY, String(px))
		});
	}

	function askPrompt(o: { title: string; label: string; value: string; ok: string }) {
		return new Promise<string | null>((resolve) => {
			prompt = { ...o, resolve };
		});
	}

	function askConfirm(o: { title: string; body: string; ok: string }) {
		return new Promise<boolean>((resolve) => {
			confirm = { ...o, resolve };
		});
	}

	function bukaPanel(tab: 'project' | 'search') {
		if (panelOpen && panelTab === tab) panelOpen = false;
		else {
			panelOpen = true;
			panelTab = tab;
		}
	}

	/** Pintasan papan tik. Semua dicegat sebelum browser sempat memakainya sendiri —
	 *  Ctrl+S yang lolos akan membuka dialog "Simpan halaman". */
	function keydown(e: KeyboardEvent) {
		const mod = e.ctrlKey || e.metaKey;

		if (mod && !e.shiftKey && e.key.toLowerCase() === 's') {
			e.preventDefault();
			void app.save();
		} else if (mod && e.key.toLowerCase() === 'p' && !e.shiftKey) {
			e.preventDefault();
			quickOpen = true;
		} else if (mod && e.shiftKey && e.key.toLowerCase() === 'f') {
			e.preventDefault();
			bukaPanel('search');
		} else if (mod && e.key.toLowerCase() === 'o') {
			e.preventDefault();
			addFolder = true;
		} else if (mod && e.key.toLowerCase() === 'w' && app.active) {
			// Ctrl+W menutup tab, bukan tab browser — yang terakhir itu tidak bisa diurungkan.
			e.preventDefault();
			app.closeTab(app.active.path);
		} else if (e.altKey && e.key === '1') {
			e.preventDefault();
			bukaPanel('project');
		} else if (e.key === 'Escape' && app.notice) {
			app.notice = null;
		}
	}
</script>

<svelte:window onkeydown={keydown} />

<!-- Satu provider untuk semua tooltip di jendela ini: ia yang menjaga hanya satu yang terbuka
     pada satu waktu, dan jeda munculnya sama di mana-mana. -->
<Tooltip.Provider delayDuration={400} disableHoverableContent>
<div class="frame">
	<TitleBar
		onsettings={() => (settings = true)}
		onaddfolder={() => (addFolder = true)}
		onquickopen={() => (quickOpen = true)}
		onsearch={() => bukaPanel('search')}
	/>

	<div class="body">
		<Stripe
			{panelOpen}
			searchOpen={panelOpen && panelTab === 'search'}
			ontoggle={() => bukaPanel('project')}
			onsearch={() => bukaPanel('search')}
		/>

		<div class="grid">
		{#if panelOpen}
			<div class="kiri" style:width="{panelWidth}px">
				<ToolWindow
					title={panelTab === 'project' ? 'Project' : 'Search'}
					ontitle={(e) => {
						e.stopPropagation();
						menuPanel = menuPanel ? null : e.currentTarget.getBoundingClientRect();
					}}
				>
					{#snippet actions()}
						<button
							class="aksi"
							onclick={() => (addFolder = true)}
							title={`Open folder (${shortcut('Ctrl+O')})`}
							aria-label="Open folder"
						>
							<Icon name="plus" size={14} />
						</button>
						<button
							class="aksi"
							onclick={() => app.refreshOpenDirs()}
							title="Reload from disk"
							aria-label="Reload from disk"
						>
							<RotateCw />
						</button>
						<button
							class="aksi"
							onclick={() => (panelOpen = false)}
							title="Hide panel"
							aria-label="Hide panel"
						>
							<Icon name="close" size={14} />
						</button>
					{/snippet}

					{#if panelTab === 'project'}
						<ProjectTree
							onaddfolder={() => (addFolder = true)}
							onprompt={askPrompt}
							onconfirm={askConfirm}
						/>
					{:else}
						<SearchPanel />
					{/if}
				</ToolWindow>
			</div>

			<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
			<div
				class="gagang"
				role="separator"
				aria-orientation="vertical"
				aria-label="Panel width"
				onpointerdown={dragStart}
			></div>
		{/if}

		<EditorArea
			oncursor={(p) => (cursor = p)}
			onquickopen={() => (quickOpen = true)}
			onsearch={() => bukaPanel('search')}
			onaddfolder={() => (addFolder = true)}
			ontogglepanel={() => bukaPanel('project')}
			onprompt={askPrompt}
			onconfirm={askConfirm}
		/>
		</div>
	</div>

	<StatusBar {cursor} />
</div>
</Tooltip.Provider>

{#if menuPanel}
	<Menu anchor={menuPanel} onclose={() => (menuPanel = null)}>
		<button role="menuitem" onclick={() => (panelTab = 'project')}><FolderTree /><span>Project</span></button>
		<button role="menuitem" onclick={() => (panelTab = 'search')}><Search /><span>Search</span></button>
	</Menu>
{/if}
{#if quickOpen}
	<QuickOpen onclose={() => (quickOpen = false)} />
{/if}
{#if addFolder}
	<AddFolderDialog onclose={() => (addFolder = false)} />
{/if}
{#if settings}
	<Settings onclose={() => (settings = false)} />
{/if}
{#if prompt}
	<Prompt
		title={prompt.title}
		label={prompt.label}
		value={prompt.value}
		ok={prompt.ok}
		onresolve={(v) => {
			prompt?.resolve(v);
			prompt = null;
		}}
	/>
{/if}
{#if confirm}
	<Confirm
		title={confirm.title}
		body={confirm.body}
		ok={confirm.ok}
		onresolve={(v) => {
			confirm?.resolve(v);
			confirm = null;
		}}
	/>
{/if}

<style>
	/* Badan jendela: stripe menempel di bingkai, setinggi penuh, lalu pulau-pulaunya. */
	.body {
		flex: 1;
		min-height: 0;
		min-width: 0;
		display: flex;
	}
	.grid {
		flex: 1;
		min-height: 0;
		min-width: 0;
		display: flex;
		gap: 0;
		/* IDEA menggambar tiap pulau di dalam batasnya, jadi editor dan panel menyisakan jarak
		   ini di bawah bilah judul dan di atas bilah status. */
		margin-block: var(--island-edge);
		/* Tanpa stripe kanan, jarak yang tadinya disediakan stripe itu tetap dipertahankan —
		   `frameNoRight` di OpenIDEA. */
		padding-right: var(--island-gap);
	}
	.kiri {
		flex: none;
		min-width: 0;
	}
	/* Tepi yang bisa ditarik: selebar jarak antar-pulau, dengan area tangkap yang lebih lebar. */
	.gagang {
		flex: none;
		width: var(--island-gap);
		cursor: col-resize;
		position: relative;
	}
	.gagang::after {
		content: '';
		position: absolute;
		inset: 0 -3px;
	}
	.gagang:hover::after {
		background: color-mix(in srgb, var(--accent) 35%, transparent);
	}
	/* Ikon Lucide di tombol header panel: ukurannya disamakan dengan ikon expui di sebelahnya. */
	.aksi :global(.lucide) {
		width: 14px;
		height: 14px;
		stroke-width: 1.5;
	}
	.aksi {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		border-radius: var(--radius-small);
		color: var(--fg-icon);
	}
	.aksi:hover {
		background: var(--bg-hover);
	}
</style>
