<script lang="ts">
	// open-file: ikon dari set aplikasi ini, bukan lucide.
	import Icon from "$lib/ui/Icon.svelte";
	import { Select as SelectPrimitive } from "bits-ui";
	import { cn, type WithoutChildrenOrChild } from "$lib/utils.js";

	let {
		ref = $bindable(null),
		class: className,
		...restProps
	}: WithoutChildrenOrChild<SelectPrimitive.ScrollUpButtonProps> = $props();
</script>

<SelectPrimitive.ScrollUpButton
	bind:ref
	data-slot="select-scroll-up-button"
	class={cn("flex cursor-default items-center justify-center py-1", className)}
	{...restProps}
>
	<Icon name="chevronUp" size={12} />
</SelectPrimitive.ScrollUpButton>
