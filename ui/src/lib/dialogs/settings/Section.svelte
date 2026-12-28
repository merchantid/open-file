<!-- Kelompok opsi berjudul: "Appearance ─────────", isinya digeser 22px seperti di IDEA. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import Mark from './Mark.svelte';

	let { title, children }: { title?: string; children: Snippet } = $props();
</script>

<section class="st-section" aria-label={title}>
	{#if title}
		<div class="st-section-title">
			<Mark text={title} />
			<span class="st-rule" aria-hidden="true"></span>
		</div>
	{/if}
	<div class={['st-group', 'st-section-body', { 'st-plain': !title }]}>
		{@render children()}
	</div>
</section>
