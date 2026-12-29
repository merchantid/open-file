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
		/** Dipasang di tiap baris; dipakai dialog supaya klik tidak mencuri kursor teks. */
		jagafokus?: boolean;
	}
	let { kolom, at, rumah = '', onhover, onpick, ondouble, jagafokus = false }: Props = $props();

	let strip = $state<HTMLElement>();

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

<div class="strip" bind:this={strip}>
	{#each kolom as k, i (k.dir)}
		{@const akhir = i === kolom.length - 1}
		<div class="kolom">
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
</style>
