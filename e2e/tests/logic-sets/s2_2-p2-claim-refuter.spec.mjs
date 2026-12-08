// §2.2 P2: Claim refuter (search over all A, B, C ⊆ {1, 2, 3}).
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/2.2/labs';
const P = 'claim-refuter';
const id = (s) => `${P}-${s}`;

test('cancellation claim: first counterexample with both sides evaluated', async ({ app }) => {
  await app.open(LABS);
  await expect(app.byTestId(id('claim-input'))).toHaveValue('A ∪ C = B ∪ C ⇒ A = B');
  await expect(app.byTestId(id('result'))).toHaveAttribute('data-result', 'counterexample');
  await expect(app.byTestId(id('verdict'))).toHaveText(
    'Refuted: for A = ∅, B = {1}, C = {1} the hypothesis is true and the conclusion is false.');
  await expect(app.byTestId(id('sets'))).toContainText('A = ∅, B = {1}, C = {1}');
  await expect(app.byTestId(id('hyp-sides'))).toHaveText('A ∪ C = {1} and B ∪ C = {1}');
  await expect(app.byTestId(id('hyp-eval'))).toHaveText('the two sides are the same set, so A ∪ C = B ∪ C is true');
  await expect(app.byTestId(id('concl-sides'))).toHaveText('A = ∅ and B = {1}');
  await expect(app.byTestId(id('concl-eval'))).toHaveText('1 is in B but not in A, so A = B is false');
  await expect(app.byTestId(id('evidence'))).toContainText('evidence, not a proof');
  await expect(app.byTestId(id('why'))).toContainText('One choice of sets');
  await app.screenshot('s2_2-p2-refuter-counterexample');
  await app.expectClean();
});

test('a true claim reports no counterexample and the counts; presets work by keyboard', async ({ app }) => {
  await app.open(LABS);
  const p = app.byTestId(id('preset-2'));
  await p.focus();
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(id('claim-input'))).toHaveValue('A ⊆ B ⇒ A ∩ C ⊆ B ∩ C');
  await expect(app.byTestId(id('result'))).toHaveAttribute('data-result', 'none');
  await expect(app.byTestId(id('verdict'))).toContainText('No counterexample among all 512 choices');
  await expect(app.byTestId(id('counts'))).toHaveText(/the hypothesis is true for 216, and for 0 of those the conclusion is false\./);
  await expect(app.byTestId(id('evidence'))).toContainText('finite universe');
  await expect(app.byTestId(id('sets'))).toHaveCount(0);
  await app.screenshot('s2_2-p2-refuter-none');
  await app.expectClean();
});

test('edge: a hypothesis that never holds is called vacuous; if/then and ASCII arrows are read', async ({ app }) => {
  await app.open(LABS);
  await app.type(id('claim-input'), 'if A^U = A then B = C');
  await expect(app.byTestId(id('result'))).toHaveAttribute('data-result', 'vacuous');
  await expect(app.byTestId(id('verdict'))).toContainText('only vacuously');
  await app.type(id('claim-input'), 'A <= B -> B <= A');
  await expect(app.byTestId(id('result'))).toHaveAttribute('data-result', 'counterexample');
  await expect(app.byTestId(id('concl-eval'))).toHaveText('1 is in B but not in A, so B ⊆ A is false');
  await app.expectClean();
});

test('junk input shows an error with the bad part marked, then recovers', async ({ app }) => {
  await app.open(LABS);
  await app.type(id('claim-input'), 'A = B ⇒ A = X');
  await expect(app.byTestId(id('claim-error'))).toContainText('X');
  await expect(app.byTestId(id('blocked'))).toBeVisible();
  await expect(app.byTestId(id('result'))).toHaveCount(0);
  for (const junk of ['A = B', '⇒', '((((', '😀 ⇒ 😀', 'A = B ⇒ B = C ⇒ A = C']) {
    await app.type(id('claim-input'), junk);
    await expect(app.byTestId(id('claim-error'))).toBeVisible();
    await expect(app.byTestId(id('claim-error'))).toHaveAttribute('role', 'alert');
  }
  await app.type(id('claim-input'), '');
  await expect(app.byTestId(id('claim-error'))).toBeVisible();
  await app.screenshot('s2_2-p2-refuter-junk');
  // recover through the palette and the keyboard
  await app.byTestId(id('preset-4')).click();
  await expect(app.byTestId(id('claim-error'))).toHaveCount(0);
  await expect(app.byTestId(id('result'))).toHaveAttribute('data-result', 'counterexample');
  await expect(app.byTestId(id('claim-input'))).toHaveValue('A ∩ B ⊆ C ⇒ A ⊆ C');
  await app.expectClean();
});
