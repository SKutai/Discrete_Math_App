// RF review of the §1.6 sqrt2 lab: empty, very long, bracketed, Unicode, huge input, rapid clicks, KaTeX, overflow.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/1.6/labs';
const P = 'sqrt2-near-miss';
const id = (s) => `${P}-${s}`;

async function overflow(app) {
  return app.page.evaluate(() => {
    const doc = document.documentElement;
    const bad = [];
    for (const el of document.querySelectorAll('.lab-error, .lab-results, aside.why, .lab-results p')) {
      if (el.scrollWidth > el.clientWidth + 1) bad.push(`${el.className || el.tagName}: ${el.scrollWidth} > ${el.clientWidth}`);
    }
    if (doc.scrollWidth > doc.clientWidth + 1) bad.push(`page scrolls horizontally ${doc.scrollWidth} > ${doc.clientWidth}`);
    return bad;
  });
}

const junk = [
  ['empty', ''],
  ['spaces', '     '],
  ['long-digits', '9'.repeat(320)],
  ['long-text', 'x'.repeat(320)],
  ['brackets', '((7'],
  ['closing', '7))'],
  ['square-brackets', '[7]'],
  ['fraction', '7/5'],
  ['decimal', '1.5'],
  ['plus', '+7'],
  ['unicode-minus', '−7'],
  ['arabic-digits', '٣'],
  ['fullwidth', '７'],
  ['emoji', '😀🚀'],
  ['rtl', '‮7'],
  ['combining', '7́'],
  ['html', '<script>alert(1)</script>'],
  ['nul', '7\u0000'],
  ['sqrt-sign', '√2'],
  ['many-vars', 'a b c d e f g h i j'],
  ['limit', '1000000000'],
  ['over-limit', '1000000001'],
  ['negative-huge', '-9223372036854775808'],
];

for (const [name, text] of junk) {
  test(`review: input ${name} in a, b and m never crashes and recovers`, async ({ app }) => {
    await app.open(LABS);
    for (const field of ['a', 'b', 'm']) {
      await app.fill(id(field), text);
      await app.page.waitForTimeout(40);
    }
    const shown = (await app.byTestId(id('error')).count()) + (await app.byTestId(id('value')).count());
    expect(shown, 'a/b pane shows an error or a value').toBeGreaterThan(0);
    const mshown = (await app.byTestId(id('m-error')).count()) + (await app.byTestId(id('m-verdict')).count());
    expect(mshown, 'm pane shows an error or a verdict').toBeGreaterThan(0);
    expect(await overflow(app)).toEqual([]);
    await expect(app.byTestId('section-title')).toBeVisible();
    // recovery
    await app.fill(id('a'), '7');
    await app.fill(id('b'), '5');
    await app.fill(id('m'), '49');
    await expect.poll(() => app.text(id('value'))).toBe('-1');
    await expect(app.byTestId(id('m-error'))).toHaveCount(0);
    await app.expectClean();
  });
}

test('review: boundary values are exact', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a'), '1000000000');
  await app.fill(id('b'), '1');
  await expect.poll(() => app.text(id('value'))).toBe('999999999999999998');
  await app.fill(id('a'), '1');
  await app.fill(id('b'), '1000000000');
  await expect.poll(() => app.text(id('value'))).toBe('-1999999999999999999');
  await app.fill(id('a'), '0');
  await app.fill(id('b'), '-3');
  await expect.poll(() => app.text(id('value'))).toBe('-2');
  await app.fill(id('a'), '-3');
  await app.fill(id('b'), '-2');
  await expect.poll(() => app.text(id('value'))).toBe('1');
  await expect(app.byTestId(id('reduced'))).toContainText('3/2');
  await app.fill(id('m'), '1000000000');
  await expect(app.byTestId(id('m-verdict'))).toContainText('irrational');
  await app.fill(id('m'), '999950884'); // 31622^2
  await expect(app.byTestId(id('m-verdict'))).toContainText('is rational');
  await expect.poll(() => app.text(id('m-witness'))).toBe('31622');
  await app.fill(id('m'), '0');
  await expect.poll(() => app.text(id('m-witness'))).toBe('0');
  await app.fill(id('m'), '1');
  await expect.poll(() => app.text(id('m-witness'))).toBe('1');
  await app.expectClean();
});

test('review: 60 rapid preset clicks end in a consistent state', async ({ app }) => {
  await app.open(LABS);
  const presets = ['3-2', '7-5', '17-12', '41-29', '14-10'];
  for (let i = 0; i < 60; i++) {
    await app.byTestId(id(`preset-${presets[i % presets.length]}`)).click({ noWaitAfter: true });
  }
  // the last click (i = 59) is preset 14/10
  await expect(app.byTestId(id('reduced'))).toContainText('7/5');
  await expect.poll(() => app.text(id('value'))).toBe('-1');
  await expect(app.byTestId(id('chain'))).toContainText('(14, 10) → (7, 5)');
  expect(await overflow(app)).toEqual([]);
  await app.expectClean();
});

test('review: rapid typing and clearing keeps the panes in step', async ({ app }) => {
  await app.open(LABS);
  for (const v of ['1', '12', '123', '', '4', '', '99', '7']) {
    await app.type(id('a'), v);
  }
  await app.fill(id('b'), '5');
  await expect.poll(() => app.text(id('value'))).toBe('-1');
  await app.expectClean();
});

test('review: the why panel explains and the walk-through is present, no KaTeX error', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a'), '41');
  await app.fill(id('b'), '29');
  const why = app.byTestId(id('why'));
  await expect(why).toBeVisible();
  await expect(why).toContainText('Theorem 1.6.0.3');
  await expect(why).toContainText('p. 44');
  await expect(app.byTestId(id('verdict'))).toContainText('41/29');
  await expect(app.byTestId(id('verdict'))).toContainText('1/841');
  await expect(app.byTestId(id('walk'))).toContainText('gcd');
  expect(await app.page.locator('.katex-error').count()).toBe(0);
  expect(await app.page.locator(`[data-lab="${P}"] .katex`).count()).toBeGreaterThan(3);
  await app.fill(id('m'), '12');
  await expect(app.byTestId(id('m-why'))).toBeVisible();
  await app.screenshot('review-s1_6-sqrt2-41-29');
  await app.expectClean();
});

test('review: lesson, puzzles and practice of §1.6 render without KaTeX errors', async ({ app }) => {
  for (const route of ['#/s/1.6', '#/s/1.6/puzzles', '#/s/1.6/practice']) {
    await app.open(route);
    await app.page.waitForTimeout(150);
    expect(await app.page.locator('.katex-error').count(), route).toBe(0);
    await app.expectClean();
  }
});
