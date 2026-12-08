import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.1.1/labs';
const P = 'division-by-well-ordering-';

test('division by well-ordering: m = -17, n = 5 gives q = -4, r = 3 with chip 3 ringed and witness x = -17', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}m`, '-17');
  await app.fill(`${P}n`, '5');
  await expect.poll(() => app.text(`${P}q`)).toBe('-4');
  await expect.poll(() => app.text(`${P}r`)).toBe('3');
  await expect(app.byTestId(`${P}chip-3`)).toHaveAttribute('data-least', 'true');
  await expect(app.byTestId(`${P}chip-8`)).toHaveAttribute('data-least', 'false');
  await expect(app.byTestId(`${P}chip-13`)).toBeVisible();
  await expect.poll(() => app.text(`${P}witness-x`)).toBe('-17');
  await expect.poll(() => app.text(`${P}witness-value`)).toBe('68');
  await expect(app.byTestId(`${P}identity`).locator('.katex')).toBeVisible();
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await expect(app.byTestId(`${P}why`)).toContainText('not empty');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await app.screenshot('division-by-well-ordering-neg17-by-5');
  await app.expectClean();
});

test('division by well-ordering: m = 0 and n = 1, keyboard stepping', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}m`, '0');
  await app.fill(`${P}n`, '7');
  await expect.poll(() => app.text(`${P}q`)).toBe('0');
  await expect.poll(() => app.text(`${P}r`)).toBe('0');
  await expect(app.byTestId(`${P}chip-0`)).toHaveAttribute('data-least', 'true');
  await expect.poll(() => app.text(`${P}witness-x`)).toBe('0');
  await app.fill(`${P}n`, '1');
  await app.fill(`${P}m`, '9');
  await expect.poll(() => app.text(`${P}q`)).toBe('9');
  await expect.poll(() => app.text(`${P}r`)).toBe('0');
  await app.byTestId(`${P}m`).click();
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}m`)).toHaveValue('8');
  await app.page.keyboard.press('ArrowUp');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}m`)).toHaveValue('10');
  await app.byTestId(`${P}n`).click();
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}n`)).toHaveValue('1');
  await app.screenshot('division-by-well-ordering-edge');
  await app.expectClean();
});

test('division by well-ordering: n = 0 and n = -3 give a message, junk recovers', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}m`, '7');
  for (const n of ['0', '-3']) {
    await app.fill(`${P}n`, n);
    await expect(app.byTestId(`${P}error`)).toBeVisible();
    await expect(app.byTestId(`${P}error`)).toContainText('n > 0');
  }
  await app.screenshot('division-by-well-ordering-bad-divisor');
  for (const junk of ['abc', '', '1e3', '1234567890123456789012345']) {
    await app.fill(`${P}m`, junk);
    await app.fill(`${P}n`, '5');
    await expect(app.byTestId(`${P}error`)).toBeVisible();
    await app.fill(`${P}m`, '7');
    await app.fill(`${P}n`, junk);
    await expect(app.byTestId(`${P}error`)).toBeVisible();
    await expect(app.byTestId(`${P}why`)).toBeVisible();
  }
  await app.fill(`${P}m`, '23');
  await app.fill(`${P}n`, '5');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}q`)).toBe('4');
  await expect.poll(() => app.text(`${P}r`)).toBe('3');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await app.expectClean();
});

test('section 4.1.1 puzzle: the Division Algorithm proof checks as correct', async ({ app }) => {
  await app.open('#/s/4.1.1/puzzles');
  const puzzle = app.byTestId('puzzle-division-by-wo');
  await expect(puzzle).toBeVisible();
  for (const id of ['s1', 's2', 's3', 's4', 's5', 's6', 's7']) {
    await puzzle.locator(`.pool-step[data-step="${id}"] .step-add`).click();
  }
  await puzzle.getByTestId('puzzle-check').click();
  await expect(puzzle.getByTestId('puzzle-result')).toContainText('Correct');
  await app.screenshot('division-by-well-ordering-puzzle');
});

test('section 4.1.1 practice: a wrong remainder is marked "Not quite"', async ({ app }) => {
  await app.open('#/s/4.1.1/practice');
  const gen = app.byTestId('practice-bwo-remainder');
  await expect(gen).toBeVisible();
  await gen.getByTestId('practice-input').fill('-99999');
  await gen.getByTestId('practice-check').click();
  await expect(gen.getByTestId('practice-feedback')).toContainText('Not quite');
  await app.screenshot('division-by-well-ordering-practice');
});
