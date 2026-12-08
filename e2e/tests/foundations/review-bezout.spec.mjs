// Independent review of the §1.3 Bézout lab: strange input, extremes, layout, keyboard.
import { test as liveTest, expect } from '../../lib/fixtures.mjs';

// The bezout lab is switched off (READY = false) until the Labs tab no longer has two
// `aside.why` panels that break division-explorer.spec / review-s1_3.spec (strict mode).
// Set LIVE = true together with READY = true.
const LIVE = true;
const test = LIVE ? liveTest : liveTest.skip;

const ROUTE = '#/s/1.3/labs';
const strange = ['', '   ', 'abc', '1/0', '-0', '+7', '−7', '1 000', '1.5', '--5', '0x10', '1e3', '1234567890123456789012345', '9223372036854775807', '-9223372036854775808', '9223372036854775808', 'x'.repeat(200)];

async function overflow(app, baseline = 0) {
  return app.page.evaluate((baseline) => {
    const lab = document.querySelector('[data-testid="lab-bezout"]');
    const bad = [];
    for (const el of lab ? [lab, ...lab.querySelectorAll('*')] : []) {
      if (el.offsetParent === null) continue;
      if (el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el).display !== 'inline' && !el.closest('.katex') && el.tagName !== 'INPUT' && getComputedStyle(el).overflowX === 'visible' && !el.parentElement.closest('[data-scroll], div[style*="overflow-x"]')) {
        bad.push(`${el.tagName}[${el.dataset.testid || ''}] ${el.scrollWidth}>${el.clientWidth}`);
      }
    }
    if (document.documentElement.scrollWidth > Math.max(baseline, document.documentElement.clientWidth) + 1) bad.push('page h-scroll');
    return bad.slice(0, 8);
  }, baseline);
}

async function sane(app) {
  const body = await app.byTestId('lab-bezout').innerText();
  expect(body).not.toMatch(/undefined|NaN|panick|\[object|✗/i);
  const err = await app.byTestId('bezout-error').count();
  const d = await app.byTestId('bezout-d').count();
  expect(err + d).toBe(1);
}

for (const [i, text] of strange.entries()) {
  test(`review ${i}: ${JSON.stringify(text.slice(0, 12))} in m and n`, async ({ app }) => {
    await app.open(ROUTE);
    for (const [a, b] of [[text, text], [text, '36'], ['84', text]]) {
      await app.fill('bezout-m', a);
      await app.fill('bezout-n', b);
      await sane(app);
      expect(await overflow(app)).toEqual([]);
    }
    await app.fill('bezout-p', text);
    await app.fill('bezout-q', text);
    const one = await app.text('bezout-one');
    expect(one).not.toMatch(/undefined|NaN|\[object/i);
    expect(one.length).toBeGreaterThan(5);
    await app.expectClean();
  });
}

// FINDING B1: ui/bezout.rs:131 i128 overflow panic for large coprime inputs; unskip after fix
test('review: extremes give exact certificates', async ({ app }) => {
  await app.open(ROUTE);
  const cases = [['-9223372036854775808', '-9223372036854775808'], ['-9223372036854775808', '9223372036854775807'], ['9223372036854775807', '9223372036854775806'], ['10000000', '10000000'], ['10000001', '5'], ['8648640', '-8648640']];
  for (const [m, n] of cases) {
    await app.fill('bezout-m', m);
    await app.fill('bezout-n', n);
    await sane(app);
    const d = BigInt(await app.text('bezout-d'));
    const s = BigInt(await app.text('bezout-s'));
    const t = BigInt(await app.text('bezout-t'));
    expect(s * BigInt(m) + t * BigInt(n)).toBe(d);
    await expect(app.byTestId('bezout-check')).toContainText('✓');
    await expect(app.byTestId('bezout-family')).not.toContainText('✗');
    expect(await overflow(app)).toEqual([]);
  }
  await app.fill('bezout-m', '-9223372036854775808');
  await app.fill('bezout-n', '9223372036854775807');
  await app.screenshot('review-bezout-extreme');
  await app.fill('bezout-m', '8648640');
  await app.fill('bezout-n', '8648640');
  await expect(app.byTestId('bezout-divisor')).toHaveCount(447);
  await expect(app.byTestId('bezout-max')).toHaveText('8648640');
  await app.screenshot('review-bezout-many-divisors');
  await app.expectClean();
});

test('review: equal, opposite, divisor and coprime pairs', async ({ app }) => {
  await app.open(ROUTE);
  for (const [m, n, d] of [['7', '7', '7'], ['7', '-7', '7'], ['-7', '-7', '7'], ['1', '1', '1'], ['-1', '5', '1'], ['12', '36', '12'], ['36', '12', '12'], ['+84', '−36', '12']]) {
    await app.fill('bezout-m', m);
    await app.fill('bezout-n', n);
    await expect.poll(() => app.text('bezout-d')).toBe(d);
    await expect(app.byTestId('bezout-max')).toHaveText(d);
    await expect(app.byTestId('bezout-check')).toContainText('✓');
  }
});

test('review: p, q mode with extremes, signs and Enter', async ({ app }) => {
  await app.open(ROUTE);
  for (const [p, q, yes] of [['-9223372036854775808', '9223372036854775807', true], ['-9223372036854775808', '2', false], ['1', '-1', true], ['7', '7', false], ['-8', '15', true], ['6', '-4', false]]) {
    await app.fill('bezout-p', p);
    await app.fill('bezout-q', q);
    await app.byTestId('bezout-q').press('Enter');
    await expect(app.byTestId('bezout-one')).toContainText(yes ? 'Yes' : 'No');
    if (yes) {
      const t = await app.text('bezout-one');
      const mm = t.match(/1 = \(?(-?\d+)\)?·\(?(-?\d+)\)? \+ \(?(-?\d+)\)?·\(?(-?\d+)\)?/);
      expect(mm).not.toBeNull();
      expect(BigInt(mm[1]) * BigInt(mm[2]) + BigInt(mm[3]) * BigInt(mm[4])).toBe(1n);
      expect(BigInt(mm[2])).toBe(BigInt(p));
      expect(BigInt(mm[4])).toBe(BigInt(q));
    }
  }
  await app.expectClean();
});

// FINDING B1 (same panic with the MIN/MAX input)
test('review: narrow viewport has no horizontal overflow', async ({ app }) => {
  await app.page.setViewportSize({ width: 375, height: 800 });
  try {
  await app.open(ROUTE);
  // the shell itself is a little wider than 375 px; the lab must not add to that
  const baseline = await app.page.evaluate(() => document.documentElement.scrollWidth);
  await app.fill('bezout-m', '-9223372036854775808');
  await app.fill('bezout-n', '9223372036854775807');
  expect(await overflow(app, baseline)).toEqual([]);
  await app.screenshot('review-bezout-narrow');
  } finally {
    await app.page.setViewportSize({ width: 1280, height: 900 });
  }
});

// FINDING M1: lesson 1.3 never embeds the bezout lab (Block::lab missing)
test('review: lab is also embedded in the lesson and typed input persists across tabs', async ({ app }) => {
  await app.open('#/s/1.3');
  await expect(app.byTestId('lab-bezout')).toHaveCount(1);
  await app.fill('bezout-m', '30');
  await app.fill('bezout-n', '42');
  await expect.poll(() => app.text('bezout-d')).toBe('6');
  await app.expectNoRawDollar();
  await app.expectClean();
});
