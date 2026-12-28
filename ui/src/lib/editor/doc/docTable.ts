import { Table } from '$lib/components/edra/extensions/table/index.js';
import type { Node as PMNode } from '@tiptap/pm/model';

// Lebar kolom hasil geser disimpan di baris komentar tepat di atas tabel markdown:
//   <!-- kolom: 180,120,90 -->
//   | A | B | C |
// Markdown biasa tidak punya lebar kolom; komentar ini tak terlihat di penampil markdown lain.
const MARK = /^<!--\s*kolom:\s*([\d,\s]+?)\s*-->\s*$/;

type MdState = {
	write: (s: string) => void;
	ensureNewLine: () => void;
	closeBlock: (n: PMNode) => void;
	renderInline: (n: PMNode) => void;
	inTable?: boolean;
};

export function tableWidths(node: PMNode): number[] | null {
	const first = node.firstChild;
	if (!first) return null;
	const w: number[] = [];
	first.forEach((cell) => w.push(cell.attrs.colwidth?.[0] ?? 0));
	return w.every((x) => x > 0) ? w : null;
}

export const DocTable = Table.extend({
	addStorage() {
		return {
			markdown: {
				// Salinan serializer tabel tiptap-markdown + baris lebar kolom.
				// ponytail: sel berisi >1 paragraf digabung dengan <br>, bukan fallback tabel HTML.
				serialize(state: MdState, node: PMNode) {
					const w = tableWidths(node);
					if (w) {
						state.write(`<!-- kolom: ${w.join(',')} -->`);
						state.ensureNewLine();
					}
					state.inTable = true;
					node.forEach((row, _p, i) => {
						state.write('| ');
						row.forEach((cell, _p2, j) => {
							if (j) state.write(' | ');
							cell.forEach((para, _p3, k) => {
								if (k) state.write('<br>');
								if (para.textContent.trim()) state.renderInline(para);
							});
						});
						state.write(' |');
						state.ensureNewLine();
						if (!i) {
							state.write(`| ${Array.from({ length: row.childCount }, () => '---').join(' | ')} |`);
							state.ensureNewLine();
						}
					});
					state.closeBlock(node);
					state.inTable = false;
				},
				parse: {
					setup(md: { core: { ruler: { push: (n: string, f: (s: { tokens: Tok[] }) => void) => void } } }) {
						md.core.ruler.push('doc_table_widths', ({ tokens }) => {
							for (let i = 0; i < tokens.length - 1; i++) {
								const m = tokens[i].type === 'html_block' && tokens[i + 1].type === 'table_open' && MARK.exec(tokens[i].content.trim());
								if (!m) continue;
								const w = m[1].split(',').map((x) => parseInt(x, 10));
								let col = 0;
								for (let j = i + 1; j < tokens.length && tokens[j].type !== 'table_close'; j++) {
									const t = tokens[j];
									if (t.type === 'tr_open') col = 0;
									if (t.type === 'th_open' || t.type === 'td_open') {
										if (w[col] > 0) t.attrSet('colwidth', String(w[col]));
										col++;
									}
								}
								tokens.splice(i, 1);
							}
						});
					}
				}
			}
		};
	}
});

type Tok = { type: string; content: string; attrSet: (k: string, v: string) => void };
