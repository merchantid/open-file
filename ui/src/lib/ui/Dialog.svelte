<!-- Dialog modal: permukaan --bg-dialog dengan radius 10, di atas latar gelap. Esc menutup,
     dan fokus tidak bisa keluar dari dalamnya selama terbuka.

     Bilah judul dan kakinya mengikuti Dialog.module.css OpenIDEA: judul tebal dengan tombol
     silang kecil di ujung kanan (tidak ikut urutan Tab, persis `tabIndex={-1}` di sana), dan
     kaki tanpa warna tersendiri — seluruh dialog satu permukaan. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import Icon from './Icon.svelte';
	interface Props {
		title: string;
		onclose: () => void;
		children: Snippet;
		footer?: Snippet;
		width?: string;
		/** Tinggi tetap; dipakai dialog yang isinya sendiri yang menggulir, seperti Settings. */
		height?: string;
		/** Isi dialog mengisi penuh tanpa padding, untuk tata letak yang punya panelnya sendiri. */
		bleed?: boolean;
		/** Dialog besar ditaruh di tengah layar, seperti bawaan Dialog OpenIDEA; yang kecil
		    tetap di atas supaya dekat dengan tempat yang diklik. */
		center?: boolean;
	}
	let {
		title,
		onclose,
		children,
		footer,
		width = '480px',
		height,
		bleed = false,
		center = false
	}: Props = $props();

	let panel = $state<HTMLElement>();

	$effect(() => {
		// Fokus ke isian pertama supaya dialog bisa langsung diketik, bukan diklik dulu.
		// Tombol silang di bilah judul dilewati (tabindex -1), seperti di OpenIDEA.
		const target = panel?.querySelector<HTMLElement>(
			'input, button:not([tabindex="-1"]), [tabindex]:not([tabindex="-1"])'
		);
		target?.focus();
	});

	function keydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.stopPropagation();
			onclose();
			return;
		}
		if (e.key !== 'Tab' || !panel) return;
		// Jebak Tab di dalam dialog: tanpa ini fokus lolos ke pohon project di belakangnya.
		const bisa = [
			...panel.querySelectorAll<HTMLElement>(
				'input, button:not([tabindex="-1"]), [tabindex]:not([tabindex="-1"])'
			)
		]
			.filter((el) => !el.hasAttribute('disabled'));
		if (bisa.length === 0) return;
		const pertama = bisa[0];
		const terakhir = bisa[bisa.length - 1];
		if (e.shiftKey && document.activeElement === pertama) {
			e.preventDefault();
			terakhir.focus();
		} else if (!e.shiftKey && document.activeElement === terakhir) {
			e.preventDefault();
			pertama.focus();
		}
	}
</script>

<svelte:window onkeydown={keydown} />

<div class={['backdrop', { center }]} role="presentation" onmousedown={(e) => e.target === e.currentTarget && onclose()}>
	<div class="panel" style:width style:height bind:this={panel} role="dialog" aria-modal="true" aria-label={title}>
		<header class="head">
			<span class="judul">{title}</span>
			<button class="tutup" type="button" tabindex="-1" title="Close" aria-label="Close" onclick={onclose}>
				<Icon name="close" size={16} />
			</button>
		</header>
		<div class={['body', { bleed }]}>{@render children()}</div>
		{#if footer}
			<footer class="foot">{@render footer()}</footer>
		{/if}
	</div>
</div>

<style>
	.backdrop {
		position: fixed;
		inset: 0;
		z-index: var(--z-dialog);
		display: flex;
		align-items: flex-start;
		justify-content: center;
		padding-top: 12vh;
		background: color-mix(in srgb, var(--bg-backdrop) 55%, transparent);
	}
	.backdrop.center {
		align-items: center;
		padding: 24px;
	}
	.backdrop.center .panel {
		max-height: calc(100vh - 48px);
	}
	.panel {
		display: flex;
		flex-direction: column;
		max-width: calc(100vw - 32px);
		max-height: 76vh;
		border-radius: var(--radius-dialog);
		background: var(--bg-dialog, var(--bg-popup));
		box-shadow: 0 12px 48px #0006;
		overflow: hidden;
	}
	.head {
		flex: none;
		height: var(--h-dialog-titlebar);
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: 0 6px 0 14px;
		font-size: var(--fs-ui);
		color: var(--fg-strong);
	}
	.judul {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 600;
	}
	.tutup {
		flex: none;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: var(--h-control-small);
		height: var(--h-control-small);
		padding: 0;
		border: 0;
		border-radius: var(--radius-control);
		background: none;
		--icon-color: var(--fg-icon);
		cursor: default;
	}
	.tutup:hover {
		background: var(--bg-toolbar-hover, var(--bg-hover));
	}
	.body {
		flex: 1;
		min-height: 0;
		overflow: auto;
		padding: 0 14px 14px;
	}
	.body.bleed {
		padding: 0;
		overflow: hidden;
	}
	.foot {
		flex: none;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: var(--space-3);
		padding: 12px 16px;
	}
</style>
