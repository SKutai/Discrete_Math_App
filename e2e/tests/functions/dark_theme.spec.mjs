// Dark theme: key verdict text in fn-arrow (§5.1) and fn-diagonal (§5.3) stays readable.
import { test, expect } from '../../lib/fixtures.mjs';

async function colours(locator) {
  return locator.evaluate((el) => {
    const fg = getComputedStyle(el).color;
    let bg = 'rgba(0, 0, 0, 0)';
    for (let n = el; n; n = n.parentElement) {
      const c = getComputedStyle(n).backgroundColor;
      if (c !== 'rgba(0, 0, 0, 0)' && c !== 'transparent') { bg = c; break; }
    }
    return { fg, bg };
  });
}

test('dark theme: lab verdicts are visible with distinct colours', async ({ app }) => {
  const page = app.page;
  await app.open('#/s/5.1/labs');
  const toggle = page.getByTestId('theme-toggle');
  for (let i = 0; i < 3 && !(await page.evaluate(() => document.documentElement.dataset.theme === 'dark')); i++) {
    await toggle.click();
  }
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');

  const fn = page.getByTestId('fn-verdict');
  await expect(fn).toBeVisible();
  await expect(fn).not.toHaveText('');
  const a = await colours(fn);
  expect(a.fg).not.toBe(a.bg);

  await app.open('#/s/5.3/labs');
  await page.locator('#diag-rows').fill('0.1234\n0.5555\n0.9090\n0.0000');
  const res = page.getByTestId('diag-result');
  await expect(res).toContainText('is not on your list');
  await expect(res).toBeVisible();
  const b = await colours(res);
  expect(b.fg).not.toBe(b.bg);
  await expect(page.locator('[data-testid="diag-grid"] td[data-diag="true"]').first()).toBeVisible();
  const d = await colours(page.locator('[data-testid="diag-grid"] td[data-diag="true"]').first());
  expect(d.fg).not.toBe(d.bg);
});
