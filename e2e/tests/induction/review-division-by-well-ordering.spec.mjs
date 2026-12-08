// Independent review of the division-by-well-ordering lab: strange input, extremes, keyboard only.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.1.1/labs';
const P = 'division-by-well-ordering-';

const BAD_M = [
  '', ' ', 'abc', '-', '+', '1.5', '1e3', '0x10', '7 7', '--5', '5-', '<script>alert(1)</script>',
  '1234567890123456789012345', '-1234567890123456789012345', '99999999999999999999',
];

test('review: strange dividends give a visible message and no stale results', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}n`, '5');
  for (const junk of BAD_M) {
    await app.fill(`${P}m`, junk);
    const err = app.byTestId(`${P}error`);
    await expect(err, JSON.stringify(junk)).toBeVisible();
    await expect(err).toContainText(/whole number|too large/);
    await expect(app.byTestId(`${P}q`)).toHaveCount(0);
    await expect(app.byTestId(`${P}chips`)).toHaveCount(0);
    await expect(app.byTestId(`${P}why`)).toBeVisible();
  }
  await app.screenshot('review-division-bad-m');
  await app.expectClean();
});

test('review: strange divisors give a message; recovery works', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}m`, '23');
  for (const [junk, re] of [
    ['', /whole number/], ['abc', /whole number/], ['-', /whole number/], ['0', /n > 0/],
    ['-1', /n > 0/], ['-5', /n > 0/], ['-9223372036854775808', /n > 0/],
    ['1234567890123456789012345', /whole number|too large/], ['2.5', /whole number/],
  ]) {
    await app.fill(`${P}n`, junk);
    await expect(app.byTestId(`${P}error`), JSON.stringify(junk)).toBeVisible();
    await expect(app.byTestId(`${P}error`)).toContainText(re);
    await expect(app.byTestId(`${P}r`)).toHaveCount(0);
  }
  await app.screenshot('review-division-bad-n');
  await app.fill(`${P}n`, '5');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}q`)).toBe('4');
  await expect.poll(() => app.text(`${P}r`)).toBe('3');
  await app.expectClean();
});

test('review: extreme valid values stay exact or give a "too large" message, never a wrong number', async ({ app }) => {
  await app.open(ROUTE);
  const cases = [
    ['9223372036854775807', '1'], ['9223372036854775807', '9223372036854775807'],
    ['-9223372036854775808', '1'], ['-9223372036854775808', '9223372036854775807'],
    ['-9223372036854775808', '3'], ['9223372036854775807', '2'], ['0', '9223372036854775807'],
    ['-1', '1'], ['0', '1'], ['-1', '2'],
  ];
  for (const [m, n] of cases) {
    await app.fill(`${P}m`, m);
    await app.fill(`${P}n`, n);
    const hasErr = await app.byTestId(`${P}error`).count();
    if (hasErr) {
      await expect(app.byTestId(`${P}error`)).toContainText(/too large|whole number/);
      continue;
    }
    const q = BigInt((await app.text(`${P}q`)).replace(/\s/g, ''));
    const r = BigInt((await app.text(`${P}r`)).replace(/\s/g, ''));
    const M = BigInt(m), N = BigInt(n);
    expect(N * q + r, `${m} ${n}`).toBe(M);
    expect(r >= 0n && r < N, `${m} ${n}`).toBe(true);
    const wx = BigInt((await app.text(`${P}witness-x`)).replace(/\s/g, ''));
    const wv = BigInt((await app.text(`${P}witness-value`)).replace(/\s/g, ''));
    expect(wx).toBe(M < 0n ? M : -M);
    expect(wv).toBe(M - N * wx);
    expect(wv >= 0n).toBe(true);
  }
  await app.screenshot('review-division-extreme');
  await app.expectClean();
});

test('review: keyboard only (arrow keys, bounds) and recovery from junk', async ({ app }) => {
  await app.open(ROUTE);
  const m = app.byTestId(`${P}m`);
  const n = app.byTestId(`${P}n`);
  await m.focus();
  await app.page.keyboard.press('ControlOrMeta+A');
  await app.page.keyboard.type('abc');
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  // arrows from junk start from 0
  await app.page.keyboard.press('ArrowUp');
  await expect(m).toHaveValue('1');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await expect(m).toHaveValue('-1');
  await app.page.keyboard.press('Tab');
  await expect(n).toBeFocused();
  await app.page.keyboard.press('ControlOrMeta+A');
  await app.page.keyboard.type('1');
  // n can never be pushed below 1 with the keys
  for (let i = 0; i < 4; i++) await app.page.keyboard.press('ArrowDown');
  await expect(n).toHaveValue('1');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}q`)).toBe('-1');
  await expect.poll(() => app.text(`${P}r`)).toBe('0');
  // bound: ArrowUp at i64::MAX must not wrap or crash
  await n.focus();
  await app.page.keyboard.press('ControlOrMeta+A');
  await app.page.keyboard.type('9223372036854775807');
  await app.page.keyboard.press('ArrowUp');
  await expect(n).toHaveValue('9223372036854775807');
  await m.focus();
  await app.page.keyboard.press('ControlOrMeta+A');
  await app.page.keyboard.type('-9223372036854775808');
  await app.page.keyboard.press('ArrowDown');
  await expect(m).toHaveValue('-9223372036854775808');
  await app.screenshot('review-division-keyboard');
  await app.expectClean();
});
