import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.2/labs';
const P = 'recurrence-closed-form-';

test('recurrence lab: g(n) = 2^n + 1 agrees for n = 1..10 and the step at n = 6 uses indices 5 and 4', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId(`${P}input-upto`)).toHaveValue('10');
  await expect(app.byTestId(`${P}pick-two-pow-plus-one`)).toHaveAttribute('aria-pressed', 'true');
  await expect(app.byTestId(`${P}recurrence`)).toBeVisible();
  await expect(app.byTestId(`${P}closed`)).toBeVisible();
  await expect(app.byTestId(`${P}source`)).toContainText('Proposition 4.2.0.3');
  // exact displayed answers: g_10 = 2^10 + 1 = 1025 from both columns
  await expect.poll(() => app.text(`${P}rec-10`)).toBe('1025');
  await expect.poll(() => app.text(`${P}closed-10`)).toBe('1025');
  await expect.poll(() => app.text(`${P}rec-4`)).toBe('17');
  await expect(app.byTestId(`${P}row-1`)).toHaveAttribute('data-base', 'true');
  await expect(app.byTestId(`${P}row-2`)).toHaveAttribute('data-base', 'true');
  await expect(app.byTestId(`${P}row-3`)).toHaveAttribute('data-base', 'false');
  await expect(app.byTestId(`${P}verdict`)).toHaveAttribute('data-first-mismatch', 'none');
  await expect(app.byTestId(`${P}verdict`)).toContainText('agrees');
  await expect(app.byTestId(`${P}proof`)).toHaveAttribute('data-bases-ok', 'true');
  await expect(app.byTestId(`${P}proof`)).toHaveAttribute('data-first-bad-step', 'none');
  // the first step is selected by default: n = 3 uses 2 and 1
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '3');
  await app.byTestId(`${P}pick-n-6`).click();
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '6');
  await expect(app.byTestId(`${P}step-uses`)).toHaveAttribute('data-k', '5');
  await expect(app.byTestId(`${P}step-uses`)).toHaveAttribute('data-k-minus-1', '4');
  await expect(app.byTestId(`${P}step-uses`)).toContainText('k = 5');
  await expect(app.byTestId(`${P}step-values`)).toContainText('g₆ = 3·g₅ + (-2)·g₄ = 3·33 + (-2)·17 = 65');
  await expect(app.byTestId(`${P}step-verdict`)).toHaveAttribute('data-holds', 'true');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await app.screenshot('induction-recurrence-default');
  await app.expectClean();
});

test('recurrence lab: the wrong claim 2^n - 1 passes both base cases and fails at n = 2', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}pick-wrong-claim`).click();
  await expect(app.byTestId(`${P}pick-wrong-claim`)).toHaveAttribute('aria-pressed', 'true');
  await expect(app.byTestId(`${P}verdict`)).toHaveAttribute('data-first-mismatch', '2');
  await expect(app.byTestId(`${P}verdict`)).toContainText('recurrence gives 1, the claimed formula gives 3');
  await expect(app.byTestId(`${P}row-0`)).toHaveAttribute('data-match', 'true');
  await expect(app.byTestId(`${P}row-1`)).toHaveAttribute('data-match', 'true');
  await expect(app.byTestId(`${P}row-2`)).toHaveAttribute('data-match', 'false');
  await expect.poll(() => app.text(`${P}rec-5`)).toBe('11');
  await expect.poll(() => app.text(`${P}closed-5`)).toBe('31');
  await expect(app.byTestId(`${P}proof`)).toHaveAttribute('data-bases-ok', 'true');
  await expect(app.byTestId(`${P}proof`)).toHaveAttribute('data-first-bad-step', '2');
  // the failing step is selected automatically
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '2');
  await expect(app.byTestId(`${P}step-verdict`)).toHaveAttribute('data-holds', 'false');
  await expect(app.byTestId(`${P}step-verdict`)).toContainText('fails');
  await expect(app.byTestId(`${P}why`)).toContainText('passes both base cases');
  await app.screenshot('induction-recurrence-wrong');
  await app.expectClean();
});

test('recurrence lab: edge indices (0, 1, 60) and an exact big value', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}input-upto`, '0');
  await expect(app.byTestId(`${P}empty`)).toBeVisible();
  await expect(app.byTestId(`${P}verdict`)).toContainText('starts at n = 1');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await app.fill(`${P}input-upto`, '1');
  await expect.poll(() => app.text(`${P}rec-1`)).toBe('3');
  await expect(app.byTestId(`${P}row-2`)).toHaveCount(0);
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-base', 'true');
  await app.fill(`${P}input-upto`, '60');
  await expect.poll(() => app.text(`${P}rec-60`)).toBe('1152921504606846977');
  await expect.poll(() => app.text(`${P}closed-60`)).toBe('1152921504606846977');
  // a sequence that starts at 0
  await app.byTestId(`${P}pick-four-six`).click();
  await app.fill(`${P}input-upto`, '0');
  await expect.poll(() => app.text(`${P}rec-0`)).toBe('1');
  await expect(app.byTestId(`${P}row-1`)).toHaveCount(0);
  await app.fill(`${P}input-upto`, '3');
  await expect.poll(() => app.text(`${P}rec-3`)).toBe('140');
  await expect.poll(() => app.text(`${P}closed-3`)).toBe('140');
  // too large to compute exactly: a message, not a crash
  await app.fill(`${P}input-upto`, '60');
  await expect(app.byTestId(`${P}error`)).toContainText('too large');
  await expect(app.byTestId(`${P}error`)).toContainText(/at most \d+/);
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await app.screenshot('induction-recurrence-overflow');
  await app.expectClean();
});

test('recurrence lab: junk input gives a message, then recovers', async ({ app }) => {
  await app.open(ROUTE);
  for (const junk of ['abc', '', '1e3', '-1', '61', '1.5', '99999999999999999999999']) {
    await app.fill(`${P}input-upto`, junk);
    await expect(app.byTestId(`${P}error`)).toBeVisible();
    await expect(app.byTestId(`${P}why`)).toBeVisible();
    await expect(app.byTestId(`${P}row-1`)).toHaveCount(0);
  }
  await app.screenshot('induction-recurrence-junk');
  await app.fill(`${P}input-upto`, '12');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}rec-12`)).toBe('4097');
  await expect(app.byTestId(`${P}verdict`)).toContainText('agrees');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await app.expectClean();
});

test('recurrence lab: keyboard selection of rows and the arrow keys in the input', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}pick-three-two-pow`).click();
  await expect(app.byTestId(`${P}source`)).toContainText('Proposition 4.2.0.4');
  await expect.poll(() => app.text(`${P}rec-3`)).toBe('10');
  await expect.poll(() => app.text(`${P}closed-3`)).toBe('10');
  await app.byTestId(`${P}table`).focus();
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '4');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '5');
  await expect(app.byTestId(`${P}step-uses`)).toHaveAttribute('data-k', '4');
  await app.page.keyboard.press('Home');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '1');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-base', 'true');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '1');
  await app.page.keyboard.press('End');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '10');
  await expect(app.byTestId(`${P}row-10`)).toHaveAttribute('data-selected', 'true');
  await app.byTestId(`${P}input-upto`).click();
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}input-upto`)).toHaveValue('11');
  await expect.poll(() => app.text(`${P}rec-11`)).toBe('3070');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}input-upto`)).toHaveValue('9');
  // the selected row is clamped to the shorter table
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '9');
  await app.screenshot('induction-recurrence-keyboard');
  await app.expectClean();
});

test('recurrence lab: the lab is embedded in the section 4.2 lesson', async ({ app }) => {
  await app.open('#/s/4.2');
  const lab = app.byTestId('lab-recurrence-closed-form');
  await lab.scrollIntoViewIfNeeded();
  await expect(lab).toBeVisible();
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await app.expectClean();
});
