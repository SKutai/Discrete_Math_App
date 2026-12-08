// §5.3 Zigzag lab (fn-zigzag): converter, Q listing, keyboard.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/5.3/labs';

test('zigzag lab: converter, Q listing and keyboard', async ({ app }) => {
  const page = app.page;
  await app.open(ROUTE);
  await expect(page.getByText('Zigzag walk', { exact: true }).first()).toBeVisible();
  // converter: (2,3) -> position 8, and back
  await app.fill('zz-i', '2');
  await app.fill('zz-j', '3');
  await expect.poll(() => app.text('zz-position')).toBe('position 8');
  await app.fill('zz-n', '8');
  await expect.poll(() => app.text('zz-cellout')).toBe('cell a(2, 3)');
  await app.fill('zz-i', '0');
  await expect.poll(() => app.text('zz-position')).toContain('Row: enter a whole number');
  // buttons
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await expect.poll(() => app.text('zz-step')).toBe('Step 2: cell a(1, 2).');
  // keyboard
  await app.byTestId('zz-keys').focus();
  await page.keyboard.press('ArrowRight');
  await expect.poll(() => app.text('zz-step')).toBe('Step 3: cell a(2, 1).');
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('ArrowLeft');
  await expect.poll(() => app.text('zz-step')).toBe('Step 1: cell a(1, 1).');
  // Q mode
  await page.getByRole('button', { name: 'ℚ mode', exact: true }).click();
  await app.fill('zz-k', '14');
  await expect.poll(() => app.text('zz-qlist')).toBe(
    '0, 1, 1/2, -1, 2, -1/2, 1/3, 1/4, -1/3, -2, 3, 2/3, -1/4, 1/5');
  await expect(page.locator('[data-testid="zz-cell"][data-repeat="true"]').first()).toBeAttached();
  await expect(page.getByText('(our choice)').first()).toBeVisible();
  // play runs on its own
  await page.getByRole('button', { name: 'Reset', exact: true }).click();
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  await expect.poll(() => app.text('zz-step'), { timeout: 8000 }).not.toBe('Step 0: press Next to start.');
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  await app.expectClean();
});
