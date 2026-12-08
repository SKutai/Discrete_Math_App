// §1.2 lab "Absolute value and triangle inequality": |x + y| <= |x| + |y|, with equality
// exactly when x and y do not have opposite signs (Notes §1.2.1, Theorem 1.2.1.3).
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.2/labs';
const num = (v) => new RegExp(`(^|[^\\d/])${v}(?![\\d/])`);

test('abs-triangle: x = 2, y = -3 is strictly less, case 3, with why', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId('lab-abs-triangle')).toBeVisible();
  await app.fill('abs-triangle-x', '2');
  await app.fill('abs-triangle-y', '-3');
  await expect.poll(() => app.text('abs-triangle-lhs')).toMatch(num('1'));
  await expect.poll(() => app.text('abs-triangle-rhs')).toMatch(num('5'));
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('strictly less');
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('2·min(|x|, |y|)');
  await expect.poll(() => app.text('abs-triangle-gap')).toMatch(num('4'));
  await expect(app.byTestId('abs-triangle-case')).toContainText('Case 3 of Proposition 1.2.1.1 (x ≥ 0 > y)');
  await expect(app.byTestId('abs-triangle-product')).toContainText('|xy| = 6');
  await expect(app.byTestId('abs-triangle-line')).toBeVisible();
  await expect(app.byTestId('abs-triangle-bars')).toBeVisible();
  await expect(app.byTestId('abs-triangle-lemma')).toContainText('x');
  await expect(app.byTestId('abs-triangle-error')).toHaveCount(0);
  const why = app.byTestId('lab-abs-triangle').locator('aside.why');
  await expect(why).toBeVisible();
  await expect(why).toContainText('opposite signs');
  await app.expectNoRawDollar();
  await app.screenshot('abs-triangle-2-minus3');
});

test('abs-triangle: x = 0, y = -4 gives equality (0 counts as non-negative)', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('abs-triangle-x', '0');
  await app.fill('abs-triangle-y', '-4');
  await expect.poll(() => app.text('abs-triangle-lhs')).toMatch(num('4'));
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('equal, because x and y do not have opposite signs');
  await expect(app.byTestId('abs-triangle-verdict')).not.toContainText('strictly less');
  await expect.poll(() => app.text('abs-triangle-gap')).toMatch(num('0'));
  await expect(app.byTestId('abs-triangle-case')).toContainText('Case 3 of Proposition 1.2.1.1 (x ≥ 0 > y)');
  await app.screenshot('abs-triangle-0-minus4');
});

test('abs-triangle: fractions and decimals are exact; swapped case 3', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('abs-triangle-x', '-7/4');
  await app.fill('abs-triangle-y', '0.5');
  await expect.poll(() => app.text('abs-triangle-lhs')).toMatch(/5\/4/);
  await expect.poll(() => app.text('abs-triangle-rhs')).toMatch(/9\/4/);
  await expect.poll(() => app.text('abs-triangle-gap')).toMatch(/1(?!\/)/);
  await expect(app.byTestId('abs-triangle-case')).toContainText('swapped');
  await app.fill('abs-triangle-x', '-1');
  await app.fill('abs-triangle-y', '-1/2');
  await expect(app.byTestId('abs-triangle-case')).toContainText('Case 2');
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('equal');
  await app.expectClean();
});

test('abs-triangle: x = "1/0" and junk show a sentence, no crash', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('abs-triangle-x', '1/0');
  await expect(app.byTestId('abs-triangle-error')).toBeVisible();
  await expect(app.byTestId('abs-triangle-error')).toContainText('denominator');
  await expect(app.byTestId('abs-triangle-error')).toHaveAttribute('role', 'alert');
  await app.screenshot('abs-triangle-error');
  await app.expectClean();
  for (const junk of ['abc', '', '-', '99999999999999999999999999999999999999', '1e5']) {
    await app.fill('abs-triangle-x', junk);
    await expect(app.byTestId('abs-triangle-error')).toBeVisible();
    await app.fill('abs-triangle-x', '1');
    await app.fill('abs-triangle-y', junk);
    await expect(app.byTestId('abs-triangle-error')).toBeVisible();
    await app.fill('abs-triangle-y', '1');
    await app.expectClean();
  }
  // very large but valid values do not panic
  const big = '9'.repeat(30);
  await app.fill('abs-triangle-x', big);
  await app.fill('abs-triangle-y', `-${big}`);
  await expect(app.byTestId('lab-abs-triangle')).toBeVisible();
  await app.expectClean();
  await app.fill('abs-triangle-x', '2');
  await app.fill('abs-triangle-y', '3');
  await expect(app.byTestId('abs-triangle-error')).toHaveCount(0);
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('equal');
});

test('abs-triangle: keyboard Tab goes from x to y', async ({ app }) => {
  await app.open(ROUTE);
  await app.page.getByTestId('abs-triangle-x').focus();
  await app.page.keyboard.press('Tab');
  await expect(app.page.getByTestId('abs-triangle-y')).toBeFocused();
});
