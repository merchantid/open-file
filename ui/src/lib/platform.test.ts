import { describe, expect, it } from 'vitest';
import { macShortcut } from './platform';

describe('macShortcut', () => {
	it('mengganti pengubah dengan lambang, tanpa plus', () => {
		expect(macShortcut('Ctrl+W')).toBe('⌘W');
		expect(macShortcut('Alt+1')).toBe('⌥1');
	});

	it('mengurutkan pengubah seperti Apple, bukan seperti yang ditulis', () => {
		expect(macShortcut('Ctrl+Shift+F')).toBe('⇧⌘F');
		// Ditulis terbalik pun hasilnya sama; itu gunanya diurutkan.
		expect(macShortcut('Shift+Ctrl+F')).toBe('⇧⌘F');
	});

	it('membiarkan tombol tanpa pengubah', () => {
		expect(macShortcut('F2')).toBe('F2');
	});
});
