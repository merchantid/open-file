<!-- TextField / SearchField: Component.arc 8 (radius 4), tinggi 28, bingkai aksen saat fokus.
     Dari openidea/src/ui/Input.module.css. -->
<script lang="ts">
	interface Props {
		value: string;
		placeholder?: string;
		mono?: boolean;
		spellcheck?: boolean;
		oninput?: (e: Event) => void;
		onkeydown?: (e: KeyboardEvent) => void;
		element?: HTMLInputElement;
	}
	let {
		value = $bindable(),
		placeholder,
		mono = false,
			spellcheck = false,
		oninput,
		onkeydown,
		element = $bindable()
	}: Props = $props();
</script>

<input
	bind:this={element}
	bind:value
	class={["input", { mono }]}
	{placeholder}
	{spellcheck}
	{oninput}
	{onkeydown}
	type="text"
	autocomplete="off"
	autocorrect="off"
	autocapitalize="off"
/>

<style>
	.input {
		height: var(--h-field, 28px);
		min-width: 0;
		padding: 0 8px;
		appearance: none;
		border: 0;
		border-radius: var(--radius-control, 4px);
		background: var(--bg-field, var(--bg-button));
		box-shadow: inset 0 0 0 1px var(--border-button);
		color: var(--fg-strong);
		font-size: var(--fs-ui);
		outline: none;
		transition: box-shadow var(--dur-fast) var(--ease);
	}
	.input::placeholder {
		color: var(--fg-faint);
	}
	.input:focus {
		box-shadow:
			inset 0 0 0 1px var(--accent),
			0 0 0 2px var(--focus-ring);
	}
	.mono {
		font-family: var(--font-mono);
	}
</style>
