// Aksi yang bisa dikenakan pada satu berkas atau folder, di mana pun ia ditunjuk: baris di
// pohon Project, baris di kolom folder, atau papan tik (F2, Delete). Dikumpulkan di sini
// supaya "New file…" berarti hal yang persis sama di kedua tempat itu — dan supaya menu
// konteksnya cukup ditulis sekali.

import { app } from '$lib/store.svelte';
import { basename, dirname, inside, samePath } from '$lib/paths';
import { namaTempatSampah } from '$lib/platform';

/** Entri yang sedang ditunjuk. `rootId` hanya diisi baris root pohon Project — ia tidak bisa
 *  diganti nama atau dibuang, hanya ditutup dari daftar. */
export interface Entri {
	path: string;
	name: string;
	isDir: boolean;
	rootId?: string;
	pinned?: boolean;
}

/** Dialog milik halaman; aksi di sini tidak membuat dialognya sendiri. */
export interface Tanya {
	prompt: (o: { title: string; label: string; value: string; ok: string }) => Promise<string | null>;
	confirm: (o: { title: string; body: string; ok: string }) => Promise<boolean>;
}

/** Folder tujuan untuk "yang baru": folder itu sendiri, atau folder induk sebuah berkas. */
export function targetDir(e: Entri): string {
	return e.isDir ? e.path : dirname(e.path);
}

/** Tempel hanya masuk akal kalau ada isinya, dan folder tidak bisa ditempel ke dalam dirinya
 *  sendiri — servernya menolak hal yang sama, tapi butirnya lebih baik mati sejak awal
 *  daripada memunculkan galat setelah diklik. */
export function bisaTempel(
	clip: { path: string; isDir: boolean; cut: boolean } | null,
	dir: string
): boolean {
	if (!clip) return false;
	if (clip.isDir && (samePath(dir, clip.path) || inside(dir, clip.path))) return false;
	// Memotong lalu menempel di tempat asalnya tidak mengubah apa pun.
	return !(clip.cut && samePath(dir, dirname(clip.path)));
}

export async function berkasBaru(e: Entri, tanya: Tanya) {
	const dir = targetDir(e);
	const name = await tanya.prompt({
		title: 'New file',
		label: `Di dalam ${basename(dir)}`,
		value: 'catatan.md',
		ok: 'Create'
	});
	if (!name) return;
	try {
		const doc = await app.rpcCreateFile(dir, name);
		await app.openDir(dir);
		await app.refreshDir(dir);
		await app.openFile(doc.path);
	} catch {
		/* pesannya sudah dimunculkan store */
	}
}

export async function folderBaru(e: Entri, tanya: Tanya) {
	const dir = targetDir(e);
	const name = await tanya.prompt({
		title: 'New folder',
		label: `Di dalam ${basename(dir)}`,
		value: 'folder-baru',
		ok: 'Create'
	});
	if (!name) return;
	await app.rpcCreateFolder(dir, name);
	await app.openDir(dir);
	await app.refreshDir(dir);
}

export async function gantiNama(e: Entri, tanya: Tanya) {
	if (e.rootId !== undefined) {
		app.say('Nama folder utama diganti lewat File Explorer, bukan dari sini.');
		return;
	}
	const name = await tanya.prompt({ title: 'Rename', label: e.name, value: e.name, ok: 'Rename' });
	if (!name || name === e.name) return;
	await app.rename(e.path, name);
}

/** Tanpa Recycle Bin. Root pohon tidak punya butir ini: menutup folder dari daftar bukan
 *  menghapusnya, dan tidak ada alasan menaruh "hapus seluruh project" satu klik dari sana. */
export async function hapusPermanen(e: Entri, tanya: Tanya) {
	if (e.rootId !== undefined) return;
	const apa = e.isDir ? 'folder' : 'berkas';
	if (
		await tanya.confirm({
			title: 'Delete permanently',
			body: `Hapus ${apa} "${e.name}" untuk selamanya? Ia tidak masuk ${namaTempatSampah} dan tidak bisa dikembalikan.`,
			ok: 'Delete'
		})
	) {
		await app.hapusPermanen(e.path);
	}
}

export async function hapus(e: Entri, tanya: Tanya) {
	if (e.rootId !== undefined) {
		if (
			await tanya.confirm({
				title: 'Close folder',
				body: `Tutup "${e.name}" dari daftar? Tidak ada berkas yang dihapus.`,
				ok: 'Close'
			})
		) {
			await app.removeRoot(e.rootId);
		}
		return;
	}
	const apa = e.isDir ? 'folder' : 'berkas';
	if (
		await tanya.confirm({
			title: `Move to ${namaTempatSampah}`,
			body: `Pindahkan ${apa} "${e.name}" ke ${namaTempatSampah}? Masih bisa dikembalikan dari sana.`,
			ok: 'Move'
		})
	) {
		await app.trash(e.path);
	}
}
