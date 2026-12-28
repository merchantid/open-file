import { Node, mergeAttributes, type NodeViewRenderer } from '@tiptap/core';
import type MarkdownIt from 'markdown-it';

// Tambahan markdown dokumen agen (docs/plan-agen/analisa-tiktok-dan-docs.md bagian C1), tetap bolak-balik lewat tiptap-markdown:
//   {{date:2026-12-18}}  → chip tanggal
//   {{mention:Nama}}     → chip orang
//   ```chart {json} ```  → diagram + "Lihat data"

const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const TOKEN = /^\{\{(date|mention):([^{}\n]{1,120})\}\}/;

/** Aturan inline markdown-it: {{date:…}} / {{mention:…}} → <span data-doc-…>. Dipasang sekali per instance. */
function tokenRule(md: MarkdownIt) {
	const m = md as MarkdownIt & { __docTokens?: true };
	if (m.__docTokens) return;
	m.__docTokens = true;
	md.inline.ruler.before('emphasis', 'doc_token', (state, silent) => {
		if (state.src.charCodeAt(state.pos) !== 0x7b) return false;
		const hit = TOKEN.exec(state.src.slice(state.pos));
		if (!hit) return false;
		if (!silent) {
			const t = state.push('html_inline', '', 0);
			t.content = `<span data-doc-${hit[1]}="${esc(hit[2].trim())}"></span>`;
		}
		state.pos += hit[0].length;
		return true;
	});
}

export const fmtDate = (v: string) => {
	const d = new Date(`${v}T00:00:00`);
	return Number.isNaN(d.getTime()) ? v : d.toLocaleDateString('id-ID', { day: 'numeric', month: 'short', year: 'numeric' });
};

function chip(kind: 'date' | 'mention') {
	return Node.create({
		name: kind === 'date' ? 'docDate' : 'docMention',
		group: 'inline',
		inline: true,
		atom: true,
		selectable: true,
		addAttributes: () => ({ value: { default: '' } }),
		parseHTML: () => [{ tag: `span[data-doc-${kind}]`, getAttrs: (el) => ({ value: (el as HTMLElement).getAttribute(`data-doc-${kind}`) ?? '' }) }],
		renderHTML: ({ node, HTMLAttributes }) => [
			'span',
			mergeAttributes(HTMLAttributes, { [`data-doc-${kind}`]: node.attrs.value, class: `doc-chip doc-chip-${kind}` }),
			kind === 'date' ? fmtDate(node.attrs.value) : node.attrs.value
		],
		renderText: ({ node }) => (kind === 'date' ? fmtDate(node.attrs.value) : node.attrs.value),
		addStorage: () => ({
			markdown: {
				serialize(state: { write: (s: string) => void }, node: { attrs: { value: string } }) {
					state.write(`{{${kind}:${node.attrs.value}}}`);
				},
				parse: { setup: tokenRule }
			}
		})
	});
}

export const DocDate = chip('date');
export const DocMention = chip('mention');

export type ChartData = {
	kind?: 'bar' | 'line';
	title?: string;
	subtitle?: string;
	labels: string[];
	series: { name: string; data: number[] }[];
	note?: string;
	/** lebar blok (px) hasil geser pil kanan; kosong = selebar kolom */
	width?: number;
};

export function parseChart(src: string): ChartData | null {
	try {
		const d = JSON.parse(src);
		if (!Array.isArray(d?.labels) || !Array.isArray(d?.series)) return null;
		return d;
	} catch {
		return null;
	}
}

/** Blok ```chart: teks JSON disimpan apa adanya (attr src) supaya markdown kembali sama persis. */
export const DocChart = (view?: NodeViewRenderer) =>
	Node.create({
		name: 'docChart',
		group: 'block',
		atom: true,
		draggable: true,
		priority: 1000,
		addAttributes: () => ({ src: { default: '{"labels":[],"series":[]}' } }),
		parseHTML: () => [
			{
				tag: 'pre',
				priority: 1000,
				getAttrs: (el) => {
					const code = (el as HTMLElement).querySelector('code.language-chart');
					return code ? { src: (code.textContent ?? '').replace(/\n$/, '') } : false;
				}
			}
		],
		renderHTML: ({ node }) => ['pre', { 'data-doc-chart': '' }, ['code', { class: 'language-chart' }, node.attrs.src]],
		addNodeView: view ? () => view : undefined,
		addStorage: () => ({
			markdown: {
				serialize(state: { write: (s: string) => void; ensureNewLine: () => void; closeBlock: (n: unknown) => void }, node: { attrs: { src: string } }) {
					state.write('```chart\n' + node.attrs.src + '\n```');
					state.closeBlock(node);
				}
			}
		})
	});
