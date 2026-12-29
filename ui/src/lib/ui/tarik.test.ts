import { describe, expect, it } from 'vitest';
import { lebarBaru } from './tarik';

describe('lebarBaru', () => {
	const t = { dari: 200, min: 150, max: 460, set: () => {} };

	it('mengikuti pointer lalu berhenti di batas', () => {
		expect(lebarBaru(t, 40)).toBe(240);
		expect(lebarBaru(t, -400)).toBe(150);
		expect(lebarBaru(t, 1000)).toBe(460);
	});

	it('arah -1 membalik tarikannya', () => {
		expect(lebarBaru({ ...t, arah: -1 }, 40)).toBe(160);
	});
});
