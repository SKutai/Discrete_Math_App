// §5.3 Hilbert's hotel lab (fn-hotel): busload, alpha converters, keyboard.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/5.3/labs';

test('hotel lab: busload, alpha converters and keyboard', async ({ app }) => {
  const page = app.page;
  await app.open(ROUTE);
  await expect(page.getByText("Hilbert's hotel", { exact: true }).first()).toBeVisible();
  await expect.poll(() => app.text('hotel-free')).toBe('Free rooms: none');
  await page.getByRole('button', { name: 'A busload (infinitely many)', exact: true }).click();
  await expect.poll(() => app.text('hotel-free')).toBe('Free rooms: 1, 3, 5, 7, …');
  await expect(page.locator('[data-testid="hotel-room"][data-room="1"]')).toHaveAttribute('data-kind', 'free');
  await expect(page.locator('[data-testid="hotel-room"][data-room="2"]')).toHaveAttribute('data-kind', 'old');
  await page.getByRole('button', { name: 'Seat the newcomers', exact: true }).click();
  await expect.poll(() => app.text('hotel-free')).toBe('Free rooms: none');
  await expect(page.getByText('(our choice', { exact: false }).first()).toBeVisible();
  // alpha converters
  await app.fill('al-n', '5');
  await expect.poll(() => app.text('al-out')).toBe('α(5) = -3');
  await app.fill('al-z', '-3');
  await expect.poll(() => app.text('al-zout')).toBe('α⁻¹(-3) = 5');
  await app.fill('al-n', '-1');
  await expect.poll(() => app.text('al-out')).toContain('n: enter a whole number');
  // keyboard
  await page.getByRole('button', { name: 'Start over', exact: true }).click();
  await app.byTestId('hotel-keys').focus();
  await page.keyboard.press('1');
  await expect.poll(() => app.text('hotel-free')).toBe('Free rooms: 1');
  await page.keyboard.press('2');
  await expect.poll(() => app.text('hotel-free')).toBe('Free rooms: 1, 3, 5, 7, …');
  await page.keyboard.press('r');
  await expect.poll(() => app.text('hotel-free')).toBe('Free rooms: none');
  await app.expectClean();
});
