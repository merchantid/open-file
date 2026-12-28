<!-- Jejak navigasi IDEA: project › folder › berkas. Bawaannya ia tinggal di bilah status
     (Settings › Appearance › Navigation Bar = "In Status Bar"), bukan di barisnya sendiri.
     Tiap ruasnya bisa diklik untuk menyorot folder itu di pohon. -->
<script lang="ts">
	import Icon from '$lib/ui/Icon.svelte';
	import { app } from '$lib/store.svelte';
	import { relative } from '$lib/paths';

	const ruas = $derived.by(() => {
		const t = app.active;
		if (!t) return [];
		const root = app.roots.find((r) => t.path.toLowerCase().startsWith(r.path.toLowerCase()));
		if (!root) return [{ name: t.name, path: t.path }];

		const out = [{ name: root.name, path: root.path }];
		let jalan = root.path;
		for (const bagian of relative(t.path, root.path).split('/')) {
			jalan = jalan + (jalan.endsWith('\\') || jalan.endsWith('/') ? '' : '\\') + bagian;
			out.push({ name: bagian, path: jalan });
		}
		return out;
	});
</script>

<div class="crumbs">
	{#each ruas as r, i (r.path)}
		{#if i > 0}
			<Icon name="chevronRight" size={10} />
		{/if}
		<button class="crumb ellipsis" onclick={() => app.revealPath(r.path)} title={r.path}>
			{r.name}
		</button>
	{/each}
</div>

<style>
	.crumbs {
		flex: 0 1 auto;
		display: flex;
		align-items: center;
		gap: var(--space-0-5);
		min-width: 0;
		overflow: hidden;
		color: var(--fg-muted);
	}
	.crumb {
		flex: 0 1 auto;
		height: var(--h-control-small);
		padding: 0 4px;
		border-radius: var(--radius-small);
		color: inherit;
		font-size: inherit;
	}
	.crumb:hover {
		background: var(--bg-hover);
		color: var(--fg-strong);
	}
	.crumb:last-child {
		color: var(--fg);
	}
</style>
