<!-- Area editor: satu panel, atau beberapa panel berjajar setelah "Split Right" / "Split Down".
     Tiap panel adalah pulau sendiri dengan jarak antar-pulau di antaranya, seperti split di
     IDEA. Isi tiap panel ada di `EditorPane`. -->
<script lang="ts">
	import { app } from '$lib/store.svelte';
	import EditorPane from './EditorPane.svelte';

	interface Props {
		oncursor: (p: { line: number; col: number } | null) => void;
		onquickopen: () => void;
		onsearch: () => void;
		onaddfolder: () => void;
		ontogglepanel: () => void;
		onprompt: (o: { title: string; label: string; value: string; ok: string }) => Promise<string | null>;
		onconfirm: (o: { title: string; body: string; ok: string }) => Promise<boolean>;
	}
	let { oncursor, onquickopen, onsearch, onaddfolder, ontogglepanel, onprompt, onconfirm }: Props =
		$props();
</script>

<div class={['split', { tumpuk: app.splitDir === 'column' }]}>
	{#each app.panes as pane (pane.id)}
		<EditorPane
			{pane}
			{oncursor}
			{onquickopen}
			{onsearch}
			{onaddfolder}
			{ontogglepanel}
			{onprompt}
			{onconfirm}
		/>
	{/each}
</div>

<style>
	.split {
		flex: 1;
		min-width: 0;
		min-height: 0;
		display: flex;
		gap: var(--island-gap);
	}
	.split.tumpuk {
		flex-direction: column;
	}
</style>
