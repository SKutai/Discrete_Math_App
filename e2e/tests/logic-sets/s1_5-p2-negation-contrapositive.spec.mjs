// §1.5 P2: negation stepper + contrapositive on integers.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/1.5/labs';
const P = 'negation-contrapositive';
const id = (s) => `${P}-${s}`;
const NEG = `${P}-neg-input`;

test('stepper: P => (Q & ~R) goes through three named laws, each checked', async ({ app }) => {
  await app.open(LABS);
  await app.fill(NEG, 'P => (Q & ~R)');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-state', 'ready');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-total', '3');
  await app.byTestId(id('step')).click();
  await expect(app.byTestId(id('rule-1'))).toHaveText('True negation of an implication');
  await expect(app.byTestId(id('line-1'))).toHaveAttribute('data-formula', 'P ∧ ∼(Q ∧ ∼R)');
  await expect(app.byTestId(id('check-1'))).toContainText('same truth table');
  await app.byTestId(id('step')).click();
  await expect(app.byTestId(id('rule-2'))).toHaveText("De Morgan's law for ∧");
  await expect(app.byTestId(id('line-2'))).toHaveAttribute('data-formula', 'P ∧ (∼Q ∨ ∼∼R)');
  await app.byTestId(id('step')).click();
  await expect(app.byTestId(id('rule-3'))).toHaveText('Double negation');
  await expect(app.byTestId(id('line-3'))).toHaveAttribute('data-formula', 'P ∧ (∼Q ∨ R)');
  await expect(app.byTestId(id('line-3'))).toHaveAttribute('data-check', 'same');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-state', 'done');
  await expect(app.byTestId(id('current'))).toHaveAttribute('data-formula', 'P ∧ (∼Q ∨ R)');
  // a further press changes nothing
  await app.byTestId(id('step')).click();
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-shown', '3');
  await expect(app.byTestId(id('neg-why'))).toContainText('Laws used so far');
  await app.screenshot('s1_5-p2-stepper-done');
  await app.expectClean();
});

test('stepper: keyboard, back, show all, start over', async ({ app }) => {
  await app.open(LABS);
  await app.fill(NEG, '(P & Q) | (~P & ~Q)');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-total', '5');
  const box = app.byTestId(NEG);
  await box.focus();
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-shown', '1');
  await expect(app.byTestId(id('rule-1'))).toHaveText("De Morgan's law for ∨");
  await app.byTestId(id('step')).focus();
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-shown', '2');
  await app.page.keyboard.press('ArrowLeft');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-shown', '1');
  await app.byTestId(id('all')).click();
  await expect(app.byTestId(id('current'))).toHaveAttribute('data-formula', '(∼P ∨ ∼Q) ∧ (P ∨ Q)');
  await app.byTestId(id('back')).click();
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-shown', '4');
  await app.byTestId(id('reset')).click();
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-shown', '0');
  // biconditional rule
  await app.fill(NEG, 'P <=> Q');
  await app.byTestId(id('step')).click();
  await expect(app.byTestId(id('rule-1'))).toHaveText('Negation of a biconditional');
  await app.expectClean();
});

test('stepper edge: a single letter has nothing to push, a double negation collapses', async ({ app }) => {
  await app.open(LABS);
  await app.fill(NEG, 'P');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-state', 'nothing-to-do');
  await app.byTestId(id('step')).click();
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-shown', '0');
  await app.fill(NEG, '~P');
  await app.byTestId(id('step')).click();
  await expect(app.byTestId(id('line-1'))).toHaveAttribute('data-formula', 'P');
  await app.expectClean();
});

test('stepper: junk input shows an error, then recovers', async ({ app }) => {
  await app.open(LABS);
  await app.fill(NEG, 'P &');
  await expect(app.byTestId(`${NEG.replace('-input', '')}-error`)).toBeVisible();
  await app.byTestId(id('step')).click();
  await app.fill(NEG, '(((');
  await expect(app.byTestId(`${NEG.replace('-input', '')}-error`)).toBeVisible();
  await app.fill(NEG, '😀 abc');
  await expect(app.byTestId(`${NEG.replace('-input', '')}-error`)).toBeVisible();
  await app.fill(NEG, '');
  await expect(app.byTestId(id('status'))).toHaveAttribute('data-state', 'empty');
  await app.fill(NEG, 'P | Q');
  await app.byTestId(id('step')).click();
  await expect(app.byTestId(id('line-1'))).toHaveAttribute('data-formula', '∼P ∧ ∼Q');
  await expect(app.byTestId(id('rule-1'))).toHaveText("De Morgan's law for ∨");
  await app.expectClean();
});

test('integers: prime => odd fails only at 2, and the contrapositive list is the same', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('p-select')).selectOption('prime');
  await app.byTestId(id('q-select')).selectOption('odd');
  await expect(app.byTestId(id('cx-implication'))).toHaveAttribute('data-values', '2');
  await expect(app.byTestId(id('cx-contrapositive'))).toHaveAttribute('data-values', '2');
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'fails');
  await expect(app.byTestId(id('verdict'))).toContainText('1 counterexample: n = 2');
  await expect(app.byTestId(id('lists-same'))).toHaveAttribute('data-same', 'true');
  await expect(app.byTestId(id('scan-note'))).toContainText('101 values');
  await expect(app.byTestId(id('int-why'))).toContainText('n = 2');
  await app.screenshot('s1_5-p2-integers-prime-odd');
  await app.expectClean();
});

test('integers: many counterexamples with negative numbers, still identical', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('int-preset-even-div4')).click();
  await expect(app.byTestId(id('cx-implication'))).toHaveAttribute('data-count', '26');
  const a = await app.byTestId(id('cx-implication')).getAttribute('data-values');
  const b = await app.byTestId(id('cx-contrapositive')).getAttribute('data-values');
  expect(a).toBe(b);
  expect(a.startsWith('-50,-46,-42')).toBe(true);
  expect(a.endsWith('42,46,50')).toBe(true);
  await expect(app.byTestId(id('cx-implication'))).toContainText('−50');
});

test('integers edge: n^2 < 0 is vacuously true; n^2 even => n even has no counterexample but is not vacuous', async ({ app }) => {
  await app.open(LABS);
  await app.byTestId(id('int-preset-vacuous')).click();
  await expect(app.byTestId(id('p-select'))).toHaveValue('sq-negative');
  await expect(app.byTestId(id('q-select'))).toHaveValue('even');
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'vacuous');
  await expect(app.byTestId(id('vacuous'))).toBeVisible();
  await expect(app.byTestId(id('cx-implication'))).toHaveAttribute('data-count', '0');
  await expect(app.byTestId(id('cx-contrapositive'))).toHaveAttribute('data-count', '0');
  await expect(app.byTestId(id('cx-implication'))).toHaveText('none');
  await expect(app.byTestId(id('int-why'))).toContainText('Nowhere');
  await app.screenshot('s1_5-p2-integers-vacuous');
  await app.byTestId(id('int-preset-sq-even')).click();
  await expect(app.byTestId(id('verdict'))).toHaveAttribute('data-result', 'holds');
  await expect(app.byTestId(id('verdict'))).toContainText('all 51 values');
  await expect(app.byTestId(id('vacuous'))).toHaveCount(0);
  await app.expectClean();
});

test('integers: keyboard selection and the lab appears in the lesson too', async ({ app }) => {
  await app.open(LABS);
  const sel = app.byTestId(id('p-select'));
  await sel.focus();
  await sel.selectOption('positive');
  await app.byTestId(id('q-select')).selectOption('negative');
  // n > 0 and not n < 0: every positive n is a counterexample
  await expect(app.byTestId(id('cx-implication'))).toHaveAttribute('data-count', '50');
  await app.open('#/s/1.5');
  await expect(app.byTestId(id('step'))).toBeVisible();
  await app.expectClean();
});
