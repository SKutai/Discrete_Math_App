// Opens every route printed by `dm-catalog -- routes` (the gate writes them to e2e/.routes.txt)
// and fails on any console error, page error or .katex-error. Saves a full-page screenshot per route.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { test, expect, normalizeRoute } from '../../lib/fixtures.mjs';

const routesFile = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../.routes.txt');
const routes = fs.existsSync(routesFile)
  ? [...new Set(fs.readFileSync(routesFile, 'utf8').split('\n').map((s) => s.trim()).filter(Boolean))]
  : [];

test.describe('every route renders cleanly', () => {
  test('route list is present', () => {
    expect(
      routes.length,
      `${routesFile} is missing or empty: run "cargo run -q -p dm-catalog -- routes > e2e/.routes.txt"`,
    ).toBeGreaterThan(0);
  });

  for (const route of routes) {
    test(`route ${route}`, async ({ app }) => {
      const hash = await app.open(route);
      await expect(app.page.locator('#app')).not.toBeEmpty();
      await app.screenshot(normalizeRoute(hash));
      // the fixture additionally fails the test on console/page errors and .katex-error
      await app.expectClean();
      await app.expectNoRawDollar(); // also run by expectClean; explicit so the sweep never loses it
    });
  }
});
