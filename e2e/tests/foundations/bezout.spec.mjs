// §1.3 Bézout certificate lab: d = gcd(m, n) = s*m + t*n, common divisors with the
// greatest ringed, five more (s, t) pairs, and a "can 1 be reached" check.
import { test as liveTest, expect } from '../../lib/fixtures.mjs';

// The bezout lab is switched off (READY = false) until the Labs tab no longer has two
// `aside.why` panels that break division-explorer.spec / review-s1_3.spec (strict mode).
// Set LIVE = true together with READY = true.
const LIVE = false;
const test = LIVE ? liveTest : liveTest.skip;

const ROUTE = '#/s/1.3/labs';

test('bezout: m = 84, n = 36 gives d = 12 and a valid certificate', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('bezout-m', '84');
  await app.fill('bezout-n', '36');
  await expect.poll(() => app.text('bezout-d')).toBe('12');
  const s = Number(await app.text('bezout-s'));
  const t = Number(await app.text('bezout-t'));
  expect(s * 84 + t * 36).toBe(12);
  await expect(app.byTestId('bezout-identity')).toContainText('12 =');
  await expect(app.byTestId('bezout-check')).toContainText('✓');
  await expect(app.byTestId('bezout-divisors')).toContainText('1');
  await expect(app.byTestId('bezout-max')).toHaveText('12');
  await expect(app.byTestId('bezout-divisor')).toHaveCount(5);
  await expect(app.byTestId('bezout-pair')).toHaveCount(5);
  await expect(app.byTestId('bezout-family')).not.toContainText('✗');
  await expect(app.byTestId('bezout-error')).toHaveCount(0);
  await expect(app.byTestId('lab-bezout').locator('aside.why')).toBeVisible();
  await app.screenshot('bezout-84-36');
});

test('bezout: negative inputs and coprime pair', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('bezout-m', '-84');
  await app.fill('bezout-n', '36');
  await expect.poll(() => app.text('bezout-d')).toBe('12');
  expect(Number(await app.text('bezout-s')) * -84 + Number(await app.text('bezout-t')) * 36).toBe(12);
  await app.fill('bezout-m', '17');
  await app.fill('bezout-n', '5');
  await expect.poll(() => app.text('bezout-d')).toBe('1');
  await expect(app.byTestId('bezout-max')).toHaveText('1');
});

test('bezout: zero and junk give a sentence, no console error', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('bezout-m', '0');
  await app.fill('bezout-n', '36');
  await expect(app.byTestId('bezout-error')).toContainText('not defined');
  await app.expectClean();
  for (const junk of ['abc', '', '99999999999999999999999']) {
    await app.fill('bezout-m', junk);
    await expect(app.byTestId('bezout-error')).toBeVisible();
    await app.expectClean();
  }
  await app.fill('bezout-m', '84');
  await expect.poll(() => app.text('bezout-d')).toBe('12');
});

test('bezout: large inputs still give d, s, t but no divisor list', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('bezout-m', '-9223372036854775808');
  await app.fill('bezout-n', '6');
  await expect.poll(() => app.text('bezout-d')).toBe('2');
  await expect(app.byTestId('bezout-divisors-note')).toBeVisible();
  await expect(app.byTestId('bezout-divisors')).toHaveCount(0);
  await app.expectClean();
});

test('bezout: can 1 be reached (Exercise 1.3.1.2 mode)', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('bezout-p', '8');
  await app.fill('bezout-q', '15');
  await expect(app.byTestId('bezout-one')).toContainText('Yes');
  await app.fill('bezout-q', '12');
  await expect(app.byTestId('bezout-one')).toContainText('No');
  await app.fill('bezout-q', '0');
  await expect(app.byTestId('bezout-one')).toContainText('not defined');
  await app.expectClean();
});

test('bezout: Tab order is m, n, p, q', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId('bezout-m').focus();
  for (const id of ['bezout-n', 'bezout-p', 'bezout-q']) {
    await app.page.keyboard.press('Tab');
    await expect(app.byTestId(id)).toBeFocused();
  }
});

test('bezout: large coprime pairs give a clean page with no failed row', async ({ app }) => {
  await app.open(ROUTE);
  const MIN = '-9223372036854775808', MAX = '9223372036854775807', MAXM1 = '9223372036854775806';
  for (const [m, n] of [[MIN, MAX], [MAX, MAXM1]]) {
    await app.fill('bezout-m', m);
    await app.fill('bezout-n', n);
    await expect.poll(() => app.text('bezout-d')).toBe('1');
    expect(await app.text('bezout-family')).not.toContain('✗');
    await app.expectClean();
  }
});
