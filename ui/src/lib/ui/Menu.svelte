<!-- Menu turun dari sebuah tombol. Dipakai bilah judul; menu konteks pohon punya versinya
     sendiri karena ia muncul di posisi kursor, bukan di bawah tombol. -->
<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		/** Kotak tombol pemicunya; menu digantung di bawahnya. */
		anchor: DOMRect;
		align?: 'left' | 'right';
		onclose: () => void;
		children: Snippet;
	}
	let { anchor, align = 'left', onclose, children }: Props = $props();

	function keydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.preventDefault();
			onclose();
		}
	}
</script>

<!-- Klik apa pun menutup menu: tombol di dalamnya sempat menjalankan onclick-nya sendiri dulu,
     karena penangan tombol berjalan sebelum klik sampai ke window. -->
<svelte:window onclick={onclose} onkeydown={keydown} />

<div
	class="menu"
	role="menu"
	tabindex="-1"
	style:top="{anchor.bottom + 4}px"
	style:left={align === 'left' ? `${anchor.left}px` : 'auto'}
	style:right={align === 'right' ? `${window.innerWidth - anchor.right}px` : 'auto'}
>
	{@render children()}
</div>

<style>
	.menu {
		position: fixed;
		z-index: var(--z-popup);
		min-width: 210px;
		max-width: 320px;
		padding: var(--space-1);
		border-radius: var(--radius-popup);
		background: var(--bg-popup);
		box-shadow:
			0 0 0 1px var(--border-popup),
			0 8px 28px #0005;
	}
	.menu :global(button) {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		width: 100%;
		height: var(--h-list-row);
		padding: 0 var(--space-2);
		border-radius: var(--radius-row);
		text-align: left;
		font-size: var(--fs-ui);
		color: var(--fg);
	}
	.menu :global(button > span:first-of-type) {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	/* Ikon butir menu: semuanya Lucide, disamakan di satu tempat — ukuran kisi 16 seperti ikon
	   expui di sisa aplikasi, garis ditipiskan supaya sebobot, dan warnanya ikut --icon-color
	   supaya tidak lebih mencolok daripada teksnya. */
	.menu :global(.lucide) {
		flex: none;
		width: 16px;
		height: 16px;
		color: var(--icon-color, var(--fg-icon));
		stroke-width: 1.5;
	}
	.menu :global(button:hover:not(:disabled)) {
		background: var(--bg-selected);
		color: var(--fg-strong);
	}
	.menu :global(button:disabled) {
		color: var(--fg-subtle);
		cursor: default;
	}
	.menu :global(hr) {
		margin: var(--space-1) var(--space-2);
		border: 0;
		border-top: 1px solid var(--border-popup);
	}
</style>
