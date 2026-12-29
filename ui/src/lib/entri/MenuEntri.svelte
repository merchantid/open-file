<!-- Menu konteks satu berkas atau folder. Muncul di posisi kursor, jadi ia tidak memakai
     `Menu.svelte` yang menggantung di bawah sebuah tombol.

     Ditulis sekali dan dipakai dua kali: baris pohon Project dan baris kolom folder. Keduanya
     menunjuk hal yang sama — sebuah jalur di disk — jadi menunya pun harus sama persis. -->
<script lang="ts">
	import Copy from '@lucide/svelte/icons/copy';
	import CopyPlus from '@lucide/svelte/icons/copy-plus';
	import Crosshair from '@lucide/svelte/icons/crosshair';
	import FilePlus from '@lucide/svelte/icons/file-plus';
	import FileText from '@lucide/svelte/icons/file-text';
	import FolderPlus from '@lucide/svelte/icons/folder-plus';
	import Pencil from '@lucide/svelte/icons/pencil';
	import Pin from '@lucide/svelte/icons/pin';
	import PinOff from '@lucide/svelte/icons/pin-off';
	import RefreshCw from '@lucide/svelte/icons/refresh-cw';
	import Scissors from '@lucide/svelte/icons/scissors';
	import ClipboardPaste from '@lucide/svelte/icons/clipboard-paste';
	import Trash from '@lucide/svelte/icons/trash';
	import Trash2 from '@lucide/svelte/icons/trash-2';
	import X from '@lucide/svelte/icons/x';
	import { app } from '$lib/store.svelte';
	import { namaTempatSampah } from '$lib/platform';
	import {
		berkasBaru,
		bisaTempel,
		folderBaru,
		gantiNama,
		hapus,
		hapusPermanen,
		targetDir,
		type Entri,
		type Tanya
	} from './aksi';

	let {
		entri,
		x,
		y,
		tanya,
		onclose
	}: { entri: Entri; x: number; y: number; tanya: Tanya; onclose: () => void } = $props();

	// Menu yang keluar dari tepi layar adalah menu yang butirnya tidak bisa diklik: klik kanan
	// di baris paling bawah sebuah kolom jatuh tepat di situ.
	let lebar = $state(0);
	let tinggi = $state(0);
	const kiri = $derived(Math.max(4, Math.min(x, window.innerWidth - lebar - 4)));
	const atas = $derived(Math.max(4, Math.min(y, window.innerHeight - tinggi - 4)));

	const root = $derived(entri.rootId !== undefined);
	const dir = $derived(targetDir(entri));
	const tempelBisa = $derived(bisaTempel(app.clip, dir));
</script>

<!-- Klik apa pun menutup menu; tombol di dalamnya sempat menjalankan onclick-nya sendiri dulu. -->
<svelte:window
	onclick={onclose}
	onkeydown={(e) => {
		if (e.key === 'Escape') onclose();
	}}
/>

<div
	class="menu"
	style:left="{kiri}px"
	style:top="{atas}px"
	role="menu"
	bind:clientWidth={lebar}
	bind:clientHeight={tinggi}
>
	{#if entri.isDir}
		<button role="menuitem" onclick={() => berkasBaru(entri, tanya)}>
			<FilePlus /><span>New file…</span>
		</button>
		<button role="menuitem" onclick={() => folderBaru(entri, tanya)}>
			<FolderPlus /><span>New folder…</span>
		</button>
	{:else}
		<button role="menuitem" onclick={() => app.openFile(entri.path)}>
			<FileText /><span>Open</span>
		</button>
		<button role="menuitem" onclick={() => berkasBaru(entri, tanya)}>
			<FilePlus /><span>New file here…</span>
		</button>
	{/if}
	<hr />

	<!-- Potong/Salin/Tempel bekerja seperti di File Explorer: yang ditunjuk masuk papan klip
	     aplikasi ini, dan Tempel di folder mana pun yang terbuka memindahkan atau menyalinnya. -->
	<button role="menuitem" onclick={() => (app.clip = { path: entri.path, isDir: entri.isDir, cut: true })}>
		<Scissors /><span>Cut</span>
	</button>
	<button role="menuitem" onclick={() => (app.clip = { path: entri.path, isDir: entri.isDir, cut: false })}>
		<Copy /><span>Copy</span>
	</button>
	<button role="menuitem" disabled={!tempelBisa} onclick={() => app.paste(dir)}>
		<ClipboardPaste /><span>Paste</span>
	</button>
	{#if !root}
		<button role="menuitem" onclick={() => app.duplicate(entri.path, entri.isDir)}>
			<CopyPlus /><span>Duplicate</span>
		</button>
	{/if}
	<hr />

	<button role="menuitem" onclick={() => navigator.clipboard.writeText(entri.path)}>
		<Copy /><span>Copy path</span>
	</button>
	<button role="menuitem" onclick={() => app.revealPath(entri.path)}>
		<Crosshair /><span>Select in Project</span>
	</button>
	{#if !root}
		<button role="menuitem" onclick={() => gantiNama(entri, tanya)}>
			<Pencil /><span>Rename…</span>
		</button>
	{/if}
	{#if root}
		<button role="menuitem" onclick={() => app.setPinned(entri.rootId!, !entri.pinned)}>
			{#if entri.pinned}<PinOff />{:else}<Pin />{/if}
			<span>{entri.pinned ? 'Unpin' : 'Pin to top'}</span>
		</button>
	{/if}
	<button role="menuitem" onclick={() => app.refreshDir(dir)}>
		<RefreshCw /><span>Reload</span>
	</button>
	<hr />

	<!-- Menutup folder utama bukan menghapusnya: ikonnya pun bukan tong sampah. -->
	<button role="menuitem" class="bahaya" onclick={() => hapus(entri, tanya)}>
		{#if root}<X />{:else}<Trash2 />{/if}
		<span>{root ? 'Close folder' : `Move to ${namaTempatSampah}`}</span>
	</button>
	{#if !root}
		<!-- Hapus betulan. Dialognya yang mengatakan "tidak bisa dikembalikan", bukan menunya —
		     butir menu yang panjang justru lebih sering salah baca daripada salah klik. -->
		<button role="menuitem" class="bahaya" onclick={() => hapusPermanen(entri, tanya)}>
			<Trash /><span>Delete permanently</span>
		</button>
	{/if}
</div>

<style>
	.menu {
		position: fixed;
		z-index: var(--z-popup);
		min-width: 190px;
		padding: var(--space-1);
		border-radius: var(--radius-popup);
		background: var(--bg-popup);
		box-shadow:
			0 0 0 1px var(--border-popup),
			0 8px 28px #0005;
	}
	.menu button {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		width: 100%;
		height: var(--h-list-row);
		padding: 0 var(--space-2);
		border-radius: var(--radius-row);
		text-align: left;
		font-size: var(--fs-ui);
		color: var(--fg);
	}
	.menu :global(.lucide) {
		flex: none;
		width: 16px;
		height: 16px;
		color: var(--icon-color, var(--fg-icon));
		stroke-width: 1.5;
	}
	.menu button:hover:not(:disabled) {
		background: var(--bg-selected);
		color: var(--fg-strong);
	}
	.menu button:disabled {
		color: var(--fg-subtle);
		cursor: default;
	}
	/* Butir yang membuang sesuatu: sorotannya sama dengan butir lain, yang berubah warnanya
	   teks dan ikon. Latar merah selebar menu lebih mirip galat daripada pilihan. */
	.menu button.bahaya:hover:not(:disabled),
	.menu button.bahaya:hover:not(:disabled) :global(.lucide) {
		color: var(--error, #d8504a);
	}
	.menu hr {
		margin: var(--space-1) var(--space-2);
		border: 0;
		border-top: 1px solid var(--border-popup);
	}
</style>
