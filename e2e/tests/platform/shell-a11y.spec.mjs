// Shell UX: skip link, focus management, theme toggle, tab arrow keys, home page.
// Every test uses a fresh browser context (empty localStorage), so progress and theme start clean.
import { test, expect } from '../../lib/fixtures.mjs';

const active = (page) =>
  page.evaluate(() => {
    const a = document.activeElement;
    return a ? { tag: a.tagName, id: a.id, testid: a.getAttribute('data-testid') } : null;
  });
const htmlTheme = (page) => page.evaluate(() => document.documentElement.getAttribute('data-theme'));
const rootBg = (page) => page.evaluate(() => getComputedStyle(document.documentElement).backgroundColor);
const LIGHT_BG = 'rgb(247, 246, 242)';
const DARK_BG = 'rgb(20, 23, 29)';

test('skip link: first Tab focuses it, Enter moves focus to main and keeps the route', async ({ freshApp: app }) => {
  await app.open('#/');
  // nothing steals the focus on first load
  expect((await active(app.page)).tag).toBe('BODY');
  await app.page.keyboard.press('Tab');
  expect((await active(app.page)).testid).toBe('skip-link');
  // visible on screen while focused, with a real outline
  const box = await app.byTestId('skip-link').boundingBox();
  expect(box.y).toBeGreaterThanOrEqual(0);
  expect(box.y + box.height).toBeGreaterThan(0);
  const outline = await app.byTestId('skip-link').evaluate((el) => {
    const c = getComputedStyle(el);
    return { style: c.outlineStyle, width: parseFloat(c.outlineWidth) };
  });
  expect(outline.style).not.toBe('none');
  expect(outline.width).toBeGreaterThanOrEqual(2);
  await app.page.keyboard.press('Enter');
  expect((await active(app.page)).id).toBe('content');
  expect(await app.page.evaluate(() => location.hash)).toBe('#/');
  await expect(app.page.locator('main#content')).toHaveAttribute('aria-label', /.+/);
  // the skip link is the first element inside #app
  expect(await app.page.evaluate(() => document.querySelector('#app').firstElementChild.getAttribute('data-testid'))).toBe('skip-link');
});

test('route change scrolls to top and focuses main', async ({ freshApp: app }) => {
  await app.open('#/s/1.3');
  await app.page.evaluate(() => window.scrollTo(0, 600));
  await app.page.locator('.sidebar a[data-section="1.2"]').click();
  await expect.poll(async () => (await active(app.page)).id).toBe('content');
  await expect(app.byTestId('section-title')).toContainText('1.2');
  expect(await app.page.evaluate(() => window.scrollY)).toBe(0);
  // tab links change the route too
  await app.byTestId('tab-labs').click();
  await expect.poll(async () => (await active(app.page)).id).toBe('content');
});

test('theme toggle cycles System, Light, Dark, sets data-theme and survives a reload', async ({ freshApp: app }) => {
  await app.open('#/');
  const toggle = app.byTestId('theme-toggle');
  await expect(toggle).toContainText('System');
  await expect(toggle).toHaveAttribute('aria-label', /System/);
  expect(await htmlTheme(app.page)).toBeNull();
  expect(await rootBg(app.page)).toBe(LIGHT_BG);

  await toggle.click();
  await expect(toggle).toContainText('Light');
  await expect(toggle).toHaveAttribute('aria-label', /Theme: Light/);
  expect(await htmlTheme(app.page)).toBe('light');

  await toggle.click();
  await expect(toggle).toContainText('Dark');
  expect(await htmlTheme(app.page)).toBe('dark');
  expect(await rootBg(app.page)).toBe(DARK_BG);
  expect(await app.page.evaluate(() => localStorage.getItem('dm-theme'))).toBe('dark');
  await app.screenshot('shell-theme-dark-home');

  // survives a reload, and is already applied from the stored value
  await app.page.reload();
  await expect(app.byTestId('theme-toggle')).toContainText('Dark');
  expect(await htmlTheme(app.page)).toBe('dark');
  expect(await rootBg(app.page)).toBe(DARK_BG);

  await app.byTestId('theme-toggle').click();
  await expect(app.byTestId('theme-toggle')).toContainText('System');
  expect(await htmlTheme(app.page)).toBeNull();
  expect(await rootBg(app.page)).toBe(LIGHT_BG);
  await app.page.reload();
  await expect(app.byTestId('theme-toggle')).toContainText('System');
  expect(await htmlTheme(app.page)).toBeNull();
});

test('theme System stays light even on a dark OS (dark is opt-in until the area dark pass); a junk stored value means System', async ({ freshApp: app }) => {
  await app.page.emulateMedia({ colorScheme: 'dark' });
  await app.open('#/s/1.3');
  expect(await htmlTheme(app.page)).toBeNull();
  expect(await rootBg(app.page)).toBe(LIGHT_BG);
  await app.byTestId('theme-toggle').click(); // Light
  expect(await htmlTheme(app.page)).toBe('light');
  expect(await rootBg(app.page)).toBe(LIGHT_BG);
  await app.byTestId('theme-toggle').click(); // Dark: opt-in
  expect(await htmlTheme(app.page)).toBe('dark');
  expect(await rootBg(app.page)).toBe(DARK_BG);
  await app.screenshot('shell-theme-dark-on-dark-os');
  await app.page.evaluate(() => localStorage.setItem('dm-theme', 'purple'));
  await app.page.reload();
  await expect(app.byTestId('theme-toggle')).toContainText('System');
  expect(await htmlTheme(app.page)).toBeNull();
  // lesson text stays readable in dark: KaTeX inherits the text colour
  await app.page.evaluate(() => localStorage.removeItem('dm-theme'));
  await app.page.reload();
  await app.open('#/s/1.3');
  const colours = await app.page.evaluate(() => {
    const k = document.querySelector('.katex');
    return k ? [getComputedStyle(k).color, getComputedStyle(k.closest('.block, .lesson, main')).color] : null;
  });
  expect(colours).not.toBeNull();
  expect(colours[0]).toBe(colours[1]);
});

test('tab links: arrow keys, Home and End move focus between the four links', async ({ freshApp: app }) => {
  await app.open('#/s/1.3');
  const order = ['tab-lesson', 'tab-labs', 'tab-puzzles', 'tab-practice'];
  await app.byTestId('tab-lesson').focus();
  const focused = async () => (await active(app.page)).testid;
  expect(await focused()).toBe('tab-lesson');
  await app.page.keyboard.press('ArrowRight');
  expect(await focused()).toBe('tab-labs');
  await app.page.keyboard.press('End');
  expect(await focused()).toBe(order[3]);
  await app.page.keyboard.press('ArrowRight'); // wraps
  expect(await focused()).toBe(order[0]);
  await app.page.keyboard.press('ArrowLeft'); // wraps back
  expect(await focused()).toBe(order[3]);
  await app.page.keyboard.press('Home');
  expect(await focused()).toBe(order[0]);
  // the focus ring is visible on a link focused by keyboard
  await app.page.keyboard.press('ArrowRight');
  const ring = await app.byTestId('tab-labs').evaluate((el) => {
    const c = getComputedStyle(el);
    return { style: c.outlineStyle, width: parseFloat(c.outlineWidth) };
  });
  expect(ring.style).not.toBe('none');
  expect(ring.width).toBeGreaterThan(0);
  // arrows only move focus; Enter follows the link
  await app.page.keyboard.press('Enter');
  await expect(app.page.locator('article.section-page')).toHaveAttribute('data-tab', /labs/i);
});

test('keyboard focus is visible on sidebar links, buttons and inputs', async ({ freshApp: app }) => {
  await app.open('#/s/1.3/labs');
  await app.page.keyboard.press('Tab'); // skip link
  await app.page.keyboard.press('Tab'); // brand link
  const check = () =>
    app.page.evaluate(() => {
      const c = getComputedStyle(document.activeElement);
      return { style: c.outlineStyle, width: parseFloat(c.outlineWidth), tag: document.activeElement.tagName };
    });
  let r = await check();
  expect(r.tag).toBe('A');
  expect(r.style).not.toBe('none');
  expect(r.width).toBeGreaterThan(0);
  for (const id of ['theme-toggle', 'div-a']) {
    await app.byTestId(id).focus();
    await app.page.keyboard.press('Shift+Tab');
    await app.page.keyboard.press('Tab'); // back onto it by keyboard, so :focus-visible applies
    r = await check();
    expect(r.style, id).not.toBe('none');
    expect(r.width, id).toBeGreaterThan(0);
  }
});

test('home: five chapters with section links, counts and a Continue link that follows progress', async ({ freshApp: app }) => {
  await app.open('#/');
  for (let n = 1; n <= 5; n++) await expect(app.byTestId(`home-chapter-${n}`)).toBeVisible();
  await expect(app.page.locator('[data-testid^="home-chapter-"]:not([data-testid^="home-chapter-title"])')).toHaveCount(5);
  // every sidebar section has a card entry with a link to its lesson
  const ids = await app.page.locator('.sidebar li a[data-section]').evaluateAll((as) => as.map((a) => a.dataset.section));
  expect(ids.length).toBeGreaterThanOrEqual(5);
  expect(ids).not.toContain('kit');
  await expect(app.page.locator('[data-testid^="home-section-"]')).toHaveCount(ids.length);
  for (const id of ids) {
    const li = app.byTestId(`home-section-${id}`);
    await expect(li.locator('a')).toHaveAttribute('href', `#/s/${id}`);
    await expect(app.byTestId(`home-counts-${id}`)).toContainText(/Puzzles .*Practice /);
  }
  // existing progress summary keeps its three counts
  const summary = app.byTestId('progress-summary');
  await expect(summary.locator('strong')).toHaveCount(3);
  await expect(summary).toContainText('Lessons visited: 0');
  await expect(app.byTestId('home-overall')).toContainText('0 of ');

  const cont = app.byTestId('home-start-link');
  await expect(cont).toHaveAttribute('href', `#/s/${ids[0]}`);
  await cont.click();
  await expect(app.byTestId('section-title')).toContainText(ids[0]);
  await app.page.locator('.brand').click();
  await expect(app.byTestId('home-start-link')).toHaveAttribute('href', `#/s/${ids[1]}`);
  await expect(app.byTestId(`home-section-${ids[0]}`).locator('.done')).toHaveText('✓');
  await expect(app.byTestId('progress-summary')).toContainText('Lessons visited: 1');

  // a gap: visit the third section only; Continue still names the first hole
  await app.page.locator(`.sidebar a[data-section="${ids[2]}"]`).click();
  await app.page.locator('.brand').click();
  await expect(app.byTestId('home-start-link')).toHaveAttribute('href', `#/s/${ids[1]}`);
  await app.page.locator(`.sidebar a[data-section="${ids[1]}"]`).click();
  await app.page.locator('.brand').click();
  await expect(app.byTestId('home-start-link')).toHaveAttribute('href', `#/s/${ids[3]}`);
  await app.screenshot('shell-home');
  await app.expectNoRawDollar();
});

test('home: solved puzzles and answered practice show up in the section counts', async ({ freshApp: app }) => {
  await app.open('#/');
  await app.page.evaluate(() => {
    localStorage.setItem('dm-lab.progress.v1', ['visited:1.3', 'puzzle:1.3/euclid-lemma', 'practice:1.3/remainder', 'puzzle:1.3x/other'].join('\n'));
  });
  await app.page.reload();
  await expect(app.byTestId('home-section-1.3').locator('.done')).toHaveText('✓');
  const counts = await app.byTestId('home-counts-1.3').innerText();
  expect(counts).toMatch(/Puzzles 1 of \d+/);
  expect(counts).toMatch(/Practice 1 of \d+/);
  // the neighbouring prefix is not counted
  await expect(app.byTestId('home-counts-1.2')).toContainText(/Puzzles 0 of \d+|Puzzles none/);
});

test('home: stale or foreign progress keys never count as solved items', async ({ freshApp: app }) => {
  await app.open('#/');
  await app.page.evaluate(() => {
    const keys = ['visited:1.3'];
    for (let i = 0; i < 200; i++) keys.push(`puzzle:1.3/junk${i}`, `practice:1.3/junk${i}`);
    localStorage.setItem('dm-lab.progress.v1', keys.join('\n'));
  });
  await app.page.reload();
  const counts = await app.byTestId('home-counts-1.3').innerText();
  expect(counts).toMatch(/Puzzles 0 of \d+/);
  expect(counts).toMatch(/Practice 0 of \d+/);
  await expect(app.byTestId('home-overall')).toContainText(/0 of \d+ puzzles solved, 0 of \d+ practice sets done/);
  // a done tick only exists for visited sections, and only those carry the aria-label
  await expect(app.byTestId('home-section-1.3').locator('.done')).toHaveAttribute('aria-label', 'visited');
  await expect(app.byTestId('home-section-1.2').locator('.done')).not.toHaveAttribute('aria-label', /.+/);
});
