<script lang="ts">
	import * as Dialog from './index.js';
	import { cn } from '$lib/utils.js';
	import type { Snippet } from 'svelte';
	import type { ComponentProps } from 'svelte';

	/**
	 * Scrollable Dialog — reusable modal with:
	 * - Sticky header (with border-bottom on scroll)
	 * - Scrollable content area (scrollbar flush to edge)
	 * - Sticky footer (with border-top)
	 *
	 * Usage:
	 *   <Dialog.Scrollable {open} {onOpenChange} title="..." description="...">
	 *     <!-- content here -->
	 *     {#snippet footer()}
	 *       <Button>Save</Button>
	 *     {/snippet}
	 *   </Dialog.Scrollable>
	 */

	interface Props {
		open?: boolean;
		onOpenChange?: (open: boolean) => void;
		title: string;
		description?: string;
		children: Snippet;
		footer?: Snippet;
		class?: string;
		contentClass?: string;
	}

	let {
		open = $bindable(false),
		onOpenChange,
		title,
		description,
		children,
		footer,
		class: className,
		contentClass
	}: Props = $props();

	let isScrolled = $state(false);

	function handleScroll(e: Event) {
		isScrolled = (e.currentTarget as HTMLElement).scrollTop > 0;
	}

	// Reset scroll state when dialog opens
	$effect(() => {
		if (open) isScrolled = false;
	});
</script>

<Dialog.Root bind:open {onOpenChange}>
	<Dialog.Content
		class={cn(
			'sm:max-w-lg max-h-[90vh] flex flex-col overflow-hidden !p-0 !gap-0',
			className
		)}
	>
		<Dialog.Header
			class={cn(
				'shrink-0 px-4 pt-4 pb-3 transition-[border-color] duration-200',
				isScrolled ? 'border-b border-border' : 'border-b border-transparent'
			)}
		>
			<Dialog.Title>{title}</Dialog.Title>
			{#if description}
				<Dialog.Description>{description}</Dialog.Description>
			{/if}
		</Dialog.Header>

		<div
			class={cn('py-4 px-4 overflow-y-auto flex-1 space-y-6', contentClass)}
			onscroll={handleScroll}
		>
			{@render children()}
		</div>

		{#if footer}
			<Dialog.Footer class="shrink-0 border-t px-4 py-4 !mx-0 !mb-0">
				{@render footer()}
			</Dialog.Footer>
		{/if}
	</Dialog.Content>
</Dialog.Root>
