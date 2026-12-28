<script lang="ts">
	import { Select as SelectPrimitive } from "bits-ui";
	import { cn } from "$lib/utils";

	interface Props {
		className?: string;
		[key: string]: any;
	}

	let {
		className,
		children,
		...restProps
	}: Props = $props();
</script>

<SelectPrimitive.Value class={cn(className)} {...restProps}>
	{#if children}
		{children}
	{/if}
</SelectPrimitive.Value>
