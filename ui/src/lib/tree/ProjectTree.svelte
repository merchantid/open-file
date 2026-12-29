<!-- Panel project. Satu daftar datar dengan indentasi, seperti Tree milik OpenIDEA:
     tinggi baris --h-row, sorotan membulat --radius-row, chevron di kiri folder. -->
<script lang="ts">
	import Icon from '$lib/ui/Icon.svelte';
	import MenuEntri from '$lib/entri/MenuEntri.svelte';
	import {
		berkasBaru,
		folderBaru,
		gantiNama,
		hapus,
		hapusPermanen,
		type Entri,
		type Tanya
	} from '$lib/entri/aksi';
	import Rangka from '$lib/ui/Rangka.svelte';
	import FileIcon from '$lib/ui/FileIcon.svelte';
	import { app } from '$lib/store.svelte';
	import { basename, dirname, looksEditable, samePath } from '$lib/paths';
	import { isMac, namaTempatSampah } from '$lib/platform';
	import { buildRows, move, type Row } from './rows';

	interface Props {
		onaddfolder: () => void;
		onprompt: (opts: { title: string; label: string; value: string; ok: string }) => Promise<string | null>;
		onconfirm: (opts: { title: string; body: string; ok: string }) => Promise<boolean>;
	}
	let { onaddfolder, onprompt, onconfirm }: Props = $props();

	const rows = $derived(buildRows(app.roots, app.children, app.expanded));
	const at = $derived(rows.findIndex((r) => app.selected && samePath(r.path, app.selected)));

	let list = $state<HTMLElement>();
	let menu = $state<{ row: Row; x: number; y: number } | null>(null);

	/** Klik dua kali, atau Enter: yang benar-benar membuka sesuatu. Klik satu kali hanya memilih
	 *  barisnya — berkas tidak terbuka hanya karena mata Anda lewat di atasnya. */
	function activate(row: Row) {
		app.selected = row.path;
		if (row.isDir) {
			// Cabangnya tetap membuka-tutup seperti pohon mana pun, dan isinya sekalian tampil
			// sebagai kolom di area editor — pertanyaan "apa isi folder ini" dijawab di tempat
			// yang punya ruang untuk menjawabnya.
			app.openFolder(row.path);
			void app.toggleDir(row.path);
		} else void app.openFile(row.path);
	}

	function keydown(e: KeyboardEvent) {
		const tujuan = move(rows, at < 0 ? 0 : at, e.key);
		if (tujuan !== null) {
			e.preventDefault();
			app.selected = rows[tujuan]?.path ?? null;
			scrollToSelected();
			return;
		}
		const row = rows[at];
		if (!row) return;

		if (e.key === 'ArrowLeft' && row.isDir && row.open) {
			e.preventDefault();
			app.closeDir(row.path);
		} else if (e.key === 'ArrowRight' && row.isDir && !row.open) {
			e.preventDefault();
			void app.openDir(row.path);
		} else if (e.key === 'Enter') {
			e.preventDefault();
			activate(row);
		} else if (e.key === 'Delete' || (isMac && e.key === 'Backspace')) {
			e.preventDefault();
			// Shift menandai "tanpa Recycle Bin", kebiasaan yang sama dengan File Explorer.
			void (e.shiftKey ? hapusPermanen : hapus)(entri(row), tanya);
		} else if (e.key === 'F2') {
			e.preventDefault();
			void gantiNama(entri(row), tanya);
		}
	}

	function scrollToSelected() {
		queueMicrotask(() => list?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }));
	}

	// ---- aksi ----

	/** Dialog milik halaman, diteruskan ke aksi bersama. */
	const tanya: Tanya = { prompt: onprompt, confirm: onconfirm };

	/** Baris pohon sebagai entri biasa: yang membedakan baris root hanyalah `rootId`. */
	function entri(row: Row): Entri {
		return {
			path: row.path,
			name: row.name,
			isDir: row.isDir,
			rootId: row.kind === 'root' ? row.rootId : undefined,
			pinned: row.pinned
		};
	}

	function openMenu(e: MouseEvent, row: Row) {
		e.preventDefault();
		app.selected = row.path;
		menu = { row, x: e.clientX, y: e.clientY };
	}
</script>

<svelte:window onclick={() => (menu = null)} />

{#if !app.ready}
	<div class="muat" role="status" aria-label="Memuat folder">
		<Rangka lebar={['62%', '78%', '54%', '70%', '46%', '66%', '58%', '74%']} />
	</div>
{:else if app.roots.length === 0}
	<div class="kosong">
		<p>Belum ada folder yang dibuka.</p>
		<p class="muted">
			Buka berapa pun folder yang Anda mau — tanpa vault, tanpa index. Isi folder baru dibaca
			saat dibutuhkan saja.
		</p>
		<button class="tautan" onclick={onaddfolder}>Open folder…</button>
	</div>
{:else}
	<!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
	<ul
		class="tree"
		bind:this={list}
		role="tree"
		tabindex="0"
		aria-label="Project"
		onkeydown={keydown}
	>
		{#each rows as row (row.path)}
			<li role="none">
				<!-- Papan tik ditangani di `ul` pohon, supaya hanya ada satu titik fokus, seperti Tree di IDEA. -->
				<!-- svelte-ignore a11y_click_events_have_key_events -->
				<div
					class={['row', { warna: !!app.fileColors[row.path] }]}
					style:--row-tint={app.fileColors[row.path]
						? `var(--file-color-${app.fileColors[row.path]})`
						: undefined}
					role="treeitem"
					aria-selected={!!app.selected && samePath(row.path, app.selected)}
					aria-expanded={row.isDir ? row.open : undefined}
					tabindex="-1"
					style:padding-left="{6 + row.depth * 14}px"
					title={row.path}
					onclick={() => (row.isDir ? activate(row) : (app.selected = row.path))}
					oncontextmenu={(e) => openMenu(e, row)}
					ondblclick={() => activate(row)}
				>
					{#if row.isDir}
						<Icon name={row.open ? 'chevronDown' : 'chevronRight'} size={12} />
						<Icon name={row.open ? 'folderOpen' : 'folder'} />
					{:else}
						<span class="gutter"></span>
						<FileIcon nama={row.name} />
					{/if}

					<span
						class={[
							"name",
							"ellipsis",
							{
								root: row.kind === "root",
								dim: row.hidden,
								open: app.tabs.some((t) => samePath(t.path, row.path))
							}
						]}
					>
						{row.name}
					</span>

					<!-- Baris root menyebut jalurnya di sebelah nama, seperti di IDEA. -->
					{#if row.kind === 'root'}<span class="jalan ellipsis">{row.path}</span>{/if}

					{#if row.symlink}<span class="tag" title="Symlink">↪</span>{/if}
					{#if row.pinned}<Icon name="pin" size={12} />{/if}
					{#if app.busyDirs[row.path]}<span class="tag muted">…</span>{/if}
				</div>
			</li>
		{/each}
	</ul>
{/if}

{#if menu}
	<MenuEntri entri={entri(menu.row)} x={menu.x} y={menu.y} {tanya} onclose={() => (menu = null)} />
{/if}

<style>
	.tree {
		list-style: none;
		margin: 0;
		padding: var(--space-1) 0 0;
		outline: none;
	}
	.tree:focus-visible .row[aria-selected='true'] {
		box-shadow: inset 0 0 0 1px var(--focus-ring);
	}
	/* File Color: baris berkas yang diberi warna dirona tipis, seperti di pohon Project IDEA. */
	.row.warna:not([aria-selected='true']) {
		background: color-mix(in srgb, var(--row-tint) var(--file-tint-strength, 14%), transparent);
	}
	.gutter {
		flex: none;
		width: 12px;
	}
	.name {
		flex: 1;
	}
	.name.root {
		/* Namanya tidak ikut menyusut: yang dipotong lebih dulu jalurnya di sebelahnya. */
		flex: none;
		max-width: 60%;
		font-weight: 600;
		color: var(--fg-strong);
	}
	.name.dim {
		color: var(--fg-muted);
	}
	/* Berkas yang sedang terbuka di sebuah tab, seperti penanda file aktif di IDEA. */
	.name.open {
		color: var(--fg-strong);
	}
	.jalan {
		flex: 1 1 0;
		min-width: 0;
		margin-left: var(--space-1);
		color: var(--fg-subtle);
		font-size: var(--fs-small);
	}
	.tag {
		flex: none;
		font-size: var(--fs-tiny);
		color: var(--fg-muted);
	}

	.muat {
		padding: var(--space-3) 12px;
	}
	.kosong {
		padding: var(--space-4) 12px;
		font-size: var(--fs-ui);
		color: var(--fg-secondary);
	}
	.kosong p {
		margin: 0 0 var(--space-2);
	}
	.tautan {
		color: var(--accent);
		cursor: pointer;
		font-size: inherit;
	}
	.tautan:hover {
		text-decoration: underline;
	}

</style>
