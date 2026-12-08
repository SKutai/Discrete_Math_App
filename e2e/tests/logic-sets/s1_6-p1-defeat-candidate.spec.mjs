// §1.6 P1: "Defeat the candidate" lab, practice G4 (two composites) and G5 (surd counterexample).
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/1.6/labs';
const P = 'defeat-candidate';
const id = (s) => `${P}-${s}`;

test('acceptance: 1/1000 is defeated by 1/2000 with the chain', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('n'), '1');
  await app.fill(id('d'), '1000');
  await expect.poll(() => app.text(id('half'))).toBe('1/2000');
  await expect(app.byTestId(id('chain'))).toContainText('1/2000 is positive and strictly smaller than 1/1000');
  await expect(app.byTestId(id('verdict'))).toContainText('not the smallest positive');
  await expect(app.byTestId(id('rounds'))).toBeVisible();
  await expect(app.byTestId(id('why'))).toContainText('Proposition 1.6.0.4');
  await app.screenshot('s1_6-p1-defeat-candidate');
  await app.expectClean();
});

test('edge: unreduced input is reduced; 0 and negatives are rejected; recovery', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('n'), '2');
  await app.fill(id('d'), '4');
  await expect(app.byTestId(id('reduced'))).toContainText('1/2');
  await expect.poll(() => app.text(id('half'))).toBe('1/4');
  await app.fill(id('n'), '0');
  await expect(app.byTestId(id('error'))).toContainText('not a positive');
  await app.fill(id('n'), '-3');
  await expect(app.byTestId(id('error'))).toContainText('positive');
  await app.fill(id('n'), '3');
  await app.fill(id('d'), '0');
  await expect(app.byTestId(id('error'))).toContainText(/denominator/i);
  await app.fill(id('d'), '7');
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect.poll(() => app.text(id('half'))).toBe('3/14');
});

test('pane 2: q = 3/4 and r/s = 5/6 solve to sqrt 2 = 10/9 with a contradiction', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('qa'), '3');
  await app.fill(id('qb'), '4');
  await app.fill(id('r'), '5');
  await app.fill(id('s'), '6');
  await expect.poll(() => app.text(id('solved'))).toBe('10/9');
  await expect(app.byTestId(id('q-verdict'))).toContainText('Theorem 1.6.0.3');
  await expect(app.byTestId(id('q-near'))).toContainText('-62');
  await expect(app.byTestId(id('q-why'))).toContainText('Proposition 1.6.0.2');
  await app.byTestId(id('q-preset-0-5-1-2')).click();
  await expect(app.byTestId(id('q-error'))).toContainText(/q = a\/b must be non-zero/);
  await app.fill(id('qa'), '0');
  await expect(app.byTestId(id('q-error'))).toContainText('non-zero');
  await app.screenshot('s1_6-p1-defeat-pretend');
});

test('junk input shows messages and never crashes; then recovery', async ({ app }) => {
  await app.open(LABS);
  for (const junk of ['abc', '', '1e3', '-', '99999999999', '1'.repeat(30), '٣']) {
    await app.fill(id('n'), junk);
    await expect(app.byTestId(id('error'))).toBeVisible();
    await app.fill(id('qa'), junk);
    await expect(app.byTestId(id('q-error'))).toBeVisible();
    await app.expectClean();
  }
  await app.fill(id('n'), '1');
  await app.fill(id('d'), '1000');
  await app.fill(id('qa'), '2');
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect(app.byTestId(id('q-error'))).toHaveCount(0);
  await expect.poll(() => app.text(id('half'))).toBe('1/2000');
  await app.fill(id('qa'), '-2');
  await app.fill(id('qb'), '-7');
  await app.fill(id('r'), '0');
  await expect.poll(() => app.text(id('solved'))).toBe('0');
});

test('lab is also embedded in the lesson', async ({ app }) => {
  await app.open('#/s/1.6');
  await expect(app.page.locator(`[data-lab="${P}"]`)).toHaveCount(1);
});

test('practice G4 and G5 are present and give feedback', async ({ app }) => {
  await app.open('#/s/1.6/practice');
  const c = app.byTestId('practice-two-composites');
  await expect(c).toBeVisible();
  await c.getByTestId('practice-input').fill('1 + 1');
  await c.getByTestId('practice-check').click();
  await expect(c.getByTestId('practice-feedback')).not.toBeEmpty();
  const g = app.byTestId('practice-irrational-counterexample');
  await expect(g).toBeVisible();
  await expect(g).toContainText('irrational');
});
