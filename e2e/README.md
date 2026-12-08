# e2e: browser tests and TeX validation

Run everything through the gate (`scripts/check.sh`); to run only these tests after `trunk build` in
`crates/dm-web` and `cargo run -q -p dm-catalog -- routes > e2e/.routes.txt`:

    cd e2e && npm ci && npx playwright test [tests/foundations] [-g "division"]

## Adding a test (any area)
Put `*.spec.mjs` files in `e2e/tests/<area>/` (areas: platform, foundations, logic-sets, relations,
induction, functions). Playwright picks up every `e2e/tests/**/*.spec.*`. Use the shared fixture:

    import { test, expect } from '../../lib/fixtures.mjs';
    test('lab works', async ({ app }) => {
      await app.open('#/s/1.3/labs');        // route; waits until #app has rendered content
      await app.fill('div-a', '12');         // by data-testid; falls back to typing for number inputs
      await expect(app.byTestId('div-q')).toHaveText(/4/);
      expect(await app.text('div-r')).toBe('0');   // normalised text (Unicode minus -> "-")
      await app.screenshot('my-lab');        // e2e/screenshots/my-lab.png (gitignored)
    });

* `app` shares one page per worker (loaded once, routes switch by `location.hash`) and fails the test at
  the end on any console error, page error or `.katex-error`. `app.expectClean()` checks mid-test (it also runs `app.expectNoRawDollar()`: no `$` in visible text outside code/pre/KaTeX MathML); helpers `app.type(testid, text)` (key by key, no Enter), `app.typeEnter(testid, text)`, `app.readText(testid)` (= `app.text`), `app.assertNoConsoleErrors()` (= `expectClean`);
  `app.allowErrors = true` opts out. `freshApp` gives a brand-new browser context (empty localStorage).
* The server: `lib/static-server.mjs` serves `crates/dm-web/dist` on 127.0.0.1 with an OS-assigned port
  (`DM_E2E_PORT` forces one). Tests get the URL via `DM_E2E_BASE_URL`; use `app.open`, never a fixed port.
* Env: `DM_E2E_WORKERS` (default 2), `DM_E2E_CHANNEL=chrome` (use installed Google Chrome),
  `DM_E2E_DIST` (serve another directory).
* Browser: Playwright's Chromium (`npx playwright install chromium`, cached in
  `~/Library/Caches/ms-playwright`); the config falls back to the installed Chrome if it is missing.

## TeX validation
`cargo run -q -p dm-catalog -- tex | node e2e/validate-tex.mjs` renders every fragment with KaTeX
(`throwOnError: true`, the version the app vendors) and prints each failure with its `where`.
