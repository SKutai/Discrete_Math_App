// §1.3 Division explorer lab: Euclidean division a = b*q + r with 0 <= r < |b|.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/1.3/labs';

test('division explorer: -7 divided by 3 gives q = -3, r = 2', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '-7');
  await app.fill('div-b', '3');
  await expect.poll(() => app.text('div-q')).toMatch(/(^|[^\d])-3(?!\d)/);
  await expect.poll(() => app.text('div-r')).toMatch(/(^|[^\d])2(?!\d)/);
  await expect(app.byTestId('div-identity')).not.toBeEmpty();
  await expect(app.byTestId('number-line')).toBeVisible();
  await expect(app.byTestId('div-error')).toHaveCount(0);
  await app.screenshot('division-explorer-neg7-by-3');
});

test('division explorer: b = 0 shows an error, no crash', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill('div-a', '7');
  await app.fill('div-b', '0');
  await expect(app.byTestId('div-error')).toBeVisible();
  await app.screenshot('division-explorer-b-zero');
  await app.expectClean();
  // recover: a valid divisor makes the error go away again
  await app.fill('div-b', '2');
  await expect.poll(() => app.text('div-q')).toMatch(/(^|[^\d])3(?!\d)/);
});

test('division explorer: junk input does not crash the app', async ({ app }) => {
  await app.open(ROUTE);
  for (const junk of ['abc', '', '99999999999999999999999']) {
    await app.fill('div-a', junk);
    await app.fill('div-b', '3');
    await app.expectClean();
    await app.fill('div-a', '5');
    await app.fill('div-b', junk);
    await app.expectClean();
  }
  await expect(app.byTestId('section-title')).toBeVisible();
  await app.screenshot('division-explorer-junk');
});
