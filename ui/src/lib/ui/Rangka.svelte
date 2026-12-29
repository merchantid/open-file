<!-- Rangka: batang-batang abu yang berdenyut sementara isinya belum datang. Dipakai saat sesi
     sebelumnya sedang dipulihkan — halaman kosong yang tiba-tiba terisi terlihat seperti
     aplikasi yang baru saja lupa, padahal ia sedang mengingat. -->
<script lang="ts">
	let {
		lebar,
		tinggi = '10px',
		mendatar = false
	}: { lebar: string[]; tinggi?: string; mendatar?: boolean } = $props();
</script>

<div class={['rangka', { mendatar }]} aria-hidden="true">
	{#each lebar as w, i (i)}
		<span style:width={w} style:height={tinggi}></span>
	{/each}
</div>

<style>
	.rangka {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}
	.rangka.mendatar {
		flex-direction: row;
		align-items: center;
	}
	.rangka span {
		flex: none;
		border-radius: var(--radius-small);
		background: var(--bg-hover);
		animation: denyut 1.4s ease-in-out infinite;
	}
	.rangka span:nth-child(2n) {
		animation-delay: 0.2s;
	}
	.rangka span:nth-child(3n) {
		animation-delay: 0.4s;
	}
	@keyframes denyut {
		0%,
		100% {
			opacity: 0.45;
		}
		50% {
			opacity: 1;
		}
	}
	/* Orang yang mematikan animasi di sistemnya tetap dapat kotaknya, tanpa denyut. */
	@media (prefers-reduced-motion: reduce) {
		.rangka span {
			animation: none;
		}
	}
</style>
