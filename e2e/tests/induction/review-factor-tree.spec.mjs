// Independent review of the factor tree lab (Notes 4.2, Theorem 4.2.0.6): strange input,
// extremes, keyboard only.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.2/labs';
const P = 'factor-tree-';

const JUNK_N = [
  '', ' ', 'abc', '-', '+', '--5', '5-', '1.5', '360.0', '1e3', '0x10', '3 60', '<script>alert(1)</script>',
  '0', '1', '-1', '-5', '-360', '1000000001', '99999999999', '9223372036854775807', '9223372036854775808',
  '-9223372036854775808', '1234567890123456789012345', '-1234567890123456789012345',
];

async function messageOf(app, testid) {
  const msg = await app.byTestId(testid).innerText();
  expect(msg).not.toMatch(/NaN|undefined|panick|\[object|unwrap/i);
  return msg;
}

test('review: strange n gives a visible message and no stale tree; recovery works', async ({ app }) => {
  await app.open(ROUTE);
  for (const junk of JUNK_N) {
    await app.fill(`${P}n`, junk);
    await expect(app.byTestId(`${P}error`), JSON.stringify(junk)).toBeVisible();
    await expect(app.byTestId(`${P}tree`)).toHaveCount(0);
    await expect(app.byTestId(`${P}result`)).toHaveCount(0);
    await expect(app.byTestId(`${P}why`)).toBeVisible();
    const msg = await messageOf(app, `${P}error`);
    expect(msg.length, JSON.stringify(junk)).toBeGreaterThan(20);
  }
  await app.fill(`${P}n`, '1234567890123456789012345');
  await expect(app.byTestId(`${P}error`)).toContainText('too many digits');
  await app.fill(`${P}n`, '-1234567890123456789012345');
  await expect(app.byTestId(`${P}error`)).toContainText('negative');
  await app.fill(`${P}n`, '1');
  await expect(app.byTestId(`${P}error`)).toContainText('below 2');
  await app.fill(`${P}n`, '1000000001');
  await expect(app.byTestId(`${P}error`)).toContainText('1000000000');
  await app.screenshot('review-factor-tree-bad-n');
  await app.fill(`${P}n`, '12');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-value', '12');
  await app.expectClean();
});

test('review: strange divisor a gives a message and leaves the tree as it was', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}n`, '360');
  for (const junk of ['', 'abc', '-', '0', '1', '-2', '360', '361', '7', '2.5', '1234567890123456789012345', '-1234567890123456789012345']) {
    await app.typeEnter(`${P}a`, junk);
    await expect(app.byTestId(`${P}split-error`), JSON.stringify(junk)).toBeVisible();
    await expect(app.byTestId(`${P}node-1`)).toHaveCount(0);
    await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-kind', 'composite');
    const msg = await messageOf(app, `${P}split-error`);
    expect(msg.length, JSON.stringify(junk)).toBeGreaterThan(20);
  }
  await app.typeEnter(`${P}a`, '7');
  await expect(app.byTestId(`${P}split-error`)).toContainText('does not divide');
  await app.typeEnter(`${P}a`, '1234567890123456789012345');
  await expect(app.byTestId(`${P}split-error`)).toContainText('larger than 360');
  await app.screenshot('review-factor-tree-bad-a');
  // a valid split clears the message
  await app.typeEnter(`${P}a`, '40');
  await expect(app.byTestId(`${P}split-error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}leaves`)).toBe('9 · 40');
  await app.expectClean();
});

test('review: extremes of the range', async ({ app }) => {
  await app.open(ROUTE);
  // largest prime below 10^9: a single prime leaf, already complete, nothing to split
  await app.fill(`${P}n`, '999999937');
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-kind', 'prime');
  await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-complete', 'true');
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '999999937');
  await expect(app.byTestId(`${P}split`)).toHaveCount(0);
  await app.byTestId(`${P}auto-all`).click();
  await expect(app.byTestId(`${P}node-1`)).toHaveCount(0);
  // 2 is the smallest input
  await app.fill(`${P}n`, '2');
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '2');
  // 10^9 = 2^9 5^9
  await app.fill(`${P}n`, '1000000000');
  await app.byTestId(`${P}auto-all`).click();
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '2^9*5^9');
  await expect(app.byTestId(`${P}check`)).toContainText('yes');
  // 2^29 has the deepest tree; the screen must cope
  await app.fill(`${P}n`, '536870912');
  await app.byTestId(`${P}auto-all`).click();
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '2^29');
  await expect(app.byTestId(`${P}node-56`)).toHaveAttribute('data-kind', 'prime');
  await app.screenshot('review-factor-tree-2-pow-29');
  // the product of two primes near sqrt(10^9) has exactly one split button
  await app.fill(`${P}n`, '998812807');
  await expect(app.page.locator(`[data-testid^="${P}split-"][data-a]`)).toHaveCount(1);
  await expect(app.byTestId(`${P}split-31601`)).toBeVisible();
  await app.expectClean();
});

async function tabTo(app, testid, max = 60) {
  for (let i = 0; i < max; i++) {
    await app.page.keyboard.press('Tab');
    const id = await app.page.evaluate(() => document.activeElement?.getAttribute('data-testid'));
    if (id === testid) return;
  }
  throw new Error(`Tab never reached ${testid}`);
}

test('review: keyboard only, arrows clamp at the ends', async ({ app }) => {
  await app.open(ROUTE);
  const n = app.byTestId(`${P}n`);
  await n.focus();
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('2');
  await app.page.keyboard.press('ArrowDown');
  await expect(n).toHaveValue('2');
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('1234567890123456789012345');
  await expect(app.byTestId(`${P}error`)).toContainText('too many digits');
  await app.page.keyboard.press('ArrowUp');
  await expect(n).toHaveValue('1000000000');
  await app.page.keyboard.press('ArrowDown');
  await expect(n).toHaveValue('999999999');
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('84');
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-value', '84');
  // split 84 = 2 * 42 with the keyboard
  await tabTo(app, `${P}split-2`);
  await app.page.keyboard.press('Enter');
  await expect.poll(() => app.text(`${P}leaves`)).toBe('2 · 42');
  // select the root with the keyboard: the Why panel explains the split
  await n.focus();
  await tabTo(app, `${P}node-0`);
  await app.page.keyboard.press('Space');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-value', '84');
  await expect(app.byTestId(`${P}why`)).toContainText('84 was split as 2 · 42');
  // auto split on a non-leaf gives a message, not a crash (no auto button for a split node)
  await expect(app.byTestId(`${P}auto`)).toHaveCount(0);
  await tabTo(app, `${P}auto-all`);
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-complete', 'true');
  await expect.poll(() => app.text(`${P}primes`)).toBe('2 · 2 · 3 · 7');
  await app.screenshot('review-factor-tree-keyboard');
  await app.expectClean();
});
