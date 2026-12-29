<!-- Bilah tab satu panel editor: tinggi --h-tab di dalam bilah --h-tabbar, membulat
     --radius-tab, yang terpilih berwarna --bg-tab-selected. Titik kecil menandai berkas yang
     belum disimpan.

     Klik kanan pada tab — atau tombol ⋮ di ujung bilah, untuk tab yang aktif — membuka menu
     tab IDEA: Close dan saudara-saudaranya, File Color, Copy Path, Split, Pin Tab, Reopen
     Closed Tab. Butir yang butuh hal yang tidak dimiliki editor ini (bookmark, Git, riwayat
     lokal, agent) memang tidak ada di sini; lihat PLAN.md bagian 8. -->
<script lang="ts">
	import FileIcon from '$lib/ui/FileIcon.svelte';
	import Icon from '$lib/ui/Icon.svelte';
	import Kbd from '$lib/ui/Kbd.svelte';
	import Menu from '$lib/ui/Menu.svelte';
	import { app, FILE_COLORS, type Pane, type Tab } from '$lib/store.svelte';
	import { downloadText } from './doc/api';
	import { isMarkdown } from './markdown';

	let { pane }: { pane: Pane } = $props();

	const tabs = $derived(app.tabsOf(pane));
	/** Tab terpilih di panel yang tidak sedang dipakai diredupkan, seperti split di IDEA. */
	const redup = $derived(app.panes.length > 1 && app.focusedPane !== pane.id);

	/** Menu yang sedang terbuka: untuk tab mana, dan digantung di mana. */
	let menu = $state<{ path: string; anchor: DOMRect; align: 'left' | 'right' } | null>(null);

	const iMenu = $derived(menu ? tabs.findIndex((t) => t.path === menu!.path) : -1);
	const tabMenu = $derived(iMenu >= 0 ? tabs[iMenu] : null);
	/** Tab lain yang boleh ditutup beramai-ramai: yang disematkan tidak dihitung. */
	const bisaTutup = (dari: number, sampai: number) =>
		tabs.slice(dari, sampai).filter((t, i) => dari + i !== iMenu && !t.pinned);
	const lain = $derived(iMenu >= 0 ? bisaTutup(0, tabs.length) : []);
	const kiri = $derived(iMenu >= 0 ? bisaTutup(0, iMenu) : []);
	const kanan = $derived(iMenu >= 0 ? bisaTutup(iMenu + 1, tabs.length) : []);
	const bersih = $derived(tabs.filter((t) => !t.pinned && !app.isDirty(t)));
	const semua = $derived(tabs.filter((t) => !t.pinned));

	const jalur = (daftar: { path: string }[]) => daftar.map((t) => t.path);
	const tutup = (daftar: { path: string }[]) => app.closeTabs(jalur(daftar), pane.id);
	const namaWarna = (w: string) => w[0].toUpperCase() + w.slice(1);

	function bukaDiKursor(e: MouseEvent, path: string) {
		e.preventDefault();
		// Menu.svelte menggantung dirinya di bawah sebuah kotak; kotak kosong di titik kursor
		// membuatnya muncul di sana. Dekat tepi kanan, menunya dibalik supaya tidak terpotong.
		const dekatTepi = e.clientX > window.innerWidth - 330;
		menu = {
			path,
			anchor: new DOMRect(e.clientX, e.clientY - 4, 0, 0),
			align: dekatTepi ? 'right' : 'left'
		};
	}

	// ---- mode editor (Code | Builder), hanya untuk berkas markdown ----

	const aktif = $derived(tabs.find((t) => t.path === pane.active) ?? null);
	/** Mode builder dipasang di satu panel saja per berkas — yang paling kiri menampilkannya;
	 *  lihat `EditorPane`. Panel lain menampilkan teksnya, dan tombol ini ikut berkata begitu. */
	const pemilikBuilder = $derived(app.panes.find((p) => p.active === pane.active)?.id === pane.id);
	const builder = $derived(aktif?.mode === 'builder' && pemilikBuilder);
	const builderTerpakai = $derived(aktif?.mode === 'builder' && !pemilikBuilder);

	let menuMode = $state<DOMRect | null>(null);

	function bukaMode(e: MouseEvent) {
		e.stopPropagation();
		menu = null;
		menuMode = menuMode ? null : (e.currentTarget as HTMLElement).getBoundingClientRect();
	}

	function bukaDariTombol(e: MouseEvent) {
		menuMode = null;
		if (!pane.active) return;
		// Klik yang sama akan sampai ke window dan menutup menu yang baru dibuka.
		e.stopPropagation();
		const anchor = (e.currentTarget as HTMLElement).getBoundingClientRect();
		menu = menu ? null : { path: pane.active, anchor, align: 'right' };
	}
</script>

<div class={['bar', { redup }]}>
	<div class="tabs" role="tablist" aria-label="Open files">
		{#each tabs as t (t.path)}
			<div
				class={['tab', { on: t.path === pane.active, warna: !!app.fileColors[t.path] }]}
				style:--tab-tint={app.fileColors[t.path]
					? `var(--file-color-${app.fileColors[t.path]})`
					: undefined}
				role="tab"
				tabindex="-1"
				aria-selected={t.path === pane.active}
				title={t.path}
				onclick={() => app.activate(pane.id, t.path)}
				onauxclick={(e) => e.button === 1 && app.closeTab(t.path, pane.id)}
				oncontextmenu={(e) => bukaDiKursor(e, t.path)}
				onkeydown={(e) => e.key === 'Enter' && app.activate(pane.id, t.path)}
			>
				{#if t.conflict}
					<span class="warn" title="Changed on disk"><Icon name="warning" size={12} /></span>
				{:else if t.isDir}
					<Icon name="folder" />
				{:else}
					<FileIcon nama={t.name} />
				{/if}
				<span class="name ellipsis">{t.name}</span>
				{#if app.isDirty(t)}
					<span class="dot" title="Unsaved"></span>
				{/if}
				{#if t.pinned}
					<!-- Tab yang disematkan menukar tombol silangnya dengan paku, seperti di IDEA;
					     mengekliknya melepas sematan. -->
					<button
						class="x pin"
						title="Unpin Tab"
						aria-label="Unpin {t.name}"
						onclick={(e) => {
							e.stopPropagation();
							app.togglePin(t.path);
						}}
					>
						<Icon name="pin" size={12} />
					</button>
				{:else}
					<button
						class="x"
						title="Close"
						aria-label="Close {t.name}"
						onclick={(e) => {
							e.stopPropagation();
							app.closeTab(t.path, pane.id);
						}}
					>
						<Icon name="close" size={12} />
					</button>
				{/if}
			</div>
		{/each}
	</div>
	{#if aktif && !aktif.isDir && isMarkdown(aktif.name)}
		<!-- Yang terlihat hanya ikon mode yang sedang dipakai; pilihannya ada di menu turunnya. -->
		<button
			class="more mode"
			title="Editor mode: {builder ? 'Builder' : 'Code'}"
			aria-label="Editor mode: {builder ? 'Builder' : 'Code'}"
			aria-haspopup="menu"
			aria-expanded={!!menuMode}
			onclick={bukaMode}
		>
			<Icon name={builder ? 'pencil' : 'code'} />
			<Icon name="chevronDown" size={10} />
		</button>
	{/if}
	<button
		class="more"
		title="Split Right"
		aria-label="Split Right"
		disabled={!pane.active}
		onclick={() => pane.active && app.split('row', pane.active, pane.id)}
	>
		<Icon name="splitRight" />
	</button>
	<button
		class="more"
		title="Tab actions"
		aria-label="Tab actions"
		aria-haspopup="menu"
		aria-expanded={!!menu}
		onclick={bukaDariTombol}
	>
		<Icon name="more" />
	</button>
</div>

{#if menuMode && aktif}
	{@render isiMode(aktif, menuMode)}
{/if}

{#snippet isiMode(t: Tab, anchor: DOMRect)}
	<Menu {anchor} align="right" onclose={() => (menuMode = null)}>
		<button
			role="menuitemradio"
			aria-checked={!builder}
			title="Edit berkasnya sebagai teks markdown"
			onclick={() => app.setMode(t.path, 'code')}
		>
			<Icon name="code" /><span>Code</span>
			{#if !builder}<Icon name="check" size={12} />{/if}
		</button>
		<button
			role="menuitemradio"
			aria-checked={builder}
			disabled={builderTerpakai}
			title={builderTerpakai
				? 'Mode builder berkas ini sedang dipakai di panel lain'
				: 'Edit berkasnya sebagai dokumen'}
			onclick={() => app.setMode(t.path, 'builder')}
		>
			<Icon name="pencil" /><span>Builder</span>
			{#if builder}<Icon name="check" size={12} />{/if}
		</button>
	</Menu>
{/snippet}

{#if menu && tabMenu}
	{@render isiMenu(tabMenu, menu.align)}
{/if}

{#snippet isiMenu(t: Tab, align: 'left' | 'right')}
	{#if menu}
		<Menu anchor={menu.anchor} {align} onclose={() => (menu = null)}>
			<button role="menuitem" onclick={() => app.closeTab(t.path, pane.id)}>
				<span>Close</span><Kbd keys="Ctrl+W" />
			</button>
			<button role="menuitem" disabled={lain.length === 0} onclick={() => tutup(lain)}>
				<span>Close Other Tabs</span>
			</button>
			<button role="menuitem" disabled={semua.length === 0} onclick={() => tutup(semua)}>
				<span>Close All Tabs</span>
			</button>
			<button role="menuitem" disabled={bersih.length === 0} onclick={() => tutup(bersih)}>
				<span>Close Unmodified Tabs</span>
			</button>
			<button role="menuitem" disabled={kiri.length === 0} onclick={() => tutup(kiri)}>
				<span>Close Tabs to the Left</span>
			</button>
			<button role="menuitem" disabled={kanan.length === 0} onclick={() => tutup(kanan)}>
				<span>Close Tabs to the Right</span>
			</button>
			<hr />
			<!-- Submenu: terbuka saat butirnya disorot atau difokus. Menu yang menempel di tepi
			     kanan membuka submenunya ke kiri supaya tidak keluar layar. -->
			<div class={['anak', { kekiri: align === 'right' }]}>
				<!-- Mengeklik butir induk tidak menutup menu; ia hanya pintu ke submenunya. -->
				<button role="menuitem" aria-haspopup="menu" onclick={(e) => e.stopPropagation()}>
					<span>File Color</span><Icon name="chevronRight" size={12} />
				</button>
				<div class="submenu" role="menu">
					{#each FILE_COLORS as w (w)}
						<button role="menuitemradio" aria-checked={app.fileColors[t.path] === w} onclick={() => app.setFileColor(t.path, w)}>
							<span>{namaWarna(w)}</span>
							{#if app.fileColors[t.path] === w}<Icon name="check" size={12} />{/if}
							<i class="contoh" style:background="var(--file-color-{w})"></i>
						</button>
					{/each}
					<hr />
					<button role="menuitem" disabled={!app.fileColors[t.path]} onclick={() => app.setFileColor(t.path, null)}>
						<span>No Color</span>
					</button>
				</div>
			</div>
			<hr />
			<button role="menuitem" onclick={() => navigator.clipboard.writeText(t.path)}>
				<span>Copy Path</span>
			</button>
			<button role="menuitem" onclick={() => app.revealPath(t.path)}>
				<span>Select in Project</span>
			</button>
			<hr />
			<button role="menuitem" onclick={() => app.split('row', t.path, pane.id)}>
				<span>Split Right</span><Icon name="splitRight" />
			</button>
			<button role="menuitem" disabled={tabs.length < 2} onclick={() => app.split('row', t.path, pane.id, true)}>
				<span>Split and Move Right</span>
			</button>
			<button role="menuitem" onclick={() => app.split('column', t.path, pane.id)}>
				<span>Split Down</span><Icon name="splitDown" />
			</button>
			<button role="menuitem" disabled={tabs.length < 2} onclick={() => app.split('column', t.path, pane.id, true)}>
				<span>Split and Move Down</span>
			</button>
			{#if builder && t.path === pane.active}
				<!-- Aksi dokumen mode builder. Isi tab adalah berkasnya utuh, frontmatter
				     sekalian, jadi yang disalin dan diunduh sama dengan yang akan disimpan. -->
				<hr />
				<button
					role="menuitemradio"
					aria-checked={!t.viewOnly && !t.readOnly}
					disabled={t.readOnly}
					title={t.readOnly ? 'Berkasnya hanya-baca di disk' : 'Ubah dokumen secara langsung'}
					onclick={() => app.setViewOnly(t.path, false)}
				>
					<span>Editing</span>
					{#if !t.viewOnly && !t.readOnly}<Icon name="check" size={12} />{/if}
				</button>
				<button
					role="menuitemradio"
					aria-checked={!!t.viewOnly || t.readOnly}
					title="Baca tanpa mengubah"
					onclick={() => app.setViewOnly(t.path, true)}
				>
					<span>Viewing</span>
					{#if t.viewOnly || t.readOnly}<Icon name="check" size={12} />{/if}
				</button>
				<hr />
				<button
					role="menuitem"
					onclick={async () => {
						await navigator.clipboard.writeText(t.content);
						app.say('Markdown disalin');
					}}
				>
					<span>Copy as Markdown</span>
				</button>
				<button role="menuitem" onclick={() => downloadText(t.content, t.name)}>
					<span>Download .md</span>
				</button>
				<!-- Dicetak setelah menunya tertutup, supaya menu tidak ikut tercetak. -->
				<button role="menuitem" onclick={() => setTimeout(() => window.print())}>
					<span>Print / Save as PDF…</span>
				</button>
			{/if}
			<hr />
			<button role="menuitem" onclick={() => app.togglePin(t.path)}>
				<span>{t.pinned ? 'Unpin Tab' : 'Pin Tab'}</span>
			</button>
			<hr />
			<button
				role="menuitem"
				disabled={app.closedTabs.length === 0}
				onclick={() => app.reopenClosedTab()}
			>
				<span>Reopen Closed Tab</span>
			</button>
		</Menu>
	{/if}
{/snippet}

<style>
	.bar {
		flex: none;
		display: flex;
		align-items: center;
		height: var(--h-tabbar);
		padding: 0 var(--space-1);
	}
	.tabs {
		flex: 1;
		min-width: 0;
		display: flex;
		align-items: center;
		gap: var(--space-0-5);
		height: 100%;
		overflow-x: auto;
		overflow-y: hidden;
		scrollbar-width: none;
	}
	.tabs::-webkit-scrollbar {
		display: none;
	}
	.more {
		flex: none;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 22px;
		margin-left: var(--space-1);
		border-radius: var(--radius-small);
	}
	.more:hover:not(:disabled),
	.more[aria-expanded='true'] {
		background: var(--bg-hover);
	}
	.more:disabled {
		opacity: 0.4;
	}
	.more.mode {
		width: auto;
		gap: 1px;
		padding: 0 3px;
	}
	.anak {
		position: relative;
	}
	.submenu {
		display: none;
		position: absolute;
		top: calc(-1 * var(--space-1));
		left: 100%;
		min-width: 170px;
		padding: var(--space-1);
		border-radius: var(--radius-popup);
		background: var(--bg-popup);
		box-shadow:
			0 0 0 1px var(--border-popup),
			0 8px 28px #0005;
	}
	.anak.kekiri .submenu {
		left: auto;
		right: 100%;
	}
	.anak:hover .submenu,
	.anak:focus-within .submenu {
		display: block;
	}
	.anak:hover > button {
		background: var(--bg-selected);
		color: var(--fg-strong);
	}
	.contoh {
		flex: none;
		width: 10px;
		height: 10px;
		border-radius: 50%;
	}
	/* File Color: tabnya diberi rona warna berkasnya; yang terpilih lebih pekat. */
	.tab.warna {
		background: color-mix(in srgb, var(--tab-tint) 16%, transparent);
	}
	.tab.warna:hover {
		background: color-mix(in srgb, var(--tab-tint) 24%, transparent);
	}
	.tab.warna.on {
		background: color-mix(in srgb, var(--tab-tint) 34%, transparent);
	}
	.bar.redup .tab.on:not(.warna) {
		background: var(--bg-tab-selected-inactive);
	}
	.tab {
		flex: 0 1 auto;
		display: flex;
		align-items: center;
		gap: var(--space-1);
		height: var(--h-tab);
		max-width: 220px;
		padding: 0 var(--space-1) 0 var(--space-2);
		border-radius: var(--radius-tab);
		font-size: var(--fs-ui);
		color: var(--fg-secondary);
		cursor: default;
	}
	.tab:hover {
		background: var(--bg-tab-hover);
	}
	.tab.on {
		background: var(--bg-tab-selected);
		color: var(--fg-strong);
	}
	.name {
		min-width: 0;
	}
	.dot {
		flex: none;
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--fg-secondary);
	}
	.tab.on .dot {
		background: var(--fg-strong);
	}
	.warn {
		display: flex;
		color: var(--warning, #c7873a);
	}
	.x {
		flex: none;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 18px;
		height: 18px;
		border-radius: var(--radius-small);
		opacity: 0;
	}
	.tab:hover .x,
	.tab.on .x {
		opacity: 1;
	}
	.x.pin {
		opacity: 1;
	}
	.x:hover {
		background: var(--bg-hover);
	}
</style>
