// §5.3 Diagonal game (fn-diagonal): six-step walk-through.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/5.3/labs';

test('diagonal lab: six-step walk-through', async ({ app }) => {
  const page = app.page;
  const rows = page.locator('#diag-rows');
  const result = () => app.text('diag-result');
  // 1
  await app.open(ROUTE);
  await expect(page.getByText('Diagonal game', { exact: true }).first()).toBeVisible();
  // 2
  await rows.fill('0.1234\n0.5555\n0.9090\n0.0000');
  await expect.poll(result).toBe('y = 0.5455… is not on your list.');
  await expect(page.locator('#diag-cert')).toContainText(
    'y differs from x2 in digit 2: x2 has 5, y has 4.');
  await expect(page.locator('[data-testid="diag-grid"] td[data-diag="true"]')).toHaveCount(4);
  // 3
  await page.getByRole('button', { name: "Add y's first digits to the list" }).click();
  await expect(rows).toHaveValue('0.1234\n0.5555\n0.9090\n0.0000\n0.5455');
  await expect.poll(result).toBe('y = 0.54555… is not on your list.');
  await expect(page.locator('[data-testid="diag-grid"] td[data-pad="true"]').first()).toBeAttached();
  // 4
  await rows.fill('0.1234\n0.12a4');
  await expect(page.locator('#diag-error')).toHaveText(
    'Line 2: use the form 0.1234 (digits only after the point).');
  await expect.poll(result).toBe(''); // an error shows only the error
  await expect(page.locator('[data-testid="diag-grid"]')).toHaveCount(0);
  // the number 1 can be entered as 0.999… (or 1)
  await rows.fill('0.999…\n0.1');
  await expect(page.locator('#diag-error')).toHaveCount(0);
  await expect.poll(result).toBe('y = 0.55… is not on your list.');
  await rows.fill('1\n0.15');
  await expect.poll(result).toBe('y = 0.54… is not on your list.');
  // 5
  await page.getByRole('button', { name: 'Binary (variant)' }).click();
  await rows.fill('0101\n1111\n0000\n1010');
  await expect(page.locator('#diag-error')).toHaveCount(0);
  await expect.poll(result).toBe('y = 1011… is not on your list.');
  await app.screenshot('functions-5.3-diagonal-binary');
  // 6
  await rows.focus();
  for (const name of ['Random list', "Add y's first digits to the list", 'Example 0.1000… / 0.0999…']) {
    await page.keyboard.press('Tab');
    // textarea -> (field note) -> buttons in DOM order
    await expect(page.getByRole('button', { name })).toBeFocused();
  }
  await page.getByRole('button', { name: 'Random list' }).focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('#diag-result')).toContainText('is not on your list.');
  await expect(page.locator('#diag-error')).toHaveCount(0);
  await app.expectClean();
});

test('diagonal lab: mode toggle precedes the textarea in Tab order', async ({ app }) => {
  const page = app.page;
  await app.open(ROUTE);
  await page.getByRole('button', { name: 'Decimal (as in the notes)' }).focus();
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: 'Binary (variant)' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(page.locator('#diag-rows')).toBeFocused();
});
