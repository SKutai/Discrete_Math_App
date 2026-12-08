// d2 review of the §1.3 Division explorer: strange input, keyboard only, layout overflow.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.3/labs';

async function overflow(app) {
  return app.page.evaluate(() => {
    const doc = document.documentElement;
    const bad = [];
    for (const el of document.querySelectorAll('[data-testid="number-line"], [data-testid="lab-division-explorer"] aside.why, .lab-results, .lab-error, [data-testid="div-try-result"], .controls')) {
      if (el.scrollWidth > el.clientWidth + 1) bad.push(`${el.className || el.tagName}: scroll ${el.scrollWidth} > client ${el.clientWidth}`);
    }
    if (doc.scrollWidth > doc.clientWidth + 1) bad.push(`page scrolls horizontally ${doc.scrollWidth} > ${doc.clientWidth}`);
    return bad;
  });
}

const cases = [
  ['empty', '', '5'],
  ['spaces', '   ', '5'],
  ['letters', 'abc', '5'],
  ['slash', '1/0', '5'],
  ['minus-zero', '-0', '5'],
  ['plus', '+7', '+3'],
  ['unicode-minus', '−7', '3'],
  ['inner-space', '1 000', '3'],
  ['decimal', '1.5', '2'],
  ['double-minus', '--5', '3'],
  ['hex', '0x10', '3'],
  ['25-digit', '1234567890123456789012345', '7'],
  ['25-digit-n', '7', '1234567890123456789012345'],
  ['max', '9223372036854775807', '2'],
  ['min', '-9223372036854775808', '7'],
  ['min-by-minus-one', '-9223372036854775808', '-1'],
  ['max-by-min', '9223372036854775807', '-9223372036854775808'],
  ['zero-by-zero', '0', '0'],
];

for (const [name, m, n] of cases) {
  test(`review: m=${JSON.stringify(m)} n=${JSON.stringify(n)} (${name}) does not crash or overflow`, async ({ app }) => {
    await app.open(ROUTE);
    await app.fill('div-a', m);
    await app.fill('div-b', n);
    await app.page.waitForTimeout(150);
    const err = await app.byTestId('div-error').count();
    const q = await app.byTestId('div-q').count();
    expect(err + q, 'either a result or an error sentence is shown').toBe(1);
    if (q) {
      // answer correct: verify identity from the displayed numbers via BigInt
      const qq = BigInt((await app.text('div-q')).replace(/[^\d-]/g, ''));
      const rr = BigInt((await app.text('div-r')).replace(/[^\d-]/g, ''));
      const mm = BigInt(m.replace('−', '-').replace('+', '').trim() || '0');
      const nn = BigInt(n.replace('−', '-').replace('+', '').trim() || '0');
      expect(nn * qq + rr).toBe(mm);
      expect(rr >= 0n && rr < (nn < 0n ? -nn : nn)).toBe(true);
      await expect(app.byTestId('lab-division-explorer').locator('aside.why')).toBeVisible();
    }
    expect(await overflow(app)).toEqual([]);
    await app.screenshot(`review-s1_3-${name}`);
    await app.expectClean();
  });
}

test('review: why text is correct for 7 / -3 and -7 / 3', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '7');
  await app.fill('div-b', '-3');
  const why = app.byTestId('lab-division-explorer').locator('aside.why');
  await expect(why).toContainText('n·q = 6');
  await expect(why).toContainText(/q = [-−]2/);
  await app.fill('div-a', '-7');
  await app.fill('div-b', '3');
  await expect(why).toContainText(/n·q = [-−]9/);
  await expect(why).toContainText(/q = [-−]3/);
  await expect(why).toContainText(/= 2, and 0 ≤ 2 < 3/);
});

test('review: keyboard only (type, Tab, Enter) reaches a verdict', async ({ app }) => {
  await app.open(ROUTE);
  const kb = app.page.keyboard;
  await app.byTestId('div-a').focus();
  await kb.press('ControlOrMeta+a');
  await kb.type('-23');
  await kb.press('Tab');
  await kb.press('ControlOrMeta+a');
  await kb.type('5');
  await expect.poll(() => app.text('div-q')).toMatch(/-5/);
  await kb.press('Tab');
  await kb.type('-5');
  await kb.press('Tab');
  await kb.type('2');
  await kb.press('Enter');
  await expect(app.byTestId('div-try-result')).toContainText('valid pair');
  // Tab to the Check button and press Space
  await kb.press('Tab');
  await expect(app.byTestId('division-explorer-check')).toBeFocused();
  await kb.press('Space');
  await expect(app.byTestId('div-try-result')).toContainText('valid pair');
  await app.screenshot('review-s1_3-keyboard');
});

test('review: try-your-own with extreme and junk values', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '9223372036854775807');
  await app.fill('div-b', '9223372036854775807');
  for (const [q, r] of [['9223372036854775807', '9223372036854775807'], ['', ''], ['1', ''], ['-0', '+0'], ['1/0', '2'], ['1', '0'], ['0', '9223372036854775807']]) {
    await app.fill('div-try-q', q);
    await app.fill('div-try-r', r);
    await app.byTestId('division-explorer-check').click();
    await expect(app.byTestId('div-try-result')).toBeVisible();
    expect(await overflow(app)).toEqual([]);
  }
  await app.screenshot('review-s1_3-try-extreme');
  // after a check, changing m to junk must not leave a stale verdict claiming success
  await app.fill('div-a', 'zzz');
  await expect(app.byTestId('div-try-result')).toContainText('whole numbers');
  await app.expectClean();
});

// FINDING d2-2 (minor): at 390 px the page scrolls horizontally (display math / sidebar are wider than the viewport).
test.skip('review: narrow viewport keeps the lab inside the page [finding d2-2]', async ({ app }) => {
  await app.page.setViewportSize({ width: 390, height: 800 });
  try {
    await app.open(ROUTE);
    await app.fill('div-a', '-9223372036854775808');
    await app.fill('div-b', '9223372036854775807');
    await app.page.waitForTimeout(150);
    const wide = await app.page.evaluate(() => [...document.querySelectorAll('body *')].filter((e) => e.getBoundingClientRect().right > innerWidth + 1).slice(0, 6).map((e) => `${e.tagName}.${e.className && e.className.baseVal === undefined ? e.className : ''}[${e.dataset.testid || ''}] right=${Math.round(e.getBoundingClientRect().right)}`));
    console.log('NARROW wide elements:', JSON.stringify(wide));
    await app.screenshot('review-s1_3-narrow');
    expect(await overflow(app)).toEqual([]);
  } finally {
    await app.page.setViewportSize({ width: 1280, height: 900 });
  }
});

// FINDING d2-1 (minor): with 19-digit values the number-line tick labels overlap and are clipped
// at the SVG edges (see review-s1_3-min.png). Fix: abbreviate long tick labels.
test('review: number-line tick labels do not overlap for huge values [finding d2-1]', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '-9223372036854775808');
  await app.fill('div-b', '7');
  const boxes = await app.page.evaluate(() => [...document.querySelectorAll('[data-testid="number-line"] text')]
    .map((t) => t.getBoundingClientRect()).filter((r) => r.width > 0));
  const svg = await app.page.evaluate(() => document.querySelector('[data-testid="number-line"]').getBoundingClientRect().toJSON());
  for (const b of boxes) { expect(b.left).toBeGreaterThanOrEqual(svg.left - 1); expect(b.right).toBeLessThanOrEqual(svg.right + 1); }
  for (let i = 0; i < boxes.length; i++) for (let j = i + 1; j < boxes.length; j++) {
    const a = boxes[i], b = boxes[j];
    const overlap = a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
    expect(overlap, `labels ${i} and ${j} overlap`).toBe(false);
  }
});
