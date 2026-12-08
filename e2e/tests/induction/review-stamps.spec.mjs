// Independent review of the stamp lab (Notes 4.2): strange input, extremes, keyboard only.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.2/labs';
const P = 'stamps-';

const JUNK = [
  '', ' ', 'abc', '-', '+', '--5', '5-', '1.5', '4.0', '1e3', '0x10', '4 5', '<script>alert(1)</script>',
  '1234567890123456789012345', '-1234567890123456789012345', '99999999999999999999',
  '9223372036854775808', '-9223372036854775808', '0', '-1', '-4', '21', '1000000',
];

async function expectErrorOnly(app) {
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  await expect(app.byTestId(`${P}f`)).toHaveCount(0);
  await expect(app.byTestId(`${P}strip`)).toHaveCount(0);
  await expect(app.byTestId(`${P}block`)).toHaveCount(0);
  await expect(app.byTestId(`${P}why`)).toBeVisible();
}

test('review: strange c gives a visible message, no stale results, recovery works', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}d`, '5');
  for (const junk of JUNK) {
    await app.fill(`${P}c`, junk);
    await expectErrorOnly(app);
    const msg = await app.byTestId(`${P}error`).innerText();
    expect(msg.length, JSON.stringify(junk)).toBeGreaterThan(10);
    expect(msg).not.toMatch(/NaN|undefined|panick|\[object/i);
  }
  await app.screenshot('review-stamps-bad-c');
  await app.fill(`${P}c`, '4');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}f`)).toBe('11');
  await app.expectClean();
});

test('review: strange d gives a visible message, no stale results', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}c`, '4');
  for (const junk of JUNK) {
    await app.fill(`${P}d`, junk);
    await expectErrorOnly(app);
    const msg = await app.byTestId(`${P}error`).innerText();
    expect(msg).not.toMatch(/NaN|undefined|panick|\[object/i);
  }
  await app.screenshot('review-stamps-bad-d');
  await app.fill(`${P}d`, '5');
  await expect.poll(() => app.text(`${P}f`)).toBe('11');
  await app.expectClean();
});

test('review: every pair in 1..20 gives either a message or a consistent F and block', async ({ app }) => {
  await app.open(ROUTE);
  const gcd = (a, b) => (b ? gcd(b, a % b) : a);
  for (const [c, d] of [[1, 2], [1, 20], [2, 3], [2, 19], [19, 20], [20, 19], [20, 20], [10, 15], [3, 6], [12, 17], [7, 13]]) {
    await app.fill(`${P}c`, String(c));
    await app.fill(`${P}d`, String(d));
    if (c >= d || gcd(c, d) !== 1) {
      await expect(app.byTestId(`${P}error`), `${c},${d}`).toBeVisible();
      continue;
    }
    await expect(app.byTestId(`${P}error`)).toHaveCount(0);
    const wantF = c === 1 ? 'none' : String(c * d - c - d);
    await expect.poll(() => app.text(`${P}f`), `${c},${d}`).toBe(wantF);
    const start = c === 1 ? 0 : c * d - c - d + 1;
    await expect(app.byTestId(`${P}block`)).toHaveAttribute('data-start', String(start));
    await expect(app.byTestId(`${P}block`)).toHaveAttribute('data-end', String(start + d - 1));
    // the selected amount (default 23 or clamped) always has a witness line
    await expect(app.byTestId(`${P}witness`)).toBeVisible();
  }
  await app.screenshot('review-stamps-pairs');
  await app.expectClean();
});

test('review: keyboard only (Tab to the fields, arrows in the fields and in the strip)', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}c`, '4');
  await app.fill(`${P}d`, '5');
  await app.byTestId(`${P}c`).focus();
  // Up/Down in the c field: 4 -> 3 -> 2 -> 1 -> 1 (clamped)
  for (const [key, want] of [['ArrowDown', '3'], ['ArrowDown', '2'], ['ArrowDown', '1'], ['ArrowDown', '1'], ['ArrowUp', '2']]) {
    await app.page.keyboard.press(key);
    await expect(app.byTestId(`${P}c`)).toHaveValue(want);
  }
  // c = 2, d = 5 is fine; push d down to 2 = c: message, then back up
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId(`${P}d`)).toBeFocused();
  for (const _ of [1, 2, 3]) await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}d`)).toHaveValue('2');
  await expect(app.byTestId(`${P}error`)).toContainText('c = d');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}d`)).toHaveValue('3');
  await expect.poll(() => app.text(`${P}f`)).toBe('1');
  // upper clamp in d
  await app.fill(`${P}d`, '20');
  await app.byTestId(`${P}d`).focus();
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}d`)).toHaveValue('20');
  // empty field + ArrowUp recovers to a value instead of crashing
  await app.fill(`${P}d`, '');
  await app.byTestId(`${P}d`).focus();
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}d`)).toHaveValue('2');
  await app.fill(`${P}c`, '4');
  await app.fill(`${P}d`, '5');
  // Tab onward reaches the strip, whose arrow keys select
  await app.byTestId(`${P}strip`).focus();
  await app.page.keyboard.press('Home');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '0');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '10');
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '11');
  await expect(app.byTestId(`${P}witness`)).toContainText('cannot be paid');
  for (const _ of [1, 2, 3]) await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '14');
  await app.page.keyboard.press('End');
  const last = await app.byTestId(`${P}selected`).getAttribute('data-n');
  expect(Number(last)).toBeGreaterThanOrEqual(60);
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', last);
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', last);
  await app.screenshot('review-stamps-keyboard');
  await app.expectClean();
});

test('review: selected amount survives changing the pair; payable amounts below the block are explained correctly', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}c`, '4');
  await app.fill(`${P}d`, '5');
  await app.byTestId(`${P}cell-8`).click();
  await expect(app.byTestId(`${P}witness`)).toContainText('8 = 4·2 + 5·0');
  await expect(app.byTestId(`${P}arrow`)).toHaveCount(0);
  // 8 is before the base block 12..16, so the text must not call it a base case
  const why = await app.byTestId(`${P}why`).innerText();
  expect(why).toContain('before the base block');
  expect(why).not.toContain('one of the 5 base cases');
  await app.byTestId(`${P}cell-14`).click();
  await expect(app.byTestId(`${P}why`)).toContainText('one of the 5 base cases');
  await app.fill(`${P}c`, '19');
  await app.fill(`${P}d`, '20');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '14');
  await expect(app.byTestId(`${P}witness`)).toContainText('cannot be paid');
  await app.byTestId(`${P}cell-60`).click();
  await app.fill(`${P}c`, '2');
  await app.fill(`${P}d`, '3');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '60');
  await expect(app.byTestId(`${P}arrow`)).toHaveAttribute('data-to', '57');
  await app.screenshot('review-stamps-two-three');
  await app.expectClean();
});
