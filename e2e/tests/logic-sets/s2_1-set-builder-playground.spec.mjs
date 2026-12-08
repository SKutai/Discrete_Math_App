// §2.1 lab "Set-builder playground and subset checker", plus a smoke check of one puzzle and one practice question.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/2.1/labs';
const P = 'set-builder-playground';
const id = (s) => `${P}-${s}`;

test('set-builder lab: N up to 20 with 4 | x lists 0, 4, 8, 12, 16, 20', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('win-n')).click();
  await app.fill(id('hi'), '20');
  await app.fill(id('a-atom-P'), '4 | x');
  await expect.poll(() => app.text(id('a-list'))).toBe('{0, 4, 8, 12, 16, 20}');
  await expect.poll(() => app.text(id('a-count'))).toBe('6');
  await app.screenshot('s2_1-set-builder-n20');
  await app.expectClean();
});

test('set-builder lab: Z from -10 to 10 with x^2 = 1 gives {-1, 1}', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('win-z')).click();
  await app.fill(id('lo'), '-10');
  await app.fill(id('hi'), '10');
  await app.fill(id('a-atom-P'), 'x^2 = 1');
  await expect.poll(() => app.text(id('a-list'))).toBe('{-1, 1}');
});

test('set-builder lab: 4 | x is a subset of 2 | x, and the swap fails with witness 2', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a-atom-P'), '4 | x');
  await app.fill(id('b-atom-P'), '2 | x');
  await expect(app.byTestId(id('verdict'))).toContainText('A ⊆ B');
  await expect(app.byTestId(id('witness'))).toHaveCount(0);
  await expect(app.byTestId(id('why'))).toBeVisible();
  await expect(app.byTestId(id('chip-8'))).toHaveAttribute('data-in-b', 'true');
  await app.fill(id('a-atom-P'), '2 | x');
  await app.fill(id('b-atom-P'), '4 | x');
  await expect(app.byTestId(id('verdict'))).toContainText('A ⊈ B');
  await expect.poll(() => app.text(id('witness'))).toBe('2');
  await expect(app.byTestId(id('chip-2'))).toHaveAttribute('data-in-b', 'false');
  await expect(app.byTestId(id('why'))).toBeVisible();
  await expect(app.byTestId(id('why'))).toContainText('2');
  await app.screenshot('s2_1-set-builder-witness');
  await app.expectClean();
});

test('set-builder lab: a combined condition (P and not Q) and the symbol palette', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a-atom-P'), 'even');
  await app.fill(id('a-atom-Q'), '4 | x');
  await app.byTestId(`${P}-a-formula-palette-open`).click();
  await app.type(`${P}-a-formula-input`, 'P ∧ ∼Q');
  await expect.poll(() => app.text(id('a-list'))).toBe('{2, 6, 10, 14, 18}');
  await app.byTestId(id('a-chip-4')).click();
});

test('set-builder lab: a window of 5000 is refused politely, then recovery', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('win-n')).click();
  await app.fill(id('hi'), '5000');
  await expect(app.byTestId(id('win-error'))).toContainText(/too wide/i);
  await expect(app.byTestId(id('blocked'))).toBeVisible();
  await app.fill(id('hi'), '20');
  await expect(app.byTestId(id('win-error'))).toHaveCount(0);
  await expect(app.byTestId(id('verdict'))).toBeVisible();
});

test('set-builder lab: edge cases (empty set, empty window)', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a-atom-P'), 'x < 0');
  await expect.poll(() => app.text(id('a-list'))).toBe('∅');
  await expect(app.byTestId(id('verdict'))).toContainText(/vacuous/i);
  await app.fill(id('hi'), '-3');
  await expect(app.byTestId(id('win-error'))).toBeVisible();
});

test('set-builder lab: junk input gives messages, nothing crashes, then recovery', async ({ app }) => {
  await app.open(LABS);
  for (const junk of ['abc', '', '1e3', '-', '1'.repeat(23)]) {
    await app.fill(id('hi'), junk);
    await expect(app.byTestId(id('win-error'))).toBeVisible();
    await app.fill(id('a-atom-P'), junk);
    await expect(app.byTestId(id('a-atom-P-error'))).toBeVisible();
    await app.expectClean();
  }
  await app.type(`${P}-a-formula-input`, 'P ∧ Q ∨ R');
  await expect(app.byTestId(`${P}-a-formula-error`)).toContainText(/bracket/i);
  await app.type(`${P}-a-formula-input`, 'P ∧ Z');
  await expect(app.byTestId(`${P}-a-formula-error`)).toBeVisible();
  await app.type(`${P}-a-formula-input`, '((');
  await expect(app.byTestId(`${P}-a-formula-error`)).toBeVisible();
  await app.type(`${P}-a-formula-input`, '😀');
  await expect(app.byTestId(`${P}-a-formula-error`)).toBeVisible();
  await expect(app.byTestId(id('blocked'))).toBeVisible();
  await app.screenshot('s2_1-set-builder-errors');
  await app.fill(id('hi'), '20');
  await app.fill(id('a-atom-P'), '4 | x');
  await app.type(`${P}-a-formula-input`, 'P');
  await expect(app.byTestId(`${P}-a-formula-error`)).toHaveCount(0);
  await expect.poll(() => app.text(id('a-list'))).toBe('{0, 4, 8, 12, 16, 20}');
  await app.expectClean();
});

test('set-builder lab: embedded in the lesson', async ({ app }) => {
  await app.open('#/s/2.1');
  await expect(app.page.locator(`[data-lab="${P}"]`)).toHaveCount(1);
});

test('§2.1 puzzle smoke: an empty proof is not accepted', async ({ app }) => {
  await app.open('#/s/2.1/puzzles');
  const z = app.byTestId('puzzle-multiples-of-four');
  await expect(z).toBeVisible();
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText(/Not yet/);
});

test('§2.1 practice smoke: a wrong answer gets feedback', async ({ app }) => {
  await app.open('#/s/2.1/practice');
  const q = app.byTestId('practice-set-builder-roster');
  await expect(q).toBeVisible();
  await q.getByTestId('practice-input').fill('{99999}');
  await q.getByTestId('practice-check').click();
  await expect(q.getByTestId('practice-feedback')).not.toBeEmpty();
  await q.getByTestId('practice-new').click();
  await expect(q).toBeVisible();
});

test('set-builder lab: 0 | x is refused with the b ≠ 0 message and lists no members', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a-atom-P'), '0 | x');
  await expect(app.byTestId(id('a-atom-P-error'))).toContainText('only written for b ≠ 0');
  await expect(app.byTestId(id('a-list'))).toHaveCount(0);
  await app.fill(id('a-atom-P'), '4 | x');
  await expect(app.byTestId(id('a-atom-P-error'))).toHaveCount(0);
  await app.expectClean();
});
