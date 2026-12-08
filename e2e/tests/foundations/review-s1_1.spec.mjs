// d2 review of the §1.1 Definition checker: strange input, keyboard only, layout overflow, the "why".
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.1/labs';
const pick = (app, key) => app.byTestId(`def-checker-radio-${key}`).check();

async function overflow(app) {
  return app.page.evaluate(() => {
    const doc = document.documentElement;
    const bad = [];
    const sel = '[data-testid="lab-def-checker"], [data-testid="lab-def-checker"] aside.why, .lab-results, .lab-error, [data-testid="def-checker-certificate"], [data-testid="def-checker-verdict"], [data-testid="def-checker-divisors"], .controls, .def-picker, .def-statement';
    for (const el of document.querySelectorAll(sel)) {
      if (el.scrollWidth > el.clientWidth + 1) bad.push(`${el.className || el.tagName}: scroll ${el.scrollWidth} > client ${el.clientWidth}`);
    }
    if (doc.scrollWidth > doc.clientWidth + 1) bad.push(`page scrolls horizontally ${doc.scrollWidth} > ${doc.clientWidth}`);
    return bad;
  });
}

const two = ['ge', 'gt', 'divides', 'gcd'];
const one = ['prime', 'composite', 'even', 'odd', 'abs'];
const inputs = [
  ['empty', ''], ['spaces', '   '], ['letters', 'abc'], ['slash', '1/0'], ['minus-zero', '-0'],
  ['plus', '+7'], ['unicode-minus', '−7'], ['inner-space', '1 000'], ['decimal', '1.5'], ['hex', '0x10'],
  ['25-digit', '1234567890123456789012345'], ['neg-25-digit', '-1234567890123456789012345'],
  ['max', '9223372036854775807'], ['min', '-9223372036854775808'], ['padded', '  42  '],
];

for (const key of [...two, ...one]) {
  for (const [name, text] of inputs) {
    test(`review ${key} / ${name}: sentence or result, no crash, no overflow`, async ({ app }) => {
      await app.open(ROUTE);
      await pick(app, key);
      await app.fill('def-checker-input-a', text);
      if (two.includes(key)) await app.fill('def-checker-input-b', text === '' ? '5' : '3');
      await app.page.waitForTimeout(120);
      const err = await app.byTestId('def-checker-error').count();
      const verdict = await app.byTestId('def-checker-verdict').count();
      expect(err + verdict, 'exactly one of error sentence / verdict').toBe(1);
      if (err) {
        const msg = await app.text('def-checker-error');
        expect(msg.length).toBeGreaterThan(15);
        expect(msg).not.toMatch(/undefined|NaN|panick|unwrap/i);
      } else {
        await expect(app.byTestId('lab-def-checker').locator('aside.why')).toBeVisible();
        expect((await app.text('def-checker-why-text')).length).toBeGreaterThan(20);
        expect(await app.text('def-checker-certificate')).not.toMatch(/undefined|NaN/);
      }
      expect(await overflow(app)).toEqual([]);
      await app.expectClean();
    });
  }
}

test('review: screenshots of extreme cases (visual check)', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'divides');
  await app.fill('def-checker-input-a', '9223372036854775807');
  await app.fill('def-checker-input-b', '-9223372036854775808');
  expect(await overflow(app)).toEqual([]);
  await app.screenshot('review-s1_1-divides-max-min');
  await pick(app, 'prime');
  await app.fill('def-checker-input-a', '999999999989');
  await expect(app.byTestId('def-checker-verdict')).toContainText('is prime');
  await app.screenshot('review-s1_1-prime-big');
  await pick(app, 'composite');
  await app.fill('def-checker-input-a', '1000000000000');
  await expect(app.byTestId('def-checker-verdict')).toContainText('is composite');
  expect(await overflow(app)).toEqual([]);
  await app.screenshot('review-s1_1-composite-1e12');
  await pick(app, 'gcd');
  await app.fill('def-checker-input-a', '8648640');
  await app.fill('def-checker-input-b', '8648640');
  await expect(app.byTestId('def-checker-verdict')).toContainText('gcd(8648640, 8648640) = 8648640');
  expect(await overflow(app)).toEqual([]);
  await app.screenshot('review-s1_1-gcd-many-divisors');
  await pick(app, 'ge');
  await app.fill('def-checker-input-a', '-9223372036854775808');
  await app.fill('def-checker-input-b', '9223372036854775807');
  expect(await overflow(app)).toEqual([]);
  await app.screenshot('review-s1_1-ge-min-max');
});

test('review: keyboard only: Tab through the lab, Enter recomputes, arrows switch definition', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'divides');
  const a = app.byTestId('def-checker-input-a');
  await a.focus();
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('0');
  await app.page.keyboard.press('Enter');
  await app.page.keyboard.press('Tab');
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('5');
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId('def-checker-verdict')).toContainText('not defined');
  // Shift+Tab back to the radio group, ArrowDown/Right cycles through every definition without a crash
  await app.byTestId('def-checker-radio-divides').focus();
  for (let i = 0; i < 9; i++) {
    await app.page.keyboard.press('ArrowRight');
    await app.expectClean();
  }
  await expect(app.byTestId('def-checker-radio-divides')).toBeChecked();
  expect(await overflow(app)).toEqual([]);
});

test('review: "-0" and "+7" are accepted and displayed canonically', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'abs');
  await app.fill('def-checker-input-a', '-0');
  await expect(app.byTestId('def-checker-verdict')).toHaveText('|0| = 0');
  await pick(app, 'even');
  await app.fill('def-checker-input-a', '-0');
  await expect(app.byTestId('def-checker-verdict')).toContainText('0 is even');
});

test('review: the why text is correct for the classic cases', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'gcd');
  await app.fill('def-checker-input-a', '84');
  await app.fill('def-checker-input-b', '36');
  expect(await app.text('def-checker-why-text')).toMatch(/largest/);
  await pick(app, 'divides');
  await app.fill('def-checker-input-a', '0');
  await app.fill('def-checker-input-b', '0');
  expect(await app.text('def-checker-why-text')).toMatch(/neither true nor false/);
  await pick(app, 'composite');
  await app.fill('def-checker-input-a', '91');
  const why = await app.text('def-checker-why-text');
  expect(why).toMatch(/7 divides 91/);
});

// FINDING review-s1_1-F1 (major): for the "prime" definition with a prime n the why says "n is not prime".
test('review-s1_1-F1: why for a prime n under "n is prime" must not say "is not prime"', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'prime');
  await app.fill('def-checker-input-a', '13');
  await expect(app.byTestId('def-checker-verdict')).toContainText('13 is prime');
  expect(await app.text('def-checker-why-text')).not.toMatch(/13 is not prime/);
});

// FINDING review-s1_1-F2 (minor): with more than 60 common divisors the chip list is cut at 60 and the ringed gcd is never shown.
test('review-s1_1-F2: the ringed gcd chip is visible even when there are more than 60 common divisors', async ({ app }) => {
  await app.open(ROUTE);
  await pick(app, 'gcd');
  await app.fill('def-checker-input-a', '8648640');
  await app.fill('def-checker-input-b', '8648640');
  await expect(app.byTestId('def-checker-divisors').locator('span[data-ring="true"]')).toHaveCount(1);
});
