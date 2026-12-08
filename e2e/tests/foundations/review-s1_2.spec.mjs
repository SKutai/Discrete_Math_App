// d2 review of the §1.2 lab "Absolute value and triangle inequality" (abs-triangle):
// strange input, keyboard only, layout overflow, correctness of the displayed numbers and the "why".
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.2/labs';

async function overflow(app) {
  return app.page.evaluate(() => {
    const doc = document.documentElement;
    const bad = [];
    const sel = '[data-testid="abs-triangle-line"], [data-testid="abs-triangle-bars"], [data-testid="lab-abs-triangle"] aside.why, .lab-results, .lab-error, .controls, [data-testid="abs-triangle-lemma"], [data-testid="abs-triangle-verdict"]';
    for (const el of document.querySelectorAll(sel)) {
      if (el.scrollWidth > el.clientWidth + 1) bad.push(`${el.className.baseVal ?? el.className}[${el.dataset.testid || ''}]: scroll ${el.scrollWidth} > client ${el.clientWidth}`);
    }
    if (doc.scrollWidth > doc.clientWidth + 1) bad.push(`page scrolls horizontally ${doc.scrollWidth} > ${doc.clientWidth}`);
    // text inside the two SVGs must stay inside their viewBox
    for (const id of ['abs-triangle-line', 'abs-triangle-bars']) {
      const svg = document.querySelector(`[data-testid="${id}"]`);
      if (!svg) continue;
      const box = svg.getBoundingClientRect();
      for (const t of svg.querySelectorAll('text')) {
        const b = t.getBoundingClientRect();
        if (b.left < box.left - 1 || b.right > box.right + 1) bad.push(`${id}: text "${t.textContent}" outside svg (${Math.round(b.left - box.left)}, ${Math.round(b.right - box.right)})`);
      }
    }
    return bad;
  });
}

const cases = [
  ['empty-x', '', '5'],
  ['empty-y', '5', ''],
  ['spaces', '   ', '5'],
  ['letters', 'abc', '5'],
  ['one-over-zero', '1/0', '5'],
  ['y-one-over-zero', '5', '1/0'],
  ['minus-zero', '-0', '-0'],
  ['minus-zero-and-neg', '-0', '-4'],
  ['plus', '+7', '+3'],
  ['unicode-minus', '−7', '3'],
  ['inner-space', '1 000', '3'],
  ['spaces-around', '  2  ', '  -3 '],
  ['decimal-neg', '-0.25', '0.75'],
  ['double-minus', '--5', '3'],
  ['hex', '0x10', '3'],
  ['sci', '1e5', '3'],
  ['25-digit', '1234567890123456789012345', '-7'],
  ['25-digit-both', '1234567890123456789012345', '-9876543210987654321098765'],
  ['30-digit', '9'.repeat(30), '-' + '9'.repeat(30)],
  ['31-digit', '9'.repeat(31), '1'],
  ['tiny-fraction', '1/' + '9'.repeat(30), '-1/' + '9'.repeat(29)],
  ['big-fractions', '7'.repeat(29) + '/3', '-' + '1'.repeat(29) + '/7'],
  ['zero-zero', '0', '0'],
  ['half-minus-half', '1/2', '-1/2'],
  ['fraction-neg-den', '1/-2', '3/-4'],
];

for (const [name, x, y] of cases) {
  test(`review: x=${JSON.stringify(x.slice(0, 20))} y=${JSON.stringify(y.slice(0, 20))} (${name}) shows a result or an error, no overflow`, async ({ app }) => {
    await app.open(ROUTE);
    await app.fill('abs-triangle-x', x);
    await app.fill('abs-triangle-y', y);
    await app.page.waitForTimeout(150);
    const err = await app.byTestId('abs-triangle-error').count();
    const ok = await app.byTestId('abs-triangle-verdict').count();
    expect(err + ok, 'exactly one of error / verdict').toBe(1);
    if (ok) {
      await expect(app.byTestId('lab-abs-triangle').locator('aside.why')).toBeVisible();
      await expect(app.byTestId('abs-triangle-why-text')).not.toBeEmpty();
      await expect(app.byTestId('abs-triangle-line')).toBeVisible();
      await expect(app.byTestId('abs-triangle-bars')).toBeVisible();
    } else {
      await expect(app.byTestId('abs-triangle-error')).toHaveAttribute('role', 'alert');
      const msg = await app.text('abs-triangle-error');
      expect(msg.length).toBeGreaterThan(10);
      expect(msg).not.toMatch(/panic|undefined|NaN|\[object/i);
    }
    expect(await overflow(app)).toEqual([]);
    await app.expectNoRawDollar();
    await app.screenshot(`review-s1_2-${name}`);
    await app.expectClean();
  });
}

test('review: displayed numbers and the why agree with BigInt arithmetic (integers -12..12 sample)', async ({ app }) => {
  await app.open(ROUTE);
  const vals = [-12, -7, -1, 0, 1, 3, 12];
  const strip = (t) => t.replace(/[^\d]/g, '');
  for (const x of vals) {
    for (const y of vals) {
      await app.fill('abs-triangle-x', String(x));
      await app.fill('abs-triangle-y', String(y));
      const lhs = Math.abs(x + y), rhs = Math.abs(x) + Math.abs(y);
      await expect.poll(async () => strip(await app.text('abs-triangle-lhs')) + '|' + strip(await app.text('abs-triangle-rhs')) + '|' + strip(await app.text('abs-triangle-gap'))).toBe(`${lhs}|${rhs}|${rhs - lhs}`);
      const v = await app.text('abs-triangle-verdict');
      if (x * y >= 0) expect(v, `x=${x} y=${y}`).toContain('equal, because');
      else {
        expect(v, `x=${x} y=${y}`).toContain('strictly less');
        expect(v).toContain(`= ${rhs - lhs}.`);
      }
      const c = await app.text('abs-triangle-case');
      const exp = x >= 0 && y >= 0 ? 'Case 1' : x < 0 && y < 0 ? 'Case 2' : 'Case 3';
      expect(c, `x=${x} y=${y}`).toContain(exp);
      if (exp === 'Case 3') expect(c.includes('swapped')).toBe(x < 0);
      const why = await app.byTestId('lab-abs-triangle').locator('aside.why').innerText();
      if (x >= 0) expect(why).toContain(`|x| = x = ${x}`);
      else expect(why).toMatch(new RegExp(`\\|x\\| = [−-]x = ${-x}`));
      if (x * y < 0) expect(why).toContain('opposite signs');
      else expect(why).toContain('do not have opposite signs');
      // |xy| = |x||y| line
      const p = await app.text('abs-triangle-product');
      expect(p).toContain(`|xy| = ${Math.abs(x * y)} and |x|·|y| = ${Math.abs(x) * Math.abs(y)}`);
    }
  }
  await app.expectClean();
});

test('review: why for a fraction pair is exact (-7/4, 1/2)', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('abs-triangle-x', '-7/4');
  await app.fill('abs-triangle-y', '1/2');
  const why = app.byTestId('lab-abs-triangle').locator('aside.why');
  await expect(why).toContainText('7/4');
  await expect(why).toContainText(/x \+ y = [−-]5\/4 < 0/);
  await expect(why).toContainText(/\|x \+ y\| = 7\/4 − 1\/2 = 5\/4/);
  await expect(why).toContainText(/2·1\/2 = 1/);
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('= 2·1/2 = 1.');
});

test('review: keyboard only (select, type, Tab) updates the verdict', async ({ app }) => {
  await app.open(ROUTE);
  const kb = app.page.keyboard;
  await app.byTestId('abs-triangle-x').focus();
  await kb.press('ControlOrMeta+a');
  await kb.type('-5');
  await kb.press('Tab');
  await expect(app.byTestId('abs-triangle-y')).toBeFocused();
  await kb.press('ControlOrMeta+a');
  await kb.type('2');
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('strictly less');
  await expect.poll(() => app.text('abs-triangle-gap')).toMatch(/4/);
  // partial entry "-" must not wipe the field
  await kb.press('ControlOrMeta+a');
  await kb.type('-');
  await expect(app.byTestId('abs-triangle-error')).toBeVisible();
  await expect(app.byTestId('abs-triangle-y')).toHaveValue('-');
  await kb.type('2');
  await expect(app.byTestId('abs-triangle-error')).toHaveCount(0);
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('equal');
  await app.screenshot('review-s1_2-keyboard');
  await app.expectClean();
});

test('review: "-0" is zero (no minus sign shown, equality)', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('abs-triangle-x', '-0');
  await app.fill('abs-triangle-y', '-3');
  await expect(app.byTestId('abs-triangle-verdict')).toContainText('equal');
  const why = await app.byTestId('lab-abs-triangle').locator('aside.why').innerText();
  expect(why).not.toMatch(/[−-]0\b/);
  await expect(app.byTestId('abs-triangle-case')).toContainText('Case 3 of Proposition 1.2.1.1 (x ≥ 0 > y)');
});

// FINDING d2-A (minor): at 390 px wide the page must not scroll horizontally. Un-skip after the fix is checked.
test.skip('review: narrow viewport keeps the lab inside the page [finding d2-A]', async ({ app }) => {
  await app.page.setViewportSize({ width: 390, height: 800 });
  try {
    await app.open(ROUTE);
    await app.fill('abs-triangle-x', '123456789/7');
    await app.fill('abs-triangle-y', '-98765/3');
    await app.page.waitForTimeout(150);
    await app.screenshot('review-s1_2-narrow');
    const bad = await overflow(app);
    console.log('NARROW overflow:', JSON.stringify(bad));
    expect(bad).toEqual([]);
  } finally {
    await app.page.setViewportSize({ width: 1280, height: 900 });
  }
});
