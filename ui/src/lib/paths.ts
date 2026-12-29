// Path datang dari server apa adanya — di Windows berarti backslash. UI tidak menormalkannya:
// path yang ditampilkan harus sama persis dengan yang ada di disk, supaya bisa disalin dan
// ditempel ke Explorer atau terminal tanpa diterjemahkan dulu.

const SEP = /[\\/]/;

export function basename(path: string): string {
	const parts = path.split(SEP).filter(Boolean);
	// `C:\` tidak punya nama dasar; pakai awalan drive-nya.
	return parts[parts.length - 1] ?? path;
}

export function dirname(path: string): string {
	const i = Math.max(path.lastIndexOf('\\'), path.lastIndexOf('/'));
	if (i <= 0) return path;
	// `C:\a` -> `C:\`, bukan `C:`
	if (path[i - 1] === ':') return path.slice(0, i + 1);
	return path.slice(0, i);
}

export function extname(path: string): string {
	const name = basename(path);
	const i = name.lastIndexOf('.');
	// `.gitignore` itu nama, bukan akhiran.
	return i > 0 ? name.slice(i + 1).toLowerCase() : '';
}

/** Pemisah yang dipakai path ini, supaya penggabungan tidak mencampur `\` dan `/`. */
export function sep(path: string): string {
	return path.includes('\\') ? '\\' : '/';
}

export function join(dir: string, name: string): string {
	const s = sep(dir);
	return dir.endsWith(s) ? dir + name : dir + s + name;
}

/** `child` berada DI DALAM `dir`, bukan `dir` itu sendiri. Pemisahnya ikut path yang diberi,
 *  bukan ditebak: menulis `dir + '\\'` membuat pemeriksaan ini tidak pernah cocok di macOS
 *  dan Linux, dan diam-diam — tidak ada galat, cuma penjaga yang tidak pernah menyala. */
export function inside(child: string, dir: string): boolean {
	const s = sep(dir);
	const awal = dir.endsWith(s) ? dir : dir + s;
	return child.toLowerCase().startsWith(awal.toLowerCase());
}

/** Setiap folder dari `path` naik sampai (dan termasuk) `root`. Dipakai untuk membuka cabang
 *  pohon sampai ke sebuah berkas. Urutannya dari luar ke dalam. */
export function ancestors(path: string, root: string): string[] {
	const out: string[] = [];
	let p = dirname(path);
	while (p.length >= root.length && p !== dirname(p)) {
		out.push(p);
		if (samePath(p, root)) break;
		p = dirname(p);
	}
	return out.reverse();
}

/** Windows tidak membedakan huruf besar-kecil, jadi dua path yang sama bisa tampil beda.
 *  Server mengembalikan huruf aslinya, tapi path yang diketik orang belum tentu. */
export function samePath(a: string, b: string): boolean {
	return a.toLowerCase() === b.toLowerCase();
}

/** `C:\proyek\situs\src\a.md` dengan root `C:\proyek\situs` -> `src/a.md` */
export function relative(path: string, root: string): string {
	if (!path.toLowerCase().startsWith(root.toLowerCase())) return path;
	return path.slice(root.length).replace(/^[\\/]/, '').replace(/\\/g, '/');
}

/** `12 KB`, `3,4 MB`. Byte mentah hanya berguna untuk berkas yang sangat kecil. */
export function humanSize(bytes: number): string {
	if (bytes < 1024) return `${bytes} B`;
	if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
	return `${(bytes / 1024 / 1024).toFixed(1).replace('.', ',')} MB`;
}

/** Berkas yang masuk akal dibuka di editor teks. Yang lain tetap bisa dicoba — server yang
 *  menolak kalau isinya biner — tapi tidak dibuka dengan satu klik. */
const TEKS = new Set([
	'md', 'markdown', 'mdx', 'txt', 'text', 'rst', 'adoc', 'org',
	'js', 'mjs', 'cjs', 'ts', 'mts', 'cts', 'jsx', 'tsx', 'svelte', 'vue',
	'json', 'jsonc', 'json5', 'yaml', 'yml', 'toml', 'ini', 'cfg', 'conf', 'env',
	'html', 'htm', 'xml', 'svg', 'css', 'scss', 'sass', 'less',
	'rs', 'go', 'py', 'rb', 'java', 'kt', 'kts', 'c', 'h', 'cpp', 'hpp', 'cs', 'php', 'swift',
	'sh', 'bash', 'zsh', 'ps1', 'bat', 'cmd', 'sql', 'graphql', 'gql',
	'gitignore', 'gitattributes', 'editorconfig', 'lock', 'log', 'csv', 'tsv', 'diff', 'patch'
]);

export function looksEditable(name: string): boolean {
	const ext = extname(name);
	if (ext) return TEKS.has(ext);
	// Tanpa akhiran: nama-nama yang sudah dikenal, atau berawalan titik seperti `.gitignore`.
	const n = name.toLowerCase();
	return n.startsWith('.') || ['readme', 'license', 'notice', 'makefile', 'dockerfile'].includes(n);
}
