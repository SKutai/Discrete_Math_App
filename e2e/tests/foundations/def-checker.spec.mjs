// §1.1 Definition checker lab: pick a definition of Notes §1.1, enter integers, read the
// certificate (witness, bracket, difference or divisor list) and the "why".
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.1/labs';
const pick = (app, key) => app.byTestId(`def-checker-radio-${key}`).check();

test('def checker: divides with b = 0 is not defined, b = -3, a = 12 gives witness -4', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId('lab-def-checker')).toBeVisible();
  await pick(app, 'divides');
  await expect(app.byTestId('def-checker-cite')).toContainText('Definition 1.1.0.5 (p. 7)');
  await app.fill('def-checker-input-a', '0');
  await app.fill('def-checker-input-b', '5');
  await expect(app.byTestId('def-checker-verdict')).toContainText('not defined');
  await expect(app.byTestId('def-checker-error')).toHaveCount(0);

  await app.fill('def-checker-input-a', '-3');
  await app.fill('def-checker-input-b', '12');
  await expect(app.byTestId('def-checker-verdict')).toContainText('is true');
  await expect.poll(() => app.text('def-checker-certificate')).toContain('12 = (-3)·(-4)');
  await expect.poll(() => app.text('def-checker-certificate')).toContain('n = -4');
  await expect(app.byTestId('lab-def-checker').locator('aside.why')).toBeVisible();

  await app.fill('def-checker-input-a', '4');
  await app.fill('def-checker-input-b', '10');
  await expect(app.byTestId('def-checker-verdict')).toContainText('is false');
  await expect.poll(() => app.text('def-checker-certificate')).toContain('4·2 = 8 < 10 < 12 = 4·3');
  await app.expectClean();
});

test('def checker: prime with 1 is neither; 13 prime; 91 composite', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'prime');
  await app.fill('def-checker-input-a', '1');
  await expect(app.byTestId('def-checker-verdict')).toContainText('neither');
  await expect(app.byTestId('def-checker-certificate')).toContainText('needs p > 1');
  await app.screenshot('def-checker-1-neither');

  await app.fill('def-checker-input-a', '13');
  await expect(app.byTestId('def-checker-verdict')).toContainText('13 is prime');
  await expect(app.byTestId('def-checker-divisors')).toContainText('1');
  await expect(app.byTestId('def-checker-divisors').locator('span[data-ring]')).toHaveCount(2);

  await app.fill('def-checker-input-a', '91');
  await expect.poll(() => app.text('def-checker-certificate')).toContain('91 = 7·13');
  await pick(app, 'composite');
  await expect(app.byTestId('def-checker-verdict')).toContainText('91 is composite');
  await app.fill('def-checker-input-a', '-7');
  await expect(app.byTestId('def-checker-verdict')).toContainText('neither');
  await app.expectClean();
});

test('def checker: order, parity, gcd with ringed maximum, absolute value', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'ge');
  await app.fill('def-checker-input-a', '4');
  await app.fill('def-checker-input-b', '7');
  await expect(app.byTestId('def-checker-verdict')).toContainText('is false');
  await expect.poll(() => app.text('def-checker-certificate')).toContain('4 - 7 = -3 ∉ ℕ');
  await pick(app, 'gt');
  await app.fill('def-checker-input-b', '4');
  await expect(app.byTestId('def-checker-verdict')).toContainText('is false');
  await expect(app.byTestId('def-checker-certificate')).toContainText('difference is 0');

  await pick(app, 'odd');
  await expect(app.byTestId('def-checker-input-b')).toBeHidden();
  await app.fill('def-checker-input-a', '-7');
  await expect.poll(() => app.text('def-checker-certificate')).toContain('-7 = 2·(-4) + 1');
  await pick(app, 'even');
  await app.fill('def-checker-input-a', '0');
  await expect(app.byTestId('def-checker-verdict')).toContainText('0 is even');

  await pick(app, 'gcd');
  await expect(app.byTestId('def-checker-input-b')).toBeVisible();
  await app.fill('def-checker-input-a', '84');
  await app.fill('def-checker-input-b', '36');
  await expect(app.byTestId('def-checker-verdict')).toHaveText('gcd(84, 36) = 12');
  const ringed = app.byTestId('def-checker-divisors').locator('span[data-ring="true"]');
  await expect(ringed).toHaveCount(1);
  await expect(ringed).toHaveText('12');
  await app.screenshot('def-checker-gcd-84-36');

  await app.fill('def-checker-input-a', '0');
  await expect(app.byTestId('def-checker-error')).toContainText('positive');

  await pick(app, 'abs');
  await app.fill('def-checker-input-a', '-5');
  await expect(app.byTestId('def-checker-verdict')).toHaveText('|−5| = 5');
  await app.expectClean();
});

test('def checker: junk and extreme input give a sentence, never a crash', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'prime');
  for (const junk of ['abc', '', '1e3', '99999999999999999999999', '1000000000001']) {
    await app.fill('def-checker-input-a', junk);
    await expect(app.byTestId('def-checker-error')).toBeVisible();
    await expect(app.byTestId('def-checker-error')).toHaveAttribute('role', 'alert');
    await app.expectClean();
  }
  await app.fill('def-checker-input-a', '-9223372036854775808');
  await expect(app.byTestId('def-checker-verdict')).toContainText('neither');
  await pick(app, 'divides');
  await app.fill('def-checker-input-a', 'x');
  await expect(app.byTestId('def-checker-error')).toContainText('not a whole number');
  await app.fill('def-checker-input-a', '3');
  await app.fill('def-checker-input-b', '');
  await expect(app.byTestId('def-checker-error')).toBeVisible();
  await app.fill('def-checker-input-b', '9');
  await expect(app.byTestId('def-checker-error')).toHaveCount(0);
  await expect(app.byTestId('section-title')).toBeVisible();
  await app.expectClean();
});

test('def checker: radios move with arrow keys; Tab goes from the radio group to the fields', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'divides');
  await app.byTestId('def-checker-radio-divides').focus();
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId('def-checker-radio-prime')).toBeFocused();
  await expect(app.byTestId('def-checker-radio-prime')).toBeChecked();
  await expect(app.byTestId('def-checker-cite')).toContainText('Definition 1.1.0.6');
  await app.page.keyboard.press('ArrowLeft');
  await expect(app.byTestId('def-checker-radio-divides')).toBeChecked();
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId('def-checker-input-a')).toBeFocused();
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId('def-checker-input-b')).toBeFocused();
});
