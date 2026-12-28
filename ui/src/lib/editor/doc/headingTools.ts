import { Extension } from '@tiptap/core';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { Node as PMNode } from '@tiptap/pm/model';

// Heading ala Claude Docs: saat hover muncul ⌄ di kiri (ciutkan bagian) dan ikon tautan di kanan ("Salin tautan ke judul").
// Lipatan hanya tampilan (dekorasi), tidak masuk markdown. Tiap heading dapat id slug supaya #anchor bisa dibuka.

export const docHeadingKey = new PluginKey<Set<number>>('docHeadingTools');
const key = docHeadingKey;

export const slugify = (s: string) =>
	s
		.toLowerCase()
		.normalize('NFKD')
		.replace(/[̀-ͯ]/g, '')
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-|-$/g, '') || 'judul';

const CHEVRON = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>';
const LINK = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>';

function button(cls: string, svg: string, label: string, tip: string | null, onClick: () => void) {
	const b = document.createElement('button');
	b.type = 'button';
	b.className = cls;
	b.contentEditable = 'false';
	b.innerHTML = svg;
	b.setAttribute('aria-label', label);
	if (tip) b.dataset.tip = tip;
	// mousedown: cegah editor memindah kursor/fokus sebelum klik
	b.addEventListener('mousedown', (e) => {
		e.preventDefault();
		e.stopPropagation();
		onClick();
	});
	return b;
}

/** id slug unik per heading, urut dokumen. */
export function headingIds(doc: PMNode): Map<number, string> {
	const seen = new Map<string, number>();
	const out = new Map<number, string>();
	doc.forEach((n, pos) => {
		if (n.type.name !== 'heading') return;
		const base = slugify(n.textContent);
		const k = (seen.get(base) ?? 0) + 1;
		seen.set(base, k);
		out.set(pos, k === 1 ? base : `${base}-${k}`);
	});
	return out;
}

export const DocHeadingTools = Extension.create<{ onCopied?: () => void }>({
	name: 'docHeadingTools',
	addOptions: () => ({ onCopied: undefined }),
	addProseMirrorPlugins() {
		const onCopied = this.options.onCopied;
		return [
			new Plugin<Set<number>>({
				key,
				state: {
					init: () => new Set(),
					apply(tr, folded) {
						const toggle = tr.getMeta(key) as number | undefined;
						let next = folded;
						if (tr.docChanged) {
							next = new Set();
							for (const p of folded) {
								const m = tr.mapping.mapResult(p, 1);
								if (!m.deleted && tr.doc.nodeAt(m.pos)?.type.name === 'heading') next.add(m.pos);
							}
						}
						if (toggle !== undefined) {
							next = new Set(next);
							if (next.has(toggle)) next.delete(toggle);
							else next.add(toggle);
						}
						return next;
					}
				},
				props: {
					decorations(state) {
						const folded = key.getState(state)!;
						const ids = headingIds(state.doc);
						const decos: Decoration[] = [];
						let hideUntil = 0; // level heading terlipat yang sedang menyembunyikan blok berikutnya (0 = tidak)
						state.doc.forEach((n, pos) => {
							const isH = n.type.name === 'heading';
							if (hideUntil && isH && n.attrs.level <= hideUntil) hideUntil = 0;
							if (hideUntil) {
								decos.push(Decoration.node(pos, pos + n.nodeSize, { class: 'doc-folded-away' }));
								return;
							}
							if (!isH) return;
							const id = ids.get(pos)!;
							const isFolded = folded.has(pos);
							decos.push(Decoration.node(pos, pos + n.nodeSize, { id, class: `doc-h${isFolded ? ' is-folded' : ''}` }));
							decos.push(
								Decoration.widget(
									pos + 1,
									(view) =>
										button('doc-h-fold', CHEVRON, isFolded ? 'Luaskan bagian' : 'Ciutkan bagian', null, () => view.dispatch(view.state.tr.setMeta(key, pos))),
									{ side: -1, key: `fold-${pos}-${isFolded}`, ignoreSelection: true }
								)
							);
							decos.push(
								Decoration.widget(
									pos + n.nodeSize - 1,
									() =>
										button('doc-h-link', LINK, 'Salin tautan ke judul', 'Salin tautan ke judul', () => {
											const url = `${location.origin}${location.pathname}${location.search}#${id}`;
											void navigator.clipboard.writeText(url).then(() => onCopied?.());
										}),
									{ side: 1, key: `link-${id}`, ignoreSelection: true }
								)
							);
							if (isFolded) hideUntil = n.attrs.level;
						});
						return DecorationSet.create(state.doc, decos);
					}
				}
			})
		];
	}
});
