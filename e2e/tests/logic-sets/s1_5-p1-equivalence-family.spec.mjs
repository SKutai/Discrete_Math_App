// §1.5 P1: equivalence checker + implication family lab, practice G4/G5, puzzle 3.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/1.5/labs';
const P = 'equivalence-implication-family';
const id = (s) => `${P}-${s}`;

test('equivalence: X => Y vs Y => X is not equivalent, first difference X = T, Y = F (F vs T)', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('left-input'), 'X => Y');
  await app.fill(id('right-input'), 'Y => X');
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'differ');
  await expect(app.byTestId(id('verdict'))).toContainText('Not equivalent');
  await expect(app.byTestId(id('verdict'))).toContainText('X = T, Y = F');
  await expect(app.byTestId(id('verdict'))).toContainText('left formula is F and the right formula is T');
  await expect(app.page.locator(`[data-testid^="${P}-cmp-row-"]`)).toHaveCount(4);
  // rows TT, TF, FT, FF: rows 1 and 2 differ, row 1 is the first difference
  await expect(app.byTestId(id('cmp-row-0'))).toHaveAttribute('data-differs', 'false');
  await expect(app.byTestId(id('cmp-row-1'))).toHaveAttribute('data-differs', 'true');
  await expect(app.byTestId(id('cmp-row-1'))).toHaveAttribute('data-assignment', 'TF');
  await expect(app.byTestId(id('cmp-row-1'))).toContainText('first difference');
  await expect(app.byTestId(id('cmp-row-2'))).toHaveAttribute('data-differs', 'true');
  await expect(app.byTestId(id('cmp-left-1'))).toHaveAttribute('data-value', 'F');
  await expect(app.byTestId(id('cmp-right-1'))).toHaveAttribute('data-value', 'T');
  await expect(app.byTestId(id('why-row'))).toContainText('X = T, Y = F');
  await app.screenshot('s1_5-p1-equivalence-differ');
  await app.expectClean();
});

test('equivalence: X => Y vs ~Y => ~X has the same table', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('left-input'), 'X => Y');
  await app.fill(id('right-input'), '~Y => ~X');
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'same');
  await expect(app.byTestId(id('verdict'))).toContainText('Same table');
  await expect(app.page.locator(`[data-testid^="${P}-cmp-row-"][data-differs="true"]`)).toHaveCount(0);
  await expect(app.byTestId(id('why'))).toContainText(/truth tables agree/);
});

test('equivalence: presets, swap, palette, keyboard', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('preset-distributive')).click();
  await expect(app.byTestId(id('left-input'))).toHaveValue('A ∨ (B ∧ C)');
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'same');
  await expect(app.page.locator(`[data-testid^="${P}-cmp-row-"]`)).toHaveCount(8);
  await app.byTestId(id('preset-converse')).click();
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'differ');
  await app.byTestId(id('swap')).click();
  await expect(app.byTestId(id('left-input'))).toHaveValue('Y ⇒ X');
  await expect(app.byTestId(id('right-input'))).toHaveValue('X ⇒ Y');
  // first difference is still X = T, Y = F, but the values trade places
  await expect(app.byTestId(id('verdict'))).toContainText('left formula is T and the right formula is F');
  // palette inserts at the caret of the focused box
  await app.fill(id('left-input'), 'PQ');
  const input = app.byTestId(id('left-input'));
  await input.focus();
  await input.evaluate((e) => e.setSelectionRange(1, 1));
  await app.byTestId(id('left-palette-and')).click();
  await expect(input).toHaveValue('P ∧ Q');
  await app.page.keyboard.press('Enter');
  await app.expectClean();
});

test('equivalence: edge cases, junk, then recovery', async ({ app }) => {
  await app.open(LABS);
  // constants and a variable on one side only
  await app.fill(id('left-input'), 'T');
  await app.fill(id('right-input'), 'P | ~P');
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'same');
  await app.fill(id('right-input'), 'F');
  await expect(app.byTestId(id('verdict'))).toContainText('no variables');
  await expect(app.page.locator(`[data-testid^="${P}-cmp-row-"]`)).toHaveCount(1);
  // six variables: no table, still a verdict
  await app.fill(id('left-input'), 'A & B & C & D & E & G');
  await app.fill(id('right-input'), 'A & B & C & D & E & G');
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'same');
  await expect(app.byTestId(id('cmp-skipped'))).toBeVisible();
  // twelve variables together
  await app.fill(id('right-input'), 'H & I & J & K & L & M');
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'too-many');
  for (const junk of ['abc', '', '((', 'P ⇒', '😀', '∩ A', '1e3', '('.repeat(300), 'P & '.repeat(120) + 'Q', 'P => Q => R']) {
    await app.fill(id('left-input'), junk);
    await app.fill(id('right-input'), junk);
    await app.expectClean();
    await expect(app.byTestId('section-title')).toBeVisible();
  }
  await app.fill(id('left-input'), 'P & Q | R');
  await expect(app.byTestId(id('left-error'))).toContainText(/bracket/i);
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'incomplete');
  await app.fill(id('left-input'), 'P ⇔ Q');
  await app.fill(id('right-input'), '(P ⇒ Q) ∧ (Q ⇒ P)');
  await expect(app.byTestId(id('left-error'))).toHaveCount(0);
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'same');
  await app.screenshot('s1_5-p1-equivalence-recovered');
});

test('family: X => Y has contrapositive coloured like the original, notes negation like the converse', async ({ app }) => {
  await app.open(LABS);
  await expect(app.byTestId(id('fam-input'))).toHaveValue('X ⇒ Y');
  const cls = async (r) => app.byTestId(id(`fam-head-${r}`)).getAttribute('data-class');
  const [o, c, k, n, t] = [await cls('original'), await cls('converse'), await cls('contrapositive'), await cls('notes-negation'), await cls('true-negation')];
  expect(k).toBe(o);
  expect(n).toBe(c);
  expect(new Set([o, c, t]).size).toBe(3);
  await expect(app.page.locator(`[data-testid^="${P}-fam-row-"]`)).toHaveCount(4);
  // rows TT, TF, FT, FF
  const col = async (r) => (await Promise.all([0, 1, 2, 3].map((i) => app.byTestId(id(`fam-cell-${i}-${r}`)).getAttribute('data-value')))).join('');
  expect(await col('original')).toBe('TFTT');
  expect(await col('converse')).toBe('TTFT');
  expect(await col('contrapositive')).toBe('TFTT');
  expect(await col('notes-negation')).toBe('TTFT');
  expect(await col('true-negation')).toBe('FTFF');
  await expect(app.byTestId(id('fam-groups'))).toContainText('original = contrapositive');
  await expect(app.byTestId(id('fam-groups'))).toContainText('converse = notes');
  await expect(app.byTestId(id('terminology'))).toContainText('inverse');
  await expect(app.byTestId(id('terminology'))).toContainText('not');
  await expect(app.byTestId(id('fam-why'))).toContainText('F at X = T, Y = F');
  await app.byTestId(id('fam-head-original')).scrollIntoViewIfNeeded();
  await app.screenshot('s1_5-p1-family');
  await app.expectClean();
});

test('family: compound parts, non-implications, junk, recovery', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('fam-preset-compound')).click();
  await expect(app.page.locator(`[data-testid^="${P}-fam-row-"]`)).toHaveCount(8);
  await expect(app.byTestId(id('fam-head-converse'))).toHaveAttribute('data-formula', 'R ⇒ (P ∧ Q)');
  await app.fill(id('fam-input'), 'X & Y');
  await expect(app.byTestId(id('fam-message'))).toContainText('not ⇒');
  await expect(app.byTestId(id('fam-table'))).toHaveCount(0);
  // X => X: four columns agree
  await app.fill(id('fam-input'), 'X => X');
  await expect(app.byTestId(id('fam-groups'))).toContainText('original = converse = contrapositive = notes');
  for (const junk of ['', 'abc', '((', 'X =>', '😀', '1e3', 'A & B & C & D & E & G', '('.repeat(300)]) {
    await app.fill(id('fam-input'), junk);
    await app.expectClean();
  }
  await app.fill(id('fam-input'), 'X =>');
  await expect(app.byTestId(id('fam-error'))).toBeVisible();
  await app.fill(id('fam-input'), 'P => Q');
  await expect(app.byTestId(id('fam-error'))).toHaveCount(0);
  await expect(app.byTestId(id('fam-table'))).toBeVisible();
});

test('the lab is also embedded in the lesson, and its lesson neighbours render', async ({ app }) => {
  await app.open('#/s/1.5');
  await expect(app.page.locator(`[data-lab="${P}"]`)).toHaveCount(1);
  await expect(app.byTestId('practice-implication-family')).toBeVisible();
  await expect(app.byTestId('practice-sentence-kind')).toBeVisible();
  await expect(app.byTestId('puzzle-square-even-contrapositive')).toBeVisible();
  await app.expectClean();
});

test('practice G5: sentence kinds', async ({ app }) => {
  await app.open('#/s/1.5/practice');
  const q = app.byTestId('practice-sentence-kind');
  await expect(q).toBeVisible();
  await expect(q).toContainText('What kind of sentence is this?');
  await q.getByText('A predicate', { exact: true }).click();
  await q.getByTestId('practice-check').click();
  await expect(q.getByTestId('practice-feedback')).toContainText(/Not quite/);
  await q.getByText('A statement', { exact: true }).click();
  await q.getByTestId('practice-check').click();
  await expect(q.getByTestId('practice-feedback')).toContainText(/Correct/);
  await q.getByTestId('practice-new').click();
  await expect(q).toBeVisible();
  await app.expectClean();
});

test('practice G4: implication family', async ({ app }) => {
  await app.open('#/s/1.5/practice');
  const q = app.byTestId('practice-implication-family');
  await expect(q).toBeVisible();
  await expect(q).toContainText('Which statement is');
  const radios = q.locator('input[type=radio]');
  await expect(radios).toHaveCount(4);
  // at most four tries find the one right option; each wrong try is explained
  let right = false;
  for (let i = 0; i < 4 && !right; i++) {
    await radios.nth(i).check();
    await q.getByTestId('practice-check').click();
    const fb = await q.getByTestId('practice-feedback').innerText();
    expect(fb.length).toBeGreaterThan(0);
    right = /Correct/.test(fb);
  }
  expect(right).toBe(true);
  await app.screenshot('s1_5-p1-practice-family');
  await q.getByTestId('practice-new').click();
  await app.expectClean();
});

test('puzzle 3: a² even ⇒ a even via the contrapositive', async ({ app }) => {
  await app.open('#/s/1.5/puzzles');
  const z = app.byTestId('puzzle-square-even-contrapositive');
  await expect(z).toBeVisible();
  // the converse decoy is not accepted
  await z.locator('.pool-step[data-step="converse"] .step-add').click();
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText(/Not yet/);
  await z.getByRole('button', { name: 'Reset' }).click();
  // an alternative valid order
  for (const s of ['goal', 'dichotomy', 'contra', 'suppose', 'square', 'not-even', 'conclude']) {
    await z.locator(`.pool-step[data-step="${s}"] .step-add`).click();
  }
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText('Correct');
  await app.screenshot('s1_5-p1-puzzle-solved');
});
