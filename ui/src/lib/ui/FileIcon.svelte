<!-- Ikon berkas per jenis: ikon jenis berkas OpenIDEA yang sama, dipilih dari nama berkas
     oleh `namaIkonBerkas()` di `fileIcon.ts`. -->
<script lang="ts">
	import Icon from './Icon.svelte';
	import { namaIkonBerkas } from './fileIcon';

	interface Props {
		/** Nama berkas, tanpa jalur. */
		nama: string;
		size?: number;
	}
	let { nama, size = 16 }: Props = $props();
</script>

<Icon name={namaIkonBerkas(nama)} {size} />
