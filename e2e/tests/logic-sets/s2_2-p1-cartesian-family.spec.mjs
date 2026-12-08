// §2.2 P1: Cartesian grid + indexed family explorer, practice G4/G5, puzzles 3 and 4.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/2.2/labs';
const P = 'cartesian-family-explorer';
const id = (s) => `${P}-${s}`;

// 2026-12-08: the integration gate once failed the keyboard test below with
// "page.waitForFunction: Timeout 20000ms exceeded" inside app.open() (not at a key press): when
// up to 8 gates share the machine (load average > 60), the reload of the debug wasm build can take
// longer than the fixture's 20 s. The test itself is deterministic; a failed attempt gets a fresh
// worker and page, so allow two retries for this file only.
test.describe.configure({ retries: 2 });

// default sets: A = {1,2,3}, B = {2,3,4}, C = {3,4,5}
async function setN(app, n) {
  await app.byTestId(id('fam-n')).evaluate((el, v) => {
    el.value = String(v);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }, n);
}

test('grid: A x B cells follow the chips and the count says why', async ({ app }) => {
  await app.open(LABS);
  await expect(app.byTestId(id('set-A'))).toHaveText('A = {1, 2, 3}');
  await expect(app.byTestId(id('ab-count'))).toContainText('3 · 3 = 9 cells');
  await expect(app.byTestId(id('ab-cell-1-2'))).toHaveAttribute('data-state', 'in');
  await expect(app.byTestId(id('ab-cell-3-4'))).toHaveAttribute('data-state', 'in');
  await expect(app.byTestId(id('ab-cell-4-2'))).toHaveAttribute('data-state', 'out');
  await expect(app.byTestId(id('ab-cell-1-1'))).toHaveAttribute('data-state', 'out');
  await expect(app.page.locator(`[data-testid^="${P}-ab-cell-"][data-state="in"]`)).toHaveCount(9);
  // drop 1 from A: the column of first entry 1 empties
  await app.byTestId(id('chip-A-1')).click();
  await expect(app.byTestId(id('chip-A-1'))).toHaveAttribute('aria-pressed', 'false');
  await expect(app.byTestId(id('set-A'))).toHaveText('A = {2, 3}');
  await expect(app.byTestId(id('ab-count'))).toContainText('2 · 3 = 6 cells');
  await expect(app.byTestId(id('ab-cell-1-2'))).toHaveAttribute('data-state', 'out');
  await app.byTestId(id('chip-A-1')).click();
  await expect(app.byTestId(id('ab-count'))).toContainText('= 9 cells');
  await app.screenshot('s2_2-p1-grid');
  await app.expectClean();
});

test('overlay: A x (B ∩ C) and (A x B) ∩ (A x C) have the same cells', async ({ app }) => {
  await app.open(LABS);
  await expect(app.byTestId(id('bc'))).toContainText('B ∩ C = {3, 4}');
  await expect(app.byTestId(id('ov-verdict'))).toHaveAttribute('data-result', 'same');
  await expect(app.byTestId(id('ov-verdict'))).toContainText('6 cells');
  await expect(app.byTestId(id('ov-verdict'))).toContainText('0 cell(s) lie in only one');
  await expect(app.byTestId(id('ov-cell-1-3'))).toHaveAttribute('data-state', 'both');
  await expect(app.byTestId(id('ov-cell-3-4'))).toHaveAttribute('data-state', 'both');
  await expect(app.byTestId(id('ov-cell-1-2'))).toHaveAttribute('data-state', 'none');
  await expect(app.page.locator(`[data-testid^="${P}-ov-cell-"][data-state="left-only"], [data-testid^="${P}-ov-cell-"][data-state="right-only"]`)).toHaveCount(0);
  // change C: still the same, for every choice
  await app.byTestId(id('chip-C-2')).click();
  await expect(app.byTestId(id('bc'))).toContainText('B ∩ C = {2, 3, 4}');
  await expect(app.byTestId(id('ov-verdict'))).toHaveAttribute('data-result', 'same');
  await expect(app.byTestId(id('ov-verdict'))).toContainText('9 cells');
  await app.expectClean();
});

test('swap: A x B differs from B x A with a named pair; equal when A = B', async ({ app }) => {
  await app.open(LABS);
  await expect(app.byTestId(id('sw-verdict'))).toHaveAttribute('data-result', 'differ');
  await expect(app.byTestId(id('sw-pair'))).toHaveText('Differing pair: (1, 2)');
  await expect(app.byTestId(id('sw-cell-1-2'))).toHaveAttribute('data-differing', 'true');
  await expect(app.byTestId(id('sw-cell-1-2'))).toHaveAttribute('data-state', 'left-only');
  await expect(app.byTestId(id('sw-cell-1-1'))).toHaveAttribute('data-state', 'none');
  await expect(app.byTestId(id('sw-cell-2-2'))).toHaveAttribute('data-state', 'both');
  await expect(app.byTestId(id('sw-verdict'))).toContainText('(1, 2) is in A × B (1 ∈ A, 2 ∈ B) but not in B × A');
  await expect(app.byTestId(id('sw-verdict'))).toContainText('1 ∉ B');
  // make B = A
  await app.byTestId(id('chip-B-1')).click();
  await app.byTestId(id('chip-B-4')).click();
  await expect(app.byTestId(id('set-B'))).toHaveText('B = {1, 2, 3}');
  await expect(app.byTestId(id('sw-verdict'))).toHaveAttribute('data-result', 'equal');
  await expect(app.byTestId(id('sw-verdict'))).toContainText('A = B');
  await expect(app.byTestId(id('sw-pair'))).toHaveText('No differing pair.');
  await app.screenshot('s2_2-p1-swap-equal');
  await app.expectClean();
});

test('grid edge cases: empty sets, all of 1..6, reset', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('sets-clear')).click();
  await expect(app.byTestId(id('set-A'))).toHaveText('A = ∅');
  await expect(app.byTestId(id('ab-count'))).toContainText('A × B is empty');
  await expect(app.byTestId(id('ov-verdict'))).toHaveAttribute('data-result', 'same');
  await expect(app.byTestId(id('sw-verdict'))).toHaveAttribute('data-result', 'equal');
  await expect(app.byTestId(id('sw-verdict'))).toContainText('empty');
  // A = {1..6}, B = {1}: A x B is one row of six cells, B x A one column
  for (let v = 1; v <= 6; v++) await app.byTestId(id(`chip-A-${v}`)).click();
  await app.byTestId(id('chip-B-1')).click();
  await expect(app.byTestId(id('ab-count'))).toContainText('6 · 1 = 6 cells');
  await expect(app.byTestId(id('sw-verdict'))).toHaveAttribute('data-result', 'differ');
  await expect(app.byTestId(id('sw-pair'))).toHaveText('Differing pair: (2, 1)');
  await expect(app.byTestId(id('sw-cell-6-1'))).toHaveAttribute('data-state', 'left-only');
  await expect(app.byTestId(id('sw-cell-1-6'))).toHaveAttribute('data-state', 'right-only');
  await app.byTestId(id('sets-reset')).click();
  await expect(app.byTestId(id('set-C'))).toHaveText('C = {3, 4, 5}');
  await app.expectClean();
});

test('keyboard: arrow keys move the selected pair and the why panel follows', async ({ app }) => {
  await app.open(LABS);
  await expect(app.byTestId(id('cell-why'))).toContainText('(1, 2) ∈ A × B');
  await app.byTestId(id('ab-grid')).focus();
  await expect(app.byTestId(id('ab-grid'))).toBeFocused();
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(id('ab-cell-2-2'))).toHaveAttribute('data-selected', 'true');
  // wait for the re-render after each key, never fire the next key blind
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(id('ab-cell-2-3'))).toHaveAttribute('data-selected', 'true');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(id('ab-cell-2-4'))).toHaveAttribute('data-selected', 'true');
  await expect(app.byTestId(id('cell-why'))).toContainText('(2, 4) ∈ A × B');
  await expect(app.byTestId(id('cell-why'))).toContainText('4 ∈ B is yes');
  await app.page.keyboard.press('End');
  await expect(app.byTestId(id('ab-cell-6-4'))).toHaveAttribute('data-selected', 'true');
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(id('ab-cell-6-4'))).toHaveAttribute('data-selected', 'true');
  await expect(app.byTestId(id('cell-why'))).toContainText('first entry 6 is not in A');
  // the selection is shared by the other grids
  await expect(app.byTestId(id('sw-cell-6-4'))).toHaveAttribute('data-selected', 'true');
  await app.byTestId(id('ov-cell-5-5')).click();
  await expect(app.byTestId(id('ab-cell-5-5'))).toHaveAttribute('data-selected', 'true');
  await expect(app.byTestId(id('cell-why'))).toContainText('neither entry');
  await app.expectClean();
});

test('family: 12 in the union of M_k (witness k = 2), not in the intersection (witness k = 5)', async ({ app }) => {
  await app.open(LABS);
  await expect(app.byTestId(id('fam-x'))).toHaveValue('12');
  await expect(app.byTestId(id('fam-n-value'))).toHaveText('6');
  await expect(app.byTestId(id('fam-union'))).toHaveAttribute('data-result', 'in');
  await expect(app.byTestId(id('fam-union'))).toHaveAttribute('data-witness', '2');
  await expect(app.byTestId(id('fam-union'))).toContainText('12 = 2 · 6');
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-result', 'out');
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-witness', '5');
  await expect(app.byTestId(id('fam-inter'))).toContainText('12 ∉ M₅');
  await expect(app.byTestId(id('fam-inter'))).toContainText('5 does not divide 12');
  await expect(app.byTestId(id('fam-totals'))).toContainText('60');
  // table cells
  await expect(app.byTestId(id('fam-cell-6-12'))).toHaveAttribute('data-in', 'true');
  await expect(app.byTestId(id('fam-cell-5-12'))).toHaveAttribute('data-in', 'false');
  await expect(app.byTestId(id('fam-cell-inter-60'))).toHaveCount(0); // window is 0..30
  await expect(app.byTestId(id('fam-cell-inter-0'))).toHaveAttribute('data-in', 'true');
  await expect(app.byTestId(id('fam-cell-union-7'))).toHaveAttribute('data-in', 'true');
  // 60 is in every M_k, k <= 6
  await app.fill(id('fam-x'), '60');
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-result', 'in');
  await expect(app.byTestId(id('fam-inter'))).toContainText('all 6 do');
  // N = 7 changes that: 7 does not divide 60
  await setN(app, 7);
  await expect(app.byTestId(id('fam-n-value'))).toHaveText('7');
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-witness', '7');
  await app.screenshot('s2_2-p1-family');
  await app.expectClean();
});

test('family: zero, negatives, residue classes, N = 1', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('fam-x'), '0');
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-result', 'in');
  await expect(app.byTestId(id('fam-inter'))).toContainText('0 = 1 · 0');
  await app.fill(id('fam-x'), '−6');
  await expect(app.byTestId(id('fam-union'))).toHaveAttribute('data-result', 'out');
  await expect(app.byTestId(id('fam-union'))).toContainText('negative');
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-witness', '1');
  await app.byTestId(id('fam-kind-residues')).click();
  await expect(app.byTestId(id('fam-kind-residues'))).toHaveAttribute('aria-pressed', 'true');
  await setN(app, 5);
  await app.fill(id('fam-x'), '-1');
  await expect(app.byTestId(id('fam-union'))).toHaveAttribute('data-witness', '4');
  await expect(app.byTestId(id('fam-union'))).toContainText('−1'.replace('−', '-'));
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-result', 'out');
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-witness', '0');
  await expect(app.byTestId(id('fam-totals'))).toContainText('∅');
  await setN(app, 1);
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-result', 'in');
  await app.expectClean();
});

test('junk input everywhere, then recovery', async ({ app }) => {
  await app.open(LABS);
  for (const junk of ['abc', '1.5', '', '   ', '😀', '99999999999999999999999', '1e3', '−', '--5', '2000000000', '9'.repeat(400)]) {
    await app.fill(id('fam-x'), junk);
    await app.expectClean();
    await expect(app.byTestId('section-title')).toBeVisible();
  }
  await app.fill(id('fam-x'), 'abc');
  await expect(app.byTestId(id('fam-x-error'))).toContainText('whole number');
  await expect(app.byTestId(id('fam-union'))).toHaveCount(0);
  await app.fill(id('fam-x'), '2000000000');
  await expect(app.byTestId(id('fam-x-error'))).toContainText('too large');
  await app.fill(id('fam-x'), '');
  await expect(app.byTestId(id('fam-x-error'))).toHaveCount(0);
  await expect(app.byTestId(id('fam-hint'))).toBeVisible();
  await app.fill(id('fam-x'), '30');
  await expect(app.byTestId(id('fam-x-error'))).toHaveCount(0);
  await expect(app.byTestId(id('fam-union'))).toHaveAttribute('data-result', 'in');
  await expect(app.byTestId(id('fam-inter'))).toHaveAttribute('data-witness', '4');
  // very fast toggling of chips does not break anything
  for (let i = 0; i < 20; i++) await app.byTestId(id('chip-B-3')).click();
  await expect(app.byTestId(id('set-B'))).toHaveText('B = {2, 3, 4}');
  await app.expectClean();
});

test('the lab is embedded in the lesson and listed among the labs', async ({ app }) => {
  await app.open('#/s/2.2');
  await expect(app.page.locator(`[data-lab="cartesian-family-explorer"]`)).toHaveCount(1);
  await expect(app.byTestId('practice-indexed-family-membership')).toBeVisible();
  await expect(app.byTestId('practice-refute-set-implication')).toBeVisible();
  await app.open(LABS);
  await expect(app.page.locator(`[data-lab="venn-membership-checker"]`)).toHaveCount(1);
  await expect(app.page.locator(`[data-lab="cartesian-family-explorer"]`)).toHaveCount(1);
  await app.expectClean();
});

test('practice G4: indexed family membership', async ({ app }) => {
  await app.open('#/s/2.2/practice');
  const q = app.byTestId('practice-indexed-family-membership');
  await expect(q).toBeVisible();
  await expect(q).toContainText('Enter the smallest index');
  await q.getByTestId('practice-input').fill('abc');
  await q.getByTestId('practice-check').click();
  await expect(q.getByTestId('practice-feedback')).not.toBeEmpty();
  await q.getByTestId('practice-input').fill('99');
  await q.getByTestId('practice-check').click();
  await expect(q.getByTestId('practice-feedback')).toContainText(/Not quite/);
  let right = false;
  for (const n of [0, 2, 3, 4, 5, 6, 7, 8, 9, 11, 13]) {
    await q.getByTestId('practice-input').fill(String(n));
    await q.getByTestId('practice-check').click();
    if (/Correct/.test(await q.getByTestId('practice-feedback').innerText())) { right = true; break; }
  }
  expect(right).toBe(true);
  await app.screenshot('s2_2-p1-practice-family');
  await q.getByTestId('practice-new').click();
  await app.expectClean();
});

test('practice G5: refute a set implication', async ({ app }) => {
  await app.open('#/s/2.2/practice');
  const q = app.byTestId('practice-refute-set-implication');
  await expect(q).toBeVisible();
  await expect(q).toContainText('is not true for all sets');
  const say = async (t) => {
    await q.getByTestId('practice-input').fill(t);
    await q.getByTestId('practice-check').click();
    return q.getByTestId('practice-feedback').innerText();
  };
  expect(await say('')).toMatch(/Not quite/);
  expect(await say('{1}, {2}')).toMatch(/exactly three/);
  expect(await say('{9}, {}, {}')).toMatch(/not in/);
  expect(await say('{a}, {}, {}')).toMatch(/could not read/);
  // one of these four refutes each statement of the bank
  let right = false;
  for (const t of ['{1}, {}, {}', '{}, {1}, {}', '{1}, {}, {1}', 'A = {1}, B = {1}, C = ∅']) {
    if (/Correct/.test(await say(t))) { right = true; break; }
  }
  expect(right).toBe(true);
  await app.screenshot('s2_2-p1-practice-refute');
  await q.getByTestId('practice-new').click();
  await app.expectClean();
});

test('puzzle 3: product over an intersection', async ({ app }) => {
  await app.open('#/s/2.2/puzzles');
  const z = app.byTestId('puzzle-product-over-intersection');
  await expect(z).toBeVisible();
  await z.locator('.pool-step[data-step="swap-factors"] .step-add').click();
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText(/Not yet/);
  await z.getByRole('button', { name: 'Reset' }).click();
  for (const s of ['plan', 'write-pair', 'split', 'repeat', 'recognise', 'combine', 'conclude']) {
    await z.locator(`.pool-step[data-step="${s}"] .step-add`).click();
  }
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText('Correct');
  await app.expectClean();
});

test('puzzle 4: no integer is both even and odd', async ({ app }) => {
  await app.open('#/s/2.2/puzzles');
  const z = app.byTestId('puzzle-even-meets-odd');
  await expect(z).toBeVisible();
  await z.locator('.pool-step[data-step="assume"] .step-add').click();
  await z.locator('.pool-step[data-step="still-integer"] .step-add').click();
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText(/Not yet/);
  await z.getByRole('button', { name: 'Reset' }).click();
  for (const s of ['assume', 'odd', 'even', 'equate', 'solve', 'clash', 'conclude']) {
    await z.locator(`.pool-step[data-step="${s}"] .step-add`).click();
  }
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText('Correct');
  await app.screenshot('s2_2-p1-puzzle-solved');
  await app.expectClean();
});
