// §1.4 Witness checker: composite above a bound, common multiple of 2..n, m = qn + r.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.4/labs';

test('witness check: composite witness 102 passes, 101 and 100 fail', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId('lab-witness-check')).toBeVisible();
  await app.byTestId('witness-check-cand-check').click();
  await expect(app.byTestId('witness-check-cand-verdict')).toContainText('is a witness');
  await expect(app.byTestId('witness-check-cand-check2')).toContainText('102 = 2·51');

  await app.fill('witness-check-cand-n', '101');
  await app.byTestId('witness-check-cand-n').press('Enter');
  await expect(app.byTestId('witness-check-cand-verdict')).toContainText('not a witness');
  await expect(app.byTestId('witness-check-cand-check2')).toContainText('prime');

  await app.fill('witness-check-cand-n', '100');
  await app.byTestId('witness-check-cand-check').click();
  await expect(app.byTestId('witness-check-cand-check1')).toContainText('fails');

  await app.fill('witness-check-cand-n', 'abc');
  await app.byTestId('witness-check-cand-check').click();
  await expect(app.byTestId('witness-check-cand-error')).toContainText('not a whole number');
  await app.fill('witness-check-cand-n', '12345678901234567890123456');
  await app.byTestId('witness-check-cand-check').click();
  await expect(app.byTestId('witness-check-cand-error')).toContainText('too large');
  await app.expectClean();
});

test('witness check: common multiple is not unique; remainder pair is unique only with a range', async ({ app }) => {
  await app.open(ROUTE);
  // arrow keys move between claims
  await app.byTestId('witness-check-tab-composite').focus();
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId('witness-check-tab-multiple')).toBeChecked();

  await app.byTestId('witness-check-lcm-check').click();
  await expect(app.byTestId('witness-check-lcm-result')).toContainText('2520');
  await expect(app.byTestId('witness-check-lcm-list')).toContainText('5040');
  await app.fill('witness-check-lcm-m', '7');
  await app.byTestId('witness-check-lcm-check').click();
  await expect(app.byTestId('witness-check-lcm-cand')).toContainText('does not divide');
  await app.fill('witness-check-lcm-n', '1');
  await app.byTestId('witness-check-lcm-check').click();
  await expect(app.byTestId('witness-check-lcm-result')).toContainText('m = 1');
  await app.fill('witness-check-lcm-n', '99');
  await app.byTestId('witness-check-lcm-check').click();
  await expect(app.byTestId('witness-check-lcm-error')).toContainText('1 to 40');

  await app.byTestId('witness-check-tab-remainder').check();
  await app.byTestId('witness-check-rep-check').click();
  await expect(app.byTestId('witness-check-rep-verdict')).toContainText('Exactly one pair');
  await expect(app.byTestId('witness-check-rep-list')).toContainText('(−4)·5 + (3)');
  await app.byTestId('witness-check-rep-any').check();
  await app.byTestId('witness-check-rep-check').click();
  await expect(app.byTestId('witness-check-rep-verdict')).toContainText('11 pairs');
  await app.fill('witness-check-rep-n', '0');
  await app.byTestId('witness-check-rep-check').click();
  await expect(app.byTestId('witness-check-rep-error')).toContainText('positive');
  await app.fill('witness-check-rep-n', '5');
  await app.byTestId('witness-check-rep-check').click();
  await app.screenshot('witness-check-1');
  await app.expectClean();
});
