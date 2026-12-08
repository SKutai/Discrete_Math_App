// RF review of the §1.5 truth-table workbench: strange input, rapid clicks, Unicode, overflow, KaTeX.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/1.5/labs';
const P = 'truth-table-workbench';
const id = (s) => `${P}-${s}`;

async function overflow(app) {
  return app.page.evaluate(() => {
    const doc = document.documentElement;
    const bad = [];
    for (const el of document.querySelectorAll(`[data-testid="${'truth-table-workbench'}-table"], .lab-error, aside.why`)) {
      if (el.scrollWidth > el.clientWidth + 1) bad.push(`${el.className || el.tagName}: ${el.scrollWidth} > ${el.clientWidth}`);
    }
    if (doc.scrollWidth > doc.clientWidth + 1) bad.push(`page scrolls horizontally ${doc.scrollWidth} > ${doc.clientWidth}`);
    return bad;
  });
}

const junk = [
  ['empty', ''],
  ['spaces', '     '],
  ['long-valid', 'P ∨ '.repeat(80) + 'P'],
  ['too-long', 'P ∧ '.repeat(120) + 'Q'],
  ['unbalanced-open', '((((P ∧ Q)'],
  ['unbalanced-close', 'P ∧ Q))))'],
  ['mixed-brackets', '(P ∧ Q]'],
  ['deep', '('.repeat(200) + 'P' + ')'.repeat(200)],
  ['emoji', 'P ∧ 😀 ∨ 🚀'],
  ['rtl', 'P ∧ ‮Q'],
  ['combining', 'Ṕ ⇒ Q'],
  ['greek', 'Ρ ⇒ Q'],
  ['fullwidth', 'Ｐ ⇒ Ｑ'],
  ['six-vars', 'A ∧ B ∧ C ∧ D ∧ E ∧ G'],
  ['twelve-vars', 'A ∧ B ∧ C ∧ D ∧ E ∧ G ∧ H ∧ I ∧ J ∧ K ∧ L ∧ M'],
  ['html', '<script>alert(1)</script>'],
  ['nul', 'P\u0000Q'],
  ['keywords', 'not P and Q'],
  ['all-constants', 'T ⇒ F'],
  ['chain', 'P ⇒ Q ⇒ R'],
  ['lowercase', 'p ∧ q'],
  ['star', '***'],
];

for (const [name, text] of junk) {
  test(`review: input ${name} never crashes, shows a message or a table`, async ({ app }) => {
    await app.open(LABS);
    await app.fill(id('input'), text);
    await app.page.waitForTimeout(80);
    const err = await app.byTestId(id('error')).count();
    const errTable = await app.byTestId(id('error-table')).count();
    const rows = await app.page.locator(`[data-testid^="${P}-row-"]`).count();
    const empty = text.trim() === '';
    expect(err + errTable + (rows > 0 ? 1 : 0) + (empty ? 1 : 0), `something is shown for ${name}`).toBeGreaterThan(0);
    expect(await overflow(app)).toEqual([]);
    await expect(app.byTestId('section-title')).toBeVisible();
    await app.expectClean();
  });
}

test('review: a typed dollar sign and TeX are shown as plain text, never as TeX', async ({ app }) => {
  await app.open(LABS);
  for (const t of ['$P ∧ Q$', '\\frac{1}{0} \\end{array} $$ P']) {
    await app.fill(id('input'), t);
    await expect(app.byTestId(id('error'))).toBeVisible();
    expect(await app.page.locator('.katex-error').count()).toBe(0);
    expect(await overflow(app)).toEqual([]);
  }
  await app.fill(id('input'), 'P ∧ Q'); // recover before the end-of-test sweep
  await expect(app.byTestId(id('error'))).toHaveCount(0);
});

test('review: a 300-character valid input still gives a table, and errors stay readable', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), 'P ∨ '.repeat(74) + 'P'); // < 300 chars
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(2);
  await app.screenshot('review-s1_5-long');
  await app.fill(id('input'), 'P ∨ '.repeat(150) + 'P');
  await expect(app.byTestId(id('error'))).toBeVisible();
  expect((await app.byTestId(id('error')).locator('p').first().innerText()).length).toBeLessThan(300);
  expect(await overflow(app)).toEqual([]);
});

test('review: rapid clicks on every control leave the lab consistent', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), '(P ⇒ Q) ∧ (Q ⇒ R)');
  for (let i = 0; i < 25; i++) {
    await app.byTestId(id('next')).click({ force: true });
    await app.byTestId(id('order-notes')).click();
    await app.byTestId(id('order-standard')).click();
    await app.byTestId(id('quiz-toggle')).click();
    await app.byTestId(id('start-over')).click();
  }
  await app.byTestId(id('show-all')).click();
  // quiz toggled 25 times: on. Switch it off, rows must be 8 and head fully shown.
  await app.byTestId(id('quiz-toggle')).click();
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(8);
  await expect(app.byTestId(id('head-2'))).toBeVisible();
  await app.expectClean();
});

test('review: quiz answers key by assignment when the row order changes', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), 'P ∧ Q ∧ R');
  await app.byTestId(id('quiz-toggle')).click();
  // answer row TTT (index 0) correctly with T, in standard order
  await app.byTestId(id('quiz-0')).click();
  await app.byTestId(id('order-notes')).click();
  // TTT is still row 0 in notes order; answer the rows with F for the rest by keyboard
  for (let i = 1; i < 8; i++) {
    await app.byTestId(id(`quiz-${i}`)).focus();
    await app.page.keyboard.press('f');
  }
  await app.byTestId(id('check')).click();
  await expect(app.page.locator('[data-state="wrong"]')).toHaveCount(0);
  await expect(app.byTestId(id('quiz-result'))).toContainText(/right|correct|all/i);
  // now move FTT-type rows: switch order, answers stay with their assignment
  await app.byTestId(id('order-standard')).click();
  await app.byTestId(id('check')).click();
  await expect(app.page.locator('[data-state="wrong"]')).toHaveCount(0);
  // fill a wrong T in a row that moves between orders
  await app.byTestId(id('order-notes')).click();
  await app.byTestId(id('quiz-3')).focus(); // FTT in notes order
  await app.page.keyboard.press('t');
  await app.byTestId(id('check')).click();
  await expect(app.page.locator('[data-state="wrong"]')).toHaveCount(1);
  await expect(app.byTestId(id('row-3'))).toHaveAttribute('data-assignment', 'FTT');
  await app.byTestId(id('order-standard')).click();
  await app.byTestId(id('check')).click();
  await expect(app.page.locator('[data-state="wrong"]')).toHaveCount(1);
  await expect(app.page.locator('[data-state="wrong"]').first().locator('xpath=ancestor::tr')).toHaveAttribute('data-assignment', 'FTT');
});

test('review: why panel text and KaTeX render for several formulas; screenshot', async ({ app }) => {
  await app.open(LABS);
  for (const f of ['P ⇒ (Q ∨ R)', '∼(P ∧ Q) ⇔ (∼P ∨ ∼Q)', '(P ⇒ Q) ∧ (Q ⇒ R) ⇒ (P ⇒ R)', 'T', 'P ∧ ∼P']) {
    await app.fill(id('input'), f);
    await expect(app.byTestId(id('error'))).toHaveCount(0);
    await app.byTestId(id('row-0')).hover();
    await expect(app.byTestId(id('why-row'))).toBeVisible();
    expect(await app.page.locator('.katex-error').count()).toBe(0);
  }
  await app.fill(id('input'), '(P ⇒ Q) ∧ (Q ⇒ R) ⇒ (P ⇒ R)');
  await app.byTestId(id('row-3')).hover();
  const why = await app.text(id('why'));
  expect(why).not.toMatch(/undefined|NaN|\[object/);
  await app.screenshot('review-s1_5-why');
  await app.expectClean();
});

test('review: palette buttons build a parseable formula; no ASCII-only characters in headers', async ({ app }) => {
  await app.open(LABS);
  await app.fill(id('input'), '');
  for (const k of ['not', 'open', 'p', 'and', 'q', 'close', 'implies', 'r']) {
    await app.byTestId(id(`palette-${k}`)).click();
  }
  await expect(app.byTestId(id('error'))).toHaveCount(0);
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(8);
  const html = await app.page.locator(`[data-testid="${P}-table"]`).innerHTML();
  expect(html).not.toMatch(/¬|↔|>1<|>0</);
});

test('review: Enter in the input does not reload or crash', async ({ app }) => {
  await app.open(LABS);
  await app.typeEnter(id('input'), 'P ⇔ Q');
  await expect(app.page.locator(`[data-testid^="${P}-row-"]`)).toHaveCount(4);
  await app.expectClean();
});

test('review: lesson page renders every table without KaTeX errors', async ({ app }) => {
  await app.open('#/s/1.5');
  await expect(app.page.locator('.katex-error')).toHaveCount(0);
  const n = await app.page.locator('.katex').count();
  expect(n).toBeGreaterThan(80);
  await app.expectClean();
});
