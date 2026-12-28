import adapter from '@sveltejs/adapter-static';

/** Satu halaman, dirender di browser: server Rust menyajikan `build/` apa adanya.
 *  `fallback` membuat setiap URL jatuh ke index.html, jadi routing terjadi di klien. */
export default {
	kit: {
		adapter: adapter({ pages: 'build', assets: 'build', fallback: 'index.html', precompress: false }),
		alias: { $lib: 'src/lib' }
	}
};
