<!-- Ikon yang sama dengan OpenIDEA: berkas SVG-nya disalin dari sana (set "expui" IntelliJ
     Platform dan ikon gambaran OpenIDEA sendiri, lihat NOTICE) dan ditanam langsung di
     halaman. Ikon satu warna mengikuti --icon-color; ikon berwarna membawa varian terang
     dan gelapnya sendiri, dipilih lewat `data-theme`. Penyiapannya ada di `icons.ts`,
     daftar namanya di `iconNames.ts`. -->
<script lang="ts">
	import { siapkan } from './icons';
	import type { NamaIkon } from './iconNames';

	interface Props {
		name: NamaIkon;
		size?: number;
		title?: string;
	}
	let { name, size = 16, title }: Props = $props();

	const id = $props.id();
	const ikon = $derived(siapkan(name, size >= 18));
	const html = $derived(
		!ikon ? '' : ikon.adaId ? ikon.html.replace(/__ID__/g, `${id}-`) : ikon.html
	);
</script>

<svg
	class={['icon', { mono: ikon?.mono }]}
	width={size}
	height={size}
	viewBox={ikon?.viewBox ?? '0 0 16 16'}
	fill="none"
	aria-hidden={title ? undefined : 'true'}
	role={title ? 'img' : undefined}
	aria-label={title}
>
	{@html html}
</svg>

<style>
	.icon {
		flex: none;
		display: block;
	}
	.mono {
		color: var(--icon-color, var(--fg-icon));
	}
	/* Ikon berwarna membawa dua varian; yang terang hanya tampil di tema terang. */
	.icon :global(.ikon-terang) {
		display: none;
	}
	:global(:root[data-theme='light']) .icon :global(.ikon-terang) {
		display: inline;
	}
	:global(:root[data-theme='light']) .icon :global(.ikon-gelap) {
		display: none;
	}
</style>
