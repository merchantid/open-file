<!-- Buka folder, atau satu berkas di dalamnya. Satu-satunya tempat UI boleh melihat ke luar
     folder yang sudah dibuka — lihat `server-rs/src/services/places.rs`, yang menjelaskan
     kenapa pengecualian itu ada.

     Bentuknya kolom berantai (Miller columns), seperti Finder dan seperti Orbit Lite: satu
     daftar cuma bisa bilang "Anda ada di sini", sedangkan kolom juga menunjukkan apa yang ada
     di samping tiap belokan yang membawa ke sini. Salah belok jadi murah — tetangga yang
     sebenarnya Anda maksud masih di layar, satu baris di kolom yang tidak pernah ditinggalkan. -->
<script lang="ts">
	// Kotak isian, tombol, dan pil tempat memakai komponen shadcn-svelte yang sudah ada di
	// `components/ui` — token warnanya dipetakan ke token Islands di `styles/shadcn.css`, jadi
	// semuanya ikut berganti waktu temanya diganti, dan cincin fokusnya setipis yang lain.
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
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

<Dialog title="Open file or folder" {onclose} width="880px" height="min(72vh, 560px)" center bleed>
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

		{#if tempat.length > 0}
			<div class="tempat">
				{#each tempat as p (p.path)}
					<!-- Klik tidak boleh mengambil kursor teks dari kotak di atas: papan tik yang
					     menyetir halaman ini. -->
					<Button
						variant="outline"
						size="xs"
						title={p.path}
						onmousedown={(e) => e.preventDefault()}
						onclick={() => masuk(p.path)}
					>
						{p.name}
					</Button>
				{/each}
			</div>
		{/if}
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

	{#snippet footer()}
		<span class="petunjuk muted">⏎ open · ← → move · klik folder untuk masuk</span>
		<Button variant="outline" onclick={onclose}>Cancel</Button>
		<Button onclick={() => buka(kursor ?? (sini || input))}>Open</Button>
	{/snippet}
</Dialog>

<style>
	.isi {
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 0;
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
	.tempat {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
		margin-top: var(--space-2);
	}
	.petunjuk {
		margin-right: auto;
		font-size: var(--fs-tiny);
	}
</style>
