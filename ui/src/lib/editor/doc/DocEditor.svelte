<script lang="ts">
	import { onDestroy, onMount, tick, untrack } from 'svelte';
	import type { Editor } from '@tiptap/core';
	import CodeBlockLowlight from '@tiptap/extension-code-block-lowlight';
	import { all, createLowlight } from 'lowlight';
	import { SvelteNodeViewRenderer } from 'svelte-tiptap';
	import initEditor from '$lib/components/edra/editor';
	import '$lib/components/edra/editor.css';
	import '$lib/components/edra/onedark.css';
	import CodeBlock from '$lib/components/edra/shadcn/components/CodeBlock.svelte';
	import SlashCommandList from '$lib/components/edra/shadcn/components/SlashCommandList.svelte';
	import slashcommand from '$lib/components/edra/extensions/slash-command/slashcommand';
	import LinkMenu from '$lib/components/edra/shadcn/menus/Link.svelte';
	import { ImageExtended } from '$lib/components/edra/extensions/image/ImageExtended';
	import ImageExtendedComp from '$lib/components/edra/shadcn/components/ImageExtended.svelte';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import TableIcon from '@lucide/svelte/icons/table';
	import Images from '@lucide/svelte/icons/images';
	import List from '@lucide/svelte/icons/list';
	import ListOrdered from '@lucide/svelte/icons/list-ordered';
	import ListChecks from '@lucide/svelte/icons/list-checks';
	import Plus from '@lucide/svelte/icons/plus';
	import Ellipsis from '@lucide/svelte/icons/ellipsis';
	import Quote from '@lucide/svelte/icons/quote';
	import Code from '@lucide/svelte/icons/code';
	import Minus from '@lucide/svelte/icons/minus';
	import Calendar from '@lucide/svelte/icons/calendar';
	import ChartColumn from '@lucide/svelte/icons/chart-column';
	import { DocChart, DocDate, DocMention } from './nodes';
	import { DocHeadingTools } from './headingTools';
	import ChartView from './ChartView.svelte';
	import TableTools from './TableTools.svelte';
	import { DocTable } from './docTable';
	import DocBubble from './DocBubble.svelte';
	import { FontFamily } from '@tiptap/extension-text-style';
	import { setDirDokumen } from './api';
	import { MarkdownBerkas, TaskListRapat, gambarBlok } from './berkas';
	import { joinFrontmatter, splitFrontmatter } from '../markdown';
	import { app } from '$lib/store.svelte';
	import './doc.css';

	// Beda utama dengan aslinya di v-auto-frontend: di sana dokumen hidup di belakang REST API
	// dengan nomor versi, riwayat, dan simpan otomatis tiap detik. Di sini yang ada cuma berkas
	// di disk, dan aturan mainnya sudah ditetapkan aplikasi: tiap ketukan masuk ke store (tab
	// jadi "belum disimpan"), Ctrl+S yang menulisnya, dan bentrok di disk ditangani store juga.
	// Jadi lapisan datanya diganti; kerangka, kerangka judul, bilah sisip, dan menunya tidak.
	let {
		path,
		name,
		content,
		readOnly,
		viewOnly = false,
		onchange,
		onprompt
	}: {
		path: string;
		name: string;
		content: string;
		readOnly: boolean;
		/** Dipilih "Viewing" di menu tab: dokumennya tampil tanpa bisa diubah. */
		viewOnly?: boolean;
		onchange: (text: string) => void;
		onprompt: (o: { title: string; label: string; value: string; ok: string }) => Promise<string | null>;
	} = $props();

	const lowlight = createLowlight(all);
	let element = $state<HTMLElement>();
	let scroller = $state<HTMLElement>();
	let col = $state<HTMLElement>();
	let editor = $state<Editor>();
	let editing = $state(untrack(() => !readOnly && !viewOnly));
	let serif = $state(false);
	let headings = $state<{ pos: number; level: number; text: string }[]>([]);
	let active = $state(0);
	let words = $state(0);
	let chars = $state(0);

	const title = $derived(name);

	/** Blok frontmatter berkas ini, dipotong sebelum diurai dan ditempel lagi saat ditulis.
	 *
	 *  Tidak ada di v-auto karena backend-nya menyimpan frontmatter terpisah. Di sini ia ada di
	 *  dalam berkas, dan Tiptap akan membacanya sebagai garis horizontal lalu beberapa baris
	 *  teks biasa — sekali disimpan, berkasnya kehilangan judul, tanggal, dan tag. */
	let front = '';
	/** Isi berkas seperti saat dimuat — dipakai hanya untuk menentukan baris akhirnya. */
	let asli = '';
	/** Teks terakhir yang kita kirim ke store, untuk mengenali gema dari props. */
	let terkirim: string | null = null;

	const md = () => (editor?.storage as unknown as { markdown: { getMarkdown: () => string } }).markdown.getMarkdown();

	/** Markdown yang ada di editor sekarang, lengkap kembali dengan frontmatter-nya. */
	function schedule() {
		if (!editor) return;
		const teks = joinFrontmatter(front, md(), asli);
		if (teks === terkirim) return;
		terkirim = teks;
		onchange(teks);
	}

	function readOutline() {
		if (!editor) return;
		const hs: typeof headings = [];
		editor.state.doc.descendants((n, pos) => {
			if (n.type.name === 'heading') hs.push({ pos, level: n.attrs.level, text: n.textContent });
			return n.type.name !== 'heading';
		});
		headings = hs;
		const text = editor.state.doc.textContent;
		chars = text.length;
		words = text.split(/\s+/).filter(Boolean).length;
		onScroll();
	}

	function onScroll() {
		if (!editor || !scroller) return;
		const top = scroller.getBoundingClientRect().top + 80;
		let a = 0;
		headings.forEach((h, i) => {
			const dom = editor!.view.nodeDOM(h.pos) as HTMLElement | null;
			if (dom && dom.getBoundingClientRect().top <= top) a = i;
		});
		active = a;
	}

	function goTo(h: { pos: number }) {
		const dom = editor?.view.nodeDOM(h.pos) as HTMLElement | null;
		dom?.scrollIntoView({ behavior: 'smooth', block: 'start' });
		editor?.chain().setTextSelection(h.pos + 1).run();
	}

	async function open(markdown: string) {
		editor?.destroy();
		await tick();
		editor = initEditor(
			element,
			markdown,
			[
				CodeBlockLowlight.configure({ lowlight }).extend({ addNodeView: () => SvelteNodeViewRenderer(CodeBlock) }),
				// Tiga override supaya satu kali simpan tidak mengubah apa pun selain yang
				// diketik; alasan masing-masing ada di `berkas.ts`.
				MarkdownBerkas,
				TaskListRapat,
				gambarBlok(ImageExtended(ImageExtendedComp)),
				DocDate,
				DocMention,
				DocTable,
				FontFamily,
				DocChart(SvelteNodeViewRenderer(ChartView)),
				DocHeadingTools.configure({ onCopied: () => app.say('Tautan ke judul disalin') }),
				slashcommand(SlashCommandList)
			],
			{
				editable: editing,
				onUpdate: () => {
					schedule();
					readOutline();
				},
				onTransaction: (p) => {
					editor = undefined;
					editor = p.editor;
				}
			}
		);
		readOutline();
		// tautan #judul (dari "Salin tautan ke judul") → gulir ke heading itu
		const id = decodeURIComponent(location.hash.slice(1));
		if (id) requestAnimationFrame(() => element?.querySelector(`[id="${CSS.escape(id)}"]`)?.scrollIntoView({ block: 'start' }));
	}

	/** Pasang isi berkas ke editor. Frontmatter dipotong dulu; lihat `front` di atas. */
	async function muat(teks: string) {
		const pecah = splitFrontmatter(teks);
		front = pecah.front;
		asli = teks;
		terkirim = teks;
		setDirDokumen(path);
		await open(pecah.body);
	}

	onMount(() => void muat(content));
	onDestroy(() => {
		clearTimeout(tundaMuat);
		editor?.destroy();
	});

	// Berkasnya dimuat ulang dari disk, atau diurungkan: seluruh isi dokumen diganti. Gema dari
	// ketikan kita sendiri dikenali lewat `terkirim` dan tidak ikut memuat ulang — tanpa itu
	// kursor melompat ke awal setiap kali satu huruf diketik.
	//
	// open-file: ditunda sebentar. Dengan split, berkas yang sama bisa sedang diketik sebagai
	// teks di panel sebelah; memuat ulang seluruh dokumen pada tiap ketukan di sana terlalu
	// mahal, jadi yang dimuat hanya keadaan setelah ketikannya berhenti.
	let tundaMuat: ReturnType<typeof setTimeout> | undefined;
	$effect(() => {
		const c = content;
		clearTimeout(tundaMuat);
		if (!editor || c === terkirim) return;
		tundaMuat = setTimeout(() => {
			if (c !== terkirim) void muat(c);
		}, 300);
	});

	// Mengedit atau hanya melihat: ikut pilihan di menu tab, dan berkas hanya-baca di disk tidak
	// pernah bisa diedit. `editor` dibaca di dalam `untrack`: setEditable memicu transaksi yang
	// mengganti `editor`, dan tanpa itu efek ini berulang tanpa henti.
	$effect(() => {
		const v = !readOnly && !viewOnly;
		untrack(() => {
			editing = v;
			// `false`: berganti antara mengedit dan melihat bukan perubahan isi, jadi tidak boleh
			// membuat berkasnya "belum disimpan".
			editor?.setEditable(v, false);
		});
	});

	const today = () => new Date(Date.now() + 7 * 3600_000).toISOString().slice(0, 10);
	const SAMPLE_CHART = JSON.stringify({ title: 'Judul diagram', labels: ['Jan', 'Feb', 'Mar'], series: [{ name: 'GMV', data: [1, 2, 3] }] });
	/** Gambar: alamat http, atau path relatif terhadap berkas ini — yang kedua itu yang masuk
	 *  akal di editor berkas, dan ditampilkan lewat `/api/raw`. */
	async function insertImage() {
		const src = await onprompt({
			title: 'Image',
			label: 'Path relatif terhadap berkas ini, atau alamat http',
			value: '',
			ok: 'Insert'
		});
		if (src) editor?.chain().focus().setImage({ src }).run();
	}

	function onKey(e: KeyboardEvent) {
		if (!editor || !(e.metaKey || e.ctrlKey) || !e.shiftKey) return;
		const run = { Digit7: () => editor!.chain().focus().toggleOrderedList().run(), Digit8: () => editor!.chain().focus().toggleBulletList().run(), Digit9: () => editor!.chain().focus().toggleTaskList().run() }[e.code];
		if (run) {
			e.preventDefault();
			run();
		}
	}
</script>

<svelte:window onkeydown={onKey} />

<div class="doc-page" class:doc-serif={serif}>
	<!-- open-file: bilah atas dokumen (salin/unduh/cetak, status simpan, tombol Save, pilihan
	     Mengedit/Melihat) tidak ada di sini. Aksinya pindah ke menu ⋮ di bilah tab
	     (`Tabs.svelte`); status dan Save sudah ada di tab, bilah judul, dan bilah status. -->

	<!-- Bentrok di disk, berkas hanya-baca, dan tab-nya sendiri ditangani di luar komponen ini:
	     peringatannya ada di EditorArea, bilah tab di atasnya, dan bilah status di bawahnya. -->

	<div class="doc-scroll" bind:this={scroller} onscroll={onScroll}>
		<div class="doc-col" bind:this={col}>
			<div bind:this={element} class="doc-body"></div>
			{#if editor && !editor.isDestroyed && editing && col}<TableTools {editor} host={col} />{/if}
		</div>
	</div>

	{#if headings.length > 1}
		<nav class="doc-outline" aria-label="Kerangka">
			<div class="doc-ticks">
				{#each headings as h, i (h.pos)}<span class="doc-tick" class:on={i === active} style="width: {i === active ? 16 : 18 - h.level * 3}px"></span>{/each}
			</div>
			<div class="doc-outline-pop">
				{#each headings as h, i (h.pos)}
					<button class:on={i === active} style="padding-left: {(h.level - 1) * 12 + 10}px" onclick={() => goTo(h)}>{h.text || 'Tanpa judul'}</button>
				{/each}
			</div>
		</nav>
	{/if}

	{#if editor && !editor.isDestroyed}
		<DocBubble {editor} bind:serif />
		<LinkMenu {editor} />
		{#if editing}
			<div class="doc-insert" role="toolbar" aria-label="Sisipkan">
				<button class="doc-ib" aria-label="Tabel" title="Tabel" onclick={() => editor!.chain().focus().insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run()}><TableIcon class="size-4" /></button>
				<DropdownMenu.Root>
					<DropdownMenu.Trigger class="doc-ib" aria-label="Media"><Images class="size-4" /><ChevronDown class="size-3 opacity-60" /></DropdownMenu.Trigger>
					<DropdownMenu.Content side="top" class="w-48">
						<DropdownMenu.Item onclick={insertImage}><Images class="size-4" />Gambar…</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
				<DropdownMenu.Root>
					<DropdownMenu.Trigger class="doc-ib" aria-label="Daftar"><List class="size-4" /><ChevronDown class="size-3 opacity-60" /></DropdownMenu.Trigger>
					<DropdownMenu.Content side="top" class="w-56">
						<DropdownMenu.Item onclick={() => editor!.chain().focus().toggleBulletList().run()}><List class="size-4" />Daftar berpoin<DropdownMenu.Shortcut>⇧⌘8</DropdownMenu.Shortcut></DropdownMenu.Item>
						<DropdownMenu.Item onclick={() => editor!.chain().focus().toggleOrderedList().run()}><ListOrdered class="size-4" />Daftar bernomor<DropdownMenu.Shortcut>⇧⌘7</DropdownMenu.Shortcut></DropdownMenu.Item>
						<DropdownMenu.Item onclick={() => editor!.chain().focus().toggleTaskList().run()}><ListChecks class="size-4" />Daftar periksa<DropdownMenu.Shortcut>⇧⌘9</DropdownMenu.Shortcut></DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
				<DropdownMenu.Root>
					<DropdownMenu.Trigger class="doc-ib" aria-label="Sisipkan"><Plus class="size-4" /><ChevronDown class="size-3 opacity-60" /></DropdownMenu.Trigger>
					<DropdownMenu.Content side="top" class="w-52">
						<DropdownMenu.Item onclick={() => editor!.chain().focus().toggleBlockquote().run()}><Quote class="size-4" />Kutipan</DropdownMenu.Item>
						<DropdownMenu.Item onclick={() => editor!.chain().focus().toggleCodeBlock().run()}><Code class="size-4" />Blok kode</DropdownMenu.Item>
						<DropdownMenu.Item onclick={() => editor!.chain().focus().setHorizontalRule().run()}><Minus class="size-4" />Pembatas</DropdownMenu.Item>
						<DropdownMenu.Item onclick={() => editor!.chain().focus().insertContent({ type: 'docDate', attrs: { value: today() } }).run()}><Calendar class="size-4" />Tanggal</DropdownMenu.Item>
						<DropdownMenu.Item onclick={() => editor!.chain().focus().insertContent({ type: 'docChart', attrs: { src: SAMPLE_CHART } }).run()}><ChartColumn class="size-4" />Diagram</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
				<DropdownMenu.Root>
					<DropdownMenu.Trigger class="doc-ib" aria-label="Alat lainnya"><Ellipsis class="size-4" /></DropdownMenu.Trigger>
					<DropdownMenu.Content side="top" class="w-56">
						<DropdownMenu.Label class="font-normal text-muted-foreground">{words.toLocaleString('id-ID')} kata · {chars.toLocaleString('id-ID')} karakter</DropdownMenu.Label>
						<DropdownMenu.Separator />
						<DropdownMenu.CheckboxItem checked={serif} onCheckedChange={() => (serif = true)}>Gaya font Serif</DropdownMenu.CheckboxItem>
						<DropdownMenu.CheckboxItem checked={!serif} onCheckedChange={() => (serif = false)}>Gaya font Sans</DropdownMenu.CheckboxItem>
					</DropdownMenu.Content>
				</DropdownMenu.Root>

			</div>
		{/if}
	{/if}
</div>
