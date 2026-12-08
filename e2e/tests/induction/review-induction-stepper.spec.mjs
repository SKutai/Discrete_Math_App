// Independent review of the Induction Stepper: strange input, extremes, keyboard only.
import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/4.1/labs';
const P = 'induction-stepper-';

async function pick(app, slug) {
  await app.byTestId(`${P}claim-${slug}`).check();
}

const STRANGE = [
  ['', /whole number/],
  [' ', /whole number/],
  ['abc', /whole number/],
  ['-', /whole number/],
  ['+', /whole number/],
  ['1.5', /whole number/],
  ['1e3', /whole number/],
  ['0x10', /whole number/],
  ['7 7', /whole number/],
  ['1234567890123456789012345', /whole number|between 0 and 30/],
  ['-1234567890123456789012345', /whole number|between 0 and 30/],
  ['99999999999999999999', /whole number|between 0 and 30/],
  ['9223372036854775807', /between 0 and 30/],
  ['-9223372036854775808', /between 0 and 30/],
  ['-5', /between 0 and 30/],
  ['31', /between 0 and 30/],
  ['1000000', /between 0 and 30/],
  ['<script>alert(1)</script>', /whole number/],
];

test('review: every strange start gives a visible, sensible message for every claim and nothing crashes', async ({ app }) => {
  await app.open(LABS);
  for (const slug of ['sum-first-n', 'rational-ineq', 'seven-pow']) {
    await pick(app, slug);
    for (const [junk, re] of STRANGE) {
      await app.fill(`${P}start`, junk);
      const err = app.byTestId(`${P}error`);
      await expect(err, `input ${JSON.stringify(junk)} on ${slug}`).toBeVisible();
      await expect(err).toHaveText(re);
      // no stale results next to an error
      await expect(app.byTestId(`${P}dominoes`)).toHaveCount(0);
      await expect(app.byTestId(`${P}table`)).toHaveCount(0);
    }
  }
  await app.screenshot('review-stepper-error');
  await app.expectClean();
});

test('review: accepted spellings of a start value', async ({ app }) => {
  await app.open(LABS);
  await pick(app, 'rational-ineq');
  for (const ok of ['7', ' 7 ', '+7', '007']) {
    await app.fill(`${P}start`, ok);
    // either accepted as 7 or a clear message, never a wrong silent value
    const errs = await app.byTestId(`${P}error`).count();
    if (errs === 0) {
      await expect(app.byTestId(`${P}base`)).toContainText('P(7) is true');
    }
  }
  await app.fill(`${P}start`, '0');
  await expect(app.byTestId(`${P}base`)).toContainText('P(0) is true');
  await app.fill(`${P}start`, '30');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}least-failure`)).toHaveText('none');
  await expect(app.byTestId(`${P}domino-45`)).toHaveAttribute('data-state', 'follows');
  await app.expectClean();
});

test('review: extreme valid starts for every claim, including the largest exact values', async ({ app }) => {
  await app.open(LABS);
  for (const slug of ['sum-first-n', 'sum-cubes', 'telescoping', 'power-ineq', 'rational-ineq', 'seven-pow', 'four-pow', 'sum-4i-minus-1', 'two-pow-gt-square']) {
    await pick(app, slug);
    await app.fill(`${P}start`, '30');
    await expect(app.byTestId(`${P}error`), slug).toHaveCount(0);
    await expect(app.byTestId(`${P}table`)).toBeVisible();
    await expect(app.byTestId(`${P}least-failure`), slug).toHaveText('none');
    // every table cell is a finite readable number, no NaN / undefined / overflow text
    const txt = await app.byTestId(`${P}table`).innerText();
    expect(txt).not.toMatch(/NaN|undefined|too large|overflow/i);
  }
  await app.screenshot('review-stepper-a30');
  await app.expectClean();
});

test('review: keyboard only (tab, type, arrows) including both bounds and recovery from junk', async ({ app }) => {
  await app.open(LABS);
  await pick(app, 'two-pow-gt-square');
  const start = app.byTestId(`${P}start`);
  await start.focus();
  await app.page.keyboard.press('Control+a');
  await app.page.keyboard.type('abc');
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  // ArrowDown from junk starts from the stated start (5) and moves down
  await app.page.keyboard.press('ArrowDown');
  await expect(start).toHaveValue('4');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  for (let i = 0; i < 10; i++) await app.page.keyboard.press('ArrowDown');
  await expect(start).toHaveValue('0');
  await app.page.keyboard.press('ArrowDown');
  await expect(start).toHaveValue('0');
  for (let i = 0; i < 40; i++) await app.page.keyboard.press('ArrowUp');
  await expect(start).toHaveValue('30');
  await app.page.keyboard.press('ArrowUp');
  await expect(start).toHaveValue('30');
  // Tab to the buttons and operate them with Enter / Space
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId(`${P}down`)).toBeFocused();
  await app.page.keyboard.press('Enter');
  await expect(start).toHaveValue('29');
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId(`${P}up`)).toBeFocused();
  await app.page.keyboard.press('Space');
  await expect(start).toHaveValue('30');
  await app.page.keyboard.press('ArrowLeft');
  await expect(start).toHaveValue('29');
  // sum claims: down arrow clamps at 1, never reaches the empty sum
  await pick(app, 'sum-4i-minus-1');
  await start.focus();
  for (let i = 0; i < 5; i++) await app.page.keyboard.press('ArrowDown');
  await expect(start).toHaveValue('1');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  // domino focus order: Tab reaches dominoes, tooltip text is meaningful
  await app.byTestId(`${P}domino-1`).focus();
  const label = await app.byTestId(`${P}domino-1`).getAttribute('aria-label');
  expect(label).toMatch(/n = 1/);
  await app.screenshot('review-stepper-keyboard');
  await app.expectClean();
});

test('review: switching claims after junk resets the start and clears the error', async ({ app }) => {
  await app.open(LABS);
  await pick(app, 'rational-ineq');
  await app.fill(`${P}start`, 'zzz');
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  await pick(app, 'four-pow');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}start`)).toHaveValue('1');
  await app.fill(`${P}start`, '-0');
  await app.expectClean();
});
