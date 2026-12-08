import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.2/labs';
const P = 'stamps-';

test('stamp lab: defaults c = 4, d = 5 mark 11 impossible, base block 12..16, 23 uses 18', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId(`${P}c`)).toHaveValue('4');
  await expect(app.byTestId(`${P}d`)).toHaveValue('5');
  await expect.poll(() => app.text(`${P}f`)).toBe('11');
  await expect(app.byTestId(`${P}cell-11`)).toHaveAttribute('data-state', 'impossible');
  await expect(app.byTestId(`${P}cell-10`)).toHaveAttribute('data-state', 'ok');
  await expect(app.byTestId(`${P}cell-12`)).toHaveAttribute('data-state', 'ok');
  for (const n of [12, 13, 14, 15, 16]) {
    await expect(app.byTestId(`${P}cell-${n}`)).toHaveAttribute('data-base', 'true');
  }
  for (const n of [11, 17]) {
    await expect(app.byTestId(`${P}cell-${n}`)).toHaveAttribute('data-base', 'false');
  }
  await expect(app.byTestId(`${P}block`)).toHaveAttribute('data-start', '12');
  await expect(app.byTestId(`${P}block`)).toHaveAttribute('data-end', '16');
  await app.byTestId(`${P}cell-23`).click();
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '23');
  await expect(app.byTestId(`${P}witness`)).toContainText('23 = 4·2 + 5·3');
  await expect(app.byTestId(`${P}arrow`)).toHaveAttribute('data-from', '23');
  await expect(app.byTestId(`${P}arrow`)).toHaveAttribute('data-to', '18');
  await expect(app.byTestId(`${P}cell-18`)).toHaveAttribute('data-source', 'true');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await expect(app.byTestId(`${P}why`)).toContainText('18');
  await app.byTestId(`${P}cell-11`).click();
  await expect(app.byTestId(`${P}witness`)).toContainText('cannot be paid');
  await expect(app.byTestId(`${P}arrow`)).toHaveCount(0);
  await expect(app.byTestId(`${P}why`)).toContainText('Counterexample');
  await app.screenshot('induction-stamps-default');
  await app.expectClean();
});

test('stamp lab: keyboard selection of a cell', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}cell-23`).click();
  await app.byTestId(`${P}strip`).focus();
  await app.page.keyboard.press('ArrowLeft');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '22');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('ArrowRight');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '24');
  await expect(app.byTestId(`${P}arrow`)).toHaveAttribute('data-to', '19');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '14');
  await expect(app.byTestId(`${P}arrow`)).toHaveCount(0);
  await app.page.keyboard.press('Home');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '0');
  await expect(app.byTestId(`${P}witness`)).toContainText('0 = 4·0 + 5·0');
  await app.page.keyboard.press('ArrowLeft');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '0');
  await app.page.keyboard.press('End');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-n', '60');
  await app.screenshot('induction-stamps-keyboard');
  await app.expectClean();
});

test('stamp lab: c = 1 and other pairs, Arrow keys in the inputs', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}c`, '1');
  await app.fill(`${P}d`, '7');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}f`)).toBe('none');
  await expect(app.byTestId(`${P}block`)).toHaveAttribute('data-start', '0');
  await expect(app.byTestId(`${P}block`)).toHaveAttribute('data-end', '6');
  await expect(app.byTestId(`${P}banner`)).toContainText('nothing is impossible');
  await app.byTestId(`${P}cell-9`).click();
  await expect(app.byTestId(`${P}arrow`)).toHaveAttribute('data-to', '2');
  await app.fill(`${P}c`, '3');
  await app.fill(`${P}d`, '7');
  await expect.poll(() => app.text(`${P}f`)).toBe('11');
  await app.byTestId(`${P}d`).click();
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}d`)).toHaveValue('8');
  await expect.poll(() => app.text(`${P}f`)).toBe('13');
  await app.fill(`${P}c`, '19');
  await app.fill(`${P}d`, '20');
  await expect.poll(() => app.text(`${P}f`)).toBe('341');
  await app.screenshot('induction-stamps-large');
  await app.expectClean();
});

test('stamp lab: c = d or gcd != 1 give a message, junk recovers', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}c`, '5');
  await app.fill(`${P}d`, '5');
  await expect(app.byTestId(`${P}error`)).toContainText('c = d');
  await app.fill(`${P}c`, '4');
  await app.fill(`${P}d`, '6');
  await expect(app.byTestId(`${P}error`)).toContainText('gcd(4, 6) = 2');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await app.screenshot('induction-stamps-gcd');
  await app.fill(`${P}c`, '6');
  await app.fill(`${P}d`, '4');
  await expect(app.byTestId(`${P}error`)).toContainText('c < d');
  for (const junk of ['abc', '', '1e3', '0', '-3', '99', '1234567890123456789012345']) {
    await app.fill(`${P}c`, junk);
    await app.fill(`${P}d`, '5');
    await expect(app.byTestId(`${P}error`)).toBeVisible();
    await app.fill(`${P}c`, '4');
    await app.fill(`${P}d`, junk);
    await expect(app.byTestId(`${P}error`)).toBeVisible();
    await expect(app.byTestId(`${P}why`)).toBeVisible();
  }
  await app.fill(`${P}c`, '4');
  await app.fill(`${P}d`, '5');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}f`)).toBe('11');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await app.expectClean();
});

test('section 4.2 puzzle: the stamps proof checks as correct', async ({ app }) => {
  await app.open('#/s/4.2/puzzles');
  const puzzle = app.byTestId('puzzle-stamps-four-five');
  await expect(puzzle).toBeVisible();
  for (const id of ['s1', 's2', 's3', 's4', 's5', 's6', 's7']) {
    await puzzle.locator(`.pool-step[data-step="${id}"] .step-add`).click();
  }
  await puzzle.getByTestId('puzzle-check').click();
  await expect(puzzle.getByTestId('puzzle-result')).toContainText('Correct');
  await app.screenshot('induction-stamps-puzzle');
});

test('section 4.2 practice: a wrong n-th term is marked "Not quite"', async ({ app }) => {
  await app.open('#/s/4.2/practice');
  const gen = app.byTestId('practice-nth-term');
  await expect(gen).toBeVisible();
  await gen.getByTestId('practice-input').fill('-99999');
  await gen.getByTestId('practice-check').click();
  await expect(gen.getByTestId('practice-feedback')).toContainText('Not quite');
  await app.screenshot('induction-stamps-practice');
});
