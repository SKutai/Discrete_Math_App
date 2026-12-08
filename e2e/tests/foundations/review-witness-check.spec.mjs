// Independent review of the §1.4 Witness checker: strange input, keyboard, overflow.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.4/labs';
const strange = ['', '   ', 'abc', '1/0', '-0', '+7', '−7', '1 000', '1.5', '--5', '0x10', '1234567890123456789012345', '9223372036854775807', '-9223372036854775808', 'x'.repeat(200)];

async function overflow(app) {
  return app.page.evaluate(() => {
    const lab = document.querySelector('[data-testid="lab-witness-check"]');
    const bad = [];
    for (const el of lab ? [lab, ...lab.querySelectorAll('*')] : []) {
      if (el.offsetParent === null) continue;
      if (el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el).display !== 'inline' && !el.closest('.katex') && el.tagName !== 'INPUT') {
        bad.push(`${el.tagName}[${el.dataset.testid || ''}] ${el.scrollWidth}>${el.clientWidth}`);
      }
    }
    if (document.documentElement.scrollWidth > document.documentElement.clientWidth + 1) bad.push('page h-scroll');
    return bad.slice(0, 8);
  });
}

async function oneOf(app, ids, label) {
  let n = 0;
  for (const id of ids) n += await app.byTestId(id).count();
  expect(n, label).toBe(1);
  for (const id of ids) {
    if (id.endsWith('error') && (await app.byTestId(id).count())) {
      const t = await app.text(id);
      expect(t.length).toBeGreaterThan(10);
      expect(t).not.toMatch(/undefined|NaN|panick|\[object/i);
    }
  }
}

for (const text of strange) {
  test(`review: ${JSON.stringify(text.slice(0, 12))} in every field`, async ({ app }) => {
    await app.open(ROUTE);
    await app.byTestId('witness-check-tab-composite').check();
    await app.fill('witness-check-cand-n', text);
    await app.fill('witness-check-cand-bound', text);
    await app.byTestId('witness-check-cand-check').click();
    await oneOf(app, ['witness-check-cand-error', 'witness-check-cand-verdict'], 'cand');
    expect(await overflow(app)).toEqual([]);

    await app.byTestId('witness-check-tab-multiple').check();
    await app.fill('witness-check-lcm-n', text);
    await app.fill('witness-check-lcm-m', text);
    await app.byTestId('witness-check-lcm-check').click();
    await oneOf(app, ['witness-check-lcm-error', 'witness-check-lcm-result'], 'lcm');
    await app.fill('witness-check-lcm-n', '40');
    await app.byTestId('witness-check-lcm-check').click();
    expect(await overflow(app)).toEqual([]);

    await app.byTestId('witness-check-tab-remainder').check();
    for (const any of [false, true]) {
      await app.byTestId(any ? 'witness-check-rep-any' : 'witness-check-rep-ranged').check();
      await app.fill('witness-check-rep-m', text);
      await app.fill('witness-check-rep-n', text);
      await app.fill('witness-check-rep-window', text);
      await app.byTestId('witness-check-rep-check').click();
      await oneOf(app, ['witness-check-rep-error', 'witness-check-rep-verdict'], 'rep');
      expect(await overflow(app)).toEqual([]);
    }
    await app.expectClean();
  });
}

test('review: values, extremes and keyboard', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('witness-check-cand-n', '999999999989');
  await app.byTestId('witness-check-cand-n').press('Enter');
  await expect(app.byTestId('witness-check-cand-check2')).toContainText('prime');
  await app.fill('witness-check-cand-n', '1000000000000');
  await app.byTestId('witness-check-cand-n').press('Enter');
  await expect(app.byTestId('witness-check-cand-verdict')).toContainText('is a witness');
  await app.fill('witness-check-cand-n', '1000000000001');
  await app.byTestId('witness-check-cand-n').press('Enter');
  await expect(app.byTestId('witness-check-cand-error')).toBeVisible();
  for (const [n, txt] of [['0', 'neither'], ['1', 'neither'], ['−5', 'neither']]) {
    await app.fill('witness-check-cand-n', n);
    await app.byTestId('witness-check-cand-n').press('Enter');
    await expect(app.byTestId('witness-check-cand-check2')).toContainText(txt);
    await expect(app.byTestId('witness-check-cand-verdict')).toContainText('not a witness');
  }
  await app.screenshot('review-witness-check-cand');

  // arrow keys cycle the claims
  await app.byTestId('witness-check-tab-composite').focus();
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId('witness-check-tab-remainder')).toBeChecked();
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId('witness-check-tab-multiple')).toBeChecked();

  await app.fill('witness-check-lcm-n', '40');
  await app.fill('witness-check-lcm-m', '0');
  await app.byTestId('witness-check-lcm-m').press('Enter');
  await expect(app.byTestId('witness-check-lcm-result')).toContainText('5342931457063200');
  await expect(app.byTestId('witness-check-lcm-cand')).toContainText('works');
  await app.fill('witness-check-lcm-m', '9223372036854775807');
  await app.byTestId('witness-check-lcm-m').press('Enter');
  await expect(app.byTestId('witness-check-lcm-cand')).toContainText('does not divide');
  await app.screenshot('review-witness-check-lcm');

  await app.byTestId('witness-check-tab-remainder').check();
  await app.fill('witness-check-rep-m', '-9223372036854775808');
  await app.fill('witness-check-rep-n', '1');
  await app.byTestId('witness-check-rep-ranged').check();
  await app.byTestId('witness-check-rep-check').click();
  await expect(app.byTestId('witness-check-rep-verdict')).toContainText('No pair');
  await app.byTestId('witness-check-rep-any').check();
  await app.byTestId('witness-check-rep-check').click();
  await expect(app.byTestId('witness-check-rep-error')).toBeVisible();
  await app.fill('witness-check-rep-m', '7');
  await app.fill('witness-check-rep-n', '1');
  await app.fill('witness-check-rep-window', '1000');
  await app.byTestId('witness-check-rep-check').click();
  await expect(app.byTestId('witness-check-rep-verdict')).toContainText('2001 pairs');
  expect(await overflow(app)).toEqual([]);
  await app.screenshot('review-witness-check-rep');
  await app.expectClean();
});

test('review: tab panels hidden panels are not reachable and why text follows the tab', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId('witness-check-cand-n')).toBeVisible();
  await expect(app.byTestId('witness-check-lcm-n')).toBeHidden();
  await app.byTestId('witness-check-tab-remainder').check();
  await expect(app.byTestId('witness-check-cand-n')).toBeHidden();
  await expect(app.byTestId('witness-check-rep-m')).toBeVisible();
});
