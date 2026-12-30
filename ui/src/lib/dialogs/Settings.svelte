<!-- Pengaturan, mengikuti dialog Settings OpenIDEA: pohon halaman di kiri dengan kotak cari di
     atasnya, remah-remah dan tautan Reset di kepala halaman, lalu OK / Cancel / Apply di kaki.

     Kontrolnya dari shadcn-svelte (Select, Checkbox, Input, Button) dengan token Islands, jadi
     warnanya ikut tema sementara ukurannya tetap ukuran medan IDEA (28px).

     Berbeda dari versi sebelumnya, perubahan di sini tidak langsung ditulis ke disk: nilainya
     dipasang ke app.settings supaya tema dan ukuran huruf langsung kelihatan, tapi baru
     disimpan saat OK atau Apply. Cancel (dan Esc) mengembalikan nilai saat dialog dibuka.
     Karena itu tiap sakelar di sini tetap harus punya nilai bawaan di Rust, supaya berkas
     pengaturan lama tetap terbaca setelah versi baru. -->
<script lang="ts">
	import { setContext, tick } from 'svelte';
	import Icon from '$lib/ui/Icon.svelte';
	import Dialog from '$lib/ui/Dialog.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { app } from '$lib/store.svelte';
	import { call, type Settings } from '$lib/rpc';
	import { lebihBaru, slugRepo } from '$lib/version';
	import Section from './settings/Section.svelte';
	import Row from './settings/Row.svelte';
	import Toggle from './settings/Toggle.svelte';
	import Choice from './settings/Choice.svelte';
	import Num from './settings/Num.svelte';
	import {
		HALAMAN,
		KUNCI_CARI,
		cariHalaman,
		cocokHalaman,
		jalur,
		ratakan,
		saring,
		type Halaman,
		type KunciSetting,
		type Pencarian
	} from './settings/pages';
	import '$lib/styles/settings.css';

	let { onclose }: { onclose: () => void } = $props();

	// Nama temanya sama dengan atribut `data-theme` di tokens.css OpenIDEA.
	const TEMA = [
		{ value: 'light', label: 'Islands Light' },
		{ value: 'dark', label: 'Islands Dark' },
		{ value: 'dark-hc', label: 'Islands Dark High Contrast' }
	];
	const MODE_MD = [
		{ value: 'code', label: 'Code — teks markdown' },
		{ value: 'builder', label: 'Builder — dokumen' }
	];

	/** Nilai saat dialog dibuka; jadi acuan "belum disimpan", Reset, dan Cancel. */
	let dasar = $state<Settings>({ ...app.settings });
	let menyimpan = $state(false);
	let galat = $state<string | null>(null);

	let cari = $state('');
	const HALAMAN_AWAL = 'appearance';
	let halamanId = $state(HALAMAN_AWAL);
	let tutup = $state<Record<string, boolean>>({});

	/** Riwayat halaman, untuk tombol ← → di kepala halaman seperti di IDEA. */
	let riwayat = $state<string[]>([HALAMAN_AWAL]);
	let indeks = $state(0);

	const KUNCI_LEBAR = 'open-file.settings.sidebar';
	/** Lebar sidebar dalam persen; batasnya sama dengan splitter OpenIDEA. */
	let lebar = $state(bacaLebar());

	function bacaLebar(): number {
		if (typeof localStorage === 'undefined') return 22.5;
		const n = Number(localStorage.getItem(KUNCI_LEBAR));
		return Number.isFinite(n) && n >= 16 && n <= 40 ? n : 22.5;
	}

	const kunciSemua = $derived(Object.keys(dasar) as KunciSetting[]);
	const berubah = $derived(kunciSemua.filter((k) => app.settings[k] !== dasar[k]));
	const halamanKotor = $derived(
		new Set(ratakan(HALAMAN).filter((h) => h.kunci?.some((k) => berubah.includes(k))).map((h) => h.id))
	);

	const pohon = $derived(saring(HALAMAN, cari));
	const tampil = $derived(ratakan(pohon).filter((h) => terlihat(h.id)));
	const aktif = $derived(cariHalaman(halamanId));
	const remah = $derived(jalur(halamanId));
	const kotor = $derived(halamanKotor.has(halamanId));

	// Dibagikan ke Row/Toggle/Section: teks yang sedang dicari, supaya labelnya bisa disorot dan
	// baris yang cocok tetap terang di atas kerudung halaman.
	setContext<Pencarian>(KUNCI_CARI, {
		get q() {
			return cari;
		},
		cocok: (label: string) => {
			const q = cari.trim().toLowerCase();
			return q.length > 0 && label.toLowerCase().includes(q);
		}
	});

	/** Grup dianggap terbuka kecuali ditutup sendiri; saat mencari semuanya dibuka. */
	function dibuka(h: Halaman): boolean {
		return cari.trim().length > 0 || !tutup[h.id];
	}

	/** Apakah barisnya ikut tampil di pohon — anak dari grup yang tertutup tidak. */
	function terlihat(id: string): boolean {
		const j = jalur(id);
		return j.slice(0, -1).every((induk) => dibuka(induk));
	}

	/** Satu-satunya jalan berpindah halaman, supaya tiap perpindahan tercatat di riwayat. */
	function keHalaman(id: string) {
		if (id === halamanId) return;
		halamanId = id;
		riwayat = [...riwayat.slice(0, indeks + 1), id];
		indeks = riwayat.length - 1;
	}

	function pilih(h: Halaman) {
		keHalaman(h.id);
	}

	function lompat(arah: 1 | -1) {
		const n = indeks + arah;
		if (n < 0 || n >= riwayat.length) return;
		indeks = n;
		halamanId = riwayat[n];
	}

	function pindah(arah: 1 | -1) {
		if (tampil.length === 0) return;
		const i = tampil.findIndex((h) => h.id === halamanId);
		const n = Math.min(tampil.length - 1, Math.max(0, (i < 0 ? 0 : i) + arah));
		keHalaman(tampil[n].id);
	}

	async function ubahCari(teks: string) {
		cari = teks;
		await tick();
		// Halaman yang sedang dibuka bisa tersaring habis. Yang dipilih berikutnya adalah
		// halaman yang isinya sendiri cocok, bukan induk yang cuma kebetulan punya anak cocok.
		if (teks.trim() && !tampil.some((h) => h.id === halamanId) && tampil.length) {
			keHalaman((tampil.find((h) => cocokHalaman(h, teks) && !h.anak) ?? tampil[0]).id);
		}
	}

	/** Menggeser batas sidebar; lebarnya diingat seperti `openidea.settings.layout` di sana. */
	function mulaiGeser(e: PointerEvent) {
		const layout = (e.currentTarget as HTMLElement).parentElement;
		if (!layout) return;
		const kotak = layout.getBoundingClientRect();
		const geser = (ev: PointerEvent) => {
			lebar = Math.min(40, Math.max(16, ((ev.clientX - kotak.left) / kotak.width) * 100));
		};
		const selesai = () => {
			window.removeEventListener('pointermove', geser);
			window.removeEventListener('pointerup', selesai);
			try {
				localStorage.setItem(KUNCI_LEBAR, String(Math.round(lebar * 10) / 10));
			} catch {
				// Mode penyamaran; lebarnya cuma tidak diingat sampai dialog berikutnya.
			}
		};
		window.addEventListener('pointermove', geser);
		window.addEventListener('pointerup', selesai);
	}

	/** Versi yang sedang jalan, dari Cargo.toml lewat server — bukan angka kedua di UI yang
	 *  bisa ketinggalan. Dibaca sekali saat dialog dibuka. */
	let tentang = $state<{ version: string; repo: string; canInstall: boolean } | null>(null);
	/** Hasil cek terakhir. `null` berarti belum pernah dicek sejak dialog ini dibuka — beda
	 *  dengan "sudah terbaru", dan itulah kenapa keduanya tidak boleh satu nilai. */
	let cek = $state<{
		status: 'cek' | 'terbaru' | 'ada' | 'pasang' | 'galat';
		versi?: string;
		url?: string;
		assets?: { name: string; url: string }[];
		pesan?: string;
	} | null>(null);

	$effect(() => {
		void call('about')
			.then((a) => (tentang = a))
			.catch(() => {
				/* tanpa versi, halaman About cuma kehilangan satu barisnya */
			});
	});

	/** Cek ke halaman rilis GitHub, dari browser dan hanya saat tombolnya ditekan: tidak ada
	 *  yang dikirim ke luar selama Anda tidak memintanya, dan server tidak perlu klien HTTP
	 *  sendiri. Daftar berkas rilisnya ikut disimpan — itu yang dipasang server kalau Anda
	 *  menekan "Pasang". */
	async function cekPembaruan() {
		if (!tentang) return;
		cek = { status: 'cek' };
		try {
			const res = await fetch(`https://api.github.com/repos/${slugRepo(tentang.repo)}/releases/latest`, {
				headers: { accept: 'application/vnd.github+json' }
			});
			if (!res.ok) throw new Error(`HTTP ${res.status}`);
			const rilis = (await res.json()) as {
				tag_name?: string;
				html_url?: string;
				assets?: { name: string; browser_download_url: string }[];
			};
			const tag = rilis.tag_name ?? '';
			cek = lebihBaru(tentang.version, tag)
				? {
						status: 'ada',
						versi: tag.replace(/^v/i, ''),
						url: rilis.html_url,
						assets: (rilis.assets ?? []).map((a) => ({ name: a.name, url: a.browser_download_url }))
					}
				: { status: 'terbaru' };
		} catch (e) {
			cek = { status: 'galat', pesan: e instanceof Error ? e.message : String(e) };
		}
	}

	/** Pasang rilis yang barusan ditemukan. Server mengunduh dan memeriksanya, lalu mematikan
	 *  dirinya sendiri dan membuka salinan yang baru di port yang sama — jadi tab ini hanya
	 *  perlu menunggu server menjawab lagi, lalu memuat ulang.
	 *
	 *  Jawaban pertama yang masih "ok" itu server lama yang belum sempat mati, jadi yang
	 *  ditunggu adalah urutannya: mati dulu, baru hidup lagi. Tanpa itu tab ini akan memuat
	 *  ulang versi yang lama dan kelihatan seperti pembaruan yang gagal. */
	async function pasangPembaruan() {
		if (!cek?.assets) return;
		const { versi, url, assets } = cek;
		cek = { status: 'pasang', versi, url, assets };
		try {
			await call('installUpdate', { assets });
		} catch (e) {
			cek = { status: 'galat', pesan: e instanceof Error ? e.message : String(e) };
			return;
		}

		let sempatMati = false;
		const batas = Date.now() + 120_000;
		while (Date.now() < batas) {
			await new Promise((r) => setTimeout(r, 1000));
			try {
				const res = await fetch('/api/health', { cache: 'no-store' });
				if (res.ok && sempatMati) {
					location.reload();
					return;
				}
			} catch {
				sempatMati = true;
			}
		}
		cek = {
			status: 'galat',
			pesan: 'Aplikasinya tidak menjawab lagi setelah dipasang. Buka Open File seperti biasa.'
		};
	}

	/** Mengubah nilai draf. Tampilannya langsung ikut; penyimpanannya menunggu OK/Apply. */
	function ubah(patch: Partial<Settings>) {
		app.settings = { ...app.settings, ...patch };
		app.applyAppearance();
	}

	function resetHalaman() {
		const kunci = aktif?.kunci ?? [];
		const patch: Partial<Settings> = {};
		for (const k of kunci) Object.assign(patch, { [k]: dasar[k] });
		ubah(patch);
	}

	async function terapkan(): Promise<boolean> {
		if (berubah.length === 0) return true;
		const patch: Partial<Settings> = {};
		// Satu per satu supaya TypeScript tidak kehilangan pasangan kunci dan nilainya.
		for (const k of berubah) Object.assign(patch, { [k]: app.settings[k] });
		const perluSegar = berubah.includes('showHidden');
		menyimpan = true;
		galat = null;
		try {
			const baru = await call('saveSettings', { patch });
			app.settings = baru;
			app.applyAppearance();
			dasar = { ...baru };
			// Daftar folder sudah terlanjur dibaca tanpa berkas tersembunyinya.
			if (perluSegar) await app.refreshOpenDirs();
			return true;
		} catch (e) {
			galat = e instanceof Error ? e.message : String(e);
			return false;
		} finally {
			menyimpan = false;
		}
	}

	async function ok() {
		if (await terapkan()) onclose();
	}

	/** Cancel dan Esc membuang draf: yang tersimpan di disk memang belum pernah berubah. */
	function batal() {
		app.settings = { ...dasar };
		app.applyAppearance();
		onclose();
	}
</script>

{#snippet simpul(h: Halaman, dalam: number)}
	<div
		class={['st-node', { 'st-top': dalam === 0, 'st-child': dalam > 0 }]}
		role="treeitem"
		aria-level={dalam + 1}
		aria-selected={halamanId === h.id}
		aria-expanded={h.anak ? dibuka(h) : undefined}
		tabindex={halamanId === h.id ? 0 : -1}
		onclick={() => pilih(h)}
		onkeydown={(e) => {
			if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
				e.preventDefault();
				pindah(e.key === 'ArrowDown' ? 1 : -1);
			} else if (e.key === 'ArrowRight' && h.anak) {
				tutup = { ...tutup, [h.id]: false };
			} else if (e.key === 'ArrowLeft' && h.anak) {
				tutup = { ...tutup, [h.id]: true };
			}
		}}
	>
		{#if h.anak}
			<button
				type="button"
				class="st-twisty"
				tabindex="-1"
				aria-label={dibuka(h) ? 'Collapse' : 'Expand'}
				onclick={(e) => {
					e.stopPropagation();
					tutup = { ...tutup, [h.id]: dibuka(h) };
				}}
			>
				{#if dibuka(h)}<Icon name="chevronDown" size={14} />{:else}<Icon name="chevronRight" size={14} />{/if}
			</button>
		{:else}
			<span class="st-twisty-spacer" aria-hidden="true"></span>
		{/if}
		<span class={['st-node-label', { 'st-dirty': halamanKotor.has(h.id) }]}>{h.judul}</span>
	</div>
	{#if h.anak && dibuka(h)}
		{#each h.anak as a (a.id)}{@render simpul(a, dalam + 1)}{/each}
	{/if}
{/snippet}

{#snippet tautanGrup(h: Halaman)}
	<div class="st-group-page">
		{#if h.ringkas}<p class="st-group-desc">{h.ringkas}</p>{/if}
		<div class="st-links">
			{#each h.anak ?? [] as a (a.id)}
				<button type="button" class="st-link" onclick={() => pilih(a)}>{a.judul}</button>
			{/each}
		</div>
	</div>
{/snippet}

{#snippet isiHalaman(h: Halaman)}
	{#if h.anak}
		{@render tautanGrup(h)}
	{:else if h.id === 'appearance'}
		<div class="st-group">
			<Section>
				<Row label="Theme" id="set-theme">
					<Choice
						id="set-theme"
						value={app.settings.theme}
						items={TEMA}
						onchange={(v) => ubah({ theme: v })}
					/>
				</Row>
				<Row label="UI font size" id="set-ui-font">
					<Num
						id="set-ui-font"
						value={app.settings.fontSize}
						min={10}
						max={20}
						unit="px"
						onchange={(v) => ubah({ fontSize: v })}
					/>
				</Row>
			</Section>
			<Section title="Accessibility">
				<Toggle
					id="set-reduce-motion"
					label="Reduce motion"
					checked={app.settings.reduceMotion}
					onchange={(v) => ubah({ reduceMotion: v })}
					hint="Mematikan animasi buka-tutup panel dan transisi yang tidak perlu."
				/>
			</Section>
		</div>
	{:else if h.id === 'editor-general'}
		<div class="st-group">
			<Section>
				<Row label="Editor font size" id="set-editor-font">
					<Num
						id="set-editor-font"
						value={app.settings.editorFontSize}
						min={10}
						max={28}
						unit="px"
						onchange={(v) => ubah({ editorFontSize: v })}
					/>
				</Row>
			</Section>
			<Section title="Appearance">
				<Toggle
					id="set-word-wrap"
					label="Word wrap"
					checked={app.settings.wordWrap}
					onchange={(v) => ubah({ wordWrap: v })}
				/>
				<Toggle
					id="set-line-numbers"
					label="Line numbers"
					checked={app.settings.lineNumbers}
					onchange={(v) => ubah({ lineNumbers: v })}
				/>
			</Section>
		</div>
	{:else if h.id === 'editor-markdown'}
		<div class="st-group">
			<Section>
				<Row
					label="Markdown opens as"
					id="set-markdown-mode"
					hint="Berlaku untuk berkas yang dibuka sesudah ini. Tiap tab tetap bisa diganti sendiri lewat sakelar Code/Builder di atas editornya."
				>
					<Choice
						id="set-markdown-mode"
						value={app.settings.markdownMode}
						items={MODE_MD}
						onchange={(v) => ubah({ markdownMode: v })}
					/>
				</Row>
			</Section>
		</div>
	{:else if h.id === 'about'}
		<div class="st-group">
			<Section>
				<div class="st-about">
					<h3>Open File</h3>
					<p class="st-hint">
						{#if tentang}Version {tentang.version}{:else}…{/if}
					</p>

					<div class="st-about-aksi">
						<Button
							class="st-button st-button-secondary"
							variant="outline"
							disabled={!tentang || cek?.status === 'cek'}
							onclick={() => void cekPembaruan()}
						>
							{cek?.status === 'cek' ? 'Mengecek…' : 'Cek pembaruan'}
						</Button>

						{#if cek?.status === 'terbaru'}
							<span class="st-hint">Sudah versi terbaru.</span>
						{:else if cek?.status === 'ada' && tentang?.canInstall}
							<Button
								class="st-button st-button-secondary"
								variant="outline"
								onclick={() => void pasangPembaruan()}
							>
								Pasang versi {cek.versi}
							</Button>
							<a class="st-link" href={cek.url} target="_blank" rel="noreferrer noopener">
								Catatan rilis
							</a>
						{:else if cek?.status === 'ada'}
							<!-- Di luar bundel macOS tidak ada yang bisa ditukar dengan aman, jadi yang
							     jujur ditawarkan di sana adalah halaman unduhannya. -->
							<a class="st-link" href={cek.url} target="_blank" rel="noreferrer noopener">
								Versi {cek.versi} tersedia — buka halaman rilis
							</a>
						{:else if cek?.status === 'pasang'}
							<span class="st-hint">
								Memasang versi {cek.versi} — aplikasinya akan mulai ulang sendiri.
							</span>
						{:else if cek?.status === 'galat'}
							<span class="st-hint">Tidak bisa mengecek: {cek.pesan}</span>
						{/if}
					</div>

					<p class="st-hint">
						Mengecek berarti menanyakan rilis terakhir ke GitHub, dan itu hanya terjadi saat
						tombol di atas ditekan.
						{#if tentang?.canInstall}
							Memasang berarti mengunduh rilis itu, memeriksa tanda tangannya, menukar
							aplikasinya, lalu menyalakannya ulang.
						{:else}
							Pembaruannya dipasang dengan membuka zip yang baru.
						{/if}
						Pengaturan dan daftar folder Anda tetap di tempatnya.
					</p>
					<p class="st-hint">
						Apache-2.0. Pengaturan disimpan di berkas konfigurasi mesin ini; dokumentasinya ada
						di <code>README.md</code>.
					</p>
				</div>
			</Section>
		</div>
	{:else if h.id === 'files'}
		<div class="st-group">
			<Section>
				<Toggle
					id="set-show-hidden"
					label="Show hidden files"
					checked={app.settings.showHidden}
					onchange={(v) => ubah({ showHidden: v })}
				/>
				<div class="st-hint st-toggle-hint">
					Mau buka berapa pun folder, tidak ada index yang dibangun dan tidak ada yang dipindai di
					latar belakang. Isi folder baru dibaca saat dibutuhkan, dan <code>.gitignore</code>
					dipakai saat mencari.
				</div>
			</Section>
		</div>
	{/if}
{/snippet}

<Dialog
	title="Settings"
	onclose={batal}
	width="980px"
	height="min(720px, calc(100vh - 48px))"
	bleed
	center
>
	<div class="st-layout">
		<div class="st-sidebar" style:flex-basis="{lebar}%">
			<div class="st-search">
				<span class="st-search-icon"><Icon name="search" size={14} /></span>
				<Input
					class="st-search-input"
					value={cari}
					aria-label="Search settings"
					oninput={(e) => void ubahCari(e.currentTarget.value)}
					onkeydown={(e) => {
						// Esc membersihkan saringan dulu, baru menutup dialognya; ↑/↓ pindah halaman
						// tanpa memindahkan fokus dari kotak cari, seperti di IDEA.
						if (e.key === 'Escape' && cari) {
							e.preventDefault();
							e.stopPropagation();
							void ubahCari('');
						} else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
							e.preventDefault();
							pindah(e.key === 'ArrowDown' ? 1 : -1);
						}
					}}
				/>
			</div>
			<div class="st-tree" role="tree" aria-label="Settings pages">
				{#each pohon as h (h.id)}
					{@render simpul(h, 0)}
				{:else}
					<div class="st-nomatch">No matches</div>
				{/each}
			</div>
		</div>

		<!-- Separator yang bisa difokus memang pola ARIA untuk pemisah panel; react-resizable-panels
		     yang dipakai OpenIDEA menghasilkan div yang persis seperti ini. -->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
		<div
			class="st-handle"
			role="separator"
			aria-label="Settings pages"
			aria-orientation="vertical"
			aria-valuenow={Math.round(lebar)}
			aria-valuemin={16}
			aria-valuemax={40}
			tabindex="0"
			onpointerdown={mulaiGeser}
			onkeydown={(e) => {
				if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
				e.preventDefault();
				lebar = Math.min(40, Math.max(16, lebar + (e.key === 'ArrowRight' ? 1 : -1)));
			}}
		></div>

		<div class="st-main">
			<div class="st-head">
				<div class="st-crumbs" aria-label="Breadcrumb">
					{#each remah.slice(0, -1) as c (c.id)}
						<button type="button" class="st-crumb-link" onclick={() => pilih(c)}>
							<span class="st-crumb-label">{c.judul}</span>
						</button>
						<span class="st-crumb-sep"><Icon name="chevronRight" size={12} /></span>
					{/each}
					<span class="st-crumb-label" aria-current="page">{remah.at(-1)?.judul ?? ''}</span>
				</div>
				<span class="st-head-gap"></span>
				{#if kotor && !menyimpan}
					<button type="button" class="st-reset" onclick={resetHalaman}>Reset</button>
				{/if}
				<span class="st-history">
					<button
						type="button"
						class="st-icon-button"
						title="Back"
						aria-label="Back"
						disabled={indeks <= 0}
						onclick={() => lompat(-1)}
					>
						<Icon name="arrowLeft" size={14} />
					</button>
					<button
						type="button"
						class="st-icon-button"
						title="Forward"
						aria-label="Forward"
						disabled={indeks >= riwayat.length - 1}
						onclick={() => lompat(1)}
					>
						<Icon name="arrowRight" size={14} />
					</button>
				</span>
			</div>
			<div class={['st-viewport', { 'st-searching': !!cari.trim() }]}>
				{#if cari.trim()}<div class="st-scrim" aria-hidden="true"></div>{/if}
				<div class="st-body">
					{#if aktif}{@render isiHalaman(aktif)}{/if}
				</div>
			</div>
		</div>
	</div>

	{#snippet footer()}
		<span class="st-status" role="status">
			{#if galat}
				<Icon name="warning" size={14} /> Could not save: {galat}
			{/if}
		</span>
		<Button class="st-button st-button-primary" disabled={menyimpan} onclick={() => void ok()}>
			OK
		</Button>
		<Button class="st-button st-button-secondary" variant="outline" onclick={batal}>Cancel</Button>
		<Button
			class="st-button st-button-secondary"
			variant="outline"
			disabled={berubah.length === 0 || menyimpan}
			onclick={() => void terapkan()}
		>
			Apply
		</Button>
	{/snippet}
</Dialog>
