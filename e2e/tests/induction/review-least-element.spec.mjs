// Independent review: strange input for the least element finder (Notes §4.1, p. 81).
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.1/labs';
const P = 'least-element-';

async function expectMessage(app, re) {
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  await expect(app.byTestId(`${P}error`)).toHaveText(re);
  await expect(app.byTestId(`${P}answer`)).toHaveCount(0);
}

test('review least element: strange t for every set gives a sensible message', async ({ app }) => {
  await app.open(ROUTE);
  for (const kind of ['multiples', 'square', 'power']) {
    await app.byTestId(`${P}set-${kind}`).check();
    if (kind === 'multiples') await app.fill(`${P}d`, '7');
    await app.fill(`${P}t`, '');
    await expectMessage(app, /Enter t as a whole number from 0 up/);
    await app.fill(`${P}t`, 'abc');
    await expectMessage(app, /Enter t as/);
    await app.fill(`${P}t`, '-');
    await expectMessage(app, /Enter t as/);
    await app.fill(`${P}t`, '1234567890123456789012345');
    await expectMessage(app, /too large/);
    await app.fill(`${P}t`, '-5');
    await expectMessage(app, /negative/);
    await app.fill(`${P}t`, '-99999999999999999999');
    await expectMessage(app, /t is/);
    await app.fill(`${P}t`, '1000000000000');
    await expect(app.byTestId(`${P}error`)).toHaveCount(0);
    await expect(app.byTestId(`${P}answer`)).toHaveAttribute('data-kind', 'least');
  }
  await app.screenshot('review-least-element-power-huge');
  await app.expectClean();
});

test('review least element: signed sets accept negatives, reject junk', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}set-below`).check();
  for (const junk of ['', 'abc', '-', '+', '3.5']) {
    await app.fill(`${P}t`, junk);
    await expectMessage(app, /Enter t as a whole number \(it may be negative/);
  }
  await app.fill(`${P}t`, '-1234567890123456789012345');
  await expectMessage(app, /too large/);
  await app.screenshot('review-least-element-below-25-digits');
  await app.fill(`${P}t`, '-1000000000000');
  await expect.poll(() => app.text(`${P}answer`)).toBe('empty');
  await app.fill(`${P}t`, '1000000000000');
  await expect.poll(() => app.text(`${P}answer`)).toBe('0');
  await expect(app.byTestId(`${P}chip-5`)).toBeVisible();

  await app.byTestId(`${P}set-integers-below`).check();
  await app.fill(`${P}t`, '-1000000000000');
  await expect.poll(() => app.text(`${P}answer`)).toBe('none');
  await expect.poll(() => app.text(`${P}chain-0`)).toBe('-1000000000001');
  await app.fill(`${P}t`, 'abc');
  await expectMessage(app, /Enter t/);
  await app.screenshot('review-least-element-integers-junk');
  await app.expectClean();
});

test('review least element: strange d, then recovery; the why of 15 mentions the gap', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}set-multiples`).check();
  await app.fill(`${P}t`, '15');
  for (const [d, re] of [
    ['', /Enter d/], ['abc', /Enter d/], ['-', /Enter d/],
    ['0', /d ≥ 1/], ['-7', /negative/],
    ['1234567890123456789012345', /too large/], ['1000001', /too large/],
  ]) {
    await app.fill(`${P}d`, d);
    await expectMessage(app, re);
  }
  await app.fill(`${P}d`, '7');
  await expect.poll(() => app.text(`${P}answer`)).toBe('21');
  await expect(app.byTestId(`${P}why`)).toContainText('15 = 7·2 + 1');
  await expect(app.byTestId(`${P}why`)).toContainText('strictly between 14 and 21');
  await app.fill(`${P}d`, '1000000');
  await app.fill(`${P}t`, '1000000000000');
  await expect.poll(() => app.text(`${P}answer`)).toBe('1000001000000');
  await app.screenshot('review-least-element-d-million');
  await app.expectClean();
});

test('review least element: keyboard only', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}set-multiples`).focus();
  await app.page.keyboard.press('Space');
  await expect(app.byTestId(`${P}set-multiples`)).toBeChecked();
  // Tab into d, then t
  await app.byTestId(`${P}d`).focus();
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('7');
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId(`${P}t`)).toBeFocused();
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('20');
  await expect.poll(() => app.text(`${P}answer`)).toBe('21');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}t`)).toHaveValue('21');
  await expect.poll(() => app.text(`${P}answer`)).toBe('28');
  // arrows on junk start from the default and give a number
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('abc');
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}t`)).toHaveValue('1');
  await expect.poll(() => app.text(`${P}answer`)).toBe('7');
  // t cannot go below 0 for a natural-number t
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}t`)).toHaveValue('0');
  // move through all set choices with arrow keys; nothing crashes
  await app.byTestId(`${P}set-multiples`).focus();
  for (const k of ['square', 'power', 'below', 'integers-below', 'reciprocals']) {
    await app.page.keyboard.press('ArrowDown');
    await expect(app.byTestId(`${P}set-${k}`)).toBeChecked();
    await expect(app.byTestId(`${P}why`)).toBeVisible();
  }
  await expect.poll(() => app.text(`${P}chain-7`)).toBe('1/8');
  await app.screenshot('review-least-element-keyboard');
  await app.expectClean();
});
