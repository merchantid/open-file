<script lang="ts">
	import type { NodeViewProps } from '@tiptap/core';
	import MediaExtended from './MediaExtended.svelte';
	// open-file: path gambar relatif di berkas markdown diterjemahkan ke /api/raw.
	import { urlGambar } from '$lib/editor/doc/api';

	const { ...rest }: NodeViewProps = $props();

	let mediaRef = $state<HTMLElement>();
</script>

<MediaExtended bind:mediaRef {...rest}>
	{@const node = rest.node}
	<img
		bind:this={mediaRef}
		src={urlGambar(node.attrs.src)}
		alt={node.attrs.alt}
		title={node.attrs.title}
		class="m-0 object-cover"
	/>
</MediaExtended>
