<!-- Huruf yang cocok di hasil pencarian, seperti di chooser IDEA: potongan yang cocok dapat
     latar sorot daftar yang membulat, bukan sekadar warna huruf lain.

     Pakai --bg-list-match, bukan --bg-search-match: yang kedua itu warna sorot di dalam editor
     dan diganti oleh skema warna (Darcula membuatnya hijau tua), sementara ini daftar. -->
<script lang="ts">
	let { text, positions = [] }: { text: string; positions?: number[] } = $props();

	// Indeks dari matcher di Rust dihitung per karakter Unicode, jadi teksnya dipecah begitu
	// juga — `text[i]` akan meleset pada emoji dan huruf di luar BMP.
	const chars = $derived([...text]);

	/** Indeks berurutan digabung jadi satu potongan, supaya "cat" di "catatan" jadi satu kotak
	 *  sorot, bukan tiga kotak yang berdempetan. */
	const parts = $derived.by(() => {
		const hit = new Set(positions);
		const out: { text: string; match: boolean }[] = [];
		for (const [i, ch] of chars.entries()) {
			const m = hit.has(i);
			const last = out[out.length - 1];
			if (last && last.match === m) last.text += ch;
			else out.push({ text: ch, match: m });
		}
		return out;
	});
</script>

<span class="wrap"
	>{#each parts as p, i (i)}{#if p.match}<mark class="hit">{p.text}</mark>{:else}{p.text}{/if}{/each}</span
>

<style>
	.wrap {
		overflow: hidden;
		text-overflow: ellipsis;
		min-width: 0;
	}
	.hit {
		background: var(--bg-list-match);
		color: var(--fg-list-match, inherit);
		border-radius: 3px;
		box-decoration-break: clone;
	}
</style>
