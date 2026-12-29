<!-- Stripe tool window IDEA: kolom tombol ikon di tepi bingkai, di luar pulau. Lebarnya
     --stripe-icon-button + dua paddingnya (30+5+5 = 40px), dan jaraknya dibuat sama dengan
     tinggi bilah judul supaya tombol pertamanya sebaris dengan tombol di bilah judul. -->
<script lang="ts">
	import { shortcut } from '$lib/platform';
	import Icon from '$lib/ui/Icon.svelte';

	interface Props {
		panelOpen: boolean;
		ontoggle: () => void;
		onsearch: () => void;
		searchOpen: boolean;
	}
	let { panelOpen, ontoggle, onsearch, searchOpen }: Props = $props();
</script>

<div class="stripe">
	<button
		class={['btn', { on: panelOpen && !searchOpen }]}
		onclick={ontoggle}
		title={`Project (${shortcut('Alt+1')})`}
		aria-label="Project"
		aria-pressed={panelOpen && !searchOpen}
	>
		<Icon name="project" size={20} />
	</button>
	<button
		class={['btn', { on: searchOpen }]}
		onclick={onsearch}
		title={`Search in files (${shortcut('Ctrl+Shift+F')})`}
		aria-label="Search in files"
		aria-pressed={searchOpen}
	>
		<Icon name="find" size={20} />
	</button>
</div>

<style>
	.stripe {
		--stripe-gap: calc(var(--h-titlebar) - var(--stripe-icon-button));
		flex: none;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--stripe-gap);
		width: calc(
			var(--stripe-icon-button) + var(--stripe-outer-padding) + var(--stripe-inner-padding)
		);
		padding-block: calc((var(--stripe-gap) + var(--titlebar-pad-top)) / 2);
		padding-left: var(--stripe-outer-padding);
		padding-right: var(--stripe-inner-padding);
		/* Tembus pandang: stripe duduk di bingkai jendela, bukan di pulau. */
		background: transparent;
		overflow-x: hidden;
		overflow-y: auto;
		scrollbar-width: none;
	}
	.stripe::-webkit-scrollbar {
		display: none;
	}
	.btn {
		flex: none;
		display: flex;
		align-items: center;
		justify-content: center;
		width: var(--stripe-icon-button);
		height: var(--stripe-icon-button);
		border-radius: var(--radius-toolbar-button);
		color: var(--fg-muted);
	}
	.btn:hover {
		background: var(--bg-stripe-hover);
	}
	.btn.on,
	.btn.on:hover {
		background: var(--bg-stripe-selected);
		color: var(--fg-strong);
	}
</style>
