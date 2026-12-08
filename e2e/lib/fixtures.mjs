// Shared Playwright fixtures. Import `test` and `expect` from here in every spec:
//
//   import { test, expect } from '../../lib/fixtures.mjs';
//   test('my lab works', async ({ app }) => {
//     await app.open('#/s/1.3/labs');          // route (with or without leading "/")
//     await app.fill('div-a', '12');           // fill the input with data-testid="div-a"
//     await expect(app.byTestId('div-q')).toHaveText(/4/);
//     await app.screenshot('my-lab');          // -> e2e/screenshots/my-lab.png
//     app.expectClean();                       // fails on console error / page error / .katex-error
//   });
//
// More helpers on `app`:
//   await app.type('lab-input', 'abc');        // focus the testid element (or its first input/textarea), select all,
//                                              //   type key by key so input events fire; no Enter
//   await app.typeEnter('lab-input', 'abc');   // same, then press Enter
//   await app.readText('div-q');               // alias of app.text: normalised text (Unicode minus -> "-", spaces collapsed)
//   await app.assertNoConsoleErrors();         // alias of expectClean(); also fails on page errors
//   await app.expectNoRawDollar();             // fails if visible text in #app (outside <code>, <pre>, KaTeX MathML/annotation)
//                                              //   still contains a "$" (an un-rendered TeX delimiter or a stray \$)
//
// `app` shares ONE page per worker (the app is loaded once; routes switch by location.hash),
// and collects console errors + page errors per test. Use `freshApp` for a page with a clean
// context (empty localStorage) loaded from scratch.
// Tests fail automatically at the end if any console error, page error or .katex-error was seen
// (opt out with `app.allowErrors = true`).
import { test as base, expect } from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
export const SCREENSHOT_DIR = path.resolve(here, '../screenshots');

export const sanitize = (s) =>
  String(s).replace(/^[#/]+/, '').replace(/[^A-Za-z0-9._-]+/g, '_').replace(/^_+|_+$/g, '') || 'home';

/** Normalise "#/s/1.3", "/s/1.3", "s/1.3", "/#/s/1.3" to "#/s/1.3"; "" and "/" to "#/". */
export function normalizeRoute(route) {
  let r = String(route).trim();
  const i = r.indexOf('#');
  if (i >= 0) r = r.slice(i + 1);
  r = r.replace(/^\/+/, '');
  return '#/' + r;
}

function baseUrl() {
  const u = process.env.DM_E2E_BASE_URL;
  if (!u) throw new Error('DM_E2E_BASE_URL not set (the global setup starts the server)');
  return u;
}

function attachErrorCollector(page, sink) {
  page.on('console', (m) => {
    if (m.type() === 'error') sink.push(`console.error: ${m.text()} (${m.location().url}:${m.location().lineNumber})`);
  });
  page.on('pageerror', (e) => sink.push(`pageerror: ${e.message}`));
}

function makeApp(page, errors) {
  const app = {
    page,
    errors,
    allowErrors: false,
    byTestId: (id) => page.getByTestId(id),

    /** Open a route and wait until #app has rendered content. Loads the app on first use. */
    async open(route, { waitFor } = {}) {
      const hash = normalizeRoute(route);
      const base = baseUrl() + '/';
      const loaded = page.url().startsWith(base) && (await page.locator('#app').count()) > 0;
      if (!loaded) {
        await page.goto(base + hash);
      } else if (new URL(page.url()).hash === hash) {
        await page.reload();
      } else {
        await page.evaluate((h) => { location.hash = h; }, hash);
      }
      await page.waitForFunction(
        () => { const a = document.querySelector('#app'); return !!a && (a.innerText.trim().length > 0 || !!a.querySelector('svg, canvas, img')); },
        undefined,
        { timeout: 60_000, polling: 100 },
      );
      if (waitFor) await page.locator(waitFor).first().waitFor({ timeout: 10_000 });
      // let the reactive UI and KaTeX settle: wait for 120 ms without DOM mutations in #app (max 3 s)
      await page.evaluate(() => new Promise((resolve) => {
        const root = document.querySelector('#app');
        let timer;
        const done = () => { obs.disconnect(); clearTimeout(cap); clearTimeout(timer); resolve(); };
        const bump = () => { clearTimeout(timer); timer = setTimeout(done, 120); };
        const obs = new MutationObserver(bump);
        obs.observe(root, { subtree: true, childList: true, characterData: true, attributes: true });
        const cap = setTimeout(done, 3000);
        bump();
      }));
      return hash;
    },

    /** Fill an input by data-testid (or an element containing one). Falls back to typing for <input type=number>. */
    async fill(testid, value) {
      let loc = page.getByTestId(testid);
      const tag = await loc.evaluate((el) => el.tagName);
      if (!['INPUT', 'TEXTAREA', 'SELECT'].includes(tag)) loc = loc.locator('input, textarea').first();
      try {
        await loc.fill(value);
      } catch {
        // e.g. non-numeric text into a number input: type it key by key instead
        await loc.click();
        await page.keyboard.press('ControlOrMeta+a');
        await page.keyboard.press('Backspace');
        if (value) await page.keyboard.type(value);
      }
    },

    /** Text of an output element, with the Unicode minus turned into "-" and whitespace collapsed. */
    async text(testid) {
      const t = await page.getByTestId(testid).innerText();
      return t.replace(/[−‒–]/g, '-').replace(/\s+/g, ' ').trim();
    },

    /** Focus a testid element (or its first input/textarea), select all, and type key by key. No Enter. */
    async type(testid, text) {
      let loc = page.getByTestId(testid);
      const tag = await loc.evaluate((el) => el.tagName);
      if (!['INPUT', 'TEXTAREA'].includes(tag)) loc = loc.locator('input, textarea').first();
      await loc.click();
      await page.keyboard.press('ControlOrMeta+a');
      await page.keyboard.press('Backspace');
      if (text) await page.keyboard.type(String(text));
    },

    /** `type`, then press Enter. */
    async typeEnter(testid, text) {
      await app.type(testid, text);
      await page.keyboard.press('Enter');
    },

    /** Alias of `text`. */
    readText: (testid) => app.text(testid),

    /** Alias of `expectClean` (console errors, page errors, .katex-error). */
    assertNoConsoleErrors: () => app.expectClean(),

    /** Fail if visible text in #app contains a "$" outside <code>, <pre>, .katex-mathml and <annotation>. */
    async expectNoRawDollar() {
      const hits = await page.evaluate(() => {
        const root = document.querySelector('#app');
        if (!root) return [];
        const clone = root.cloneNode(true);
        clone.querySelectorAll('code, pre, .katex-mathml, annotation, script, style').forEach((n) => n.remove());
        return (clone.textContent || '').split(/\n+/).filter((l) => l.includes('$')).map((l) => l.trim().slice(0, 120));
      });
      expect(hits, 'raw "$" in visible text (un-rendered TeX delimiter or stray dollar)').toEqual([]);
    },

    /** Number of rendered KaTeX errors on the page. */
    katexErrors: () => page.locator('.katex-error').count(),

    async screenshot(name) {
      fs.mkdirSync(SCREENSHOT_DIR, { recursive: true });
      const file = path.join(SCREENSHOT_DIR, `${sanitize(name)}.png`);
      await page.screenshot({ path: file, fullPage: true });
      return file;
    },

    /** Throw if any console error / page error / .katex-error has been seen since the test began. */
    async expectClean() {
      const k = await app.katexErrors();
      const all = [...errors];
      if (k > 0) all.push(`${k} .katex-error element(s) on the page`);
      expect(all, 'console errors, page errors or KaTeX errors').toEqual([]);
      await app.expectNoRawDollar();
    },
  };
  return app;
}

export const test = base.extend({
  // One page per worker: the app is loaded once, later routes switch by hash.
  workerPage: [async ({ browser }, use) => {
    const context = await browser.newContext();
    const page = await context.newPage();
    const sink = [];
    attachErrorCollector(page, sink);
    await use({ page, sink });
    await context.close();
  }, { scope: 'worker' }],

  app: async ({ workerPage }, use) => {
    workerPage.sink.length = 0;
    const app = makeApp(workerPage.page, workerPage.sink);
    await use(app);
    if (!app.allowErrors) await app.expectClean();
  },

  freshApp: async ({ browser }, use) => {
    const context = await browser.newContext();
    const page = await context.newPage();
    const sink = [];
    attachErrorCollector(page, sink);
    const app = makeApp(page, sink);
    await use(app);
    try {
      if (!app.allowErrors) await app.expectClean();
    } finally {
      await context.close();
    }
  },
});

export { expect };
