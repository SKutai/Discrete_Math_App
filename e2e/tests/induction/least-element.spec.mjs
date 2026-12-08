import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.1/labs';
const P = 'least-element-';

test('least element: multiples of 7 above 20 gives 21, with the reasons', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}set-multiples`).check();
  await app.fill(`${P}d`, '7');
  await app.fill(`${P}t`, '20');
  await expect.poll(() => app.text(`${P}answer`)).toBe('21');
  await expect(app.byTestId(`${P}chip-21`)).toHaveAttribute('data-least', 'true');
  await expect(app.byTestId(`${P}chip-28`)).toHaveAttribute('data-least', 'false');
  await expect(app.byTestId(`${P}below-20`)).toHaveAttribute('data-member', 'false');
  await expect(app.byTestId(`${P}below`)).toContainText('20 is not above 20');
  await expect(app.byTestId(`${P}statement`).locator('.katex')).toBeVisible();
  await expect(app.byTestId(`${P}line`)).toBeVisible();
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await expect(app.byTestId(`${P}why`)).toContainText('S is not empty');
  await expect(app.byTestId(`${P}why`)).toContainText('20 = 7·2 + 6');
  await expect(app.byTestId(`${P}checks`)).toContainText('every n from 0 to 20');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await app.screenshot('least-element-multiples-7-20');

  await app.byTestId(`${P}set-square`).check();
  await app.fill(`${P}t`, '50');
  await expect.poll(() => app.text(`${P}answer`)).toBe('8');
  await expect(app.byTestId(`${P}why`)).toContainText('7² = 49 ≤ 50 < 64 = 8²');

  await app.byTestId(`${P}set-power`).check();
  await app.fill(`${P}t`, '100');
  await expect.poll(() => app.text(`${P}answer`)).toBe('10');
  await expect(app.byTestId(`${P}below`)).toContainText('2^9 = 512 ≤ 9·100 = 900');
  await app.screenshot('least-element-power-100');
  await app.expectClean();
});

test('least element: edge cases t = 0, the empty set, keyboard', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}set-multiples`).check();
  await app.fill(`${P}d`, '5');
  await app.fill(`${P}t`, '0');
  // 0 is a multiple of 5 but 0 > 0 is false: the least element is 5
  await expect.poll(() => app.text(`${P}answer`)).toBe('5');
  await app.fill(`${P}d`, '1');
  await expect.poll(() => app.text(`${P}answer`)).toBe('1');

  await app.byTestId(`${P}set-below`).check();
  await app.fill(`${P}t`, '0');
  await expect.poll(() => app.text(`${P}answer`)).toBe('empty');
  await expect(app.byTestId(`${P}answer`)).toHaveAttribute('data-kind', 'empty');
  await expect(app.byTestId(`${P}why`)).toContainText('S is empty');
  await expect(app.byTestId(`${P}why`)).toContainText('nonempty');
  await app.screenshot('least-element-empty-set');
  await app.fill(`${P}t`, '-9');
  await expect.poll(() => app.text(`${P}answer`)).toBe('empty');
  await app.fill(`${P}t`, '3');
  await expect.poll(() => app.text(`${P}answer`)).toBe('0');
  await expect(app.byTestId(`${P}chip-2`)).toBeVisible();
  await expect(app.byTestId(`${P}chip-3`)).toHaveCount(0);

  // keyboard: Up/Down in the number box, arrows between the radio choices
  await app.byTestId(`${P}t`).click();
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}t`)).toHaveValue('0');
  await expect.poll(() => app.text(`${P}answer`)).toBe('empty');
  await app.byTestId(`${P}set-below`).focus();
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}set-integers-below`)).toBeChecked();
  await expect.poll(() => app.text(`${P}answer`)).toBe('none');
  await app.expectClean();
});

test('least element: contrast sets show a descending chain', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}set-integers-below`).check();
  await app.fill(`${P}t`, '5');
  await expect.poll(() => app.text(`${P}answer`)).toBe('none');
  await expect.poll(() => app.text(`${P}chain-0`)).toBe('4');
  await expect.poll(() => app.text(`${P}chain-7`)).toBe('-3');
  await expect(app.byTestId(`${P}why`)).toContainText('x − 1');
  await app.byTestId(`${P}set-reciprocals`).check();
  await expect.poll(() => app.text(`${P}chain-0`)).toBe('1');
  await expect.poll(() => app.text(`${P}chain-7`)).toBe('1/8');
  await expect(app.byTestId(`${P}why`)).toContainText('1/(n + 1)');
  await expect(app.byTestId(`${P}why`)).toContainText('not a subset of ℕ');
  await app.screenshot('least-element-reciprocals');
  await app.expectClean();
});

test('least element: junk input shows a message, then the lab recovers', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}set-multiples`).check();
  await app.fill(`${P}d`, '7');
  for (const junk of ['abc', '', '1e3', '-4', '1234567890123456789012345', '1000000000001']) {
    await app.fill(`${P}t`, junk);
    await expect(app.byTestId(`${P}error`)).toBeVisible();
    await expect(app.byTestId(`${P}why`)).toBeVisible();
  }
  for (const junk of ['0', 'abc', '', '-3', '1234567890123456789012345']) {
    await app.fill(`${P}t`, '20');
    await app.fill(`${P}d`, junk);
    await expect(app.byTestId(`${P}error`)).toBeVisible();
  }
  await app.fill(`${P}d`, '0');
  await expect(app.byTestId(`${P}error`)).toContainText('d ≥ 1');
  await app.screenshot('least-element-d-zero');
  await app.fill(`${P}d`, '7');
  await app.fill(`${P}t`, '20');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}answer`)).toBe('21');
  await expect(app.byTestId(`${P}why`)).toContainText('S is not empty');
  // a huge but valid t is answered by the formula
  await app.fill(`${P}t`, '1000000000000');
  await expect.poll(() => app.text(`${P}answer`)).toBe('1000000000006');
  await expect(app.byTestId(`${P}checks`)).toHaveAttribute('data-scanned', 'false');
  await app.expectClean();
});

test('least element: the lab is embedded in the lesson of section 4.1', async ({ app }) => {
  await app.open('#/s/4.1');
  await expect(app.byTestId('lab-least-element')).toBeVisible();
  await app.expectClean();
});
