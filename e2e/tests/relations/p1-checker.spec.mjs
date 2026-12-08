import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/3.3/labs';
const C = 'partition-checker';
const Z = 'zn-tables';

async function openChecker(app) {
  await app.open(ROUTE, { waitFor: `[data-testid="${C}-input"]` });
}
async function setSize(app, n) {
  for (let i = 0; i < 9; i++) {
    const cur = Number(await app.byTestId(`${C}-size`).textContent());
    if (cur === n) return;
    await app.byTestId(`${C}-size-${cur < n ? 'inc' : 'dec'}`).click();
  }
}
const kinds = (app) => app.byTestId('partition-checker-result');

test('partition checker: a valid partition, then every violation named', async ({ app }) => {
  await openChecker(app);
  await setSize(app, 4);
  await app.fill(`${C}-input`, '{a, c}, {b}, {d}');
  await expect(kinds(app)).toHaveAttribute('data-verdict', 'yes');
  await expect(kinds(app)).toHaveAttribute('data-block-count', '3');
  for (const c of ['nonempty', 'subset', 'disjoint', 'union'])
    await expect(app.byTestId(`${C}-cond-${c}`)).toHaveAttribute('data-ok', 'true');
  await app.screenshot('partition-checker-valid');

  // all four violations at once: block 1 empty, block 2 sticks out (e), blocks 2 and 3 share b, d missing
  await app.fill(`${C}-input`, '{}, {a, b, e}, {b, c}');
  await expect(kinds(app)).toHaveAttribute('data-verdict', 'no');
  await expect(kinds(app)).toHaveAttribute('data-violation-count', '4');
  await expect(kinds(app)).toHaveAttribute('data-kinds', 'empty,not-subset,overlap,missing');
  const v = (k) => app.byTestId(`${C}-violation-${k}`);
  await expect(v(1)).toHaveAttribute('data-kind', 'empty');
  await expect(v(1)).toHaveAttribute('data-block', '1');
  await expect(v(2)).toHaveAttribute('data-kind', 'not-subset');
  await expect(v(2)).toHaveAttribute('data-block', '2');
  await expect(v(2)).toHaveAttribute('data-elem', 'e');
  await expect(v(3)).toHaveAttribute('data-kind', 'overlap');
  await expect(v(3)).toHaveAttribute('data-block', '2');
  await expect(v(3)).toHaveAttribute('data-block2', '3');
  await expect(v(3)).toHaveAttribute('data-elem', 'b');
  await expect(v(4)).toHaveAttribute('data-kind', 'missing');
  await expect(v(4)).toHaveAttribute('data-elem', 'd');
  await expect(v(1)).toContainText('is empty');
  await expect(v(3)).toContainText('overlap');
  for (const c of ['nonempty', 'subset', 'disjoint', 'union'])
    await expect(app.byTestId(`${C}-cond-${c}`)).toHaveAttribute('data-ok', 'false');
  await app.screenshot('partition-checker-violations');
});

test('partition checker: example buttons, duplicates, no blocks, size change', async ({ app }) => {
  await openChecker(app);
  for (const [slug, kind] of [
    ['overlap', 'overlap'],
    ['outside', 'not-subset'],
    ['missing', 'missing'],
    ['empty', 'empty'],
  ]) {
    await app.byTestId(`${C}-example-${slug}`).click();
    await expect(kinds(app)).toHaveAttribute('data-verdict', 'no');
    await expect(kinds(app)).toHaveAttribute('data-kinds', kind);
  }
  await app.byTestId(`${C}-example-valid`).click();
  await expect(kinds(app)).toHaveAttribute('data-verdict', 'yes');
  // a block written twice counts once
  await app.fill(`${C}-input`, '{a, c}, {b}, {d}, {c, a}');
  await expect(kinds(app)).toHaveAttribute('data-verdict', 'yes');
  // no blocks at all: every element is missing
  await app.fill(`${C}-input`, '');
  await expect(kinds(app)).toHaveAttribute('data-violation-count', '4');
  await expect(kinds(app)).toHaveAttribute('data-kinds', 'missing');
  // shrinking S makes d an element outside S
  await app.fill(`${C}-input`, '{a, c}, {b}, {d}');
  await setSize(app, 3);
  await expect(kinds(app)).toHaveAttribute('data-kinds', 'not-subset');
  await expect(app.byTestId(`${C}-violation-1`)).toHaveAttribute('data-elem', 'd');
  // n = 1
  await setSize(app, 1);
  await app.fill(`${C}-input`, '{a}');
  await expect(kinds(app)).toHaveAttribute('data-verdict', 'yes');
  await expect(app.byTestId(`${C}-size-dec`)).toHaveAttribute('aria-disabled', 'true');
});

test('partition checker: junk input is reported, then recovery; why panel', async ({ app }) => {
  await openChecker(app);
  await setSize(app, 3);
  for (const junk of ['abc', '{a', '{a}}', '{1, 2}', '{{a}, b}', '{ab}', 'x'.repeat(10000), '{'.repeat(5000)]) {
    await app.fill(`${C}-input`, junk);
    await expect(kinds(app)).toHaveAttribute('data-verdict', 'unreadable');
    await expect(app.byTestId(`${C}-input-error`)).toBeVisible();
  }
  await app.fill(`${C}-input`, '{a, b}, {c}');
  await expect(kinds(app)).toHaveAttribute('data-verdict', 'yes');
  await expect(app.byTestId(`${C}-input-error`)).toHaveCount(0);
  await expect(app.byTestId(`${C}-why`)).toBeVisible();
});

async function openZn(app) {
  await app.open(ROUTE, { waitFor: `[data-testid="${Z}-n"]` });
  await app.fill(`${Z}-n`, '6');
}
const cell = (op, a, b) => `${Z}-${op}-cell-${a}-${b}`;

test('zn tables: n = 6 addition and multiplication, zero divisors highlighted', async ({ app }) => {
  await openZn(app);
  await expect(app.byTestId(`${Z}-add`)).toHaveAttribute('data-n', '6');
  await expect(app.byTestId(`${Z}-add`).locator('tbody tr')).toHaveCount(6);
  await expect(app.byTestId(cell('add', 4, 5))).toHaveAttribute('data-value', '3');
  await expect(app.byTestId(cell('add', 0, 0))).toHaveAttribute('data-value', '0');
  await expect(app.byTestId(cell('mul', 3, 4))).toHaveAttribute('data-value', '0');
  await expect(app.byTestId(cell('mul', 3, 4))).toHaveAttribute('data-zero-divisor', 'true');
  await expect(app.byTestId(cell('mul', 2, 3))).toHaveAttribute('data-zero-divisor', 'true');
  await expect(app.byTestId(cell('mul', 0, 3))).toHaveAttribute('data-zero-divisor', 'false'); // [0] is not a zero divisor
  await expect(app.byTestId(cell('mul', 5, 5))).toHaveAttribute('data-value', '1');
  await expect(app.byTestId(cell('mul', 5, 5))).toHaveAttribute('data-zero-divisor', 'false');
  await expect(app.byTestId(`${Z}-zero-divisors`)).toHaveAttribute('data-elements', '2,3,4');
  await expect(app.byTestId(`${Z}-zero-divisors`)).toContainText('extra, not in the notes');
  // clicking a cell shows the computation
  await app.byTestId(cell('mul', 3, 4)).click();
  await expect(app.byTestId(`${Z}-detail`)).toHaveAttribute('data-value', '0');
  await expect(app.byTestId(`${Z}-detail`)).toContainText('3 · 4 = 12');
  await app.byTestId(cell('add', 4, 5)).click();
  await expect(app.byTestId(`${Z}-detail`)).toHaveAttribute('data-op', 'add');
  await expect(app.byTestId(`${Z}-detail`)).toContainText('= [3] in ℤ_6');
  await app.screenshot('zn-tables-6');
});

test('zn tables: prime n has no zero divisors, n = 1 and n = 12, errors recover', async ({ app }) => {
  await openZn(app);
  await app.fill(`${Z}-n`, '7');
  await expect(app.byTestId(`${Z}-zero-divisors`)).toHaveAttribute('data-count', '0');
  await expect(app.byTestId(`${Z}-mul`).locator('[data-zero-divisor="true"]')).toHaveCount(0);
  await app.fill(`${Z}-n`, '1');
  await expect(app.byTestId(cell('add', 0, 0))).toHaveAttribute('data-value', '0');
  await expect(app.byTestId(`${Z}-add`).locator('tbody tr')).toHaveCount(1);
  await app.fill(`${Z}-n`, '12');
  await expect(app.byTestId(`${Z}-add`).locator('tbody tr')).toHaveCount(12);
  await expect(app.byTestId(cell('mul', 11, 11))).toHaveAttribute('data-value', '1');
  await expect(app.byTestId(`${Z}-zero-divisors`)).toHaveAttribute('data-elements', '2,3,4,6,8,9,10');
  for (const bad of ['', '0', '-3', '13', 'abc', '2.5', '1e1', '9'.repeat(30)]) {
    await app.fill(`${Z}-n`, bad);
    await expect(app.byTestId(`${Z}-n-error`)).toBeVisible();
    await expect(app.byTestId(`${Z}-add`)).toHaveCount(0);
  }
  await app.fill(`${Z}-n`, '5');
  await expect(app.byTestId(`${Z}-n-error`)).toHaveCount(0);
  await expect(app.byTestId(cell('mul', 2, 3))).toHaveAttribute('data-value', '1');
  await expect(app.byTestId(`${Z}-why`)).toBeVisible();
});

test('zn tables: a picked cell outside a smaller table is dropped', async ({ app }) => {
  await openZn(app);
  await app.byTestId(cell('mul', 5, 5)).click();
  await app.fill(`${Z}-n`, '3');
  await expect(app.byTestId(`${Z}-detail`)).toContainText('Click a cell');
});

test('practice G3.4: arithmetic modulo n, keyboard only', async ({ app }) => {
  await app.open('#/s/3.3/practice', { waitFor: '[data-testid="practice-zn-arithmetic"]' });
  const gen = app.byTestId('practice-zn-arithmetic');
  for (let round = 0; round < 5; round++) {
    const input = gen.getByTestId('practice-input');
    const feedback = gen.getByTestId('practice-feedback');
    await input.fill('abc');
    await input.press('Enter');
    await expect(feedback).toContainText('Could not read');
    // -1 is never a representative
    await input.fill('-1');
    await input.press('Enter');
    await expect(feedback).toContainText('Not quite');
    const m = /The answer is (\d+)/.exec(await feedback.innerText());
    expect(m).not.toBeNull();
    await input.fill(m[1]);
    await input.press('Enter');
    await expect(feedback).toContainText('Correct');
    if (round === 0) await app.screenshot('practice-zn-arithmetic');
    await gen.getByTestId('practice-new').click();
  }
});

test('partition checker: keyboard only, focus stays on the size button at the limit', async ({ app }) => {
  await openChecker(app);
  await app.byTestId(`${C}-size-inc`).focus();
  for (let i = 0; i < 6; i++) await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${C}-size`)).toHaveText('7');
  await expect(app.byTestId(`${C}-size-inc`)).toHaveAttribute('aria-disabled', 'true');
  await expect(app.byTestId(`${C}-size-inc`)).toBeFocused();
  await app.page.keyboard.press('Shift+Tab');
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${C}-size`)).toHaveText('6');
  // the screen-reader text "(fails)" / "(holds)" takes no room on the page
  await app.byTestId(`${C}-example-overlap`).focus();
  await app.page.keyboard.press('Space');
  await expect(app.byTestId(`${C}-cond-disjoint`)).toHaveAttribute('data-ok', 'false');
  const box = await app.byTestId(`${C}-cond-disjoint`).getByText('(fails)').boundingBox();
  expect(box.width).toBeLessThanOrEqual(1);
});

test('zn tables: each table is one tab stop, arrows move, Enter picks a cell', async ({ app }) => {
  await openZn(app);
  const stops = await app.byTestId(`${Z}-add`).locator('button[tabindex="0"]').count();
  expect(stops).toBe(1);
  await app.byTestId(cell('mul', 0, 0)).focus();
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(cell('mul', 2, 1))).toBeFocused();
  await app.page.keyboard.press('End');
  await expect(app.byTestId(cell('mul', 2, 5))).toBeFocused();
  await app.page.keyboard.press('ArrowRight'); // clamps, no wrap
  await expect(app.byTestId(cell('mul', 2, 5))).toBeFocused();
  await app.page.keyboard.press('Home');
  await app.page.keyboard.press('ArrowUp');
  await app.page.keyboard.press('ArrowUp');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(cell('mul', 0, 0))).toBeFocused();
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${Z}-detail`)).toHaveAttribute('data-op', 'mul');
  await expect(app.byTestId(`${Z}-detail`)).toHaveAttribute('data-a', '3');
  await expect(app.byTestId(`${Z}-detail`)).toHaveAttribute('data-b', '3');
  await expect(app.byTestId(`${Z}-detail`)).toHaveAttribute('data-value', '3');
  // shrinking the table never leaves the table without a tab stop
  await app.fill(`${Z}-n`, '2');
  await expect(app.byTestId(`${Z}-mul`).locator('button[tabindex="0"]')).toHaveCount(1);
  await app.screenshot('zn-tables-keyboard');
});
