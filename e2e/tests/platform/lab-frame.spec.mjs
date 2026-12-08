// LabFrame pass-through (default data-testid), the e2e helpers type/typeEnter/readText,
// assertNoConsoleErrors and the raw-dollar guard, on the section 1.3 lab.
import { test, expect } from '../../lib/fixtures.mjs';

test('LabFrame renders section.lab with a data-testid; helpers type and read', async ({ app }) => {
  await app.open('#/s/1.3/labs');
  const lab = app.page.locator('section.lab').first();
  await expect(lab).toBeVisible();
  const labId = await lab.getAttribute('data-lab');
  expect(labId).toBeTruthy();
  // default test id is lab-<info.id> unless the caller passed `testid`
  const testid = await lab.getAttribute('data-testid');
  expect(testid).toBeTruthy();
  expect(testid).toBe(`lab-${labId}`);
  await expect(app.byTestId(testid)).toBeVisible();

  await app.type('div-a', '-7');
  await app.type('div-b', '3');
  await expect.poll(() => app.readText('div-q')).toMatch(/(^|[^\d])-3(?!\d)/);
  await app.typeEnter('div-b', '4');
  await expect.poll(() => app.readText('div-q')).toMatch(/(^|[^\d])-2(?!\d)/);

  await app.assertNoConsoleErrors();
  await app.expectNoRawDollar();
});

test('expectNoRawDollar fails on a stray dollar and ignores code', async ({ app }) => {
  await app.open('#/s/1.3/labs');
  await app.page.evaluate(() => {
    const d = document.createElement('div');
    d.id = 'dm-test-dollar';
    d.innerHTML = '<code>$x$</code><pre>$y$</pre>';
    document.querySelector('#app').appendChild(d);
  });
  await app.expectNoRawDollar(); // code/pre are ignored
  await app.page.evaluate(() => { document.querySelector('#dm-test-dollar').innerHTML = '<p>price $5</p>'; });
  await expect(app.expectNoRawDollar()).rejects.toThrow();
  await app.page.evaluate(() => document.querySelector('#dm-test-dollar').remove());
});
