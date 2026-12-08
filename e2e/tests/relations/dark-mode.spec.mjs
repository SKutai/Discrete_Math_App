// Dark theme: every piece of visible text on the relations routes keeps contrast >= 4.5 against the
// background it is actually drawn on (inline pastel chips must set text colour with their background).
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTES = ['#/s/3.1', '#/s/3.1/labs', '#/s/3.2', '#/s/3.2/labs', '#/s/3.3', '#/s/3.3/labs', '#/s/3.2/puzzles', '#/s/3.3/puzzles'];

// Returns [{text, ratio, ...}] for every leaf element with direct visible text whose contrast is below 4.5.
async function lowContrast(page) {
  return page.evaluate(() => {
    const parse = (c) => {
      const m = c.match(/rgba?\(([^)]+)\)/);
      if (!m) return null;
      const p = m[1].split(/[ ,/]+/).filter(Boolean).map(Number);
      return { r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1 };
    };
    const lum = ({ r, g, b }) => {
      const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); };
      return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
    };
    const bgOf = (el) => {
      for (let e = el; e; e = e.parentElement) {
        const c = parse(getComputedStyle(e).backgroundColor);
        if (c && c.a > 0.5) return c;
      }
      return { r: 255, g: 255, b: 255, a: 1 };
    };
    const bad = [];
    const root = document.querySelector('main') || document.body;
    for (const el of root.querySelectorAll('*')) {
      if (el.closest('.katex-mathml, svg')) continue;
      const own = [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
      if (!own) continue;
      const cs = getComputedStyle(el);
      if (cs.visibility === 'hidden' || cs.display === 'none') continue;
      const r = el.getBoundingClientRect();
      if (r.width < 2 || r.height < 2) continue;
      if (el.matches(':disabled, [aria-disabled="true"]')) continue;
      const fg = parse(cs.color);
      const bg = bgOf(el);
      if (!fg) continue;
      const l1 = lum(fg), l2 = lum(bg);
      const ratio = (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
      if (ratio < 4.5) bad.push({ text: el.textContent.trim().slice(0, 30), ratio: Math.round(ratio * 100) / 100, fg: cs.color, bg: `rgb(${bg.r},${bg.g},${bg.b})` });
    }
    return bad;
  });
}

test('relations routes stay readable in the Dark theme', async ({ freshApp: app }) => {
  await app.open('#/');
  await app.page.evaluate(() => localStorage.setItem('dm-theme', 'dark'));
  await app.page.reload();
  await expect(app.page.locator('html')).toHaveAttribute('data-theme', 'dark');
  for (const route of ROUTES) {
    await app.open(route);
    expect(await lowContrast(app.page), route).toEqual([]);
  }
});

test('partition chips and congruence classes are readable in Dark', async ({ freshApp: app }) => {
  await app.open('#/');
  await app.page.evaluate(() => localStorage.setItem('dm-theme', 'dark'));
  await app.page.reload();
  await expect(app.page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await app.open('#/s/3.3/labs', { waitFor: '[data-testid="relation-partition-grid"]' });
  await app.byTestId('relation-partition-mode-partition').click();
  await app.byTestId('relation-partition-preset-singletons').click();
  expect(await lowContrast(app.page), 'partition mode, singletons').toEqual([]);
  await app.byTestId('relation-partition-mode-relation').click();
  await app.byTestId('relation-partition-preset-identity').click();
  expect(await lowContrast(app.page), 'relation mode').toEqual([]);
  await app.open('#/s/3.2/labs');
  expect(await lowContrast(app.page), 'congruence explorer').toEqual([]);
});
