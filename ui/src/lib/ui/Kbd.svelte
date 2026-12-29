<script lang="ts">
	import { shortcut } from '$lib/platform';

	// `keys` selalu ditulis dalam bentuk Windows (`Ctrl+Shift+F`); di Mac ia keluar sebagai ⇧⌘F.
	let { keys }: { keys: string } = $props();
</script>

<kbd class="kbd">{shortcut(keys)}</kbd>

<style>
	.kbd {
		font-family: var(--font-keys);
		font-size: var(--fs-small);
		color: var(--fg-muted);
		white-space: nowrap;
		letter-spacing: 0.02em;
	}
</style>
