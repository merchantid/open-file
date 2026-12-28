import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
	return twMerge(clsx(inputs));
}

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type WithoutChild<T> = T extends { child?: any } ? Omit<T, "child"> : T;
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type WithoutChildren<T> = T extends { children?: any } ? Omit<T, "children"> : T;
export type WithoutChildrenOrChild<T> = WithoutChildren<WithoutChild<T>>;
export type WithElementRef<T, U extends HTMLElement = HTMLElement> = T & { ref?: U | null };

/** Format waktu relatif: "baru saja", "5 menit lalu", "3 jam lalu".
 *  Kalau lebih dari 1 hari, tampilkan tanggal (contoh: "16 Sep 2026").
 *
 *  Catatan: `created_at`/`updated_at` dari backend adalah waktu lokal server
 *  yang terserialisasi dengan suffix Z — kita strip Z dan parse sebagai lokal. */
export function formatAgo(iso: string | null | undefined): string {
	if (!iso) return '-';
	const str = String(iso);
	const d = new Date(str.endsWith('Z') ? str.slice(0, -1) : str);
	if (Number.isNaN(d.getTime())) return '-';

	const now = new Date();
	const diffMs = now.getTime() - d.getTime();
	if (diffMs < 0) return 'baru saja';

	const diffMin = Math.floor(diffMs / 60000);
	if (diffMin < 1) return 'baru saja';
	if (diffMin < 60) return `${diffMin} menit lalu`;

	const diffHour = Math.floor(diffMin / 60);
	if (diffHour < 24) return `${diffHour} jam lalu`;

	// > 1 hari → tampilkan tanggal
	return d.toLocaleDateString('id-ID', { day: 'numeric', month: 'short', year: 'numeric' });
}
