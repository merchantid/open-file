<script lang="ts">
	import Button from '$lib/ui/Button.svelte';
	import Dialog from '$lib/ui/Dialog.svelte';

	interface Props {
		title: string;
		body: string;
		ok: string;
		onresolve: (yes: boolean) => void;
	}
	let { title, body, ok, onresolve }: Props = $props();
</script>

<Dialog {title} onclose={() => onresolve(false)} width="440px">
	<p class="teks">{body}</p>

	{#snippet footer()}
		<Button onclick={() => onresolve(false)}>Cancel</Button>
		<Button kind="primary" onclick={() => onresolve(true)}>{ok}</Button>
	{/snippet}
</Dialog>

<style>
	.teks {
		margin: 0;
		font-size: var(--fs-ui);
		line-height: 1.5;
		color: var(--fg);
	}
</style>
