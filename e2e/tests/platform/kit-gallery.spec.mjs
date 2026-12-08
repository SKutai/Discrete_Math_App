// Kit gallery (#/s/kit/labs): FormulaInput and TruthGrid.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/kit/labs';
const activeId = (app) => app.page.evaluate(() => document.activeElement?.getAttribute('data-testid'));
const inputValue = (app, id) => app.byTestId(id).inputValue();

test('formula input: palette inserts at the caret and keeps focus', async ({ app }) => {
  await app.open(ROUTE);
  await app.type('kit-formula-input', 'pq');
  await app.page.keyboard.press('ArrowLeft');
  await app.byTestId('kit-formula-input-sym-1').click(); // ∧
  expect(await inputValue(app, 'kit-formula-input')).toBe('p∧q');
  expect(await activeId(app)).toBe('kit-formula-input');
  await app.page.keyboard.type('r'); // the caret sits after the inserted symbol
  expect(await inputValue(app, 'kit-formula-input')).toBe('p∧rq');
  await expect(app.byTestId('kit-formula-input-sym-1')).toHaveAttribute('aria-label', 'and');
});

test('formula input: Enter shows the text; parenthesis error is underlined', async ({ app }) => {
  await app.open(ROUTE);
  await app.typeEnter('kit-formula-input', '(p ∧ q');
  await expect.poll(() => app.readText('kit-formula-entered')).toContain('(p ∧ q');
  await expect(app.byTestId('kit-formula-input-error')).toBeVisible();
  await expect.poll(() => app.readText('kit-formula-verdict')).toContain('unmatched parenthesis at position 1');
  await app.type('kit-formula-input', '(p ∧ q)');
  await expect(app.byTestId('kit-formula-input-error')).toHaveCount(0);
  await app.screenshot('kit-gallery');
});

test('formula input: empty, junk and very long input do not break', async ({ app }) => {
  await app.open(ROUTE);
  await app.type('kit-formula-input', '');
  await app.byTestId('kit-formula-input-sym-0').click();
  expect(await inputValue(app, 'kit-formula-input')).toBe('¬');
  await app.type('kit-formula-input', ')))−é😀(');
  await expect(app.byTestId('kit-formula-input-error')).toBeVisible();
  await app.byTestId('kit-formula-input').fill('(p∧'.repeat(3000));
  await expect(app.byTestId('kit-formula-input-error')).toBeVisible();
  await app.type('kit-formula-input', '');
  await expect(app.byTestId('kit-formula-input-error')).toHaveCount(0);
  await app.expectClean();
});

test('truth grid: click cycles blank, T, F, blank; read-only cells ignore clicks', async ({ app }) => {
  await app.open(ROUTE);
  const cell = 'kit-grid-cell-0-2';
  const seen = [await app.readText(cell)];
  for (let i = 0; i < 3; i++) {
    await app.byTestId(cell).click();
    seen.push(await app.readText(cell));
  }
  expect(seen).toEqual(['—', 'T', 'F', '—']);
  await app.byTestId('kit-grid-cell-0-0').click();
  expect(await app.readText('kit-grid-cell-0-0')).toBe('T');
  expect(await app.readText('kit-grid-cell-1-1')).toBe('F');
});

test('truth grid: arrows move focus, t / f / Backspace edit, row highlight follows focus', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId('kit-grid-cell-0-2').focus();
  expect(await activeId(app)).toBe('kit-grid-cell-0-2');
  await app.page.keyboard.press('ArrowDown');
  expect(await activeId(app)).toBe('kit-grid-cell-1-2');
  await expect(app.byTestId('kit-grid-cell-1-0')).toHaveClass(/hl/);
  await expect.poll(() => app.readText('kit-grid-focus')).toContain('Focused row: 2');
  await app.page.keyboard.press('t');
  expect(await app.readText('kit-grid-cell-1-2')).toBe('T');
  await app.page.keyboard.press('f');
  expect(await app.readText('kit-grid-cell-1-2')).toBe('F');
  await app.page.keyboard.press('Backspace');
  expect(await app.readText('kit-grid-cell-1-2')).toBe('—');
  await app.page.keyboard.press('Space');
  expect(await app.readText('kit-grid-cell-1-2')).toBe('T');
  await app.page.keyboard.press('Control+f'); // modified keys must not edit the cell
  expect(await app.readText('kit-grid-cell-1-2')).toBe('T');
  await app.page.keyboard.press('ArrowLeft');
  expect(await activeId(app)).toBe('kit-grid-cell-1-1');
  await app.page.keyboard.press('t'); // read-only cell: no change
  expect(await app.readText('kit-grid-cell-1-1')).toBe('F');
  await app.page.keyboard.press('ArrowLeft');
  await app.page.keyboard.press('ArrowLeft');
  expect(await activeId(app)).toBe('kit-grid-cell-1-0'); // clamped, no wrap
  await app.page.keyboard.press('ArrowUp');
  await app.page.keyboard.press('ArrowUp');
  expect(await activeId(app)).toBe('kit-grid-cell-0-0');
  // roving tabindex: exactly one cell is tabbable
  expect(await app.page.locator('[data-testid^="kit-grid-cell-"][tabindex="0"]').count()).toBe(1);
  await app.screenshot('kit-gallery-grid');
  await app.expectClean();
});
