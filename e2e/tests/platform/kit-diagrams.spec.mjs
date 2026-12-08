// Kit gallery (#/s/kit/labs): ArrowDiagram and RelationDigraph.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/kit/labs';
const activeId = (app) => app.page.evaluate(() => document.activeElement?.getAttribute('data-testid'));
const pathD = (app, id) => app.byTestId(id).locator('path').getAttribute('d');

test('arrow diagram: three arrows, click sets the readout, arrows follow the mapping', async ({ app }) => {
  await app.open(ROUTE);
  const svg = app.byTestId('kit-arrows');
  await expect(svg).toBeVisible();
  await expect(svg).toHaveAttribute('role', 'group');
  await expect(svg.locator('[data-testid^="kit-arrows-arrow-"]')).toHaveCount(3);
  await expect(app.byTestId('kit-arrows-arrow-0')).toHaveAttribute('data-from', '0,0');
  await expect(app.byTestId('kit-arrows-arrow-0')).toHaveAttribute('data-to', '1,1');
  await expect(app.byTestId('kit-arrows-arrow-0')).toHaveAttribute('aria-label', 'from 1 to b');
  await app.byTestId('kit-arrows-node-0-1').click();
  await expect.poll(() => app.readText('kit-arrows-readout')).toContain('column 1 node 2');
  await expect(app.byTestId('kit-arrows-node-0-1')).toHaveClass(/hl/);
  await app.byTestId('kit-arrows-remap').click();
  await expect(app.byTestId('kit-arrows-arrow-0')).toHaveAttribute('data-to', '1,2');
  await expect(svg.locator('[data-testid^="kit-arrows-arrow-"]')).toHaveCount(3);
  await app.screenshot('kit-arrows');
  await app.expectClean();
});

test('arrow diagram: arrow keys move focus within and across columns, clamped', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId('kit-arrows-node-0-0').focus();
  expect(await activeId(app)).toBe('kit-arrows-node-0-0');
  await app.page.keyboard.press('ArrowDown');
  expect(await activeId(app)).toBe('kit-arrows-node-0-1');
  await app.page.keyboard.press('ArrowRight');
  expect(await activeId(app)).toBe('kit-arrows-node-1-1');
  await app.page.keyboard.press('ArrowRight'); // clamped, no wrap
  expect(await activeId(app)).toBe('kit-arrows-node-1-1');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  expect(await activeId(app)).toBe('kit-arrows-node-1-2');
  await app.page.keyboard.press('ArrowLeft');
  expect(await activeId(app)).toBe('kit-arrows-node-0-2');
  await app.page.keyboard.press('Enter');
  await expect.poll(() => app.readText('kit-arrows-readout')).toContain('column 1 node 3');
  expect(await app.page.locator('[data-testid^="kit-arrows-node-"][tabindex="0"]').count()).toBe(1);
  await app.expectClean();
});

test('relation digraph: loop and symmetric pair are drawn and distinct', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId('kit-digraph').locator('[data-testid^="kit-digraph-node-"]')).toHaveCount(4);
  await expect(app.byTestId('kit-digraph-edge-0-0')).toBeVisible(); // self-loop
  const ab = await pathD(app, 'kit-digraph-edge-0-1');
  const ba = await pathD(app, 'kit-digraph-edge-1-0');
  expect(ab).toBeTruthy();
  expect(ab).not.toBe(ba);
  expect(`${ab}${ba}${await pathD(app, 'kit-digraph-edge-0-0')}`).not.toMatch(/NaN|inf/);
  await expect(app.byTestId('kit-digraph-edge-2-3')).toHaveClass(/ok/);
  await app.screenshot('kit-digraph');
  await app.expectClean();
});

test('relation digraph: node click calls back, a button changes the edge count', async ({ app }) => {
  await app.open(ROUTE);
  const edges = app.byTestId('kit-digraph').locator('[data-testid^="kit-digraph-edge-"]');
  await expect(edges).toHaveCount(4);
  await expect.poll(() => app.readText('kit-digraph-count')).toBe('Edges: 4');
  await app.byTestId('kit-digraph-node-2').click();
  await expect.poll(() => app.readText('kit-digraph-readout')).toContain('Picked node: 3');
  await expect(app.byTestId('kit-digraph-node-2')).toHaveClass(/hl/);
  await app.byTestId('kit-digraph-toggle').click();
  await expect(edges).toHaveCount(5);
  await expect(app.byTestId('kit-digraph-edge-1-2')).toBeVisible();
  await expect.poll(() => app.readText('kit-digraph-count')).toBe('Edges: 5');
  await app.byTestId('kit-digraph-toggle').click();
  await expect(edges).toHaveCount(4);
  // keyboard: arrows move focus between nodes, Enter activates
  await app.byTestId('kit-digraph-node-0').focus();
  await app.page.keyboard.press('ArrowRight');
  expect(await activeId(app)).toBe('kit-digraph-node-1');
  await app.page.keyboard.press('Enter');
  await expect.poll(() => app.readText('kit-digraph-readout')).toContain('Picked node: 2');
  await app.page.keyboard.press('End');
  await app.page.keyboard.press('ArrowRight');
  expect(await activeId(app)).toBe('kit-digraph-node-3');
  await app.expectClean();
});
