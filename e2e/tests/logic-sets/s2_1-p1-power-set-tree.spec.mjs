// §2.1 P1: Power-set decision tree, practice G4/G5, puzzle 4.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/2.1/labs';
const P = 'power-set-decision-tree';
const id = (s) => `${P}-${s}`;

test('acceptance: {∅, {∅}} has 4 subsets including {{∅}}', async ({ app }) => {
  await app.open(LABS);
  // default example first
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '8');
  await app.fill(id('input'), '{∅, {∅}}');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-n', '2');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '4');
  await expect(app.byTestId(id('count'))).toContainText('|𝒫(S)| = 2^2 = 4');
  await expect(app.page.locator(`[data-testid^="${P}-leaf-"]`)).toHaveCount(4);
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(4);
  await expect(app.byTestId(id('row-0'))).toHaveAttribute('data-subset', '{∅, {∅}}');
  await expect(app.byTestId(id('row-1'))).toHaveAttribute('data-subset', '{∅}');
  await expect(app.byTestId(id('row-2'))).toHaveAttribute('data-subset', '{{∅}}');
  await expect(app.byTestId(id('row-3'))).toHaveAttribute('data-subset', '∅');
  await expect(app.byTestId(id('row-2'))).toContainText('out');
  await expect(app.byTestId(id('row-2'))).toContainText('in');
  await expect(app.byTestId(id('leaf-2'))).toHaveAttribute('data-code', '01');
  // click the leaf of {{∅}}: the path says why
  await app.byTestId(id('leaf-2')).click();
  await expect(app.byTestId(id('selected'))).toContainText('∅: out; {∅}: in ⟹ {{∅}}');
  await expect(app.byTestId(id('row-2'))).toHaveAttribute('data-selected', 'true');
  await expect(app.byTestId(id('row-0'))).toHaveAttribute('data-selected', 'false');
  await app.screenshot('s2_1-p1-power-tree');
  await app.expectClean();
});

test('six elements are politely refused; five (or six with a repeat) are drawn', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), '{1, 2, 3, 4, 5, 6}');
  await expect(app.byTestId(id('refused'))).toContainText('6 distinct elements');
  await expect(app.byTestId(id('refused'))).toContainText('at most 5');
  await expect(app.byTestId(id('count'))).toHaveCount(0);
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await app.fill(id('input'), '{1, 2, 3, 4, 5}');
  await expect(app.byTestId(id('refused'))).toHaveCount(0);
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '32');
  await expect(app.page.locator(`[data-testid^="${P}-leaf-"]`)).toHaveCount(32);
  await app.fill(id('input'), '{1, 2, 3, 4, 5, 5, 1}');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-n', '5');
  await app.screenshot('s2_1-p1-power-tree-32');
  await app.expectClean();
});

test('edge cases: empty set, one element, nested sets, repeats', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), '{}');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '1');
  await expect(app.byTestId(id('count'))).toContainText('single leaf');
  await expect(app.byTestId(id('row-0'))).toHaveAttribute('data-subset', '∅');
  await app.fill(id('input'), '∅');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '1');
  await app.fill(id('input'), '{7}');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '2');
  await expect(app.byTestId(id('row-0'))).toHaveAttribute('data-subset', '{7}');
  await expect(app.byTestId(id('row-1'))).toHaveAttribute('data-subset', '∅');
  await app.fill(id('input'), '{1, 1, {1}, {1}}');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-n', '2');
  await expect(app.byTestId(id('why'))).toContainText('decided about as one unit');
  await app.fill(id('input'), '{a, {a, b}, (1, 2)}');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '8');
  await app.expectClean();
});

test('keyboard: arrow keys, Home and End move the selected leaf; palette inserts', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), '{a, b}');
  await expect(app.byTestId(id('leaf-0'))).toHaveAttribute('data-selected', 'true');
  await app.byTestId(id('tree')).focus();
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(id('leaf-1'))).toHaveAttribute('data-selected', 'true');
  await expect(app.byTestId(id('selected'))).toContainText('a: in; b: out ⟹ {a}');
  await app.page.keyboard.press('End');
  await expect(app.byTestId(id('leaf-3'))).toHaveAttribute('data-selected', 'true');
  await expect(app.byTestId(id('selected'))).toContainText('a: out; b: out ⟹ ∅');
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(id('leaf-3'))).toHaveAttribute('data-selected', 'true');
  await app.page.keyboard.press('Home');
  await expect(app.byTestId(id('selected'))).toContainText('⟹ {a, b}');
  // the row buttons work with the keyboard too
  await app.byTestId(id('pick-2')).focus();
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(id('row-2'))).toHaveAttribute('data-selected', 'true');
  // selection falls back to the first leaf when the tree shrinks
  await app.fill(id('input'), '{x}');
  await expect(app.byTestId(id('leaf-0'))).toHaveAttribute('data-selected', 'true');
  // palette: ∅ button inserts at the caret
  await app.fill(id('input'), '{');
  await app.byTestId(id('palette-empty')).click();
  await app.byTestId(id('palette-close')).click();
  await expect(app.byTestId(id('input'))).toHaveValue('{∅}');
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '2');
  await app.expectClean();
});

test('junk input, then recovery', async ({ app }) => {
  await app.open(LABS);
  for (const junk of ['abc', '5', '', '   ', '{', '}', '{1,,2}', '{1 2}', '😀', '{😀}', '{99999999999999999999999}', '(', '{{{{{{{{}}}}}}}}', '{'.repeat(400), '1,'.repeat(300), '{a, b']) {
    await app.fill(id('input'), junk);
    await app.expectClean();
    await expect(app.byTestId('section-title')).toBeVisible();
    await expect(app.byTestId(id('count'))).toHaveCount(0);
  }
  await app.fill(id('input'), '{1,,2}');
  await expect(app.byTestId(id('error'))).toBeVisible();
  await expect(app.byTestId(id('error-mark'))).toBeVisible();
  await app.fill(id('input'), '{1, 2');
  await expect(app.byTestId(id('error'))).toContainText('never closed');
  // recovery
  await app.fill(id('input'), '{1, 2}');
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect(app.byTestId(id('count'))).toHaveAttribute('data-count', '4');
  await app.expectClean();
});

test('the lab is in the lesson and on the Labs tab; practice and puzzle are listed', async ({ app }) => {
  await app.open('#/s/2.1');
  await expect(app.page.locator(`[data-lab="${P}"]`)).toHaveCount(1);
  await expect(app.byTestId('practice-power-set-list-or-count')).toBeVisible();
  await expect(app.byTestId('practice-subset-or-witness')).toBeVisible();
  await expect(app.byTestId('puzzle-fourth-power-inside-square')).toBeVisible();
  await app.open(LABS);
  await expect(app.page.locator(`[data-lab="${P}"]`)).toHaveCount(1);
  await expect(app.page.locator('[data-lab="set-builder-playground"]')).toHaveCount(1);
  await app.expectClean();
});

test('practice G4: list the power set (or count it)', async ({ app }) => {
  await app.open('#/s/2.1/practice');
  const q = app.byTestId('practice-power-set-list-or-count');
  await expect(q).toBeVisible();
  const input = q.getByTestId('practice-input');
  const fb = q.getByTestId('practice-feedback');
  // try several seeds until a list question appears, then answer it by hand
  let listed = false;
  for (let i = 0; i < 12 && !listed; i++) {
    const prompt = await q.innerText();
    if (/List all elements of the power set/.test(prompt)) listed = true;
    else await q.getByTestId('practice-new').click();
  }
  expect(listed).toBe(true);
  await input.fill('abc');
  await q.getByTestId('practice-check').click();
  await expect(fb).toContainText(/Not quite/);
  await expect(fb).toContainText(/could not read/);
  await input.fill('{}');
  await q.getByTestId('practice-check').click();
  await expect(fb).toContainText('Missing');
  await app.screenshot('s2_1-p1-practice-power');
  // numeric question: 2^n
  let counted = false;
  for (let i = 0; i < 20 && !counted; i++) {
    await q.getByTestId('practice-new').click();
    if (/How many subsets does/.test(await q.innerText())) counted = true;
  }
  expect(counted).toBe(true);
  await input.fill('7');
  await q.getByTestId('practice-check').click();
  await expect(fb).toContainText(/Not quite/);
  await expect(fb).toContainText('2^');
  await app.expectClean();
});

test('practice G5: subset or witness', async ({ app }) => {
  await app.open('#/s/2.1/practice');
  const q = app.byTestId('practice-subset-or-witness');
  await expect(q).toBeVisible();
  await expect(q).toContainText('Is');
  const input = q.getByTestId('practice-input');
  const fb = q.getByTestId('practice-feedback');
  const say = async (t) => {
    await input.fill(t);
    await q.getByTestId('practice-check').click();
    return fb.innerText();
  };
  expect(await say('')).toMatch(/Not quite/);
  expect(await say('{')).toMatch(/could not read/);
  expect(await say('1, 2')).toMatch(/exactly one element/);
  // one of yes / the atoms is right for the first question
  let right = false;
  for (const t of ['yes', '1', '2', '3', 'a', 'b', '{a}', '∅', '{1}']) {
    if (/Correct/.test(await say(t))) { right = true; break; }
  }
  expect(right).toBe(true);
  await app.screenshot('s2_1-p1-practice-witness');
  await q.getByTestId('practice-new').click();
  await app.expectClean();
});

test('puzzle 4: A ⊆ X for fourth and second powers below 1000', async ({ app }) => {
  await app.open('#/s/2.1/puzzles');
  const z = app.byTestId('puzzle-fourth-power-inside-square');
  await expect(z).toBeVisible();
  await z.locator('.pool-step[data-step="examples"] .step-add').click();
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText(/Not yet/);
  await z.getByRole('button', { name: 'Reset' }).click();
  for (const s of ['take', 'nonneg', 'square', 'root', 'bound', 'conclude']) {
    await z.locator(`.pool-step[data-step="${s}"] .step-add`).click();
  }
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText('Correct');
  await app.screenshot('s2_1-p1-puzzle-solved');
  await app.expectClean();
});
