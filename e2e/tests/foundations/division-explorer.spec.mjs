// §1.3 Division explorer lab: for integers m and n with n > 0 there are unique q, r
// with m = n*q + r and 0 <= r < n. The lab also shows the extension to n < 0
// (0 <= r < |n|) behind a "Beyond the notes (ext)" badge.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.3/labs';
const num = (v) => new RegExp(`(^|[^\\d])${v}(?!\\d)`);

test('division explorer: m = -7, n = 3 gives q = -3, r = 2, with why panel', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '-7');
  await app.fill('div-b', '3');
  await expect.poll(() => app.text('div-q')).toMatch(num('-3'));
  await expect.poll(() => app.text('div-r')).toMatch(num('2'));
  await expect(app.byTestId('div-identity')).not.toBeEmpty();
  await expect(app.byTestId('number-line')).toBeVisible();
  await expect(app.byTestId('div-error')).toHaveCount(0);
  await expect(app.byTestId('div-ext-badge')).toHaveCount(0);
  await expect(app.byTestId('division-explorer-cond')).toBeVisible();
  const why = app.byTestId('lab-division-explorer').locator('aside.why');
  await expect(why).toBeVisible();
  await expect(why).toContainText('n·q');
  await app.screenshot('division-explorer-neg7-by-3');
});

test('division explorer: n = -3, m = 7 shows the ext badge and q, r', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '7');
  await app.fill('div-b', '-3');
  await expect(app.byTestId('div-ext-badge')).toBeVisible();
  await expect(app.byTestId('div-ext-badge')).toContainText('Beyond the notes (ext)');
  await expect.poll(() => app.text('div-q')).toMatch(num('-2'));
  await expect.poll(() => app.text('div-r')).toMatch(num('1'));
  await expect(app.byTestId('number-line')).toBeVisible();
  await app.screenshot('division-explorer-n-negative');
  // back to a positive divisor: the badge disappears
  await app.fill('div-b', '3');
  await expect(app.byTestId('div-ext-badge')).toHaveCount(0);
});

test('division explorer: n = 0 says the notes require n > 0', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '7');
  await app.fill('div-b', '0');
  await expect(app.byTestId('div-error')).toBeVisible();
  await expect(app.byTestId('div-error')).toContainText('requires n > 0');
  await expect(app.byTestId('div-error')).toHaveAttribute('role', 'alert');
  await app.screenshot('division-explorer-n-zero');
  await app.expectClean();
  // recover: a valid divisor makes the error go away again
  await app.fill('div-b', '2');
  await expect.poll(() => app.text('div-q')).toMatch(num('3'));
});

test('division explorer: a 23-digit input shows the error sentence', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '12345678901234567890123');
  await app.fill('div-b', '3');
  await expect(app.byTestId('div-error')).toBeVisible();
  await app.expectClean();
  await app.fill('div-a', '5');
  await expect(app.byTestId('div-error')).toHaveCount(0);
});

test('division explorer: junk input does not crash the app', async ({ app }) => {
  await app.open(ROUTE);
  for (const junk of ['abc', '', '99999999999999999999999']) {
    await app.fill('div-a', junk);
    await app.fill('div-b', '3');
    await expect(app.byTestId('div-error')).toBeVisible();
    await app.expectClean();
    await app.fill('div-a', '5');
    await app.fill('div-b', junk);
    await expect(app.byTestId('div-error')).toBeVisible();
    await app.expectClean();
  }
  await expect(app.byTestId('section-title')).toBeVisible();
  await app.screenshot('division-explorer-junk');
});

test('division explorer: try your own (q, r) names the failing condition', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '-7');
  await app.fill('div-b', '3');
  const check = app.byTestId('division-explorer-check');

  // (-2, -1): identity holds, 0 <= r fails
  await app.fill('div-try-q', '-2');
  await app.fill('div-try-r', '-1');
  await check.click();
  await expect(app.byTestId('div-try-result')).toBeVisible();
  await expect(app.byTestId('div-try-identity')).toContainText('holds');
  await expect(app.byTestId('div-try-nonneg')).toContainText('fails');
  await expect(app.byTestId('div-try-below')).toContainText('holds');

  // (-4, 5): identity holds, r < n fails
  await app.fill('div-try-q', '-4');
  await app.fill('div-try-r', '5');
  await check.click();
  await expect(app.byTestId('div-try-identity')).toContainText('holds');
  await expect(app.byTestId('div-try-nonneg')).toContainText('holds');
  await expect(app.byTestId('div-try-below')).toContainText('fails');

  // (-3, 3): identity fails
  await app.fill('div-try-q', '-3');
  await app.fill('div-try-r', '3');
  await check.click();
  await expect(app.byTestId('div-try-identity')).toContainText('fails');

  // the right pair, submitted with Enter
  await app.fill('div-try-q', '-3');
  await app.fill('div-try-r', '2');
  await app.byTestId('div-try-r').press('Enter');
  await expect(app.byTestId('div-try-result')).toContainText('valid pair');

  // junk gives a sentence
  await app.fill('div-try-q', 'x');
  await check.click();
  await expect(app.byTestId('div-try-result')).toContainText('whole numbers');
  await app.fill('div-try-q', '-3');
  await app.fill('div-try-r', '2');
  await check.click();
  await app.screenshot('division-explorer-try');
  await app.expectClean();
});

test('division explorer: Tab order is m, n, q′, r′, Check', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId('div-a').focus();
  for (const id of ['div-b', 'div-try-q', 'div-try-r', 'division-explorer-check']) {
    await app.page.keyboard.press('Tab');
    await expect(app.byTestId(id)).toBeFocused();
  }
});

test('division explorer: huge m gets distinct symbolic tick labels, exact numbers in Why', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '9223372036854775807');
  await app.fill('div-b', '2');
  await expect.poll(() => app.text('div-q')).toMatch(num('4611686018427387903'));
  const labels = await app.page.evaluate(() => [...document.querySelectorAll('[data-testid="number-line"] text.tick-label')]
    .map((t) => t.textContent));
  expect(labels.length).toBeGreaterThan(1);
  expect(new Set(labels).size).toBe(labels.length);
  const why = app.byTestId('lab-division-explorer').locator('aside.why');
  await expect(why).toContainText('9223372036854775807');
  await app.expectClean();
});
