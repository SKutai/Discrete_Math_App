// "New question" must rebuild the answer controls: nothing ticked or typed may survive the reset.
import { test, expect } from '../../lib/fixtures.mjs';

const SECTIONS = ['1.1', '1.2', '1.3', '1.4', '1.5', '1.6', '2.1', '2.2', '3.1', '3.2', '3.3', '4.1', '4.2', '5.1', '5.2', '5.3'];

/** Opens practice tabs until one has a widget whose answer controls match `selector`; returns its locator. */
async function findWidget(app, selector) {
  for (const s of SECTIONS) {
    await app.open(`#/s/${s}/practice`);
    const widgets = app.page.locator('section.practice');
    const n = await widgets.count();
    for (let i = 0; i < n; i++) {
      const w = widgets.nth(i);
      if ((await w.locator(`.answer ${selector}`).count()) > 0) return w;
    }
  }
  return null;
}

test('practice: New question clears a ticked radio (single choice)', async ({ app }) => {
  const w = await findWidget(app, 'input[type=radio]');
  test.skip(!w, 'no multiple-choice practice generator in this build');
  // find a multiple-choice widget with at least 2 radios in the same group (not True/False is fine too)
  const radios = w.locator('.answer input[type=radio]');
  await radios.nth(1).check();
  await expect(radios.nth(1)).toBeChecked();
  await w.getByTestId('practice-new').click();
  const after = w.locator('.answer input[type=radio]');
  const n = await after.count();
  for (let i = 0; i < n; i++) await expect(after.nth(i)).not.toBeChecked();
  await w.getByTestId('practice-check').click();
  await expect(w.getByTestId('practice-feedback')).toContainText(/Choose (one option|True or False) first\./);
  await app.expectClean();
});

test('practice: New question clears ticked checkboxes (select many)', async ({ app }) => {
  const w = await findWidget(app, 'input[type=checkbox]');
  test.skip(!w, 'no select-many practice generator in this build');
  const boxes = w.locator('.answer input[type=checkbox]');
  await boxes.nth(0).check();
  await expect(boxes.nth(0)).toBeChecked();
  await w.getByTestId('practice-new').click();
  const after = w.locator('.answer input[type=checkbox]');
  const n = await after.count();
  for (let i = 0; i < n; i++) await expect(after.nth(i)).not.toBeChecked();
  await app.expectClean();
});

test('practice: New question empties a typed answer, and feedback is cleared', async ({ app }) => {
  const w = await findWidget(app, 'input[type=text]');
  test.skip(!w, 'no typed practice generator in this build');
  const input = w.getByTestId('practice-input');
  await input.click();
  await app.page.keyboard.type('7');
  await expect(input).toHaveValue('7');
  await app.page.keyboard.press('Enter'); // Enter still checks
  await expect(w.getByTestId('practice-feedback')).not.toHaveText('');
  await w.getByTestId('practice-new').click();
  await expect(w.getByTestId('practice-input')).toHaveValue('');
  await expect(w.getByTestId('practice-feedback')).toHaveText('');
  await app.expectClean();
});

test('practice: a 25-digit answer says too many digits (no integer-parse error)', async ({ app }) => {
  let target = null;
  for (const s of SECTIONS) {
    await app.open(`#/s/${s}/practice`);
    const widgets = app.page.locator('section.practice');
    const n = await widgets.count();
    for (let i = 0; i < n && !target; i++) {
      const cand = widgets.nth(i);
      const hints = cand.locator('.hint');
      if ((await hints.count()) === 0) continue;
      if (/^Type an integer/.test(await hints.first().innerText())) target = cand;
    }
    if (target) break;
  }
  test.skip(!target, 'no integer-typed practice generator in this build');
  await target.getByTestId('practice-input').click();
  await app.page.keyboard.type('9'.repeat(25));
  await app.page.keyboard.press('Enter');
  await expect(target.getByTestId('practice-feedback')).toContainText('has too many digits (limit 18).');
  await expect(target.getByTestId('practice-feedback')).not.toContainText('is not an integer');
  await app.expectClean();
});
