// §1.4 Counterexample hunter: pick a claim, test values, read the verdict and certificate,
// ask for the first counterexample in the stated order.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.4/labs';

test('cx hunter: 2^p + 1 claim: holds at 2, hypothesis fails at 4, counterexample at 3; first is 3', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId('lab-cx-hunter')).toBeVisible();
  await app.byTestId('cx-hunter-claim-two-pow').check();
  await expect(app.byTestId('cx-hunter-cite')).toContainText('1.4.0.8');

  await app.fill('cx-hunter-input-p', '2');
  await app.byTestId('cx-hunter-check').click();
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('holds here');

  await app.fill('cx-hunter-input-p', '4');
  await app.byTestId('cx-hunter-check').click();
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('hypothesis fails');
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('not a counterexample');

  await app.fill('cx-hunter-input-p', '3');
  await app.byTestId('cx-hunter-check').click();
  await expect(app.byTestId('cx-hunter-verdict')).toContainText('a counterexample');
  await expect(app.byTestId('cx-hunter-hypothesis-result')).toContainText('Hypothesis holds');
  await expect(app.byTestId('cx-hunter-conclusion-result')).toContainText('Conclusion fails');
  await expect.poll(() => app.text('cx-hunter-certificate')).toContain('9 = 3');
  await expect(app.byTestId('cx-hunter-order')).toContainText('Search order');

  await app.byTestId('cx-hunter-first').click();
  await expect(app.byTestId('cx-hunter-first-result')).toContainText('p = 3');
  await app.screenshot('cx-hunter-1');
  await app.expectClean();
});

test('cx hunter: errors are sentences; decoy has no counterexample; keyboard', async ({ app }) => {
  await app.open(ROUTE);
  await app.byTestId('cx-hunter-claim-two-pow').check();
  await app.fill('cx-hunter-input-p', 'abc');
  await app.byTestId('cx-hunter-input-p').press('Enter');
  await expect(app.byTestId('cx-hunter-error')).toContainText('not a whole number');
  await app.fill('cx-hunter-input-p', '12345678901234567890123456');
  await app.byTestId('cx-hunter-input-p').press('Enter');
  await expect(app.byTestId('cx-hunter-error')).toContainText('too large');
  await app.fill('cx-hunter-input-p', '5000');
  await app.byTestId('cx-hunter-check').click();
  await expect(app.byTestId('cx-hunter-error')).toContainText('from 0 to 100');

  // arrow keys move between claims
  await app.byTestId('cx-hunter-claim-two-pow').focus();
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId('cx-hunter-claim-no-composite')).toBeChecked();
  await expect(app.byTestId('cx-hunter-cite')).toContainText('1.4.0.10');

  await app.byTestId('cx-hunter-claim-odd-square').check();
  await app.fill('cx-hunter-bound', '200');
  await app.byTestId('cx-hunter-first').click();
  await expect(app.byTestId('cx-hunter-first-result')).toContainText('evidence, not a proof');

  await app.byTestId('cx-hunter-claim-product-split').check();
  await app.fill('cx-hunter-bound', '100');
  await app.byTestId('cx-hunter-first').click();
  await expect(app.byTestId('cx-hunter-first-error')).toContainText('at most 60');
  await app.fill('cx-hunter-bound', '10');
  await app.byTestId('cx-hunter-first').click();
  await expect(app.byTestId('cx-hunter-first-result')).toContainText('a = 4, b = 2, c = 2');

  await app.byTestId('cx-hunter-claim-four-square').check();
  await app.fill('cx-hunter-bound', '20');
  await app.byTestId('cx-hunter-first').click();
  await expect(app.byTestId('cx-hunter-first-result')).toContainText('n = −1');
  await app.expectClean();
});
