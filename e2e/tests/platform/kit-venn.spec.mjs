// Kit gallery (#/s/kit/labs): VennSvg (three sets, clickable; two sets, read-only).
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/kit/labs';
const activeId = (app) => app.page.evaluate(() => document.activeElement?.getAttribute('data-testid'));
const region = (app, m, id = 'kit-venn') => app.byTestId(`${id}-region-${m}`);

// Click the svg at a point of the 560x320 drawing (tests the real hit testing of the clipped shapes).
async function clickAt(app, id, x, y) {
  const box = await app.byTestId(id).boundingBox();
  const s = box.width / 560;
  await app.byTestId(id).click({ position: { x: x * s, y: y * s } });
}

test('three sets: eight regions with the right names, circles and classes', async ({ app }) => {
  await app.open(ROUTE);
  const svg = app.byTestId('kit-venn');
  await expect(svg).toBeVisible();
  await expect(svg).toHaveAttribute('role', 'group');
  await expect(svg.locator('[data-testid^="kit-venn-region-"]')).toHaveCount(8);
  await expect(svg.locator('[data-testid^="kit-venn-set-"]')).toHaveCount(3);
  const names = [
    'outside A, B and C',
    'in A, not B, not C',
    'in B, not A, not C',
    'in A and B, not C',
    'in C, not A, not B',
    'in A and C, not B',
    'in B and C, not A',
    'in A, B and C',
  ];
  for (let m = 0; m < 8; m++) {
    await expect(region(app, m)).toHaveAttribute('aria-label', names[m]);
    await expect(region(app, m)).toHaveAttribute('data-mask', String(m));
    await expect(region(app, m)).toHaveAttribute('role', 'button');
  }
  // roving tabindex: exactly one region is in the tab order
  expect(await svg.locator('[data-testid^="kit-venn-region-"][tabindex="0"]').count()).toBe(1);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: none');
  await app.screenshot('kit-venn');
  await app.expectNoRawDollar();
  await app.expectClean();
});

test('three sets: clicking a region toggles its shade and the status line', async ({ app }) => {
  await app.open(ROUTE);
  // points inside regions 1 (A only), 7 (A, B and C) and 0 (outside)
  await clickAt(app, 'kit-venn', 195, 105);
  await expect(region(app, 1)).toHaveClass(/hl/);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: 1');
  await expect.poll(() => app.readText('kit-venn-last')).toBe('Last region: in A, not B, not C');
  await clickAt(app, 'kit-venn', 280, 152);
  await expect(region(app, 7)).toHaveClass(/hl/);
  await clickAt(app, 'kit-venn', 60, 280);
  await expect(region(app, 0)).toHaveClass(/hl/);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: 0, 1, 7');
  // the other regions stay unshaded
  for (const m of [2, 3, 4, 5, 6]) await expect(region(app, m)).not.toHaveClass(/hl/);
  // click again: unshaded
  await clickAt(app, 'kit-venn', 195, 105);
  await expect(region(app, 1)).not.toHaveClass(/hl/);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: 0, 7');
  await clickAt(app, 'kit-venn', 280, 152);
  await clickAt(app, 'kit-venn', 60, 280);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: none');
  await app.expectClean();
});

test('three sets: every region can be hit by a click at its label position', async ({ app }) => {
  await app.open(ROUTE);
  const pos = [[60, 280], [195, 105], [365, 105], [280, 85], [280, 255], [237, 185], [323, 185], [280, 152]];
  for (let m = 0; m < 8; m++) await clickAt(app, 'kit-venn', pos[m][0], pos[m][1]);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: 0, 1, 2, 3, 4, 5, 6, 7');
  await app.screenshot('kit-venn-all');
  for (let m = 0; m < 8; m++) await clickAt(app, 'kit-venn', pos[m][0], pos[m][1]);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: none');
  await app.expectClean();
});

test('three sets: keyboard moves between regions, clamped, Enter and Space toggle', async ({ app }) => {
  await app.open(ROUTE);
  await region(app, 0).focus();
  expect(await activeId(app)).toBe('kit-venn-region-0');
  await app.page.keyboard.press('ArrowLeft'); // clamped at the first
  expect(await activeId(app)).toBe('kit-venn-region-0');
  await app.page.keyboard.press('ArrowRight');
  expect(await activeId(app)).toBe('kit-venn-region-1');
  await app.page.keyboard.press('ArrowDown');
  expect(await activeId(app)).toBe('kit-venn-region-2');
  await app.page.keyboard.press('Enter');
  await expect(region(app, 2)).toHaveClass(/hl/);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: 2');
  await app.page.keyboard.press('End');
  expect(await activeId(app)).toBe('kit-venn-region-7');
  await app.page.keyboard.press('ArrowRight'); // clamped at the last
  expect(await activeId(app)).toBe('kit-venn-region-7');
  await app.page.keyboard.press('Space');
  await expect(region(app, 7)).toHaveClass(/hl/);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: 2, 7');
  await app.page.keyboard.press('ArrowUp');
  await app.page.keyboard.press('ArrowUp');
  expect(await activeId(app)).toBe('kit-venn-region-5');
  await app.page.keyboard.press('Home');
  expect(await activeId(app)).toBe('kit-venn-region-0');
  expect(await app.page.locator('[data-testid^="kit-venn-region-"][tabindex="0"]').count()).toBe(1);
  await expect(region(app, 0)).toHaveAttribute('tabindex', '0');
  // toggle the two chosen regions off again
  await region(app, 2).focus();
  await app.page.keyboard.press('Enter');
  await region(app, 7).focus();
  await app.page.keyboard.press('Enter');
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: none');
  await app.expectClean();
});

test('two sets: read-only diagram with four regions, classes and no focus', async ({ app }) => {
  await app.open(ROUTE);
  const svg = app.byTestId('kit-venn2');
  await expect(svg).toBeVisible();
  await expect(svg).toHaveAttribute('role', 'img');
  await expect(svg).toHaveAttribute('aria-label', 'Read-only Venn diagram of Evens and Squares');
  await expect(svg.locator('[data-testid^="kit-venn2-region-"]')).toHaveCount(4);
  await expect(svg.locator('[data-testid^="kit-venn2-set-"]')).toHaveCount(2);
  const names = ['outside Evens and Squares', 'in Evens, not Squares', 'in Squares, not Evens', 'in Evens and Squares'];
  for (let m = 0; m < 4; m++) {
    await expect(region(app, m, 'kit-venn2')).toHaveAttribute('aria-label', names[m]);
    await expect(region(app, m, 'kit-venn2')).not.toHaveAttribute('tabindex', /.*/);
    await expect(region(app, m, 'kit-venn2')).not.toHaveAttribute('role', 'button');
  }
  await expect(region(app, 1, 'kit-venn2')).toHaveClass(/ok/);
  await expect(region(app, 2, 'kit-venn2')).toHaveClass(/bad/);
  await expect(region(app, 3, 'kit-venn2')).toHaveClass(/hl/);
  await expect(region(app, 0, 'kit-venn2')).not.toHaveClass(/hl|ok|bad/);
  // clicking does nothing
  await clickAt(app, 'kit-venn2', 280, 160);
  await expect.poll(() => app.readText('kit-venn-status')).toBe('Chosen masks: none');
  await expect(svg.locator('title', { hasText: 'Evens' }).first()).toBeAttached();
  await expect(svg.locator('text.venn-universe')).toHaveText('N');
  expect(await svg.locator('[tabindex]').count()).toBe(0);
  await app.screenshot('kit-venn2');
  await app.expectNoRawDollar();
  await app.expectClean();
});

test('two sets: Tab never stops on a read-only region', async ({ app }) => {
  await app.open(ROUTE);
  await region(app, 7).focus();
  for (let i = 0; i < 6; i++) {
    await app.page.keyboard.press('Tab');
    const id = await activeId(app);
    expect(id ?? '').not.toMatch(/^kit-venn2-region-/);
  }
  await app.expectClean();
});

test('three sets: hovering keeps the shade visible and clicking shows at once', async ({ app }) => {
  await app.open(ROUTE);
  const fill = (m) => region(app, m).locator('.venn-shape').evaluate((el) => getComputedStyle(el).fill);
  const svg = app.byTestId('kit-venn');
  await svg.scrollIntoViewIfNeeded();
  const s = (await svg.boundingBox()).width / 560;
  const at = { x: 195 * s, y: 105 * s };
  await svg.hover({ position: at });
  const hoverUnshaded = await fill(1);
  await svg.click({ position: at }); // the pointer stays over the region
  await expect(region(app, 1)).toHaveClass(/hl/);
  expect(await fill(1)).not.toBe(hoverUnshaded);
  await svg.click({ position: at });
  await expect(region(app, 1)).not.toHaveClass(/hl/);
  await app.expectClean();
});
