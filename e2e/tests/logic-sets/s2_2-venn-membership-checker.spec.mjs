// §2.2 lab "Venn and membership-table identity checker", plus a smoke check of one puzzle and one practice question.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/2.2/labs';
const P = 'venn-membership-checker';
const id = (s) => `${P}-${s}`;
const INPUT = id('formula-input');

const circles = (app, which) =>
  app.page.locator(`[data-testid^="${id(`venn-${which}-circle-`)}"]`).count();
const shaded = async (app, which, n) => {
  const out = [];
  for (let m = 0; m < n; m++) {
    out.push(await app.byTestId(id(`venn-${which}-region-${m}`)).getAttribute('data-shaded'));
  }
  return out;
};

test('venn lab: a valid identity holds, all 8 rows agree, no row is red', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, 'C - (A & B) = (C - A) | (C - B)');
  await expect(app.byTestId(id('verdict'))).toContainText('Identity holds (all 8 rows agree)');
  await expect(app.byTestId(id('why'))).toBeVisible();
  await expect(app.page.locator(`[data-testid^="${id('row-')}"]`)).toHaveCount(8);
  await expect(app.page.locator(`[data-testid^="${id('row-')}"][data-differs="true"]`)).toHaveCount(0);
  expect(await circles(app, 'lhs')).toBe(3);
  expect(await shaded(app, 'lhs', 8)).toEqual(await shaded(app, 'rhs', 8));
  await app.screenshot('s2_2-venn-holds');
  await app.expectClean();
});

test('venn lab: a false identity gives a counterexample that differs on both sides', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, 'A - (B | C) = (A - B) | (A - C)');
  await expect(app.byTestId(id('verdict'))).toContainText('Not an identity');
  await expect(app.byTestId(id('why'))).toBeVisible();
  const l = await app.text(id('lhs-value'));
  const r = await app.text(id('rhs-value'));
  expect(l).not.toBe(r);
  await expect(app.byTestId(id('witness-sets'))).toContainText('U = {1}');
  await expect(app.page.locator(`[data-testid^="${id('row-')}"][data-differs="true"]`).first()).toBeVisible();
  await app.screenshot('s2_2-venn-fails');
  await app.expectClean();
});

test('venn lab: De Morgan with a complement holds and a 2-set input draws 2 circles', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, '(A | B)^U = A^U & B^U');
  await expect(app.byTestId(id('verdict'))).toContainText('Identity holds (all 4 rows agree)');
  expect(await circles(app, 'lhs')).toBe(2);
  expect(await circles(app, 'rhs')).toBe(2);
  await app.expectClean();
});

test('venn lab: a subset statement, the row highlight and the symbol palette', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, 'A | B <= A');
  await expect(app.byTestId(id('verdict'))).toContainText('Not always true');
  await expect(app.byTestId(id('witness-sets'))).toContainText('B = {1}');
  await app.type(INPUT, 'A <= A | B');
  await expect(app.byTestId(id('verdict'))).toContainText('Inclusion holds');
  await app.byTestId(id('row-0')).click();
  await expect(app.byTestId(id('venn-lhs-region-3'))).toBeVisible();
  await app.type(INPUT, 'A');
  await app.byTestId(id('formula-palette-subset')).click();
  await app.byTestId(id('formula-palette-b')).click();
  await expect(app.byTestId(id('verdict'))).toContainText(/Not always true/);
  await app.expectClean();
});

test('venn lab: A | B & C asks for brackets and does not crash', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, 'A | B & C');
  await expect(app.byTestId(id('formula-error'))).toContainText(/bracket/i);
  await expect(app.byTestId(id('blocked'))).toBeVisible();
  await app.expectClean();
});

test('venn lab: edge cases (constants, other letters, many sets)', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, '∅ = A - A');
  await expect(app.byTestId(id('verdict'))).toContainText('Identity holds (all 2 rows agree)');
  await app.type(INPUT, 'X & Y = Y & X');
  await expect(app.byTestId(id('verdict'))).toContainText('Identity holds');
  await expect(app.byTestId(id('venn-note'))).toBeVisible();
  await app.type(INPUT, 'A & B & C & D & E & F = F');
  await expect(app.byTestId(id('formula-error'))).toBeVisible();
  await app.expectClean();
});

test('venn lab: junk input gives messages, then recovery', async ({ app }) => {
  await app.open(LABS);
  for (const junk of ['abc', '=', 'A =', '((A', 'A ⊆ B ⊆ C', '😀', '1e3', 'A = B | ']) {
    await app.type(INPUT, junk);
    await expect(app.byTestId(id('formula-error'))).toBeVisible();
    await expect(app.byTestId(id('verdict'))).toHaveCount(0);
  }
  await app.type(INPUT, 'A = '.concat('A | '.repeat(400), 'A'));
  await expect(app.byTestId(id('formula-error'))).toBeVisible();
  await app.screenshot('s2_2-venn-errors');
  await app.type(INPUT, 'A & (B | C) = (A & B) | (A & C)');
  await expect(app.byTestId(id('formula-error'))).toHaveCount(0);
  await expect(app.byTestId(id('verdict'))).toContainText('Identity holds (all 8 rows agree)');
  await app.expectClean();
});

test('venn lab: quiz mode, shade the left side by clicking and by keyboard', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, 'A - B = A - B');
  await expect(app.byTestId(id('verdict'))).toContainText('holds');
  await app.byTestId(id('quiz-toggle')).click();
  await expect(app.byTestId(id('quiz-venn'))).toBeVisible();
  // A - B is the region with bit A set and bit B clear: mask 1.
  await app.byTestId(id('quiz-venn-region-3')).click();
  await app.byTestId(id('quiz-check')).click();
  await expect(app.byTestId(id('quiz-result'))).toContainText(/2 region/);
  await app.byTestId(id('quiz-venn-region-3')).click();
  await app.byTestId(id('quiz-venn-region-1')).focus();
  await app.page.keyboard.press('Space');
  await app.byTestId(id('quiz-check')).click();
  await expect(app.byTestId(id('quiz-result'))).toContainText('Correct');
  await app.screenshot('s2_2-venn-quiz');
  await app.byTestId(id('quiz-reset')).click();
  await app.expectClean();
});

test('venn lab: presets and the lesson embed', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('preset-2')).click();
  await expect(app.byTestId(id('verdict'))).toContainText('all 4 rows agree');
  await app.open('#/s/2.2');
  await expect(app.page.locator(`[data-lab="venn-membership-checker"]`)).toHaveCount(1);
});

test('§2.2 puzzle smoke: an empty proof is not accepted', async ({ app }) => {
  await app.open('#/s/2.2/puzzles');
  const z = app.byTestId('puzzle-difference-of-intersection');
  await expect(z).toBeVisible();
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText(/Not yet/);
});

test('§2.2 practice smoke: a wrong answer gets feedback', async ({ app }) => {
  await app.open('#/s/2.2/practice');
  const q = app.byTestId('practice-set-operation-value');
  await expect(q).toBeVisible();
  await q.getByTestId('practice-input').fill('{99999}');
  await q.getByTestId('practice-check').click();
  await expect(q.getByTestId('practice-feedback')).toContainText(/Not quite/);
  await q.getByTestId('practice-new').click();
  await expect(q).toBeVisible();
});

test('venn lab: a keyboard-focused quiz region shows a visible focus outline', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, 'A - B = A - B');
  await app.byTestId(id('quiz-toggle')).click();
  const region = app.byTestId(id('quiz-venn-region-3'));
  await expect(region).toBeVisible();
  await region.focus();
  await app.page.keyboard.press('Shift+Tab');
  await app.page.keyboard.press('Tab'); // keyboard focus, so :focus-visible applies
  const outline = await region.evaluate((el) => {
    const s = getComputedStyle(el);
    return { style: s.outlineStyle, width: parseFloat(s.outlineWidth) };
  });
  expect(outline.style).not.toBe('none');
  expect(outline.width).toBeGreaterThan(0);
});
