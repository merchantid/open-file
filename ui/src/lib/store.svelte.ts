// Keadaan aplikasi. Satu objek, dibagi ke semua komponen — tidak ada prop yang diturunkan
// berlapis-lapis, karena hampir setiap panel perlu tahu berkas mana yang aktif.
import { namaTempatSampah, shortcut } from './platform';
import { isMarkdown } from './editor/markdown';
import { basename, dirname, inside, samePath } from './paths';
import { catat, type Jejak } from './riwayat';
import { susunUlang } from './editor/tabbar';
import { bacaSesi, saring, tulisSesi, type SesiTab } from './sesi';
import { RpcError, call, watchFiles, type DirEntry, type FileChange, type Root, type Settings } from './rpc';

/** Satu berkas yang sedang dibuka di sebuah tab.
 *
 *  `content` adalah yang ada di editor, `saved` yang terakhir diketahui ada di disk. Keduanya
 *  dipisah supaya "sudah berubah atau belum" bisa dijawab tanpa menanya disk. */
export interface Tab {
	path: string;
	name: string;
	content: string;
	saved: string;
	mtimeMs: number;
	readOnly: boolean;
	/** Akhir baris yang dipakai berkas ini di disk. CodeMirror hanya bisa memegang \n, jadi
	 *  CRLF dilepas saat dibaca dan dipasang lagi saat disimpan — tanpa ini, membuka berkas
	 *  Windows lalu menyimpannya akan diam-diam menukar seluruh akhir barisnya. */
	eol: '\n' | '\r\n';
	/** Berkasnya berubah di disk sementara Anda mengetik. Menyimpan akan menimpa. */
	conflict: boolean;
	/** Cara berkas ini disunting: `code` sebagai teks, `builder` sebagai dokumen.
	 *
	 *  Per tab, bukan per aplikasi: satu berkas README enak dibaca sebagai dokumen sementara
	 *  berkas di sebelahnya sedang dirapikan tabelnya sebagai teks. Berkas yang bukan markdown
	 *  selalu `code` — mode builder mengurai isinya sebagai markdown, dan `.json` yang diurai
	 *  begitu akan rusak. */
	mode: EditorMode;
	/** Tab yang disematkan: duduk di kiri dan tidak ikut tertutup oleh "Close Other Tabs"
	 *  dan kawan-kawannya. Hanya `Close` pada tab itu sendiri yang menutupnya. */
	pinned?: boolean;
	/** Mode builder saja: dokumennya dibuka untuk dibaca, tidak bisa diubah ("Viewing"). */
	viewOnly?: boolean;
	/** Tab folder: isinya bukan teks melainkan rantai kolom. Semua yang berurusan dengan
	 *  menyimpan, mengubah, dan memantau berkas melewatinya. */
	isDir?: boolean;
}

export type EditorMode = 'code' | 'builder';

/** Satu panel editor. Tanpa split hanya ada satu; "Split Right" dan "Split Down" menambahnya.
 *
 *  Panel hanya memegang *jalur*; isi berkasnya tetap satu di `tabs`. Karena itu berkas yang
 *  sama bisa tampil di dua panel dan ketikan di satu panel langsung terlihat di panel lain. */
export interface Pane {
	id: number;
	/** Tab panel ini, berurutan dari kiri. */
	paths: string[];
	active: string | null;
}

/** Warna berkas IDEA (File Color); namanya sama dengan token `--file-color-*`. */
export const FILE_COLORS = ['blue', 'green', 'orange', 'rose', 'violet', 'yellow', 'gray'] as const;
export type FileColor = (typeof FILE_COLORS)[number];

const KUNCI_WARNA = 'open-file.fileColors';

/** Warna berkas disimpan di browser ini saja, seperti lebar panel: ia hiasan, bukan isi. */
function bacaWarna(): Record<string, FileColor> {
	try {
		const mentah = JSON.parse(localStorage.getItem(KUNCI_WARNA) ?? '{}');
		const hasil: Record<string, FileColor> = {};
		for (const [k, v] of Object.entries(mentah)) {
			if ((FILE_COLORS as readonly string[]).includes(v as string)) hasil[k] = v as FileColor;
		}
		return hasil;
	} catch {
		return {};
	}
}

/** Pisahkan akhir baris dari isinya. Yang menentukan jenisnya adalah pemisah baris pertama;
 *  berkas tanpa baris baru dianggap \n. */
function pisahEol(isi: string): { eol: '\n' | '\r\n'; teks: string } {
	const i = isi.indexOf('\n');
	const eol = i > 0 && isi[i - 1] === '\r' ? '\r\n' : '\n';
	return { eol, teks: eol === '\r\n' ? isi.replace(/\r\n/g, '\n') : isi };
}

const SETTINGS_AWAL: Settings = {
	theme: 'light',
	fontSize: 13,
	editorFontSize: 13,
	showHidden: false,
	wordWrap: true,
	lineNumbers: true,
	reduceMotion: false,
	markdownMode: 'code'
};

class AppState {
	roots = $state<Root[]>([]);
	/** Isi tiap folder yang pernah dibuka, supaya menutup lalu membuka lagi tidak perlu membaca disk. */
	children = $state<Record<string, DirEntry[]>>({});
	expanded = $state<Record<string, boolean>>({});
	busyDirs = $state<Record<string, boolean>>({});

	/** Berkas yang sedang dibuka, masing-masing sekali — di panel mana pun ia tampil. */
	tabs = $state<Tab[]>([]);
	panes = $state<Pane[]>([{ id: 1, paths: [], active: null }]);
	/** Panel yang terakhir diklik atau diketik; ke sanalah berkas baru dibuka. */
	focusedPane = $state(1);
	/** Arah susunan panel: `row` berdampingan (Split Right), `column` bertumpuk (Split Down). */
	splitDir = $state<'row' | 'column'>('row');
	private nomorPanel = 1;

	private get pane(): Pane {
		return this.panes.find((p) => p.id === this.focusedPane) ?? this.panes[0];
	}

	/** Tab aktif di panel yang sedang dipakai. Mengisinya dengan jalur yang belum ada di
	 *  panel itu sekaligus menambahkannya sebagai tab di sana. */
	get activePath(): string | null {
		return this.pane.active;
	}
	set activePath(path: string | null) {
		const p = this.pane;
		if (path && !p.paths.includes(path)) p.paths.push(path);
		p.active = path;
	}

	fileColors = $state<Record<string, FileColor>>(bacaWarna());
	/** Baris yang disorot di pohon; tidak selalu sama dengan tab aktif. */
	selected = $state<string | null>(null);

	settings = $state<Settings>({ ...SETTINGS_AWAL });
	connected = $state(true);
	ready = $state(false);
	notice = $state<{ text: string; kind: 'info' | 'error' } | null>(null);

	active = $derived(this.tabs.find((t) => t.path === this.activePath) ?? null);
	anyDirty = $derived(this.tabs.some((t) => t.content !== t.saved));

	isDirty(t: Tab): boolean {
		return t.content !== t.saved;
	}

	private noticeTimer: ReturnType<typeof setTimeout> | undefined;

	/** Pesan di bilah status. Kabar biasa menghilang sendiri setelah beberapa detik; galat
	 *  tetap tinggal sampai ada pesan lain atau Esc, karena yang perlu dibaca justru itu. */
	say(text: string, kind: "info" | "error" = "info") {
		this.notice = { text, kind };
		clearTimeout(this.noticeTimer);
		if (kind === "info") {
			this.noticeTimer = setTimeout(() => {
				if (this.notice?.text === text) this.notice = null;
			}, 4000);
		}
	}

	/** Galat RPC jadi pesan yang bisa dibaca. 401 artinya cookie-nya belum ada atau tidak
	 *  berlaku lagi — `/api/login` memasangnya lalu kembali ke sini, atau menjelaskan sendiri
	 *  kalau server menuntut token. Sekali saja per tab, supaya browser yang menolak cookie
	 *  tidak berputar-putar; dan tidak saat ada ketikan yang belum disimpan. */
	private fail(e: unknown) {
		if (e instanceof RpcError) {
			if (e.status === 401) {
				if (!this.anyDirty && !sessionStorage.getItem('of-login')) {
					sessionStorage.setItem('of-login', '1');
					location.href = '/api/login';
					return;
				}
				this.say('Sesi berakhir. Muat ulang halaman ini untuk masuk lagi.', 'error');
				return;
			}
			this.say(e.message, 'error');
			return;
		}
		this.say(String(e), 'error');
	}

	// ---- memulai ----

	async start() {
		try {
			const [roots, settings] = await Promise.all([call('listRoots'), call('getSettings')]);
			this.roots = roots;
			this.settings = settings;
			this.applyAppearance();
			// Root yang tidak terlipat langsung dibaca isinya, supaya pohonnya tidak kosong.
			await Promise.all(roots.filter((r) => !r.collapsed).map((r) => this.openDir(r.path)));
			await this.pulihkanSesi();
			this.ready = true;
		} catch (e) {
			this.fail(e);
			this.ready = true;
		}
		this.listen();
	}

	// ---- sesi: keadaan jendela yang diingat browser ini ----

	/** Simpan keadaan sekarang. Dipanggil dari satu efek di halaman, jadi tiap tab yang dibuka,
	 *  digeser, atau ditutup langsung tercatat — tanpa menaburkan pemanggilan di mana-mana. */
	simpanSesi(ui: { panelOpen: boolean; panelTab: 'project' | 'search' }) {
		if (!this.ready) return;
		tulisSesi({
			tabs: this.tabs.map((t) => ({
				path: t.path,
				isDir: t.isDir,
				pinned: t.pinned,
				mode: t.mode
			})),
			panes: this.panes.map((p) => ({ paths: [...p.paths], active: p.active })),
			splitDir: this.splitDir,
			fokus: Math.max(
				this.panes.findIndex((p) => p.id === this.focusedPane),
				0
			),
			expanded: Object.keys(this.expanded).filter((k) => this.expanded[k]),
			selected: this.selected,
			...ui
		});
	}

	/** Buka lagi apa yang terbuka terakhir kali. Berkas yang sudah hilang atau tidak terbaca
	 *  dilewati diam-diam: sesi yang basi tidak boleh menghalangi aplikasinya terbuka. */
	private async pulihkanSesi() {
		const sesi = saring(
			bacaSesi(),
			this.roots.map((r) => r.path)
		);
		await Promise.all(sesi.expanded.map((d) => this.openDir(d)));
		await Promise.all(sesi.tabs.map((t) => this.muatTab(t)));
		if (sesi.panes.length > 0) {
			this.panes = sesi.panes.map((p, i) => ({ id: i + 1, paths: [...p.paths], active: p.active }));
			this.nomorPanel = this.panes.length;
			this.splitDir = sesi.splitDir;
			this.focusedPane = this.panes[sesi.fokus]?.id ?? this.panes[0].id;
		}
		this.selected = sesi.selected;
		// Berkas yang gagal dibaca meninggalkan jalur tanpa tab; ini yang membereskannya.
		this.rapikan();
	}

	private async muatTab(s: SesiTab) {
		if (this.tabs.some((t) => samePath(t.path, s.path))) return;
		if (s.isDir) {
			this.tabs.push({
				path: s.path,
				name: basename(s.path),
				isDir: true,
				content: '',
				saved: '',
				mtimeMs: 0,
				readOnly: true,
				eol: '\n',
				conflict: false,
				mode: 'code'
			});
			return;
		}
		try {
			const doc = await call('readFile', { path: s.path });
			const { eol, teks } = pisahEol(doc.content);
			this.tabs.push({
				path: doc.path,
				name: doc.name,
				content: teks,
				saved: teks,
				mtimeMs: doc.stat.mtimeMs,
				readOnly: doc.stat.readOnly,
				eol,
				conflict: false,
				mode: s.mode ?? this.modeAwal(doc.name),
				pinned: s.pinned
			});
		} catch {
			// Berkasnya sudah tidak ada: tabnya tidak dibuka, jalurnya dibereskan `rapikan`.
		}
	}

	private stopListening: (() => void) | null = null;

	private listen() {
		this.stopListening?.();
		this.stopListening = watchFiles({
			onChange: (c) => this.applyChange(c),
			// Tertinggal terlalu jauh: muat ulang yang terbuka, jangan menebak.
			onMissed: () => this.refreshOpenDirs(),
			onStatus: (connected) => {
				const kembali = connected && !this.connected;
				this.connected = connected;
				if (kembali) this.refreshOpenDirs();
			}
		});
	}

	// ---- folder ----

	async addRoot(path: string) {
		try {
			const root = await call('addRoot', { path });
			if (!this.roots.some((r) => r.id === root.id)) this.roots = [...this.roots, root];
			await this.openDir(root.path);
			this.say(`Folder ${root.name} dibuka`);
		} catch (e) {
			this.fail(e);
		}
	}

	async removeRoot(id: string) {
		const root = this.roots.find((r) => r.id === id);
		try {
			this.roots = await call('removeRoot', { id });
			if (root) this.forget(root.path);
		} catch (e) {
			this.fail(e);
		}
	}

	async setPinned(id: string, value: boolean) {
		try {
			this.roots = await call('setRootPinned', { id, value });
		} catch (e) {
			this.fail(e);
		}
	}

	/** Lupakan isi folder yang sudah ditutup, dan tab apa pun dari dalamnya. Tab berkas yang
	 *  belum disimpan **tidak** ditutup: menutup folder tidak boleh membuang ketikan orang. */
	private forget(rootPath: string) {
		for (const key of Object.keys(this.children)) {
			if (key.toLowerCase().startsWith(rootPath.toLowerCase())) {
				delete this.children[key];
				delete this.expanded[key];
			}
		}
		const tersisa = this.tabs.filter(
			(t) => !t.path.toLowerCase().startsWith(rootPath.toLowerCase()) || this.isDirty(t)
		);
		const terbuang = this.tabs.length - tersisa.length;
		this.tabs = tersisa;
		this.rapikan();
		const masihKotor = this.tabs.some((t) => t.path.toLowerCase().startsWith(rootPath.toLowerCase()));
		if (masihKotor) {
			this.say('Folder ditutup. Tab yang belum disimpan dibiarkan terbuka.');
		} else if (terbuang > 0) {
			this.say('Folder ditutup.');
		}
	}

	async openDir(path: string) {
		this.expanded[path] = true;
		if (this.children[path]) return;
		this.busyDirs[path] = true;
		try {
			this.children[path] = await call('listDir', { path });
		} catch (e) {
			this.fail(e);
			delete this.expanded[path];
		} finally {
			delete this.busyDirs[path];
		}
	}

	closeDir(path: string) {
		delete this.expanded[path];
	}

	async toggleDir(path: string) {
		if (this.expanded[path]) this.closeDir(path);
		else await this.openDir(path);
	}

	/** Baca ulang satu folder dari disk. */
	async refreshDir(path: string) {
		// Kolom folder membaca disk lewat `pathColumns`, bukan lewat `children`, jadi ia tidak
		// ikut berubah hanya karena cabang pohon dibaca ulang. Satu folder yang isinya mungkin
		// berubah sudah cukup jadi alasan kolomnya dibaca lagi — termasuk folder yang tidak
		// pernah dibuka di pohon, yang keluar lebih dulu di baris berikutnya.
		this.nonceBrowse++;
		if (!(path in this.children)) return;
		try {
			this.children[path] = await call('listDir', { path });
		} catch (e) {
			// Folder yang sudah dihapus bukan galat yang perlu diteriakkan.
			if (e instanceof RpcError && e.status === 404) {
				delete this.children[path];
				delete this.expanded[path];
				return;
			}
			this.fail(e);
		}
	}

	async refreshOpenDirs() {
		await Promise.all(Object.keys(this.children).map((p) => this.refreshDir(p)));
	}

	/** Buka cabang pohon sampai sebuah berkas terlihat. */
	async revealPath(path: string) {
		const root = this.roots.find((r) => path.toLowerCase().startsWith(r.path.toLowerCase()));
		if (!root) return;
		let p = dirname(path);
		const rantai: string[] = [];
		while (p.length >= root.path.length) {
			rantai.unshift(p);
			if (samePath(p, root.path)) break;
			const naik = dirname(p);
			if (naik === p) break;
			p = naik;
		}
		for (const dir of rantai) await this.openDir(dir);
		this.selected = path;
	}

	/** Buka satu berkas yang diketik dari kotak "Open". Folder induknya ikut dibuka kalau
	 *  berkas itu belum ada di dalam root mana pun: tanpa root, sandbox menolak membacanya
	 *  (lihat `server-rs/src/sandbox.rs`). */
	async openPath(path: string) {
		if (!this.roots.some((r) => path.toLowerCase().startsWith(r.path.toLowerCase()))) {
			await this.addRoot(dirname(path));
		}
		await this.openFile(path);
		await this.revealPath(path);
	}

	// ---- tab dan berkas ----

	/** Buka folder sebagai tab: isinya rantai kolom, bukan teks. Satu tab per folder, dan
	 *  folder yang sudah punya tab tinggal diaktifkan — sama persis dengan berkas. */
	openFolder(path: string) {
		const ada = this.tabs.find((t) => samePath(t.path, path));
		if (!ada) {
			this.tabs.push({
				path,
				name: basename(path),
				isDir: true,
				content: '',
				saved: '',
				mtimeMs: 0,
				readOnly: true,
				eol: '\n',
				conflict: false,
				mode: 'code'
			});
		}
		this.activePath = path;
		this.selected = path;
	}

	/** Tab folder berpindah ke folder lain. Satu tab adalah satu jendela ke pohon berkas, dan
	 *  menyusuri kolomnya menggeser jendela itu — bukan menumpuk satu tab baru tiap belokan. */
	openInFolderTab(from: string, to: string) {
		const t = this.tabs.find((x) => samePath(x.path, from) && x.isDir);
		// Tujuannya sudah punya tab sendiri: pakai yang itu daripada membuat dua tab kembar.
		if (!t || this.tabs.some((x) => samePath(x.path, to))) {
			this.openFolder(to);
			return;
		}
		t.path = to;
		t.name = basename(to);
		for (const p of this.panes) {
			p.paths = p.paths.map((x) => (samePath(x, from) ? to : x));
			if (p.active && samePath(p.active, from)) p.active = to;
		}
		this.selected = to;
	}

	async openFile(path: string) {
		const ada = this.tabs.find((t) => samePath(t.path, path));
		if (ada) {
			this.activePath = ada.path;
			this.selected = ada.path;
			return;
		}
		try {
			const doc = await call('readFile', { path });
			const { eol, teks } = pisahEol(doc.content);
			// Klik ganda memanggil ini dua kali berurutan, dan keduanya lolos pemeriksaan di
			// atas sebelum berkasnya selesai dibaca. Tanpa pemeriksaan ulang, berkas yang sama
			// jadi dua tab dengan kunci yang sama.
			const keduluan = this.tabs.find((t) => samePath(t.path, doc.path));
			if (keduluan) {
				this.activePath = keduluan.path;
				this.selected = keduluan.path;
				return;
			}
			this.tabs = [
				...this.tabs,
				{
					path: doc.path,
					name: doc.name,
					content: teks,
					saved: teks,
					mtimeMs: doc.stat.mtimeMs,
					readOnly: doc.stat.readOnly,
					eol,
					conflict: false,
					mode: this.modeAwal(doc.name)
				}
			];
			this.activePath = doc.path;
			this.selected = doc.path;
		} catch (e) {
			this.fail(e);
		}
	}

	// ---- riwayat: tombol mundur dan maju di bilah judul ----

	/** Yang pernah dilihat di jendela ini, berurutan, seperti riwayat satu tab browser. */
	riwayat = $state<Jejak[]>([]);
	riwayatAt = $state(-1);
	bisaMundur = $derived(this.riwayatAt > 0);
	bisaMaju = $derived(this.riwayatAt >= 0 && this.riwayatAt < this.riwayat.length - 1);

	/** Dipanggil dari satu `$effect` di halaman, jadi apa pun yang mengganti apa yang sedang
	 *  dilihat ikut tercatat: klik tab, buka dari pohon, menyusuri kolom folder, menutup tab,
	 *  sesi yang dipulihkan — tanpa perlu satu panggilan di tiap tempat itu. */
	catatRiwayat(path: string | null) {
		if (!path) return;
		const isDir = this.tabs.find((t) => samePath(t.path, path))?.isDir ?? false;
		const { riwayat, at } = catat(this.riwayat, this.riwayatAt, { path, isDir });
		this.riwayat = riwayat;
		this.riwayatAt = at;
	}

	mundur() {
		this.loncat(this.riwayatAt - 1);
	}

	maju() {
		this.loncat(this.riwayatAt + 1);
	}

	/** Yang tabnya sudah ditutup dibuka lagi, seperti tombol mundur di browser. */
	private loncat(i: number) {
		const jejak = this.riwayat[i];
		if (!jejak) return;
		this.riwayatAt = i;
		const ada = this.tabs.find((t) => samePath(t.path, jejak.path));
		if (ada) {
			const pane = this.panes.find((p) => p.paths.includes(ada.path));
			if (pane) this.activate(pane.id, ada.path);
			else this.activePath = ada.path;
			return;
		}
		// Tab folder berganti jalur saat kolomnya disusuri, jadi folder yang tadi dilihat tidak
		// punya tab lagi: bawa tab folder yang sedang terbuka kembali ke sana, bukan membuka tab
		// kedua — itu yang dilakukan tombol mundur browser pada tabnya sendiri.
		const kini = this.active;
		if (!jejak.isDir) void this.openFile(jejak.path);
		else if (kini?.isDir) this.openInFolderTab(kini.path, jejak.path);
		else this.openFolder(jejak.path);
	}

	/** Dibaca `FolderBrowser`: dinaikkan untuk memaksa kolomnya dibaca ulang dari disk. */
	nonceBrowse = $state(0);

	/** Tombol muat ulang: baca lagi dari disk apa yang sedang dilihat, berkas maupun folder. */
	async reloadActive() {
		const t = this.active;
		if (!t) return;
		if (!t.isDir) {
			await this.revert(t.path);
			return;
		}
		await this.refreshDir(t.path);
		this.nonceBrowse++;
	}

	/** Tab sebuah panel, sebagai berkasnya. */
	tabsOf(pane: Pane): Tab[] {
		return pane.paths
			.map((p) => this.tabs.find((t) => t.path === p))
			.filter((t): t is Tab => !!t);
	}

	/** Pilih sebuah tab di sebuah panel, dan pindahkan fokus ke panel itu. */
	activate(paneId: number, path: string) {
		const pane = this.panes.find((p) => p.id === paneId);
		if (!pane || !pane.paths.includes(path)) return;
		this.focusedPane = paneId;
		pane.active = path;
	}

	/** Tab yang diseret dijatuhkan: digeser di dalam panelnya sendiri, atau pindah ke panel
	 *  lain. `sebelum` adalah tab yang akan berada di kanannya, `null` berarti paling kanan. */
	dropTab(path: string, dariId: number, keId: number, sebelum: string | null) {
		const dari = this.panes.find((p) => p.id === dariId);
		const ke = this.panes.find((p) => p.id === keId);
		if (!dari || !ke || !dari.paths.includes(path)) return;
		if (dari !== ke) this.lepas(dari, new Set([path]));
		ke.paths = susunUlang(ke.paths, path, sebelum);
		ke.active = path;
		this.focusedPane = ke.id;
		// Panel asal bisa jadi kosong setelah tab terakhirnya pergi.
		this.rapikan();
	}

	/** Tutup satu tab di sebuah panel (bawaan: panel yang sedang dipakai). */
	closeTab(path: string, paneId = this.focusedPane) {
		this.closeTabs([path], paneId, true);
	}

	/** Jalur tab yang baru ditutup, yang terakhir di ujung — untuk "Reopen Closed Tab". */
	closedTabs = $state<string[]>([]);

	private ingatTertutup(paths: string[]) {
		const baru = this.closedTabs.filter((p) => !paths.includes(p));
		this.closedTabs = [...baru, ...paths].slice(-20);
	}

	/** Cabut beberapa jalur dari satu panel, dan pilih tetangga terdekat kalau tab aktifnya
	 *  ikut tercabut: ke kanan dulu, baru ke kiri. */
	private lepas(pane: Pane, tutup: Set<string>) {
		if (pane.active && tutup.has(pane.active)) {
			const i = pane.paths.indexOf(pane.active);
			const kanan = pane.paths.slice(i + 1).find((p) => !tutup.has(p));
			const kiri = pane.paths.slice(0, i).findLast((p) => !tutup.has(p));
			pane.active = kanan ?? kiri ?? null;
		}
		pane.paths = pane.paths.filter((p) => !tutup.has(p));
	}

	/** Samakan panel dengan `tabs` setelah ada berkas yang ditutup: jalur yang berkasnya sudah
	 *  tidak dibuka dibuang, dan panel yang jadi kosong ditutup — kecuali panel terakhir. */
	private rapikan() {
		const ada = new Set(this.tabs.map((t) => t.path));
		for (const p of this.panes) {
			if (p.paths.some((x) => !ada.has(x))) p.paths = p.paths.filter((x) => ada.has(x));
			if (!p.active || !p.paths.includes(p.active)) p.active = p.paths[0] ?? null;
		}
		if (this.panes.length > 1) {
			const berisi = this.panes.filter((p) => p.paths.length > 0);
			if (berisi.length !== this.panes.length) {
				this.panes = berisi.length > 0 ? berisi : [this.panes[0]];
			}
		}
		if (!this.panes.some((p) => p.id === this.focusedPane)) this.focusedPane = this.panes[0].id;
	}

	/** Menutup tab di satu panel (Close, Close Other Tabs, Close All Tabs, dst.).
	 *
	 *  Berkas yang masih tampil di panel lain hanya dicabut dari panel ini. Berkas yang tidak
	 *  tampil di mana-mana lagi benar-benar ditutup — kecuali kalau belum disimpan: ia
	 *  dibiarkan dan disebut di bilah status, karena tidak ada dialog "simpan dulu?" di sini
	 *  dan menolak lebih jujur daripada membuang ketikan diam-diam. Tab yang disematkan
	 *  dilewati, sama seperti di IDEA, kecuali `termasukPin` (butir `Close` pada tab itu). */
	closeTabs(paths: string[], paneId = this.focusedPane, termasukPin = false) {
		const pane = this.panes.find((p) => p.id === paneId);
		if (!pane) return;
		const diminta = new Set(paths);
		const diPanelLain = (p: string) => this.panes.some((x) => x !== pane && x.paths.includes(p));
		const calon = this.tabsOf(pane).filter(
			(t) => diminta.has(t.path) && (termasukPin || !t.pinned)
		);
		const kotor = calon.filter((t) => this.isDirty(t) && !diPanelLain(t.path));
		const tutup = new Set(calon.filter((t) => !kotor.includes(t)).map((t) => t.path));
		if (tutup.size > 0) {
			this.lepas(pane, tutup);
			const hilang = [...tutup].filter((p) => !this.panes.some((x) => x.paths.includes(p)));
			if (hilang.length > 0) {
				this.tabs = this.tabs.filter((t) => !hilang.includes(t.path));
				this.ingatTertutup(hilang);
			}
			this.rapikan();
		}
		if (kotor.length === 1 && paths.length === 1) {
			this.say(`${kotor[0].name} belum disimpan. Simpan dulu (${shortcut('Ctrl+S')}), atau urungkan.`, 'error');
		} else if (kotor.length === 1) {
			this.say(`${kotor[0].name} belum disimpan, jadi tetap dibuka.`, 'error');
		} else if (kotor.length > 1) {
			this.say(`${kotor.length} tab belum disimpan, jadi tetap dibuka.`, 'error');
		}
	}

	/** Sematkan atau lepas sematan. Tab yang disematkan dikumpulkan di kiri, di tiap panel
	 *  yang menampilkannya. */
	togglePin(path: string) {
		const t = this.tabs.find((x) => x.path === path);
		if (!t) return;
		t.pinned = !t.pinned;
		for (const pane of this.panes) {
			if (!pane.paths.includes(path)) continue;
			const lain = pane.paths.filter((p) => p !== path);
			const batas = lain.filter((p) => this.tabs.find((x) => x.path === p)?.pinned).length;
			pane.paths = [...lain.slice(0, batas), path, ...lain.slice(batas)];
		}
	}

	/** Membuka lagi tab yang terakhir ditutup dan belum dibuka kembali. */
	async reopenClosedTab() {
		const sisa = [...this.closedTabs];
		let path: string | undefined;
		while ((path = sisa.pop())) {
			if (!this.tabs.some((t) => samePath(t.path, path!))) break;
		}
		this.closedTabs = sisa;
		if (path) await this.openFile(path);
	}

	/** Split Right / Split Down: panel baru di sebelah panel asal, berisi berkas yang sama.
	 *
	 *  `move` memindahkan tabnya alih-alih menggandakannya ("Split and Move Right"). Panelnya
	 *  berjajar satu arah saja; memilih arah lain menyusun ulang semua panel ke arah itu. */
	split(dir: 'row' | 'column', path: string, paneId = this.focusedPane, move = false) {
		const i = this.panes.findIndex((p) => p.id === paneId);
		const asal = this.panes[i];
		if (!asal || !asal.paths.includes(path)) return;
		if (move && asal.paths.length < 2) return;
		const baru: Pane = { id: ++this.nomorPanel, paths: [path], active: path };
		if (move) this.lepas(asal, new Set([path]));
		this.panes = [...this.panes.slice(0, i + 1), baru, ...this.panes.slice(i + 1)];
		this.splitDir = dir;
		this.focusedPane = baru.id;
	}

	/** Mode builder: `true` untuk hanya melihat, `false` untuk mengedit. */
	setViewOnly(path: string, value: boolean) {
		const t = this.tabs.find((x) => x.path === path);
		if (t) t.viewOnly = value;
	}

	/** Pasang atau cabut warna sebuah berkas. */
	setFileColor(path: string, color: FileColor | null) {
		if (color) this.fileColors[path] = color;
		else delete this.fileColors[path];
		try {
			localStorage.setItem(KUNCI_WARNA, JSON.stringify(this.fileColors));
		} catch {
			// Penyimpanan browser penuh atau dimatikan: warnanya tetap berlaku sampai halaman ditutup.
		}
	}

	edit(path: string, content: string) {
		const t = this.tabs.find((x) => x.path === path);
		if (t) t.content = content;
	}

	/** Mode saat sebuah berkas baru dibuka: ikut pengaturan, tapi hanya untuk markdown. */
	private modeAwal(name: string): EditorMode {
		return isMarkdown(name) && this.settings.markdownMode === 'builder' ? 'builder' : 'code';
	}

	/** Sudah dijelaskan sekali di sesi ini bahwa builder menulis ulang markdown-nya. */
	private sudahDijelaskan = false;

	/** Pindah antara mode teks dan mode dokumen.
	 *
	 *  Isi tab tidak disentuh di sini: kedua mode membaca `content` yang sama, jadi berpindah
	 *  tidak pernah menghapus ketikan yang belum disimpan. */
	setMode(path: string, mode: EditorMode) {
		const t = this.tabs.find((x) => samePath(x.path, path));
		if (!t || t.mode === mode) return;
		if (mode === 'builder' && !isMarkdown(t.name)) {
			this.say(`${t.name} bukan berkas markdown; mode builder tidak berlaku.`, 'error');
			return;
		}
		t.mode = mode;
		// Dikatakan sekali, bukan tiap kali: mode builder mengurai markdown lalu menulisnya
		// kembali, jadi format berkasnya bisa dirapikan ulang begitu ada satu huruf diubah.
		// Orang berhak tahu itu sebelum menekan Ctrl+S, bukan sesudah melihat diff-nya.
		if (mode === 'builder' && !this.sudahDijelaskan) {
			this.sudahDijelaskan = true;
			this.say('Mode builder menulis ulang markdown-nya saat Anda mengubah isinya — tanda daftar dan pembungkus baris bisa berubah bentuk.');
		}
	}

	/** Simpan. `force` mengabaikan `mtime` dan menimpa apa pun yang ada di disk — itulah yang
	 *  dilakukan tombol "Timpa" pada peringatan bentrok. */
	async save(path?: string, force = false) {
		const t = path ? this.tabs.find((x) => x.path === path) : this.active;
		// Ctrl+S saat tab folder yang terbuka tidak menyimpan apa pun dan tidak mengeluh.
		if (!t || t.isDir) return;
		if (t.readOnly) {
			this.say(`${t.name} hanya-baca di disk.`, 'error');
			return;
		}
		if (!this.isDirty(t) && !force) return;
		try {
			const hasil = await call('writeFile', {
				path: t.path,
				// Akhir baris dipasang kembali seperti aslinya di disk.
				content: t.eol === '\r\n' ? t.content.replace(/\n/g, '\r\n') : t.content,
				expectedMtimeMs: force ? undefined : t.mtimeMs
			});
			if (hasil.conflict) {
				t.conflict = true;
				t.mtimeMs = hasil.stat.mtimeMs;
				this.say(`${t.name} berubah di disk. Tidak ada yang ditimpa.`, 'error');
				return;
			}
			t.saved = t.content;
			t.mtimeMs = hasil.stat.mtimeMs;
			t.conflict = false;
			this.say(`${t.name} tersimpan`);
		} catch (e) {
			this.fail(e);
		}
	}

	/** Buang ketikan dan ambil ulang dari disk. */
	async revert(path: string) {
		const t = this.tabs.find((x) => x.path === path);
		if (!t) return;
		try {
			const doc = await call('readFile', { path: t.path });
			const { eol, teks } = pisahEol(doc.content);
			t.content = teks;
			t.saved = teks;
			t.eol = eol;
			t.mtimeMs = doc.stat.mtimeMs;
			t.conflict = false;
			this.say(`${t.name} dimuat ulang dari disk`);
		} catch (e) {
			this.fail(e);
		}
	}

	// ---- membuat, mengganti nama, menyalin, membuang ----

	/** Papan klip berkas: Cut/Copy menaruhnya di sini, Paste di folder mana pun mengambilnya.
	 *  Isinya jalur, bukan isi berkas — yang dipindahkan tetap disk yang mengerjakan. */
	clip = $state<{ path: string; isDir: boolean; cut: boolean } | null>(null);

	/** Satu pintu untuk salin, pindah, duplikat, dan tempel: servernya memakai panggilan yang
	 *  sama, dan tiga perbedaannya hanya folder tujuan dan `copy`. */
	async pindah(path: string, dir: string, copy: boolean, isDir = false) {
		const asal = dirname(path);
		try {
			const { path: baru } = await call('moveEntry', { path, dir, copy });
			if (!copy) this.retarget(path, baru, isDir);
			await this.refreshDir(asal);
			if (!samePath(asal, dir)) await this.refreshDir(dir);
			this.selected = baru;
			this.say(copy ? `${basename(baru)} dibuat` : `${basename(baru)} dipindah ke ${basename(dir)}`);
			return baru;
		} catch (e) {
			this.fail(e);
			return null;
		}
	}

	/** Salinan di sebelahnya. Nama bentroknya diberi nomor oleh server, seperti "New file". */
	duplicate(path: string, isDir = false) {
		return this.pindah(path, dirname(path), true, isDir);
	}

	/** Tempel yang dipotong = pindah; yang disalin = salin. Yang dipotong hilang dari papan
	 *  klip setelah ditempel sekali, karena jalurnya sudah tidak ada lagi. */
	async paste(dir: string) {
		const c = this.clip;
		if (!c) return null;
		const baru = await this.pindah(c.path, dir, !c.cut, c.isDir);
		if (baru && c.cut) this.clip = null;
		return baru;
	}

	async rpcCreateFile(dir: string, name: string) {
		const doc = await call('createFile', { dir, name, content: '' }).catch((e) => {
			this.fail(e);
			throw e;
		});
		this.say(`${doc.name} dibuat`);
		return doc;
	}

	async rpcCreateFolder(dir: string, name: string) {
		try {
			const { path } = await call('createFolder', { dir, name });
			this.say(`${basename(path)} dibuat`);
			return path;
		} catch (e) {
			this.fail(e);
			return null;
		}
	}

	/** Ganti nama, lalu ikut perbaiki path tab yang terbuka. Tanpa itu, tab menunjuk ke berkas
	 *  yang sudah tidak ada dan penyimpanan berikutnya akan membuatnya lagi dengan nama lama. */
	async rename(path: string, name: string) {
		const dir = dirname(path);
		const adalahFolder = (this.children[dir] ?? []).find((e) => samePath(e.path, path))?.isDir ?? false;
		try {
			const { path: baru } = await call(adalahFolder ? 'renameFolder' : 'renameFile', { path, name });
			this.retarget(path, baru, adalahFolder);
			await this.refreshDir(dir);
			this.selected = baru;
			this.say(`Diganti jadi ${basename(baru)}`);
		} catch (e) {
			this.fail(e);
		}
	}

	/** Pindahkan tab, cabang pohon, dan sorotan dari path lama ke path baru. */
	private retarget(lama: string, baru: string, adalahFolder: boolean) {
		const ganti = (p: string) =>
			samePath(p, lama) ? baru : inside(p, lama) ? baru + p.slice(lama.length) : p;

		for (const t of this.tabs) {
			const p = ganti(t.path);
			if (p === t.path) continue;
			t.path = p;
			t.name = basename(p);
		}
		for (const p of this.panes) {
			p.paths = p.paths.map(ganti);
			if (p.active) p.active = ganti(p.active);
		}
		// Warna berkas ikut pindah ke nama barunya.
		for (const [k, v] of Object.entries(this.fileColors)) {
			const baruK = ganti(k);
			if (baruK === k) continue;
			delete this.fileColors[k];
			this.setFileColor(baruK, v);
		}

		if (adalahFolder) {
			// Isi cabang lama dilupakan, bukan dipindah: path setiap anaknya berubah, dan
			// membacanya ulang lebih murah daripada menulis ulang semuanya di sini.
			for (const key of Object.keys(this.children)) {
				if (samePath(key, lama) || inside(key, lama)) {
					delete this.children[key];
					delete this.expanded[key];
				}
			}
		}
	}

	/** Hapus betulan, tanpa Recycle Bin. Jalannya sama dengan `trash` — tab yang masih kotor
	 *  tetap menolak, tab yang bersih tetap ditutup — hanya panggilan terakhirnya yang beda. */
	hapusPermanen(path: string) {
		return this.buang(path, true);
	}

	/** Ke Recycle Bin / Trash. Berkas yang masih punya ketikan belum tersimpan ditolak di sini, bukan
	 *  dibuang lalu disesali. */
	trash(path: string) {
		return this.buang(path, false);
	}

	private async buang(path: string, permanen: boolean) {
		const t = this.tabs.find((x) => samePath(x.path, path));
		if (t && this.isDirty(t)) {
			this.say(`${t.name} belum disimpan. Simpan atau urungkan dulu.`, 'error');
			return;
		}
		const dir = dirname(path);
		try {
			await call(permanen ? 'deleteForever' : 'deleteFile', { path });
			if (t) this.tabs = this.tabs.filter((x) => x !== t);
			// Tab dari dalam folder yang dibuang ikut ditutup kalau bersih.
			this.tabs = this.tabs.filter(
				(x) => !inside(x.path, path) || this.isDirty(x)
			);
			this.rapikan();
			if (samePath(this.selected ?? '', path)) this.selected = null;
			await this.refreshDir(dir);
			this.say(permanen ? `${basename(path)} dihapus permanen` : `Dibuang ke ${namaTempatSampah}`);
		} catch (e) {
			this.fail(e);
		}
	}

	// ---- perubahan dari luar ----

	/** Berkas berubah di disk, dari Notepad, `git checkout`, atau apa pun.
	 *
	 *  Tab yang belum diubah dimuat ulang diam-diam — itu yang orang harapkan. Tab yang sedang
	 *  diketik **tidak** disentuh; ia hanya ditandai bentrok, karena menimpa ketikan orang
	 *  tanpa bertanya adalah cara tercepat kehilangan kepercayaan. */
	applyChange(c: FileChange) {
		if (c.dir in this.children) void this.refreshDir(c.dir);

		const t = this.tabs.find((x) => samePath(x.path, c.path));
		// Tab folder tidak punya isi yang bisa basi; kolomnya dibaca ulang saat dibuka lagi.
		if (!t || t.isDir) return;
		if (c.kind === 'remove') {
			t.conflict = true;
			this.say(`${t.name} hilang dari disk.`, 'error');
			return;
		}
		if (this.isDirty(t)) {
			t.conflict = true;
			return;
		}
		void this.reloadQuietly(t.path);
	}

	private async reloadQuietly(path: string) {
		try {
			const doc = await call('readFile', { path });
			const t = this.tabs.find((x) => x.path === path);
			// Dicek lagi: orang mungkin sudah mulai mengetik sementara `readFile` berjalan.
			if (!t || this.isDirty(t)) return;
			const { eol, teks } = pisahEol(doc.content);
			t.content = teks;
			t.saved = teks;
			t.eol = eol;
			t.mtimeMs = doc.stat.mtimeMs;
		} catch {
			// Berkas yang keburu hilang lagi tidak perlu dilaporkan dua kali.
		}
	}

	// ---- tampilan ----

	async setSettings(patch: Partial<Settings>) {
		const sebelum = { ...this.settings };
		this.settings = { ...this.settings, ...patch };
		this.applyAppearance();
		try {
			this.settings = await call('saveSettings', { patch });
			this.applyAppearance();
		} catch (e) {
			this.settings = sebelum;
			this.applyAppearance();
			this.fail(e);
		}
	}

	/** Token OpenIDEA dipilih lewat atribut di elemen `<html>`, persis seperti di sana. */
	applyAppearance() {
		if (typeof document === 'undefined') return;
		const el = document.documentElement;
		el.dataset.theme = this.settings.theme;
		// Kelas `dark` dipasang berdampingan dengan `data-theme`. Komponen Edra dan CSS
		// dokumen yang disalin dari v-auto-frontend memilih versi gelapnya lewat `.dark`;
		// satu baris di sini jauh lebih murah daripada menyunting belasan pemilih di sana,
		// dan membuat berkas salinan itu tetap bisa dibandingkan dengan aslinya.
		el.classList.toggle('dark', this.settings.theme.startsWith('dark'));
		// Dicermin ke localStorage supaya skrip kecil di app.html bisa memasang temanya sebelum
		// JavaScript aplikasi dimuat. Tanpa itu, pengguna tema gelap melihat kedipan putih
		// setiap kali halaman dibuka.
		try {
			localStorage.setItem("open-file.theme", this.settings.theme);
		} catch {
			// Mode penyamaran atau penyimpanan penuh; temanya tetap terpasang, cuma berkedip.
		}
		el.style.setProperty('--fs-ui', `${this.settings.fontSize}px`);
		if (this.settings.reduceMotion) el.dataset.reduceMotion = '';
		else delete el.dataset.reduceMotion;
	}
}

export const app = new AppState();

export { basename };
