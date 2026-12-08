// §5.3 Cantor lab (fn-cantor): headline, reason lines, keyboard toggle.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/5.3/labs';

test('cantor lab: default f misses B, Space toggles update the headline', async ({ app }) => {
  const page = app.page;
  await app.open(ROUTE);
  await expect.poll(() => app.text('cantor-result')).toContain('is not hit by f');
  await expect.poll(() => app.text('cantor-result')).toBe('B = {2} is not hit by f.');
  await expect(page.getByText('1 ∈ f(1) but 1 ∉ B, so f(1) ≠ B.', { exact: true })).toBeVisible();
  // put 2 into f(2): B loses 2
  await app.byTestId('cantor-c-2-2').focus();
  await page.keyboard.press('Space');
  await expect.poll(() => app.text('cantor-result')).toBe('B = ∅ is not hit by f.');
  await expect(page.getByText('2 ∈ f(2) but 2 ∉ B, so f(2) ≠ B.', { exact: true })).toBeVisible();
  await app.expectClean();
});
