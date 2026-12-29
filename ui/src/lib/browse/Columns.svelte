<!-- Rantai folder sebagai kolom-kolom, bentuk yang sama dengan Finder sejak NeXT: kolom
     terakhir adalah tempat Anda membaca, kolom di belakangnya adalah jalan ke sini. Dipakai
     dua kali — di dialog "Open file or folder" dan di panel folder area editor — supaya
     mengklik folder di pohon memberi tampilan yang persis sama dengan membukanya dari dialog.

     Komponen ini tidak mengambil data dan tidak tahu apa artinya "buka": ia menggambar apa
     yang diberikan dan melapor apa yang diklik. Yang memakainya yang memutuskan. -->
<script lang="ts">
	import FileIcon from '$lib/ui/FileIcon.svelte';
	import Icon from '$lib/ui/Icon.svelte';
	import { basename, samePath } from '$lib/paths';
	import type { Column } from '$lib/rpc';
	import { entri, type Entri } from './kolom';
	import { tarik } from '$lib/ui/tarik';

	interface Props {
		kolom: Column[];
		/** Kursor papan tik, indeks baris di kolom terakhir. `-1` berarti belum memilih apa pun. */
		at: number;
		/** Folder rumah, supaya kolomnya berjudul `~` seperti path yang ditulis orang. */
		rumah?: string;
		onhover: (i: number) => void;
		/** Klik satu kali: masuk ke folder, atau buka berkas. */
		onpick: (e: Entri) => void;
		/** Klik dua kali. Tanpa ini, klik dua kali sama dengan klik satu kali. */
		ondouble?: (e: Entri) => void;
		/** Klik kanan sebuah baris, atau latar sebuah kolom — yang kedua mengirim foldernya
		 *  sendiri, supaya "New file…" tetap ada di kolom yang isinya kosong. */
		oncontext?: (e: Entri, ev: MouseEvent) => void;
		/** Dipasang di tiap baris; dipakai dialog supaya klik tidak mencuri kursor teks. */
		jagafokus?: boolean;
	}
	let { kolom, at, rumah = '', onhover, onpick, ondouble, oncontext, jagafokus = false }: Props =
		$props();

	let strip = $state<HTMLElement>();

	// Satu lebar untuk semua kolom: kolom di sini adalah satu tingkat dari rantai yang sama,
	// jadi lebar per kolom harus dikunci ke posisi — dan posisi itu folder yang berbeda tiap
	// kali Anda menyusuri rantainya. Diingat di browser ini saja, seperti lebar panel.
	const BAWAAN = 232;
	const MIN = 150;
	const MAX = 460;
	const LEBAR_KEY = 'open-file.kolomWidth';
	let lebar = $state(BAWAAN);

	$effect(() => {
		const simpan = Number(localStorage.getItem(LEBAR_KEY));
		if (simpan) lebar = Math.min(MAX, Math.max(MIN, simpan));
	});

	function simpanLebar(px: number) {
		localStorage.setItem(LEBAR_KEY, String(px));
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

	// Baris di bawah kursor papan tik ikut digeser ke dalam pandangan; menahan ↓ kalau tidak
	// akan menggerakkan kursor ke tempat yang tidak kelihatan.
	$effect(() => {
		void at;
		strip?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
	});

	/** Baris yang dilalui path: folder kolom berikutnya. Itu yang menggambar jejaknya. */
	function dijalur(i: number, path: string): boolean {
		return kolom[i + 1] ? samePath(kolom[i + 1].dir, path) : false;
	}
</script>

<div class="strip" bind:this={strip} style:--kolom-w="{lebar}px">
	{#each kolom as k, i (k.dir)}
		{@const akhir = i === kolom.length - 1}
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
		<div
			class="kolom"
			role="group"
			oncontextmenu={(ev) =>
				oncontext?.({ path: k.dir, name: basename(k.dir), dir: true } as Entri, ev)}
		>
			<div class="kepala ellipsis" title={k.dir}>
				{rumah && samePath(k.dir, rumah) ? '~' : basename(k.dir)}
			</div>
			<ul class="daftar" role="listbox" aria-label={k.dir}>
				{#each entri(k) as s, j (s.path)}
					<!-- Daftar ini digerakkan dari luar — kotak isian dialog atau panel yang difokus —
					     bukan difokus sendiri. -->
					<!-- svelte-ignore a11y_click_events_have_key_events -->
					<li
						class={['row', { jalur: dijalur(i, s.path) }]}
						role="option"
						aria-selected={akhir && j === at}
						tabindex="-1"
						title={s.path}
						onmouseenter={() => akhir && onhover(j)}
						onmousedown={(e) => jagafokus && e.preventDefault()}
						onclick={() => onpick(s)}
						ondblclick={() => ondouble?.(s)}
						oncontextmenu={(ev) => {
							// Barisnya yang dimaksud, bukan kolom di belakangnya.
							ev.stopPropagation();
							oncontext?.(s, ev);
						}}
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
				<!-- Daftar yang dipotong diam-diam adalah daftar yang berbohong: folder dengan ribuan
				     anak tidak dikirim seluruhnya, dan mengetik namanya yang menyaringnya. -->
				<div class="potong muted">Terlalu banyak — ketik untuk menyaring</div>
			{/if}

			<!-- Satu gagang per kolom, semuanya mengubah lebar yang sama — jadi tepi yang paling
			     dekat dengan pointer selalu tepi yang bisa ditarik. Klik dua kali mengembalikan
			     ke lebar bawaan: pembatalan termurah untuk tarikan yang kelewatan. -->
			<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
			<div
				class="gagang"
				role="separator"
				aria-orientation="vertical"
				aria-label="Lebar kolom"
				title="Lebar kolom — tarik, klik 2× untuk mengembalikan"
				onpointerdown={(e) =>
					tarik(e, {
						dari: lebar,
						min: MIN,
						max: MAX,
						set: (px) => (lebar = px),
						simpan: simpanLebar
					})}
				ondblclick={() => {
					lebar = BAWAAN;
					simpanLebar(BAWAAN);
				}}
			></div>
		</div>
	{/each}
</div>

<style>
	/* Kolomnya menggulir mendatar; yang paling kanan selalu digeser ke dalam layar. */
	.strip {
		flex: 1;
		min-height: 0;
		display: flex;
		overflow-x: auto;
	}
	.kolom {
		position: relative;
		flex: none;
		width: var(--kolom-w, 232px);
		min-width: 0;
		display: flex;
		flex-direction: column;
		border-right: 1px solid var(--border-popup);
	}
	/* Menunggangi garis batas yang digesernya: area tangkapnya lebih lebar daripada garis
	   1px yang dibidik orang, dan sorotannya mewarnai garis itu juga — bukan memunculkan
	   garis kedua yang membuat tepi panel bergoyang saat pointer lewat. */
	.gagang {
		position: absolute;
		top: 0;
		right: -4px;
		width: 9px;
		height: 100%;
		z-index: 1;
		cursor: col-resize;
		touch-action: none;
	}
	.gagang::after {
		content: '';
		position: absolute;
		inset: 0 4px;
	}
	/* Kolom terakhir: gagangnya ditarik ke dalam, supaya 4px yang menjorok keluar tidak
	   menambah gulir mendatar ke seluruh rantai. */
	.kolom:last-child .gagang {
		right: 0;
	}
	.gagang:hover::after {
		background: color-mix(in srgb, var(--accent) 35%, transparent);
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
</style>
