// §1.1 Divisibility grid: certificate of the focused cell, keyboard movement, b = 0 row.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.1/labs';

test('div-grid: focusing (b = 4, a = -8) shows -8 = 4·(-2)', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId('lab-div-grid')).toBeVisible();
  await app.byTestId('div-grid-cell-4--8').click();
  await expect(app.byTestId('div-grid-verdict')).toHaveText(/−8 = 4·\(−2\)/);
  await expect(app.byTestId('div-grid-why')).toBeVisible();
  await app.screenshot('div-grid-4-minus8');
  await app.expectClean();
});

test('div-grid: arrow keys move, non-divisor shows surrounding multiples, b = 0 not defined', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId('div-grid-cell-1-0').click();
  await app.byTestId('div-grid-cell-1-0').press('ArrowRight');
  await expect(app.byTestId('div-grid-focus')).toHaveText(/b = 1, a = 1/);
  await app.byTestId('div-grid-cell-1-1').press('ArrowUp');
  await expect(app.byTestId('div-grid-focus')).toHaveText(/b = 0, a = 1/);
  await expect(app.byTestId('div-grid-verdict')).toContainText('not defined');
  await app.byTestId('div-grid-cell-0-1').press('End');
  await expect(app.byTestId('div-grid-focus')).toHaveText(/b = 0, a = 12/);
  await app.byTestId('div-grid-cell-0-12').press('ArrowRight');
  await expect(app.byTestId('div-grid-focus')).toHaveText(/b = 0, a = 12/);
  await app.byTestId('div-grid-cell-0-12').press('ArrowDown');
  await app.byTestId('div-grid-cell-1-12').press('ArrowDown');
  await expect(app.byTestId('div-grid-focus')).toHaveText(/b = 2, a = 12/);
  await app.byTestId('div-grid-cell-4--7').click();
  await expect(app.byTestId('div-grid-verdict')).toContainText('between the consecutive multiples −8 and −4');
  await app.expectClean();
});
