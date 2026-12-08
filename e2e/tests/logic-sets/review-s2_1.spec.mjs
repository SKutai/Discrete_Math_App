// RF review of the §2.1 set-builder lab: empty, very long, bracketed, Unicode, too many letters, rapid clicks, KaTeX, why-panel.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/2.1/labs';
const P = 'set-builder-playground';
const id = (s) => `${P}-${s}`;
const FI = (n) => `${P}-${n}-formula-input`;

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

const formulas = [
  ['empty', ''],
  ['spaces', '     '],
  ['long', 'P ∧ '.repeat(80) + 'P'],
  ['very-long', 'P'.repeat(400)],
  ['unbalanced-open', '((P'],
  ['unbalanced-close', 'P))'],
  ['mismatched', '(P]'],
  ['mix', 'P ∧ Q ∨ R'],
  ['unicode', 'P ∧ ∼Q ⇒ 😀'],
  ['rtl', '‮P'],
  ['too-many-letters', 'P ∧ Q ∧ R ∧ S ∧ T ∧ U ∧ V ∧ W'],
  ['sets-op', 'P ∩ Q'],
  ['html', '<img src=x onerror=alert(1)>'],
  ['nul', 'P\u0000'],
  ['deep', '('.repeat(200) + 'P' + ')'.repeat(200)],
];

for (const [name, text] of formulas) {
  test(`review §2.1: formula ${name} never crashes and recovers`, async ({ app }) => {
    await app.open(LABS);
    await app.fill(id('a-atom-P'), '4 | x');
    await app.fill(id('a-atom-Q'), 'x < 5');
    await app.type(FI('a'), text);
    await app.page.waitForTimeout(60);
    const shown =
      (await app.byTestId(id('a-list')).count()) +
      (await app.byTestId(`${P}-a-formula-error`).count()) +
      (await app.byTestId(id('a-atom-R-error')).count());
    expect(shown, 'either a list or an error').toBeGreaterThan(0);
    expect(await overflow(app)).toEqual([]);
    await expect(app.byTestId('section-title')).toBeVisible();
    await app.type(FI('a'), 'P');
    await expect.poll(() => app.text(id('a-list'))).toBe('{0, 4, 8, 12, 16, 20}');
    await app.expectClean();
  });
}

for (const [name, text] of [
  ['empty', ''],
  ['long', 'x < ' + '9'.repeat(320)],
  ['unicode', 'x ≤ ３'],
  ['emoji', '😀'],
  ['html', '<b>'],
  ['negative-huge', 'x > -9223372036854775808'],
  ['over-limit', 'x^2 < 1000000001'],
  ['limit', 'x^2 < 1000000000'],
  ['formula-in-atom', 'P ∧ Q'],
]) {
  test(`review §2.1: condition ${name} never crashes and recovers`, async ({ app }) => {
    await app.open(LABS);
    await app.fill(id('a-atom-P'), text);
    await app.page.waitForTimeout(60);
    const shown = (await app.byTestId(id('a-list')).count()) + (await app.byTestId(id('a-atom-P-error')).count());
    expect(shown).toBeGreaterThan(0);
    expect(await overflow(app)).toEqual([]);
    await app.fill(id('a-atom-P'), '4 | x');
    await expect.poll(() => app.text(id('a-list'))).toBe('{0, 4, 8, 12, 16, 20}');
    await app.expectClean();
  });
}

for (const [name, lo, hi] of [
  ['both-huge', '-99999999999999999999', '99999999999999999999'],
  ['reversed', '5', '-5'],
  ['limit', '-1000000000', '-999998000'],
  ['width-2001', '0', '2000'],
  ['width-2002', '0', '2001'],
  ['plus', '+3', '+9'],
  ['spaces', ' 3 ', ' 9 '],
]) {
  test(`review §2.1: window ${name}`, async ({ app }) => {
    await app.open(LABS);
    await app.byTestId(id('win-z')).click();
    await app.fill(id('lo'), lo);
    await app.fill(id('hi'), hi);
    await app.page.waitForTimeout(60);
    const a = await app.byTestId(id('win-error')).count();
    const b = await app.byTestId(id('verdict')).count();
    expect(a + b).toBeGreaterThan(0);
    expect(await overflow(app)).toEqual([]);
    await app.expectClean();
  });
}

test('review §2.1: rapid clicks on window toggles and chips keep a consistent state', async ({ app }) => {
  await app.open(LABS);
  for (let i = 0; i < 40; i++) {
    await app.byTestId(id(i % 2 ? 'win-z' : 'win-n')).click();
    await app.byTestId(id(`a-chip-${i % 8}`)).click();
    await app.byTestId(id(`b-chip-${(i * 3) % 8}`)).click();
  }
  await expect(app.byTestId(id('verdict'))).toBeVisible();
  await app.byTestId(id('win-n')).click();
  await app.fill(id('hi'), '20');
  await app.byTestId(id('a-chip-0')).click();
  await app.byTestId(id('b-chip-1')).click();
  await expect.poll(() => app.text(id('a-list'))).toBe('{0, 4, 8, 12, 16, 20}');
  await expect(app.byTestId(id('verdict'))).toContainText('A ⊆ B');
  await app.expectClean();
});

test('review §2.1: why panel and KaTeX on witness, definition lines, screenshot', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('a-atom-P'), '2 | x');
  await app.fill(id('b-atom-P'), '4 | x');
  await expect(app.byTestId(id('verdict'))).toContainText('A ⊈ B');
  await expect(app.byTestId(id('why'))).toContainText('x = 2');
  await expect(app.byTestId(id('why'))).toContainText('4 | x');
  // the definition lines are KaTeX, with no error nodes
  await expect(app.byTestId(id('a-def')).locator('.katex')).toHaveCount(1);
  expect(await app.page.locator('.katex-error').count()).toBe(0);
  const def = await app.text(id('a-def'));
  expect(def).not.toMatch(/\\|\$/);
  await app.screenshot('review-s2_1-witness');
  await app.expectClean();
});

test('review §2.1: lesson, puzzles and practice pages render with no TeX errors', async ({ app }) => {
  for (const r of ['#/s/2.1', '#/s/2.1/labs', '#/s/2.1/puzzles', '#/s/2.1/practice']) {
    await app.open(r);
    await expect(app.byTestId('section-title')).toBeVisible();
    expect(await app.page.locator('.katex-error').count()).toBe(0);
    await app.expectNoRawDollar();
  }
  // generated feedback must not show raw TeX commands outside math
  await app.open('#/s/2.1/practice');
  const q = app.byTestId('practice-element-or-subset');
  for (let i = 0; i < 6; i++) {
    await q.getByTestId('practice-check').click();
    const fb = await q.getByTestId('practice-feedback').innerText();
    expect(fb).not.toMatch(/\\[a-zA-Z{]/);
    await q.getByTestId('practice-new').click();
  }
});
