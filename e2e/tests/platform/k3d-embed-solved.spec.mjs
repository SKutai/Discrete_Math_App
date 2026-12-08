// K3d: inline lesson embeds carry a scoping wrapper; a solved puzzle shows a check mark after a reload.
import { test, expect } from '../../lib/fixtures.mjs';

const PUZZLE = 'three-exceeds-minus-two';
// ORDER is the correct step order of this puzzle in crates/area-foundations/src/content/s1_1/puzzles.rs
const ORDER = ['difference', 'natural', 'nonzero', 'conclude'];

test('lesson tab wraps inline embeds in lesson-embed-<kind>-<id>', async ({ app }) => {
  await app.open('#/s/1.1');
  const embed = app.byTestId(`lesson-embed-puzzle-${PUZZLE}`);
  await expect(embed).toBeVisible();
  // the inner test ids keep their names and live inside the wrapper
  await expect(embed.getByTestId(`puzzle-${PUZZLE}`)).toBeVisible();
  await expect(embed.getByTestId('puzzle-check')).toBeVisible();
  // exactly one wrapper per embed id
  await expect(app.byTestId(`lesson-embed-puzzle-${PUZZLE}`)).toHaveCount(1);
  await app.expectClean();
});

test('a solved puzzle shows a check mark, also after a reload', async ({ freshApp: app }) => {
  await app.open('#/s/1.1'); // fresh context: empty progress
  const embed = app.byTestId(`lesson-embed-puzzle-${PUZZLE}`);
  await expect(embed).toBeVisible();
  await expect(embed.getByTestId('puzzle-solved')).toHaveCount(0);

  for (const s of ORDER) await embed.locator(`.pool-step[data-step="${s}"] .step-add`).click();
  await embed.getByTestId('puzzle-check').click();
  await expect(embed.getByTestId('puzzle-result')).toContainText('Correct');
  // right after solving
  const mark = embed.getByTestId('puzzle-solved');
  await expect(mark).toHaveCount(1);
  await expect(mark).toBeVisible();
  await expect(mark).toHaveAttribute('aria-label', 'Solved before');

  // reload: the puzzle is fresh again but the mark comes from stored progress
  await app.open('#/s/1.1');
  const again = app.byTestId(`lesson-embed-puzzle-${PUZZLE}`);
  await expect(again.getByTestId('puzzle-solved')).toHaveCount(1);
  await expect(again.getByTestId('puzzle-result')).toHaveText('');

  // the Puzzles tab shows it too
  await app.open('#/s/1.1/puzzles');
  await expect(app.byTestId(`puzzle-${PUZZLE}`).getByTestId('puzzle-solved')).toHaveCount(1);
  await app.expectClean();
});
