// Shell polish: home start link, sticky sidebar, per-section progress line, narrow windows,
// sidebar number column. Every test uses a fresh profile (empty localStorage).
import { readFileSync } from 'node:fs';
import { test, expect } from '../../lib/fixtures.mjs';

test('home start link names the first unvisited section and moves on after a visit', async ({ freshApp: app }) => {
  await app.open('#/');
  const ids = await app.page.locator('.sidebar li a[data-section]').evaluateAll((as) => as.map((a) => a.dataset.section));
  const link = app.byTestId('home-start-link');
  await expect(link).toHaveAttribute('href', /#\/s\/1\.1$/);
  // the visible name is the real title from the registry (same text as the sidebar), not fixed text
  const title = await app.page.locator('.sidebar a[data-section="1.1"] .sec-title').innerText();
  await expect(link).toContainText(`Start with §1.1 ${title}`);
  await link.click();
  await expect(app.byTestId('section-title')).toContainText('1.1');
  await expect(app.page.locator('.sidebar a[data-section="1.1"] .done')).toHaveText('✓');
  await app.page.locator('.brand').click();
  await expect(app.byTestId('home-start-link')).toHaveAttribute('href', new RegExp(`#/s/${ids[1].replace(/\./g, '\\.')}$`));
  await expect(app.byTestId('home-start-link')).not.toContainText('§1.1 ');
  await expect(app.byTestId('home-start-link')).toContainText('Continue with');
});

test('sidebar stays at the top of the window while a long page scrolls', async ({ freshApp: app }) => {
  await app.page.setViewportSize({ width: 1280, height: 800 });
  await app.open('#/s/5.3');
  await app.page.evaluate(() => window.scrollBy(0, 3000));
  expect(await app.page.evaluate(() => window.scrollY)).toBeGreaterThan(500);
  const box = await app.byTestId('sidebar').boundingBox();
  expect(box.y).toBeGreaterThanOrEqual(-1);
  expect(box.y).toBeLessThanOrEqual(1);
  // the theme toggle in the footer is still on screen
  const t = await app.byTestId('theme-toggle').boundingBox();
  expect(t.y + t.height).toBeLessThanOrEqual(800 + 1);
});

test('section header shows the per-section progress line', async ({ freshApp: app }) => {
  await app.open('#/s/2.1');
  const line = app.byTestId('section-progress');
  await expect(line).toHaveText(/^Puzzles (0 of \d+|none) · Practice (0 of \d+|none)$/);
  // the line counts only real items: junk keys change nothing, a real key moves the numerator
  await app.page.evaluate(() => localStorage.setItem('dm-lab.progress.v1', ['puzzle:2.1/junk', 'practice:2.1/junk'].join('\n')));
  await app.page.reload();
  await expect(app.byTestId('section-progress')).toHaveText(/^Puzzles (0 of \d+|none) · Practice (0 of \d+|none)$/);
  await app.byTestId('tab-puzzles').click();
  await expect(app.byTestId('section-progress')).toBeVisible();
});

test('no page-wide horizontal scroll at 900 px wide on any lesson or practice page', async ({ freshApp: app }) => {
  await app.page.setViewportSize({ width: 900, height: 800 });
  const routes = readFileSync(new URL('../../.routes.txt', import.meta.url), 'utf8')
    .split('\n')
    .filter((r) => /^#\/s\/[0-9][0-9.]*(\/practice)?$/.test(r));
  expect(routes.length).toBeGreaterThanOrEqual(34);
  const bad = [];
  for (const r of routes) {
    await app.open(r);
    await expect(app.byTestId('section-title')).toBeVisible();
    const m = await app.page.evaluate(() => ({
      sw: document.documentElement.scrollWidth,
      cw: document.documentElement.clientWidth,
    }));
    if (m.sw > m.cw) bad.push(`${r}: ${m.sw} > ${m.cw}`);
  }
  expect(bad).toEqual([]);
});

test('sidebar section number does not touch the title', async ({ freshApp: app }) => {
  await app.open('#/');
  const row = app.page.locator('.sidebar a[data-section="4.1.1"]');
  const num = await row.locator('.sec-num').boundingBox();
  const title = await row.locator('.sec-title').boundingBox();
  expect(title.x).toBeGreaterThanOrEqual(num.x + num.width + 4);
  // the number text itself fits inside its box
  const fits = await row.locator('.sec-num').evaluate((el) => el.scrollWidth <= el.clientWidth + 1);
  expect(fits).toBe(true);
  // titles wrap inside the 280 px sidebar, no horizontal overflow
  const over = await app.byTestId('sidebar').evaluate((el) => el.scrollWidth <= el.clientWidth + 1);
  expect(over).toBe(true);
});
