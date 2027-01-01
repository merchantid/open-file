<!-- Buka folder, atau satu berkas di dalamnya. Satu-satunya tempat UI boleh melihat ke luar
     folder yang sudah dibuka — lihat `server-rs/src/services/places.rs`, yang menjelaskan
     kenapa pengecualian itu ada.

     Bentuknya kolom berantai (Miller columns), seperti Finder dan seperti Orbit Lite: satu
     daftar cuma bisa bilang "Anda ada di sini", sedangkan kolom juga menunjukkan apa yang ada
     di samping tiap belokan yang membawa ke sini. Salah belok jadi murah — tetangga yang
     sebenarnya Anda maksud masih di layar, satu baris di kolom yang tidak pernah ditinggalkan. -->
<script lang="ts">
	// Kotak isian dan tombolnya memakai komponen shadcn-svelte yang sudah ada di
	// `components/ui` — token warnanya dipetakan ke token Islands di `styles/shadcn.css`, jadi
	// semuanya ikut berganti waktu temanya diganti, dan cincin fokusnya setipis yang lain.
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import Clock from '@lucide/svelte/icons/clock';
	import Folder from '@lucide/svelte/icons/folder';
	import Columns from '$lib/browse/Columns.svelte';
	import { entri, type Entri } from '$lib/browse/kolom';
	import Dialog from '$lib/ui/Dialog.svelte';
	import { call, type Column, type Suggestion } from '$lib/rpc';
	import { dirname, samePath, sep } from '$lib/paths';
	import { app } from '$lib/store.svelte';

	let { onclose }: { onclose: () => void } = $props();

	let input = $state('');
	// Contoh di kotak yang kosong. Diambil dari folder rumah yang dikirim server, jadi bentuknya
	// ikut sistem yang sedang dipakai — `C:\\…` hanya benar di Windows.
	let rumah = $state('');
	let kolom = $state<Column[]>([]);
	let tempat = $state<Suggestion[]>([]);
	/** Folder yang pernah dibuka, terbaru di depan — dari server, jadi yang ditutup pun ada. */
	let riwayat = $state<Suggestion[]>([]);
	let at = $state(-1);
	let timer: ReturnType<typeof setTimeout> | undefined;
	let nomor = 0;

	/** Kolom terakhir adalah yang sedang dibaca, dan satu-satunya yang dimasuki papan tik. */
	const baris = $derived<Entri[]>(entri(kolom[kolom.length - 1]));
	const kursor = $derived(baris[at]);
	/** Folder yang sedang dibuka kolom terakhir — yang ditambahkan tombol Open. */
	const sini = $derived(kolom[kolom.length - 1]?.dir ?? '');

	$effect(() => {
		void (async () => {
			try {
				const p = await call('listPlaces');
				tempat = p.places;
				riwayat = p.recents;
				rumah = p.home;
				masuk(p.home);
			} catch {
				/* store yang melaporkan */
			}
		})();
	});

	/** Turun ke sebuah folder: path diakhiri pemisah, jadi kolom terakhir mendaftar isinya
	 *  penuh, bukan disaring oleh nama folder itu sendiri. */
	function masuk(dir: string) {
		input = dir.endsWith(sep(dir)) ? dir : dir + sep(dir);
		lengkapi();
	}

	function lengkapi() {
		clearTimeout(timer);
		const nilai = input;
		timer = setTimeout(async () => {
			const saya = ++nomor;
			try {
				const hasil = await call('pathColumns', { input: nilai });
				if (saya === nomor) {
					kolom = hasil.columns;
					at = -1;
				}
			} catch {
				if (saya === nomor) kolom = [];
			}
		}, 100);
	}

	/** Yang diketik sendiri tidak membawa jenisnya; dicocokkan ke isi kolom terakhir, yang
	 *  memang folder tempat path itu berada. Tidak ketemu = dianggap folder, dan server yang
	 *  menolaknya dengan pesan yang jelas. */
	async function buka(e: Entri | string) {
		const path = (typeof e === 'string' ? e : e.path).trim();
		if (!path) return;
		const dir = typeof e === 'string' ? (baris.find((s) => samePath(s.path, path))?.dir ?? true) : e.dir;
		onclose();
		if (dir) await app.addRoot(path);
		else await app.openPath(path);
	}

	function naik() {
		const induk = dirname(sini);
		if (induk && !samePath(induk, sini)) masuk(induk);
	}

	function keydown(e: KeyboardEvent) {
		const akhir =
			e.currentTarget instanceof HTMLInputElement
				? e.currentTarget.selectionStart === input.length && e.currentTarget.selectionEnd === input.length
				: true;

		if (e.key === 'ArrowDown') {
			e.preventDefault();
			at = Math.min(at + 1, baris.length - 1);
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			at = Math.max(at - 1, -1);
		} else if (akhir && e.key === 'ArrowLeft' && input.endsWith(sep(input))) {
			// Di ujung kotak, panah tidak punya teks lagi untuk dilewati — di situlah ia boleh
			// berpindah folder. Tanpa syarat itu, `←` tidak bisa lagi membetulkan salah ketik.
			e.preventDefault();
			naik();
		} else if (akhir && e.key === 'ArrowRight' && kursor?.dir) {
			e.preventDefault();
			masuk(kursor.path);
		} else if (e.key === 'Tab' && kursor?.dir) {
			// Tab melengkapi tanpa membuka, supaya bisa turun lagi satu tingkat.
			e.preventDefault();
			masuk(kursor.path);
		} else if (e.key === 'Enter') {
			e.preventDefault();
			void buka(kursor ?? input);
		}
	}
</script>

<Dialog title="Open file or folder" {onclose} width="1000px" height="min(72vh, 560px)" center bleed>
	<div class="wadah">
	<!-- Tempat-tempat di satu sisi, berurut dari yang paling pribadi: ke mana Anda baru saja
	     pergi, apa yang sudah terbuka, lalu tempat yang sama setiap hari. Riwayat duluan karena
	     cuma daftar itu yang tumbuh dari kebiasaan Anda — dua yang lain tidak pernah berubah.
	     Klik tidak boleh mengambil kursor teks dari kotak path: papan tik yang menyetir. -->
	<nav class="rail">
		{#snippet daftar(judul: string, isi: { path: string; name: string }[], jam: boolean)}
			{#if isi.length > 0}
				<p class="seksi">{judul}</p>
				{#each isi as t (t.path)}
					<button
						class={['baris', { kini: samePath(t.path, sini) }]}
						type="button"
						title={t.path}
						onmousedown={(e) => e.preventDefault()}
						onclick={() => masuk(t.path)}
					>
						{#if jam}<Clock size={13} />{:else}<Folder size={13} />{/if}
						<span class="ellipsis">{t.name}</span>
					</button>
				{/each}
			{/if}
		{/snippet}
		{@render daftar('Recent', riwayat, true)}
		{@render daftar('In the sidebar', app.roots, false)}
		{@render daftar('Places', tempat, false)}
	</nav>

	<div class="isi">
	<div class="atas">
		<Input
			bind:value={input}
			oninput={lengkapi}
			onkeydown={keydown}
			placeholder={rumah}
			spellcheck={false}
			autocomplete="off"
			aria-label="Path"
			class="h-[var(--h-field)] w-full rounded-[var(--radius-control)] border-[var(--border-button)]
			       bg-[var(--bg-field)] px-2 font-mono text-[0.8125rem] shadow-none
			       focus-visible:border-ring focus-visible:ring-1 focus-visible:ring-ring/40"
		/>
	</div>

	<Columns
		{kolom}
		{at}
		{rumah}
		jagafokus
		onhover={(i) => (at = i)}
		onpick={(e) => (e.dir ? masuk(e.path) : buka(e))}
		ondouble={(e) => buka(e)}
	/>
	</div>
	</div>

	{#snippet footer()}
		<span class="petunjuk muted">⏎ open · ← → move · klik folder untuk masuk</span>
		<Button variant="outline" onclick={onclose}>Cancel</Button>
		<Button onclick={() => buka(kursor ?? (sini || input))}>Open</Button>
	{/snippet}
</Dialog>

<style>
	.wadah {
		display: flex;
		height: 100%;
		min-height: 0;
	}
	.isi {
		flex: 1;
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
	}
	.rail {
		flex: none;
		width: 186px;
		overflow-y: auto;
		padding: 0 var(--space-1) var(--space-2);
		border-right: 1px solid var(--border-popup);
		background: var(--bg-input);
	}
	.seksi {
		margin: var(--space-2) 0 2px;
		padding: 0 8px;
		font-size: var(--fs-tiny);
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--fg-faint);
	}
	.baris {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		width: 100%;
		padding: 4px 8px;
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		color: var(--fg);
		font: inherit;
		font-size: var(--fs-small);
		text-align: left;
		cursor: default;
	}
	.baris :global(svg) {
		flex: none;
		color: var(--fg-faint);
	}
	.baris:hover {
		background: var(--bg-hover);
	}
	.baris.kini {
		background: var(--bg-selected, var(--bg-hover));
	}
	.atas {
		flex: none;
		padding: 0 14px 10px;
	}
	/* Garis dan permukaannya milik dialog ini, bukan milik kolomnya. */
	.isi :global(.strip) {
		border-top: 1px solid var(--border-popup);
		background: var(--bg-input);
	}
	.petunjuk {
		margin-right: auto;
		font-size: var(--fs-tiny);
	}
</style>
