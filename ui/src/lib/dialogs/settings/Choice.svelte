<!-- Combo box satu pilihan (Select shadcn-svelte), seukuran medan isian Islands. -->
<script lang="ts">
	import * as Select from '$lib/components/ui/select';

	let {
		id,
		value,
		items,
		onchange
	}: {
		id: string;
		value: string;
		items: { value: string; label: string }[];
		onchange: (nilai: string) => void;
	} = $props();

	const terpilih = $derived(items.find((i) => i.value === value)?.label ?? value);
</script>

<Select.Root type="single" {value} onValueChange={(v) => v && onchange(v)}>
	<Select.Trigger {id} class="st-field">{terpilih}</Select.Trigger>
	<Select.Content class="st-popup">
		{#each items as i (i.value)}
			<Select.Item value={i.value} label={i.label} class="st-option">{i.label}</Select.Item>
		{/each}
	</Select.Content>
</Select.Root>
