// §1.6 lab "√2 near-miss and descent", plus a smoke check of one puzzle and one practice question.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/1.6/labs';
const P = 'sqrt2-near-miss';
const id = (s) => `${P}-${s}`;

test('sqrt2 lab: 7/5 gives a^2 - 2b^2 = -1 with odd parities and the walk-through', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a'), '7');
  await app.fill(id('b'), '5');
  await expect.poll(() => app.text(id('value'))).toBe('-1');
  await expect(app.byTestId(id('parity'))).toContainText('odd');
  await expect(app.byTestId(id('why'))).toBeVisible();
  await expect(app.byTestId(id('walk'))).toBeVisible();
  await app.byTestId(id('preset-41-29')).click();
  await expect.poll(() => app.text(id('value'))).toBe('-1');
  await app.byTestId(id('preset-17-12')).click();
  await expect.poll(() => app.text(id('value'))).toBe('1');
  await app.screenshot('s1_6-sqrt2-17-12');
  await app.expectClean();
});

test('sqrt2 lab: 14/10 is reduced to 7/5 and the halving chain is shown', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a'), '14');
  await app.fill(id('b'), '10');
  await expect(app.byTestId(id('reduced'))).toContainText('7/5');
  await expect(app.byTestId(id('chain'))).toContainText('(14, 10) → (7, 5)');
  await expect.poll(() => app.text(id('value'))).toBe('-1');
});

test('sqrt2 lab: b = 0, huge and junk input give messages, then recovery', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a'), '5');
  await app.fill(id('b'), '0');
  await expect(app.byTestId(id('error'))).toContainText(/denominator/i);
  await app.fill(id('a'), '99999999999');
  await app.fill(id('b'), '1');
  await expect(app.byTestId(id('error'))).toContainText(/too large/i);
  await app.fill(id('a'), '1234567890123456789012345');
  await expect(app.byTestId(id('error'))).toContainText(/too large.*10\^9/i);
  await expect(app.byTestId(id('error'))).not.toContainText(/digits only/i);
  for (const junk of ['abc', '', '1e3', '-', '1'.repeat(23)]) {
    await app.fill(id('a'), junk);
    await expect(app.byTestId(id('error'))).toBeVisible();
    await app.fill(id('m'), junk);
    await expect(app.byTestId(id('m-error'))).toBeVisible();
    await app.expectClean();
  }
  await app.screenshot('s1_6-sqrt2-error');
  await app.fill(id('a'), '3');
  await app.fill(id('b'), '2');
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect.poll(() => app.text(id('value'))).toBe('1');
  await app.fill(id('m'), '12');
  await expect(app.byTestId(id('m-error'))).toHaveCount(0);
});

test('sqrt2 lab: m = 49 is rational with witness 7, m = 12 irrational with 2·sqrt 3', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('m'), '49');
  await expect(app.byTestId(id('m-verdict'))).toContainText('rational');
  await expect(app.byTestId(id('m-verdict'))).not.toContainText('irrational');
  await expect.poll(() => app.text(id('m-witness'))).toBe('7');
  await app.fill(id('m'), '12');
  await expect(app.byTestId(id('m-verdict'))).toContainText('irrational');
  await expect(app.byTestId(id('m-witness'))).toContainText('2² · 3');
  await expect(app.byTestId(id('m-why'))).toBeVisible();
  await app.fill(id('m'), '-4');
  await expect(app.byTestId(id('m-error'))).toBeVisible();
  await app.screenshot('s1_6-sqrt2-roots');
});

test('sqrt2 lab: also embedded in the lesson', async ({ app }) => {
  await app.open('#/s/1.6');
  await expect(app.page.locator(`[data-lab="${P}"]`)).toHaveCount(1);
});

test('§1.6 puzzle smoke: an empty proof is not accepted', async ({ app }) => {
  await app.open('#/s/1.6/puzzles');
  const z = app.byTestId('puzzle-sqrt2-irrational');
  await expect(z).toBeVisible();
  await z.getByTestId('puzzle-check').click();
  await expect(z.getByTestId('puzzle-result')).toContainText(/Not yet/);
});

test('§1.6 practice smoke: a wrong answer gets feedback', async ({ app }) => {
  await app.open('#/s/1.6/practice');
  const q = app.byTestId('practice-lowest-terms');
  await expect(q).toBeVisible();
  await q.getByTestId('practice-input').fill('123456');
  await q.getByTestId('practice-check').click();
  await expect(q.getByTestId('practice-feedback')).not.toBeEmpty();
  await q.getByTestId('practice-new').click();
  await expect(q).toBeVisible();
});
