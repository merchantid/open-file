<!-- Buka folder, atau satu berkas di dalamnya. Satu-satunya tempat UI boleh melihat ke luar
     folder yang sudah dibuka — lihat `server-rs/src/services/places.rs`, yang menjelaskan
     kenapa pengecualian itu ada.

     Bentuknya kolom berantai (Miller columns), seperti Finder dan seperti Orbit Lite: satu
     daftar cuma bisa bilang "Anda ada di sini", sedangkan kolom juga menunjukkan apa yang ada
     di samping tiap belokan yang membawa ke sini. Salah belok jadi murah — tetangga yang
     sebenarnya Anda maksud masih di layar, satu baris di kolom yang tidak pernah ditinggalkan. -->
<script lang="ts">
	import Button from '$lib/ui/Button.svelte';
	import Dialog from '$lib/ui/Dialog.svelte';
	import FileIcon from '$lib/ui/FileIcon.svelte';
	import Icon from '$lib/ui/Icon.svelte';
	import Input from '$lib/ui/Input.svelte';
	import { call, type Column, type Suggestion } from '$lib/rpc';
	import { basename, dirname, samePath, sep } from '$lib/paths';
	import { app } from '$lib/store.svelte';

	/** Folder dan berkas dipakai dalam satu daftar supaya papan tik cuma punya satu kursor.
	 *  `dir` yang membedakan apa yang terjadi saat dibuka. */
	type Entri = Suggestion & { dir: boolean };

	let { onclose }: { onclose: () => void } = $props();

	let input = $state('');
	// Contoh di kotak yang kosong. Diambil dari folder rumah yang dikirim server, jadi bentuknya
	// ikut sistem yang sedang dipakai — `C:\\…` hanya benar di Windows.
	let rumah = $state('');
	let kolom = $state<Column[]>([]);
	let tempat = $state<Suggestion[]>([]);
	let at = $state(-1);
	let strip = $state<HTMLElement>();
	let timer: ReturnType<typeof setTimeout> | undefined;
	let nomor = 0;

	/** Kolom terakhir adalah yang sedang dibaca, dan satu-satunya yang dimasuki papan tik. */
	const baris = $derived<Entri[]>(entri(kolom[kolom.length - 1]));
	const kursor = $derived(baris[at]);
	/** Folder yang sedang dibuka kolom terakhir — yang ditambahkan tombol Open. */
	const sini = $derived(kolom[kolom.length - 1]?.dir ?? '');

	function entri(k: Column | undefined): Entri[] {
		if (!k) return [];
		// Folder dulu, baru berkas — urutan yang sama dengan pohonnya.
		return [...k.dirs.map((d) => ({ ...d, dir: true })), ...k.files.map((f) => ({ ...f, dir: false }))];
	}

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

	// Kolom paling kanan adalah tempat Anda bekerja, jadi itu yang harus kelihatan: kolom baru
	// yang muncul di luar tepi kanan adalah kolom yang tidak ada yang tahu sudah muncul. Dan di
	// kolom di belakangnya, baris yang dilalui path harus ikut terlihat — menyusuri rantai yang
	// panjang kalau tidak akan meninggalkan baris asal Anda tergulir di luar pandangan.
	$effect(() => {
		void kolom;
		if (!strip) return;
		strip.scrollLeft = strip.scrollWidth;
		for (const el of strip.querySelectorAll('.jalur')) el.scrollIntoView({ block: 'nearest' });
	});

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

	/** Baris yang dilalui path: folder kolom berikutnya. Itu yang menggambar jejaknya. */
	function dijalur(i: number, path: string): boolean {
		return kolom[i + 1] ? samePath(kolom[i + 1].dir, path) : false;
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
		<Input bind:value={input} oninput={lengkapi} onkeydown={keydown} mono placeholder={rumah} />

		{#if tempat.length > 0}
			<div class="tempat">
				{#each tempat as p (p.path)}
					<button class="pil" onclick={() => masuk(p.path)} title={p.path}>{p.name}</button>
				{/each}
			</div>
		{/if}
	</div>

	<div class="strip" bind:this={strip}>
		{#each kolom as k, i (k.dir)}
			{@const akhir = i === kolom.length - 1}
			<div class="kolom">
				<div class="kepala ellipsis" title={k.dir}>{samePath(k.dir, rumah) ? '~' : basename(k.dir)}</div>
				<ul class="daftar" role="listbox" aria-label={k.dir}>
					{#each entri(k) as s, j (s.path)}
						<!-- Tombol papan tik ada di kotak isian: daftar ini digerakkan dari sana, bukan
						     difokus sendiri. Klik pun tidak boleh mengambil kursor teks dari kotak itu. -->
						<!-- svelte-ignore a11y_click_events_have_key_events -->
						<li
							class={['row', { jalur: dijalur(i, s.path) }]}
							role="option"
							aria-selected={akhir && j === at}
							tabindex="-1"
							title={s.path}
							onmouseenter={() => akhir && (at = j)}
							onmousedown={(e) => e.preventDefault()}
							onclick={() => (s.dir ? masuk(s.path) : buka(s))}
							ondblclick={() => buka(s)}
						>
							{#if s.dir}
								<Icon name="folder" />
							{:else}
								<FileIcon nama={s.name} />
							{/if}
							<span class="ellipsis">{s.name}</span>
							{#if s.dir}
								<span class="spacer"></span>
								<Icon name="chevronRight" size={12} />
							{/if}
						</li>
					{:else}
						<li class="kosong muted">Tidak ada apa-apa di sini</li>
					{/each}
				</ul>
				{#if k.truncated}
					<!-- Daftar yang dipotong diam-diam adalah daftar yang berbohong: folder dengan
					     ribuan anak tidak dikirim seluruhnya, dan mengetik namanya yang menyaringnya. -->
					<div class="potong muted">Terlalu banyak — ketik untuk menyaring</div>
				{/if}
			</div>
		{/each}
	</div>
	</div>

	{#snippet footer()}
		<span class="petunjuk muted">⏎ open · ← → move · klik folder untuk masuk</span>
		<Button onclick={onclose}>Cancel</Button>
		<Button kind="primary" onclick={() => buka(kursor ?? (sini || input))}>Open</Button>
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
	.atas :global(input) {
		width: 100%;
	}
	.tempat {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-1);
		margin-top: var(--space-2);
	}
	.pil {
		height: var(--h-control-small);
		padding: 0 10px;
		border-radius: var(--radius-control);
		background: var(--bg-button);
		box-shadow: inset 0 0 0 1px var(--border-button);
		font-size: var(--fs-small);
		color: var(--fg);
	}
	.pil:hover {
		background: var(--bg-hover);
	}
	/* Kolomnya menggulir mendatar; yang paling kanan selalu digeser ke dalam layar. */
	.strip {
		flex: 1;
		min-height: 0;
		display: flex;
		overflow-x: auto;
		border-top: 1px solid var(--border-popup);
		background: var(--bg-input);
	}
	.kolom {
		flex: none;
		width: 232px;
		min-width: 0;
		display: flex;
		flex-direction: column;
		border-right: 1px solid var(--border-popup);
	}
	.kepala {
		flex: none;
		padding: 6px 10px;
		border-bottom: 1px solid var(--border-popup);
		font-size: var(--fs-tiny);
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--fg-faint);
	}
	.daftar {
		flex: 1;
		min-height: 0;
		list-style: none;
		margin: 0;
		padding: var(--space-1);
		overflow-y: auto;
	}
	/* Dua sorotan, dua pertanyaan berbeda: `jalur` adalah baris yang dilalui path — tetap
	   menyala di tiap kolom di belakang Anda — sedangkan sorot `aria-selected` dari `.row`
	   adalah tempat papan tiknya, dan cuma kolom terakhir yang punya. */
	.row.jalur {
		background: var(--bg-hover);
	}
	.potong {
		flex: none;
		padding: 4px 10px;
		border-top: 1px solid var(--border-popup);
		font-size: var(--fs-tiny);
	}
	.kosong {
		padding: 8px 10px;
		font-size: var(--fs-small);
	}
	.petunjuk {
		margin-right: auto;
		font-size: var(--fs-tiny);
	}
</style>
