// Independent review: strange input for the recurrence versus closed form lab (Notes §4.2, pp. 99-100).
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.2/labs';
const P = 'recurrence-closed-form-';
const KEYS = ['two-pow-plus-one', 'three-two-pow', 'four-six', 'three-pow', 'double-root', 'wrong-claim'];

async function expectMessage(app, re) {
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  await expect(app.byTestId(`${P}error`)).toHaveText(re);
  await expect(app.byTestId(`${P}table`)).toHaveCount(0);
  await expect(app.byTestId(`${P}why`)).toBeVisible();
}

test('review recurrence: strange last index for every library entry gives a sensible message', async ({ app }) => {
  await app.open(ROUTE);
  for (const key of KEYS) {
    await app.byTestId(`${P}pick-${key}`).click();
    await expect(app.byTestId(`${P}pick-${key}`)).toHaveAttribute('aria-pressed', 'true');
    for (const junk of ['', 'abc', '-', '+', '3.5', '1e2', '0x10']) {
      await app.fill(`${P}input-upto`, junk);
      await expectMessage(app, /Enter the last index as a whole number from 0 to 60/);
    }
    for (const big of ['1234567890123456789012345', '-1234567890123456789012345', '-1', '-60', '61', '4294967296']) {
      await app.fill(`${P}input-upto`, big);
      await expectMessage(app, /must be a whole number from 0 to 60/);
    }
    await app.fill(`${P}input-upto`, '5');
    await expect(app.byTestId(`${P}error`)).toHaveCount(0);
    await expect(app.byTestId(`${P}row-5`)).toBeVisible();
  }
  await app.screenshot('review-recurrence-junk-recovered');
  await app.expectClean();
});

test('review recurrence: 60 for every entry is either exact or names the safe bound, and that bound works', async ({ app }) => {
  await app.open(ROUTE);
  for (const key of KEYS) {
    await app.byTestId(`${P}pick-${key}`).click();
    await app.fill(`${P}input-upto`, '60');
    const err = app.byTestId(`${P}error`);
    if (await err.count()) {
      await expect(err).toContainText('too large');
      const m = (await err.textContent()).match(/at most (\d+)/);
      expect(m).not.toBeNull();
      const safe = m[1];
      await app.fill(`${P}input-upto`, safe);
      await expect(app.byTestId(`${P}error`)).toHaveCount(0);
      await expect(app.byTestId(`${P}row-${safe}`)).toBeVisible();
      await app.fill(`${P}input-upto`, String(Number(safe) + 1));
      await expect(app.byTestId(`${P}error`)).toContainText('too large');
    } else {
      await expect(app.byTestId(`${P}row-60`)).toBeVisible();
    }
  }
  // four-six at its bound: both columns agree in the last row
  await app.byTestId(`${P}pick-four-six`).click();
  await app.fill(`${P}input-upto`, '60');
  const safe = (await app.text(`${P}error`)).match(/at most (\d+)/)[1];
  await app.fill(`${P}input-upto`, safe);
  await expect.poll(() => app.text(`${P}rec-${safe}`)).toBe(await app.text(`${P}closed-${safe}`));
  await expect(app.byTestId(`${P}verdict`)).toHaveAttribute('data-first-mismatch', 'none');
  await app.screenshot('review-recurrence-four-six-bound');
  await app.expectClean();
});

test('review recurrence: below the start shows an empty note with the right letter', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId(`${P}pick-two-pow-plus-one`).click();
  await app.fill(`${P}input-upto`, '0');
  await expect(app.byTestId(`${P}empty`)).toContainText('g₁');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}step`)).toHaveCount(0);
  await app.byTestId(`${P}pick-three-pow`).click();
  await expect(app.byTestId(`${P}empty`)).toContainText('a₁');
  await app.screenshot('review-recurrence-empty');
  await app.expectClean();
});

test('review recurrence: keyboard only', async ({ app }) => {
  await app.open(ROUTE);
  // the library buttons are reachable with Tab and work with Enter / Space
  await app.byTestId(`${P}pick-two-pow-plus-one`).focus();
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId(`${P}pick-three-two-pow`)).toBeFocused();
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${P}pick-three-two-pow`)).toHaveAttribute('aria-pressed', 'true');
  for (let i = 0; i < 4; i += 1) await app.page.keyboard.press('Tab');
  await expect(app.byTestId(`${P}pick-wrong-claim`)).toBeFocused();
  await app.page.keyboard.press('Space');
  await expect(app.byTestId(`${P}pick-wrong-claim`)).toHaveAttribute('aria-pressed', 'true');
  await expect(app.byTestId(`${P}verdict`)).toHaveAttribute('data-first-mismatch', '2');
  // Tab to the input, type junk, then arrows recover
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId(`${P}input-upto`)).toBeFocused();
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('abc');
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}input-upto`)).toHaveValue('1');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}verdict`)).toHaveAttribute('data-first-mismatch', 'none');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}input-upto`)).toHaveValue('0');
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('60');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}input-upto`)).toHaveValue('60');
  await app.page.keyboard.press('ControlOrMeta+a');
  await app.page.keyboard.type('8');
  // Tab into the table and move with the keys
  await app.page.keyboard.press('Tab');
  await expect(app.byTestId(`${P}table`)).toBeFocused();
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '2');
  await app.page.keyboard.press('End');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '8');
  await expect(app.byTestId(`${P}step-verdict`)).toHaveAttribute('data-holds', 'false');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '8');
  await app.page.keyboard.press('Home');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '0');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-base', 'true');
  await expect(app.byTestId(`${P}step-verdict`)).toHaveAttribute('data-holds', 'true');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}step`)).toHaveAttribute('data-n', '0');
  await app.screenshot('review-recurrence-keyboard');
  await app.expectClean();
});
