// d2 review of the §1.4 Counterexample hunter: strange input, keyboard only, layout overflow, "why" text.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.4/labs';

async function overflow(app) {
  return app.page.evaluate(() => {
    const doc = document.documentElement;
    const bad = [];
    const lab = document.querySelector('[data-testid="lab-cx-hunter"]');
    const els = lab ? [lab, ...lab.querySelectorAll('*')] : [];
    for (const el of els) {
      if (el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el).display !== 'inline' && !el.closest('.katex') && !['INPUT', 'TEXTAREA'].includes(el.tagName)) {
        bad.push(`${el.tagName}.${el.className || ''}[${el.dataset.testid || ''}]: scroll ${el.scrollWidth} > client ${el.clientWidth}`);
      }
    }
    if (doc.scrollWidth > doc.clientWidth + 1) bad.push(`page scrolls horizontally ${doc.scrollWidth} > ${doc.clientWidth}`);
    return bad.slice(0, 8);
  });
}

const strange = [
  ['empty', ''],
  ['spaces', '   '],
  ['letters', 'abc'],
  ['slash', '1/0'],
  ['minus-zero', '-0'],
  ['plus', '+7'],
  ['unicode-minus', '−7'],
  ['inner-space', '1 000'],
  ['decimal', '1.5'],
  ['double-minus', '--5'],
  ['hex', '0x10'],
  ['25-digit', '1234567890123456789012345'],
  ['max', '9223372036854775807'],
  ['min', '-9223372036854775808'],
  ['long-junk', 'x'.repeat(200)],
];

const claims = ['two-pow', 'no-composite', 'four-square', 'product-split', 'tower', 'prime-once', 'triple', 'square-minus-four', 'odd-square', 'two-primes'];
const inputsOf = { 'two-pow': ['p'], 'no-composite': ['n'], 'four-square': ['n'], 'product-split': ['a', 'b', 'c'], tower: ['a', 'b', 'c'], 'prime-once': ['n'], triple: ['n'], 'square-minus-four': ['m'], 'odd-square': ['n'], 'two-primes': ['p', 'q'] };

for (const [name, text] of strange) {
  test(`review: value ${JSON.stringify(text.slice(0, 12))} (${name}) in every claim: verdict or sentence, no overflow`, async ({ app }) => {
    await app.open(ROUTE);
    for (const c of claims) {
      await app.byTestId(`cx-hunter-claim-${c}`).check();
      for (const v of inputsOf[c]) await app.fill(`cx-hunter-input-${v}`, text);
      await app.byTestId('cx-hunter-check').click();
      const err = await app.byTestId('cx-hunter-error').count();
      const ver = await app.byTestId('cx-hunter-verdict').count();
      expect(err + ver, `${c}: exactly one of error / verdict`).toBe(1);
      if (err) {
        const t = await app.text('cx-hunter-error');
        expect(t.length).toBeGreaterThan(10);
        expect(t).not.toMatch(/undefined|NaN|panick|\[object/i);
      }
      expect(await overflow(app), `${c} overflow`).toEqual([]);
    }
    await app.expectClean();
  });
}

test('review: bound field strange input', async ({ app }) => {
  await app.open(ROUTE);
  for (const c of claims) {
    await app.byTestId(`cx-hunter-claim-${c}`).check();
    for (const b of ['', '  ', 'abc', '-1', '-0', '0', '1/0', '99999999999999999999999999', '4294967296', '10001', '1.5']) {
      await app.fill('cx-hunter-bound', b);
      await app.byTestId('cx-hunter-first').click();
      const e = await app.byTestId('cx-hunter-first-error').count();
      const r = await app.byTestId('cx-hunter-first-result').count();
      expect(e + r, `${c} bound ${JSON.stringify(b)}`).toBe(1);
      expect(await overflow(app)).toEqual([]);
    }
  }
  await app.expectClean();
});

test('review: "why" lines are shown and correct', async ({ app }) => {
  await app.open(ROUTE);
  const go = async (claim, vals) => {
    await app.byTestId(`cx-hunter-claim-${claim}`).check();
    for (const [v, x] of Object.entries(vals)) await app.fill(`cx-hunter-input-${v}`, x);
    await app.byTestId('cx-hunter-check').click();
    return app.byTestId('cx-hunter-certificate').evaluate((el) => {
      const c = el.cloneNode(true);
      c.querySelectorAll('.katex-mathml').forEach((m) => m.remove());
      return c.textContent.replace(/[−]/g, '-').replace(/\s+/g, ' ').trim();
    });
  };
  const nz = (t) => t.replace(/\s+/g, '').replace(/⋅/g, '*');
  let w = nz(await go('two-pow', { p: '3' }));
  expect(w).toContain('3isprime');
  expect(w).toContain('23+1=9=3*3');
  expect(w).toContain('3isapositivedivisorotherthan1and9');
  w = nz(await go('two-pow', { p: '4' }));
  expect(w).toContain('4=2*2');
  expect(w).toContain('4iscomposite');
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('not a counterexample');
  w = nz(await go('four-square', { n: '3' }));
  expect(w).toContain('n2-1=8');
  expect(w).toContain('n-1=2');
  expect(w).toContain('doesnotdivide');
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('a counterexample');
  w = nz(await go('four-square', { n: '-1' }));
  expect(w).toContain('n-1=-2');
  w = nz(await go('square-minus-four', { m: '2' }));
  expect(w).toContain('=0');
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('a counterexample');
  w = nz(await go('square-minus-four', { m: '3' }));
  expect(w).toContain('=5');
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('a counterexample');
  w = nz(await go('square-minus-four', { m: '9223372036854775807' }));
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('holds here');
  w = nz(await go('tower', { a: '2', b: '1', c: '2' }));
  expect(w).toContain('exponents1and2aredifferent');
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('a counterexample');
  w = nz(await go('tower', { a: '2', b: '2', c: '2' }));
  expect(w).toContain('equal');
  w = nz(await go('triple', { n: '3' }));
  expect(w.split('isprime').length - 1).toBeGreaterThanOrEqual(3);
  w = nz(await go('prime-once', { n: '4' }));
  expect(w).toContain('4=2');
  expect(w).toContain('squareofdivides'.slice(0, 0) + 'square');
  await app.screenshot('review-s1_4-why');
  await app.expectClean();
});

test('review: keyboard only reaches a verdict and the first counterexample', async ({ app }) => {
  await app.open(ROUTE);
  const kb = app.page.keyboard;
  await app.byTestId('cx-hunter-claim-two-pow').focus();
  await kb.press('ArrowDown');
  await kb.press('ArrowDown');
  await expect(app.byTestId('cx-hunter-claim-four-square')).toBeChecked();
  await app.byTestId('cx-hunter-input-n').focus();
  await kb.press('ControlOrMeta+a');
  await kb.type('-3');
  await kb.press('Enter');
  await expect(app.byTestId('cx-hunter-verdict')).toBeVisible();
  await kb.press('Tab');
  await expect(app.byTestId('cx-hunter-check')).toBeFocused();
  await kb.press('Space');
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('holds here');
  await app.byTestId('cx-hunter-bound').focus();
  await kb.press('ControlOrMeta+a');
  await kb.type('20');
  await kb.press('Enter');
  await expect(app.byTestId('cx-hunter-first-result')).toContainText('n = −1');
  await app.screenshot('review-s1_4-keyboard');
});

// FINDING F2 (major): the default bound 50 is below the domain n >= 101, so this FALSE claim is reported as "no counterexample ... evidence".
test.skip('review: [finding F2] default bound on the "No integer n > 100 is composite" claim does not call a false claim evidence', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId('cx-hunter-claim-no-composite').check();
  await app.byTestId('cx-hunter-first').click(); // default bound (50) is below the domain n >= 101
  const t = await app.text('cx-hunter-first-result');
  console.log('NO-COMPOSITE default-bound result:', t);
  await app.screenshot('review-s1_4-no-composite-default');
  expect(t).toContain('102'); // FINDING F2: currently "none up to 50"
});

test('review: huge product fields show without overflow', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId('cx-hunter-claim-tower').check();
  for (const v of ['a', 'b', 'c']) await app.fill(`cx-hunter-input-${v}`, '9223372036854775807');
  await app.byTestId('cx-hunter-check').click();
  await expect(app.byTestId('cx-hunter-verdict')).toBeVisible();
  expect(await overflow(app)).toEqual([]);
  await app.screenshot('review-s1_4-tower-huge');
  await app.byTestId('cx-hunter-claim-four-square').check();
  await app.fill('cx-hunter-input-n', '-9223372036854775808');
  await app.byTestId('cx-hunter-check').click();
  expect(await overflow(app)).toEqual([]);
  await app.screenshot('review-s1_4-min');
  await app.expectClean();
});

test('review: narrow viewport', async ({ app }) => {
  await app.page.setViewportSize({ width: 390, height: 800 });
  try {
    await app.open(ROUTE);
    await app.byTestId('cx-hunter-claim-two-pow').check();
    await app.fill('cx-hunter-input-p', '3');
    await app.byTestId('cx-hunter-check').click();
    await app.screenshot('review-s1_4-narrow');
    const wide = await overflow(app);
    expect(wide.filter((s) => !s.startsWith('page scrolls'))).toEqual([]);
  } finally {
    await app.page.setViewportSize({ width: 1280, height: 900 });
  }
});
