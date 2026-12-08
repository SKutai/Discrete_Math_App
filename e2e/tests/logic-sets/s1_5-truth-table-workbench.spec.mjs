// §1.5 lab "Truth-table workbench", plus a smoke check of one puzzle and one practice question.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/1.5/labs';
const P = 'truth-table-workbench';
const id = (s) => `${P}-${s}`;

test('workbench: P => Q | R has 8 rows, header P ⇒ (Q ∨ R), only TFF is F', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), 'P => Q | R');
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(8);
  // the target is the last column: Q ∨ R, then P ⇒ (Q ∨ R)
  await expect(app.byTestId(id('head-1'))).toHaveAttribute('data-formula', 'P ⇒ (Q ∨ R)');
  const falseRows = app.page.locator(`[data-testid^="${P}-row-"][data-target="F"]`);
  await expect(falseRows).toHaveCount(1);
  await expect(falseRows).toHaveAttribute('data-assignment', 'TFF');
  await expect(app.byTestId(id('verdict'))).toContainText(/neither/i);
  await app.screenshot('s1_5-workbench-implication');

  // notes order: row 5 is TFF
  await app.byTestId(id('order-notes')).click();
  await expect(app.byTestId(id('row-4'))).toHaveAttribute('data-assignment', 'TFF');
  await expect(app.byTestId(id('row-4'))).toHaveAttribute('data-target', 'F');
  await app.byTestId(id('order-standard')).click();
  await expect(app.byTestId(id('row-3'))).toHaveAttribute('data-assignment', 'TFF');
});

test('workbench: missing brackets give a friendly error, X & ~X is a contradiction', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), 'P & Q | R');
  await expect(app.byTestId(id('error'))).toContainText(/bracket/i);
  await expect(app.byTestId(id('error-mark'))).toBeVisible();
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(0);
  await app.screenshot('s1_5-workbench-bracket-error');
  await app.expectClean();

  await app.fill(id('input'), 'X & ~X');
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect(app.byTestId(id('verdict'))).toContainText(/contradiction/i);
  await expect(app.byTestId(id('why'))).toContainText(/contradiction/i);
});

test('workbench: stepping through columns and the why panel for a row', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), '(P => Q) & (Q => P)');
  await app.byTestId(id('start-over')).click();
  await expect(app.byTestId(id('steps'))).toContainText(/Showing 0 of/);
  await expect(app.byTestId(id('head-0'))).toHaveCount(0);
  await app.byTestId(id('next')).click();
  await expect(app.byTestId(id('head-0'))).toBeVisible();
  await expect(app.byTestId(id('head-1'))).toHaveCount(0);
  await app.byTestId(id('show-all')).click();
  await expect(app.byTestId(id('head-2'))).toBeVisible();

  await app.byTestId(id('row-1')).hover();
  await expect(app.byTestId(id('why-row'))).toBeVisible();
  await expect(app.byTestId(id('why-row'))).toContainText('Row 2');
  await app.byTestId(id('row-2')).focus();
  await expect(app.byTestId(id('why-row'))).toContainText('Row 3');
  await app.screenshot('s1_5-workbench-why-row');
});

test('workbench: quiz mode flags exactly the wrong cell', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), 'P ∧ Q');
  await app.byTestId(id('quiz-toggle')).click();
  await expect(app.byTestId(id('verdict'))).toHaveCount(0);
  await expect(app.byTestId(id('why'))).toHaveCount(0);
  // rows TT, TF, FT, FF with targets T, F, F, F; fill row 0 correctly and row 1 wrongly
  await app.byTestId(id('quiz-0')).click(); // T: right
  await app.byTestId(id('quiz-1')).click(); // T: wrong
  await app.byTestId(id('check')).click();
  await expect(app.byTestId(id('quiz-1'))).toHaveAttribute('data-state', 'wrong');
  await expect(app.byTestId(id('quiz-0'))).toHaveAttribute('data-state', 'right');
  await expect(app.page.locator(`[data-state="wrong"]`)).toHaveCount(1);
  await expect(app.byTestId(id('quiz-result'))).toContainText(/1 wrong/);
  await expect(app.byTestId(id('verdict'))).toBeVisible();
  await expect(app.byTestId(id('why'))).toBeVisible();
  await app.screenshot('s1_5-workbench-quiz');
  // fix the cell with the keyboard
  await app.byTestId(id('quiz-1')).focus();
  await app.page.keyboard.press('f');
  await app.byTestId(id('check')).click();
  await expect(app.page.locator(`[data-state="wrong"]`)).toHaveCount(0);
});

test('workbench: symbol palette inserts at the caret', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), 'PQ');
  const input = app.byTestId(id('input'));
  await input.focus();
  await app.page.keyboard.press('Home');
  await app.page.keyboard.press('ArrowRight');
  await app.byTestId(id('palette-implies')).click();
  await expect(input).toHaveValue('P ⇒ Q');
  await expect(app.byTestId(id('error'))).toHaveCount(0);
});

test('workbench: edge inputs, junk, then recovery', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), 'T');
  await expect(app.byTestId(id('verdict'))).toContainText(/tautology/i);
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(1);
  await app.fill(id('input'), 'A & B & C & D & E & G');
  await expect(app.byTestId(id('error-table'))).toBeVisible();
  for (const junk of ['abc', '', '((', 'P ⇒', '😀', '∩ A', '1e3', '(' .repeat(300), 'P & '.repeat(120) + 'Q']) {
    await app.fill(id('input'), junk);
    await app.expectClean();
    await expect(app.byTestId('section-title')).toBeVisible();
  }
  await app.fill(id('input'), 'abc');
  await expect(app.byTestId(id('error'))).toBeVisible();
  await app.fill(id('input'), 'P ⇔ Q');
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(4);
  await app.screenshot('s1_5-workbench-recovered');
});

test('workbench: the lab is also embedded in the lesson', async ({ app }) => {
  await app.open('#/s/1.5');
  await expect(app.page.locator(`[data-lab="${P}"]`)).toHaveCount(1);
});

test('§1.5 puzzle smoke: an empty proof is not accepted', async ({ app }) => {
  await app.open('#/s/1.5/puzzles');
  await expect(app.byTestId('puzzle-distributive-law')).toBeVisible();
  await app.byTestId('puzzle-distributive-law').getByTestId('puzzle-check').click();
  await expect(app.byTestId('puzzle-distributive-law').getByTestId('puzzle-result')).toContainText(/Not yet/);
});

test('§1.5 practice smoke: a wrong answer gets feedback', async ({ app }) => {
  await app.open('#/s/1.5/practice');
  const q = app.byTestId('practice-fill-table');
  await expect(q).toBeVisible();
  await q.getByTestId('practice-input').fill('F');
  await q.getByTestId('practice-check').click();
  await expect(q.getByTestId('practice-feedback')).not.toBeEmpty();
  await q.getByTestId('practice-new').click();
  await expect(q).toBeVisible();
});
