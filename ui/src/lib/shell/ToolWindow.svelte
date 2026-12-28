<!-- Satu pulau panel: judul di atas, isi di bawah. Tinggi judulnya --h-toolwindow-header,
     sama dengan tool window OpenIDEA. Judulnya tombol dengan chevron, dan tombol-tombol
     aksinya baru muncul saat panelnya disentuh — persis seperti di sana. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import Icon from '$lib/ui/Icon.svelte';

	interface Props {
		title: string;
		/** Dipanggil saat judulnya diklik; tanpa ini judulnya teks biasa. */
		ontitle?: (e: MouseEvent & { currentTarget: HTMLButtonElement }) => void;
		actions?: Snippet;
		children: Snippet;
	}
	let { title, ontitle, actions, children }: Props = $props();
</script>

<section class="island pane">
	<header class="head">
		{#if ontitle}
			<button class="titleButton" onclick={ontitle} aria-haspopup="menu">
				<span class="title">{title}</span>
				<Icon name="chevronDown" size={12} />
			</button>
		{:else}
			<span class="title titlePlain">{title}</span>
		{/if}
		{#if actions}
			<div class="headActions">{@render actions()}</div>
		{/if}
	</header>
	<div class="body">{@render children()}</div>
</section>

<style>
	.pane {
		height: 100%;
	}
	.head {
		flex: none;
		display: flex;
		align-items: center;
		gap: var(--space-1);
		height: var(--h-toolwindow-header);
		padding: 0 var(--space-2);
		color: var(--fg-emphasis);
		font-size: var(--fs-chrome);
	}
	.title {
		min-width: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		color: var(--fg-strong);
	}
	.titlePlain {
		padding: 0 4px;
	}
	.titleButton {
		height: 24px;
		min-width: 0;
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		padding: 0 4px;
		overflow: hidden;
		border-radius: var(--radius-small);
		color: inherit;
		font-size: inherit;
	}
	.titleButton:hover {
		background: var(--bg-toolbar-hover);
	}
	/* Tersembunyi sampai panelnya disentuh atau salah satu tombolnya dapat fokus papan tik. */
	.headActions {
		flex: none;
		display: flex;
		align-items: center;
		gap: var(--space-0-5);
		margin-inline-start: auto;
		opacity: 0;
		transition: opacity var(--dur) var(--ease);
	}
	.pane:hover .headActions,
	.pane:focus-within .headActions {
		opacity: 1;
	}
	.body {
		flex: 1;
		min-height: 0;
		overflow: auto;
		padding: 0 var(--space-1) var(--space-2);
	}
</style>
