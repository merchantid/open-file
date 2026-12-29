<!-- Tooltip shadcn-svelte untuk tombol ikon, dengan satu lapis saja yang perlu ditulis di
     pemakainya. `Tooltip.Provider`-nya satu untuk seluruh halaman (lihat `+page.svelte`), supaya
     membuka satu tooltip menutup tooltip tetangganya — provider per tombol membuat dua tooltip
     bisa menggantung berbarengan. Anaknya menerima `props` dari pemicunya: tombolnya tetap tombol kita sendiri,
     bukan tombol di dalam tombol seperti kalau `Tooltip.Trigger` dibiarkan menggambar sendiri. -->
<script lang="ts">
	import * as Tooltip from '$lib/components/ui/tooltip/index.js';
	import type { Snippet } from 'svelte';

	let {
		teks,
		side = 'bottom',
		children
	}: {
		teks: string;
		side?: 'top' | 'bottom' | 'left' | 'right';
		children: Snippet<[{ props: Record<string, unknown> }]>;
	} = $props();
</script>

<Tooltip.Root>
	<Tooltip.Trigger>
		{#snippet child({ props })}
			{@render children({ props })}
		{/snippet}
	</Tooltip.Trigger>
	<!-- Warnanya diatur di `app.css` lewat token --*-tooltip milik tema ini, bukan hitam pekat
	     bawaan shadcn: tooltip punya tokennya sendiri, beda dari popup dan menu. -->
	<Tooltip.Content {side} align="start" sideOffset={8}>{teks}</Tooltip.Content>
</Tooltip.Root>
