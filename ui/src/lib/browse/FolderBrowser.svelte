<!-- Isi sebuah folder di area editor, sebagai rantai kolom — tampilan yang sama persis dengan
     dialog "Open file or folder", karena pertanyaannya memang sama: apa isi folder ini, dan
     apa yang ada di sebelah tiap belokan yang membawa ke sini.

     Isi satu tab folder — dibuka dengan mengklik folder di pohon Project. Menyusuri kolomnya
     menggeser tab itu ke folder lain, jadi nama di tab selalu folder yang sedang dilihat, dan
     Esc menutup tabnya seperti menutup berkas. -->
<script lang="ts">
	import Columns from './Columns.svelte';
	import MenuEntri from '$lib/entri/MenuEntri.svelte';
	import type { Entri as EntriAksi, Tanya } from '$lib/entri/aksi';
	import { entri, type Entri } from './kolom';
	import { call, type Column } from '$lib/rpc';
	import { basename, dirname, inside, samePath, sep } from '$lib/paths';
	import { app } from '$lib/store.svelte';

	let {
		dir,
		tanya,
		onnavigate,
		onclose
	}: { dir: string; tanya: Tanya; onnavigate: (ke: string) => void; onclose: () => void } =
		$props();

	/** Menu konteks baris kolom — yang sama persis dengan menu di pohon Project. */
	let menu = $state<{ entri: EntriAksi; x: number; y: number } | null>(null);

	let kolom = $state<Column[]>([]);
	let at = $state(-1);
	let wadah = $state<HTMLElement>();
	let nomor = 0;

	/** Root yang memuat folder ini. Rantainya dipotong di situ: kolom di atas root adalah
	 *  folder yang tidak dibuka siapa pun di jendela ini, dan tidak ada gunanya ditelusuri. */
	const root = $derived(
		app.roots.find((r) => samePath(dir, r.path) || inside(dir, r.path))?.path ?? null
	);
	const baris = $derived(kolom[kolom.length - 1]);
	const kursor = $derived(at >= 0 ? entri(baris)[at] : undefined);

	$effect(() => {
		const tujuan = dir;
		// Tombol muat ulang di bilah judul: kolomnya ikut dibaca lagi dari disk.
		void app.nonceBrowse;
		void (async () => {
			const saya = ++nomor;
			try {
				const hasil = await call('pathColumns', { input: tujuan + sep(tujuan) });
				if (saya !== nomor) return;
				// Dipotong di sisi sini, bukan di server: servernya menjawab pertanyaan yang sama
				// untuk dialog, yang justru harus bisa keluar dari root mana pun.
				const r = app.roots.find((x) => samePath(tujuan, x.path) || inside(tujuan, x.path))?.path;
				kolom = r ? hasil.columns.filter((k) => samePath(k.dir, r) || inside(k.dir, r)) : hasil.columns;
				at = -1;
			} catch {
				if (saya === nomor) kolom = [];
			}
		})();
	});

	// Panah baru berarti apa-apa kalau papan tiknya ada di sini.
	$effect(() => {
		wadah?.focus();
	});

	/** Pindah folder = tabnya yang pindah, bukan keadaan tersembunyi di dalam komponen ini.
	 *  Dengan begitu nama di tab selalu folder yang sedang dilihat. */
	function masuk(path: string) {
		onnavigate(path);
	}

	function naik() {
		if (!root || samePath(dir, root)) return;
		const induk = dirname(dir);
		if (induk && !samePath(induk, dir)) masuk(induk);
	}

	async function buka(e: Entri) {
		if (e.dir) masuk(e.path);
		else await app.openFile(e.path);
	}

	function keydown(ev: KeyboardEvent) {
		// Esc saat menu konteks terbuka hanya menutup menunya; menutup tab sekalian akan
		// membuang dua hal dengan satu tekan.
		if (menu) return;
		const rows = entri(baris);
		if (ev.key === 'ArrowDown') {
			ev.preventDefault();
			at = Math.min(at + 1, rows.length - 1);
		} else if (ev.key === 'ArrowUp') {
			ev.preventDefault();
			at = Math.max(at - 1, -1);
		} else if (ev.key === 'ArrowLeft') {
			ev.preventDefault();
			naik();
		} else if (ev.key === 'ArrowRight' && kursor?.dir) {
			ev.preventDefault();
			masuk(kursor.path);
		} else if (ev.key === 'Enter' && kursor) {
			ev.preventDefault();
			void buka(kursor);
		} else if (ev.key === 'Escape') {
			ev.preventDefault();
			onclose();
		}
	}
</script>

<!-- Panelnya sendiri yang difokus: tidak ada kotak isian di sini, jadi panah dan Enter harus
     punya tempat untuk mendarat. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="browse" bind:this={wadah} role="group" aria-label="Isi folder {basename(dir)}" tabindex="-1" onkeydown={keydown}>
	<Columns
		{kolom}
		{at}
		onhover={(i) => (at = i)}
		onpick={(e) => e.dir && masuk(e.path)}
		ondouble={(e) => void buka(e)}
		oncontext={(e, ev) => {
			ev.preventDefault();
			menu = { entri: { path: e.path, name: e.name, isDir: e.dir }, x: ev.clientX, y: ev.clientY };
		}}
	/>

	{#if menu}
		<MenuEntri entri={menu.entri} x={menu.x} y={menu.y} {tanya} onclose={() => (menu = null)} />
	{/if}

	<div class="kaki muted">
	<span class="ellipsis" title={dir}>{dir}</span>
		<span class="spacer"></span>
		<span>klik 2× / ⏎ open · ← → move · Esc tutup</span>
	</div>
</div>

<style>
	.browse {
		flex: 1;
		/* Garis yang memisahkannya dari bilah tab di atasnya — tanpa ini kolomnya terbaca
		   sebagai lanjutan tab, bukan sebagai isi tab. */
		border-top: 1px solid var(--border-popup);
		min-height: 0;
		min-width: 0;
		display: flex;
		flex-direction: column;
		outline: none;
	}
	.kaki {
		flex: none;
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: 4px 10px;
		border-top: 1px solid var(--border-popup);
		font-size: var(--fs-tiny);
	}
</style>
