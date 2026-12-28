import tailwindcss from '@tailwindcss/vite';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

// Saat `vite dev`, UI ada di 5377 dan server Rust di 5378. `/api` diteruskan ke sana, jadi
// mengubah berkas Svelte langsung terlihat tanpa membangun ulang apa pun di sisi Rust.
//
// `changeOrigin` sengaja tidak dipakai: server memeriksa host untuk cookie tokennya, dan
// menukar Origin akan membuat cookie itu dipasang untuk host yang salah.
const API_PORT = Number(process.env.OPEN_FILE_API_PORT) || 5378;
const UI_PORT = Number(process.env.OPEN_FILE_UI_PORT) || 5377;

export default defineConfig({
	server: {
		port: UI_PORT,
		strictPort: true,
		proxy: {
			'/api': { target: `http://127.0.0.1:${API_PORT}`, ws: true }
		}
	},
	// Tailwind ada di sini hanya demi komponen Edra dan shadcn yang disalin dari
	// v-auto-frontend; kerangka aplikasinya sendiri tetap memakai CSS biasa.
	plugins: [tailwindcss(), sveltekit()],
	test: {
		environment: 'jsdom',
		include: ['src/**/*.test.ts']
	}
});
