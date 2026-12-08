// §5.1 and §5.3 P1 puzzles: independent halves of a proof may come in either order.
import { test, expect } from '../../lib/fixtures.mjs';

async function addSteps(z, ids) {
  for (const s of ids) await z.locator(`.pool-step[data-step="${s}"] .step-add`).click();
}

test('P1 puzzles: shift solves with either half first, halving and power solve', async ({ app }) => {
  await app.open('#/s/5.1/puzzles');
  const shift = app.byTestId('puzzle-pz-5.1-shift');
  await expect(shift).toBeVisible();
  // an unfinished proof is not accepted
  await addSteps(shift, ['zero-target']);
  await shift.getByTestId('puzzle-check').click();
  await expect(shift.getByTestId('puzzle-result')).toContainText(/Not yet/);
  await shift.getByRole('button', { name: 'Reset' }).click();
  await addSteps(shift, ['inj-assume', 'inj-done', 'zero-target', 'no-preimage', 'not-onto', 'conclude']);
  await shift.getByTestId('puzzle-check').click();
  await expect(shift.getByTestId('puzzle-result')).toContainText('Correct');
  // the two halves are independent: the other order is a proof as well
  await shift.getByRole('button', { name: 'Reset' }).click();
  await addSteps(shift, ['zero-target', 'no-preimage', 'not-onto', 'inj-assume', 'inj-done', 'conclude']);
  await shift.getByTestId('puzzle-check').click();
  await expect(shift.getByTestId('puzzle-result')).toContainText('Correct');

  const halving = app.byTestId('puzzle-pz-5.1-halving');
  await addSteps(halving, ['wd', 'surj-assume', 'surj-pick', 'surj-check', 'noninj-pick', 'val-two', 'val-one', 'noninj-done', 'conclude']);
  await halving.getByTestId('puzzle-check').click();
  await expect(halving.getByTestId('puzzle-result')).toContainText('Correct');

  await app.open('#/s/5.3/puzzles');
  const power = app.byTestId('puzzle-pz-5.3-power');
  await expect(power).toBeVisible();
  await addSteps(power, ['plan', 'sub-take', 'sub-both', 'sub-done', 'sup-take', 'sup-elem', 'sup-done', 'conclude']);
  await power.getByTestId('puzzle-check').click();
  await expect(power.getByTestId('puzzle-result')).toContainText('Correct');
  await app.expectClean();
});
