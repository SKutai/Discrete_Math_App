// RF review of the §2.2 Venn / membership lab: empty, very long, bracketed, Unicode, too many sets, rapid clicks, KaTeX, why-panel.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/2.2/labs';
const P = 'venn-membership-checker';
const id = (s) => `${P}-${s}`;
const INPUT = id('formula-input');

async function overflow(app) {
  return app.page.evaluate(() => {
    const doc = document.documentElement;
    const bad = [];
    for (const el of document.querySelectorAll('.lab-error, aside.why, .verdict')) {
      if (el.scrollWidth > el.clientWidth + 1) bad.push(`${el.className || el.tagName}: ${el.scrollWidth} > ${el.clientWidth}`);
    }
    if (doc.scrollWidth > doc.clientWidth + 1) bad.push(`page scrolls horizontally ${doc.scrollWidth} > ${doc.clientWidth}`);
    return bad;
  });
}

const statements = [
  ['empty', ''],
  ['spaces', '     '],
  ['long-chain', 'A = ' + 'A | '.repeat(120) + 'A'],
  ['very-long', 'A'.repeat(400) + ' = A'],
  ['unbalanced-open', '((A | B = A'],
  ['unbalanced-close', 'A | B)) = A'],
  ['mismatched', '(A | B] = A'],
  ['mix', 'A | B & C = A'],
  ['unicode', 'A ∪ B = B ∪ 😀'],
  ['rtl', '‮A = A'],
  ['six-sets', 'A | B | C | D | E | F = F'],
  ['logic-ops', 'A => B'],
  ['html', '<img src=x onerror=alert(1)>'],
  ['nul', 'A = A\u0000'],
  ['deep', '('.repeat(200) + 'A' + ')'.repeat(200) + ' = A'],
  ['double-relation', 'A ⊆ B = C'],
  ['no-relation', 'A | B'],
];

for (const [name, text] of statements) {
  test(`review §2.2: statement ${name} never crashes and recovers`, async ({ app }) => {
    await app.open(LABS);
    await app.type(INPUT, text);
    await app.page.waitForTimeout(80);
    const shown = (await app.byTestId(id('verdict')).count()) + (await app.byTestId(id('formula-error')).count());
    expect(shown, 'either a verdict or an error').toBeGreaterThan(0);
    expect(await overflow(app)).toEqual([]);
    await expect(app.byTestId('section-title')).toBeVisible();
    await app.type(INPUT, 'A - B = A & B^U');
    await expect(app.byTestId(id('verdict'))).toContainText('Identity holds (all 4 rows agree)');
    await app.expectClean();
  });
}

test('review §2.2: rapid clicks on presets, rows, quiz regions and toggle stay consistent', async ({ app }) => {
  await app.open(LABS);
  for (let i = 0; i < 30; i++) {
    await app.byTestId(id(`preset-${i % 5}`)).click();
    await app.byTestId(id('row-0')).click();
    if (i % 7 === 0) await app.byTestId(id('quiz-toggle')).click();
  }
  await app.byTestId(id('preset-0')).click();
  await expect(app.byTestId(id('verdict'))).toContainText('all 8 rows agree');
  await app.byTestId(id('quiz-toggle')).click();
  const on = await app.byTestId(id('quiz-toggle')).getAttribute('aria-pressed');
  if (on !== 'true') await app.byTestId(id('quiz-toggle')).click();
  for (let i = 0; i < 40; i++) await app.byTestId(id(`quiz-venn-region-${i % 8}`)).dispatchEvent('click');
  await app.byTestId(id('quiz-check')).click();
  await expect(app.byTestId(id('quiz-result'))).toBeVisible();
  await app.byTestId(id('quiz-reset')).click();
  await app.expectClean();
});

test('review §2.2: the cancellation falsity gives a witness that really differs; why-panel, KaTeX, screenshot', async ({ app }) => {
  await app.open(LABS);
  await app.type(INPUT, 'A | C ⊆ B | C');
  await expect(app.byTestId(id('verdict'))).toContainText('Not always true');
  await expect(app.byTestId(id('why'))).toContainText('exactly when');
  await expect(app.byTestId(id('witness-sets'))).toContainText('U = {1}');
  await app.type(INPUT, 'A - (B | C) = (A - B) | (A - C)');
  await expect(app.byTestId(id('verdict'))).toContainText('Not an identity');
  await expect(app.byTestId(id('why'))).toContainText('different sets');
  await expect(app.page.locator(`[data-testid^="${id('row-')}"][data-differs="true"]`)).toHaveCount(2);
  const lhs = await app.text(id('lhs-value'));
  const rhs = await app.text(id('rhs-value'));
  expect(lhs).not.toBe(rhs);
  expect(await app.page.locator('.katex-error').count()).toBe(0);
  await app.expectNoRawDollar();
  await app.screenshot('review-s2_2-witness');
  await app.expectClean();
});

test('review §2.2: lesson, labs, puzzles and practice pages render with no TeX errors', async ({ app }) => {
  for (const r of ['#/s/2.2', '#/s/2.2/labs', '#/s/2.2/puzzles', '#/s/2.2/practice']) {
    await app.open(r);
    await expect(app.byTestId('section-title')).toBeVisible();
    expect(await app.page.locator('.katex-error').count(), r).toBe(0);
    await app.expectNoRawDollar();
  }
  await app.expectClean();
});
