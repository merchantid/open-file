<!-- Satu panel editor, satu pulau: bilah tab di atas, teks di bawah, plus peringatan bentrok
     kalau berkasnya berubah di disk sementara Anda mengetik. Tanpa split hanya ada satu;
     `EditorArea` menjajarkan beberapa. -->
<script lang="ts">
	import { shortcut } from '$lib/platform';
	import Button from '$lib/ui/Button.svelte';
	import Rangka from '$lib/ui/Rangka.svelte';
	import { app, type Pane } from '$lib/store.svelte';
	import FolderBrowser from '$lib/browse/FolderBrowser.svelte';
	import CodeEditor from './CodeEditor.svelte';
	import Tabs from './Tabs.svelte';

	interface Props {
		pane: Pane;
		oncursor: (p: { line: number; col: number } | null) => void;
		onquickopen: () => void;
		onsearch: () => void;
		onaddfolder: () => void;
		ontogglepanel: () => void;
		onprompt: (o: { title: string; label: string; value: string; ok: string }) => Promise<string | null>;
		onconfirm: (o: { title: string; body: string; ok: string }) => Promise<boolean>;
	}
	let { pane, oncursor, onquickopen, onsearch, onaddfolder, ontogglepanel, onprompt, onconfirm }: Props =
		$props();

	const t = $derived(app.tabs.find((x) => x.path === pane.active) ?? null);
	const fokus = $derived(app.focusedPane === pane.id);

	/** Mode builder hanya dipasang di satu panel per berkas: panel paling kiri yang sedang
	 *  menampilkannya. Panel lain yang membuka berkas yang sama menampilkan teks markdown-nya —
	 *  dua editor dokumen untuk satu berkas akan saling memuat ulang tiap ketukan, sedangkan
	 *  dokumen di satu sisi dan sumbernya di sisi lain justru berguna. */
	const pemilikBuilder = $derived(app.panes.find((p) => p.active === pane.active)?.id === pane.id);
	const builder = $derived(t?.mode === 'builder' && pemilikBuilder);

	/** Posisi kursor terakhir panel ini; bilah status hanya menampilkan milik panel yang
	 *  sedang dipakai. */
	let kursor: { line: number; col: number } | null = null;
	function lapor(p: { line: number; col: number }) {
		kursor = p;
		if (app.focusedPane === pane.id) oncursor(p);
	}

	// Tiptap dan teman-temannya hanya diambil saat mode builder benar-benar dipakai. Itu yang
	// membuat membuka satu berkas `.rs` di mode code tidak ikut membayar harga editor dokumen —
	// dan janji "ringan" di PLAN.md tetap berlaku untuk orang yang tidak memakainya.
	const muatBuilder = () => import('./doc/DocEditor.svelte');

	// Angka baris:kolom di bilah status dikosongkan begitu masuk mode dokumen. Membiarkan
	// angka terakhir dari mode code di sana lebih buruk daripada tidak menampilkan apa pun:
	// ia terlihat seperti posisi kursor yang sebenarnya, padahal sudah basi.
	$effect(() => {
		if (fokus) oncursor(builder || !t ? null : kursor);
	});
</script>

<!-- Klik atau fokus di mana pun di panel ini menjadikannya panel yang sedang dipakai. -->
<section
	class="island area"
	onpointerdowncapture={() => (app.focusedPane = pane.id)}
	onfocusin={() => (app.focusedPane = pane.id)}
>
	{#if pane.paths.length > 0}
		<Tabs {pane} />
	{/if}

	{#if !app.ready}
		<!-- Sesi sebelumnya sedang dibaca dari disk: yang muncul rangka tab dan barisnya, bukan
		     layar kosong yang sedetik kemudian berubah pikiran. -->
		<div class="muat-sesi" role="status" aria-label="Memuat sesi sebelumnya">
			<Rangka mendatar lebar={['104px', '88px', '76px']} tinggi="22px" />
			<Rangka lebar={['34%', '72%', '58%', '80%', '44%', '68%', '52%', '76%']} />
		</div>
	{:else if t?.isDir}
		<!-- Tab folder: isinya rantai kolom, bukan teks. Menyusuri kolomnya menggeser tab ini
		     ke folder lain, seperti satu jendela yang berpindah tempat. -->
		<FolderBrowser
			dir={t.path}
			tanya={{ prompt: onprompt, confirm: onconfirm }}
			onnavigate={(ke) => app.openInFolderTab(t.path, ke)}
			onclose={() => app.closeTab(t.path, pane.id)}
		/>
	{:else if t}
		{#if t.conflict}
			<!-- Dua tombol, tidak ada pilihan ketiga yang diam-diam: timpa, atau ambil dari disk. -->
			<div class="banner" role="alert">
				<span class="ellipsis">
					<b>{t.name}</b> berubah di disk sejak dibaca. Tidak ada yang ditimpa.
				</span>
				<span class="spacer"></span>
				<Button small onclick={() => app.revert(t.path)}>Reload from disk</Button>
				<Button small kind="primary" onclick={() => app.save(t.path, true)}>Overwrite</Button>
			</div>
		{/if}

		<!-- Satu editor per berkas, bukan satu editor yang dokumennya ditukar: riwayat undo
		     CodeMirror ikut state-nya, jadi tanpa ini Ctrl+Z setelah pindah tab bisa menarik teks
		     berkas sebelumnya ke dalam berkas ini. -->
		{#key t.path}
			{#if builder}
				<!-- Posisi kursor tidak punya arti di mode dokumen; bilah status menyembunyikannya
				     daripada memamerkan angka dari mode sebelumnya. -->
				{#await muatBuilder()}
					<div class="memuat">Menyiapkan editor builder…</div>
				{:then modul}
					<modul.default
						path={t.path}
						name={t.name}
						content={t.content}
						readOnly={t.readOnly}
						viewOnly={!!t.viewOnly}
						onchange={(text) => app.edit(t.path, text)}
						{onprompt}
					/>
				{:catch}
					<div class="memuat">
						Editor builder gagal dimuat. Berkasnya tetap bisa diedit di mode Code.
					</div>
				{/await}
			{:else}
				<CodeEditor
					path={t.path}
					content={t.content}
					readOnly={t.readOnly}
					wordWrap={app.settings.wordWrap}
					showLineNumbers={app.settings.lineNumbers}
					fontSize={app.settings.editorFontSize}
					onchange={(text) => app.edit(t.path, text)}
					oncursor={lapor}
					onsave={() => app.save(t.path)}
				/>
			{/if}
		{/key}
	{:else}
		<!-- Keadaan kosong IDEA: daftar aksi dan pintasannya, rata kiri sebagai satu blok. -->
		<div class="hampa">
			<dl class="hints">
				<div class="hint">
					<dt><button class="hintButton" onclick={onquickopen}>Find file</button></dt>
					<dd class="keys">{shortcut('Ctrl+P')}</dd>
				</div>
				<div class="hint">
					<dt><button class="hintButton" onclick={onsearch}>Search in files</button></dt>
					<dd class="keys">{shortcut('Ctrl+Shift+F')}</dd>
				</div>
				<div class="hint">
					<dt><button class="hintButton" onclick={onaddfolder}>Open folder</button></dt>
					<dd class="keys">{shortcut('Ctrl+O')}</dd>
				</div>
				<div class="hint">
					<dt><button class="hintButton" onclick={ontogglepanel}>Project panel</button></dt>
					<dd class="keys">{shortcut('Alt+1')}</dd>
				</div>
				<div class="hint"><dt>Pilih berkas di panel Project untuk membukanya</dt></div>
			</dl>
		</div>
	{/if}
</section>

<style>
	.area {
		flex: 1 1 0;
		min-width: 0;
		min-height: 0;
		background: var(--bg-editor);
	}
	.muat-sesi {
		display: flex;
		flex-direction: column;
		gap: var(--space-4);
		padding: var(--space-3) 12px;
	}
	.memuat {
		flex: 1;
		min-height: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: var(--space-4);
		font-size: var(--fs-ui);
		color: var(--fg-muted);
	}
	.banner {
		flex: none;
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-1-5) var(--space-3);
		background: var(--bg-editor-banner);
		font-size: var(--fs-ui);
		color: var(--fg-strong);
	}
	/* Disalin bentuknya dari EditorArea.module.css OpenIDEA: blok rata kiri, dinaikkan
	   sedikit di atas tengah supaya tidak terlihat jatuh ke dasar pulau. */
	.hampa {
		flex: 1;
		min-height: 0;
		min-width: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: var(--space-4);
		overflow: auto;
		font-family: var(--font-ui);
		font-size: calc(var(--fs-ui) + 3px);
		line-height: 1.8;
	}
	.hampa::before {
		content: '';
		flex: 0 1 calc(37.5% - 1.5em);
	}
	.hints {
		flex: none;
		max-inline-size: 100%;
		margin: 0;
		color: var(--fg-muted);
	}
	.hint {
		display: flex;
		align-items: baseline;
		flex-wrap: wrap;
		column-gap: var(--space-2);
		overflow-wrap: anywhere;
	}
	.hint:last-child dt {
		color: var(--fg-subtle);
	}
	.hint dt,
	.hint dd {
		margin: 0;
	}
	.hintButton {
		color: inherit;
		border-radius: var(--radius-small);
		text-align: start;
		max-inline-size: 100%;
		font-size: inherit;
	}
	.hintButton:hover {
		color: var(--fg-secondary);
	}
	.keys {
		font-family: var(--font-keys);
		color: var(--fg-strong);
	}
</style>
