<script lang="ts">
	// Bilah format teks ala Claude Docs: yang sering dipakai tampil, sisanya di dropdown.
	import type { Editor } from '@tiptap/core';
	import { EdraBubbleMenu } from '$lib/components/edra/shadcn';
	import QuickColors from '$lib/components/edra/shadcn/components/toolbar/QuickColors.svelte';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import Bold from '@lucide/svelte/icons/bold';
	import Italic from '@lucide/svelte/icons/italic';
	import Underline from '@lucide/svelte/icons/underline';
	import Strikethrough from '@lucide/svelte/icons/strikethrough';
	import Superscript from '@lucide/svelte/icons/superscript';
	import Subscript from '@lucide/svelte/icons/subscript';
	import Braces from '@lucide/svelte/icons/braces';
	import List from '@lucide/svelte/icons/list';
	import ListOrdered from '@lucide/svelte/icons/list-ordered';
	import ListChecks from '@lucide/svelte/icons/list-checks';
	import AlignLeft from '@lucide/svelte/icons/align-left';
	import AlignCenter from '@lucide/svelte/icons/align-center';
	import AlignRight from '@lucide/svelte/icons/align-right';
	import AlignJustify from '@lucide/svelte/icons/align-justify';
	import Link from '@lucide/svelte/icons/link';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import Check from '@lucide/svelte/icons/check';

	let { editor, serif = $bindable(false) }: { editor: Editor; serif?: boolean } = $props();

	// Bilah ikut dirender ulang tiap transaksi (Edra mengganti `editor`), jadi isActive selalu segar.
	const on = (name: string, attrs?: Record<string, unknown>) => editor.isActive(name, attrs);
	const chain = () => editor.chain().focus();
	const level = $derived([1, 2, 3].find((l) => on('heading', { level: l })) ?? 0);
	const styleName = $derived(level ? `Judul ${level}` : 'Isi');

	let tab = $state<'gaya' | 'kustom'>('gaya');
	const SIZES = [9, 10, 11, 12, 14, 16, 18, 24, 30, 36];
	// Ukuran tampil dalam pt (seperti Claude); tersimpan sebagai px di mark textStyle.
	const sizePt = $derived.by(() => {
		const fs = editor.getAttributes('textStyle').fontSize as string | undefined;
		if (fs) return Math.round(parseFloat(fs) * (fs.endsWith('pt') ? 1 : 0.75));
		return level ? [27, 18, 15][level - 1] : 12;
	});
	const family = $derived((editor.getAttributes('textStyle').fontFamily as string | undefined) ?? '');
	const FAMILIES = [
		{ label: 'Sans', value: '' },
		{ label: 'Serif', value: 'var(--doc-serif)' },
		{ label: 'Mono', value: 'ui-monospace, monospace' }
	];

	function setLink() {
		if (on('link')) return chain().unsetLink().run();
		const url = window.prompt('Alamat tautan:', 'https://');
		if (url && url !== 'https://') chain().setLink({ href: url }).run();
	}

	const styles = [
		{ label: 'Isi', key: '⌥⌘0', active: () => level === 0, run: () => chain().setParagraph().run(), cls: 'is-body' },
		{ label: 'Judul 1', key: '⌥⌘1', active: () => level === 1, run: () => chain().setHeading({ level: 1 }).run(), cls: 'is-h1' },
		{ label: 'Judul 2', key: '⌥⌘2', active: () => level === 2, run: () => chain().setHeading({ level: 2 }).run(), cls: 'is-h2' },
		{ label: 'Judul 3', key: '⌥⌘3', active: () => level === 3, run: () => chain().setHeading({ level: 3 }).run(), cls: 'is-h3' }
	];
	const marks = [
		{ label: 'Garis bawah', key: '⌘U', icon: Underline, active: () => on('underline'), run: () => chain().toggleUnderline().run() },
		{ label: 'Coret', key: '⇧⌘S', icon: Strikethrough, active: () => on('strike'), run: () => chain().toggleStrike().run() },
		{ label: 'Superskrip', key: '⌘.', icon: Superscript, active: () => on('superscript'), run: () => chain().toggleSuperscript().run() },
		{ label: 'Subskrip', key: '⌘,', icon: Subscript, active: () => on('subscript'), run: () => chain().toggleSubscript().run() }
	];
	const lists = [
		{ label: 'Daftar berpoin', icon: List, active: () => on('bulletList'), run: () => chain().toggleBulletList().run() },
		{ label: 'Daftar bernomor', icon: ListOrdered, active: () => on('orderedList'), run: () => chain().toggleOrderedList().run() },
		{ label: 'Daftar tugas', icon: ListChecks, active: () => on('taskList'), run: () => chain().toggleTaskList().run() }
	];
	const aligns = [
		{ label: 'Rata kiri', value: 'left', icon: AlignLeft },
		{ label: 'Rata tengah', value: 'center', icon: AlignCenter },
		{ label: 'Rata kanan', value: 'right', icon: AlignRight },
		{ label: 'Rata kiri-kanan', value: 'justify', icon: AlignJustify }
	];
	const alignNow = $derived(aligns.find((a) => a.value !== 'left' && on('paragraph', { textAlign: a.value })) ?? aligns[0]);
	const listNow = $derived(lists.find((l) => l.active()) ?? lists[0]);
	const noPortal = { disabled: true };
</script>

<EdraBubbleMenu {editor} class="doc-bubble">
	<!-- Isi / Judul -->
	<DropdownMenu.Root onOpenChange={(o) => o && (tab = 'gaya')}>
		<DropdownMenu.Trigger class="doc-bb doc-bb-style" aria-label="Gaya teks">
			{styleName} <span class="doc-bb-dim">{sizePt}</span><ChevronDown class="size-3 opacity-60" />
		</DropdownMenu.Trigger>
		<DropdownMenu.Content portalProps={noPortal} align="start" sideOffset={6} class="doc-bm w-[240px]">
			<div class="doc-bm-tabs">
				<button class:on={tab === 'gaya'} onclick={() => (tab = 'gaya')}>Gaya</button>
				<button class:on={tab === 'kustom'} onclick={() => (tab = 'kustom')}>Kustom</button>
			</div>
			{#if tab === 'gaya'}
				{#each styles as s (s.label)}
					<DropdownMenu.Item class="doc-bm-item {s.cls}" onSelect={s.run}>
						<span class="flex-1">{s.label}</span>
						{#if s.active()}<Check class="doc-bm-check" />{/if}
						<kbd>{s.key}</kbd>
					</DropdownMenu.Item>
				{/each}
				<DropdownMenu.Separator />
				<DropdownMenu.Sub>
					<DropdownMenu.SubTrigger class="doc-bm-item">
						<span class="flex-1">Gaya font</span><span class="doc-bb-dim">{serif ? 'Serif' : 'Serif, Sans'}</span>
					</DropdownMenu.SubTrigger>
					<DropdownMenu.SubContent class="doc-bm w-[200px]">
						<DropdownMenu.Item class="doc-bm-item" onSelect={() => (serif = false)}>
							<span class="flex-1">Serif, Sans</span>{#if !serif}<Check class="doc-bm-check" />{/if}
						</DropdownMenu.Item>
						<DropdownMenu.Item class="doc-bm-item" onSelect={() => (serif = true)}>
							<span class="flex-1">Serif</span>{#if serif}<Check class="doc-bm-check" />{/if}
						</DropdownMenu.Item>
					</DropdownMenu.SubContent>
				</DropdownMenu.Sub>
			{:else}
				<div class="doc-bm-kustom">
					<select aria-label="Jenis huruf" value={family} onchange={(e) => {
						const v = (e.currentTarget as HTMLSelectElement).value;
						if (v) chain().setFontFamily(v).run();
						else chain().unsetFontFamily().run();
					}}>
						{#each FAMILIES as f (f.label)}<option value={f.value}>{f.label}</option>{/each}
					</select>
					<label class="doc-bm-size">
						<select aria-label="Ukuran huruf" value={sizePt} onchange={(e) => chain().setFontSize(`${(e.currentTarget as HTMLSelectElement).value}pt`).run()}>
							{#each SIZES.includes(sizePt) ? SIZES : [...SIZES, sizePt].sort((a, b) => a - b) as n (n)}<option value={n}>{n}</option>{/each}
						</select>
						<span>pt</span>
					</label>
				</div>
			{/if}
		</DropdownMenu.Content>
	</DropdownMenu.Root>

	<button class="doc-bb" class:on={on('bold')} aria-label="Tebal (⌘B)" title="Tebal ⌘B" onclick={() => chain().toggleBold().run()}><Bold class="size-4" /></button>
	<button class="doc-bb" class:on={on('italic')} aria-label="Miring (⌘I)" title="Miring ⌘I" onclick={() => chain().toggleItalic().run()}><Italic class="size-4" /></button>
	<button class="doc-bb" class:on={on('underline')} aria-label="Garis bawah (⌘U)" title="Garis bawah ⌘U" onclick={() => chain().toggleUnderline().run()}><Underline class="size-4" /></button>
	<DropdownMenu.Root>
		<DropdownMenu.Trigger class="doc-bb doc-bb-caret" aria-label="Format lain"><ChevronDown class="size-3" /></DropdownMenu.Trigger>
		<DropdownMenu.Content portalProps={noPortal} align="start" sideOffset={6} class="doc-bm w-[220px]">
			{#each marks as m (m.label)}
				<DropdownMenu.Item class="doc-bm-item {m.active() ? 'is-on' : ''}" onSelect={m.run}>
					<m.icon class="size-4" /><span class="flex-1">{m.label}</span><kbd>{m.key}</kbd>
				</DropdownMenu.Item>
			{/each}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	<button class="doc-bb" class:on={on('code')} aria-label="Kode" title="Kode ⌘E" onclick={() => chain().toggleCode().run()}><Braces class="size-4" /></button>
	<span class="doc-bb-colors"><QuickColors {editor} /></span>

	<span class="doc-bb-sep"></span>

	<DropdownMenu.Root>
		<DropdownMenu.Trigger class="doc-bb doc-bb-dd {lists.some((l) => l.active()) ? 'on' : ''}" aria-label="Daftar">
			<listNow.icon class="size-4" /><ChevronDown class="size-3 opacity-60" />
		</DropdownMenu.Trigger>
		<DropdownMenu.Content portalProps={noPortal} align="start" sideOffset={6} class="doc-bm doc-bm-row">
			{#each lists as l (l.label)}
				<DropdownMenu.Item class="doc-bm-icon {l.active() ? 'is-on' : ''}" title={l.label} aria-label={l.label} onSelect={l.run}><l.icon class="size-4" /></DropdownMenu.Item>
			{/each}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	<DropdownMenu.Root>
		<DropdownMenu.Trigger class="doc-bb doc-bb-dd" aria-label="Perataan"><alignNow.icon class="size-4" /><ChevronDown class="size-3 opacity-60" /></DropdownMenu.Trigger>
		<DropdownMenu.Content portalProps={noPortal} align="start" sideOffset={6} class="doc-bm doc-bm-row">
			{#each aligns as a (a.value)}
				<DropdownMenu.Item class="doc-bm-icon {alignNow.value === a.value ? 'is-on' : ''}" title={a.label} aria-label={a.label} onSelect={() => chain().setTextAlign(a.value).run()}><a.icon class="size-4" /></DropdownMenu.Item>
			{/each}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
	<button class="doc-bb" class:on={on('link')} aria-label="Tautan" title={on('link') ? 'Hapus tautan' : 'Tautan ⌘K'} onclick={setLink}><Link class="size-4" /></button>
</EdraBubbleMenu>
