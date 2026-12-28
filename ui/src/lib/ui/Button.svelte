<!-- Tombol IntelliJ new UI: Button.arc 8 (radius 4), tinggi 28, minimum 72px, cincin fokus
     2px di luar. CSS-nya dari openidea/src/ui/Button.module.css. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	interface Props {
		kind?: 'primary' | 'secondary' | 'quiet';
		small?: boolean;
		disabled?: boolean;
		title?: string;
		type?: 'button' | 'submit';
		onclick?: (e: MouseEvent) => void;
		children: Snippet;
	}
	let {
		kind = 'secondary',
		small = false,
		disabled = false,
		title,
		type = 'button',
		onclick,
		children
	}: Props = $props();
</script>

<button class={["button", kind, { small }]} {disabled} {title} {type} {onclick}>
	{@render children()}
</button>

<style>
	.button {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		gap: var(--space-1-5);
		height: var(--h-button, 28px);
		min-width: 72px;
		padding: 0 16px;
		border-radius: var(--radius-control, 4px);
		font-size: var(--fs-ui);
		line-height: 1;
		white-space: nowrap;
		transition:
			background var(--dur-fast) var(--ease),
			color var(--dur-fast) var(--ease),
			box-shadow var(--dur-fast) var(--ease);
	}
	.button:focus-visible {
		outline: 2px solid var(--focus-ring);
		outline-offset: 1px;
	}
	.small {
		height: var(--h-control);
		min-width: 0;
		padding: 0 10px;
	}

	.primary {
		background: var(--bg-button-primary);
		color: var(--fg-button-primary);
	}
	.primary:not(:disabled):hover {
		background: var(--bg-button-primary-hover);
	}

	.secondary {
		background: var(--bg-button);
		color: var(--fg-strong);
		box-shadow: inset 0 0 0 1px var(--border-button);
	}
	.secondary:not(:disabled):hover {
		background: color-mix(in srgb, var(--bg-button) 94%, var(--fg-strong));
	}

	/* Tombol tanpa bingkai, untuk bilah alat. */
	.quiet {
		min-width: 0;
		padding: 0 8px;
		height: var(--h-control);
		border-radius: var(--radius-toolbar-button);
		color: var(--fg);
	}
	.quiet:not(:disabled):hover {
		background: var(--bg-hover);
	}

	.button:disabled {
		background: transparent;
		color: var(--fg-faint);
		box-shadow: inset 0 0 0 1px var(--border);
	}
</style>
