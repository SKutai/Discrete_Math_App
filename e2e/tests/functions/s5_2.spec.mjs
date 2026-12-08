// §5.2 Composition: lesson content renders, citations are shown, no raw TeX.
import { test, expect } from '../../lib/fixtures.mjs';

test('5.2 lesson: definitions, results and citations are on the page', async ({ app }) => {
  const page = app.page;
  await app.open('#/s/5.2');
  await expect(page.getByText('Doing one function after another')).toBeVisible();
  for (const cite of [
    'Definition 5.2.0.1',
    'Proposition 5.2.0.5',
    'Proposition 5.2.0.6',
    'Definition 5.2.0.8',
    'Proposition 5.2.0.9',
    'Note 5.2.0.11',
    'Proposition 5.2.0.13',
  ]) {
    await expect(page.getByText(cite).first()).toBeAttached();
  }
  await expect(page.getByText('Image of a subset (our definition)')).toBeVisible();
  await app.expectClean();
});

test('5.2 practice: the composition item shows a typed answer box', async ({ app }) => {
  const page = app.page;
  await app.open('#/s/5.2');
  await expect(page.getByText('Compose two finite functions').first()).toBeVisible();
  await expect(page.getByText('Compute a pre-image').first()).toBeVisible();
  await expect(page.getByText('Compose two affine maps').first()).toBeVisible();
  await app.expectClean();
});

// ---- lab fn-compose ----
const LAB = '#/s/5.2/labs';
const t = (app, id) => expect.poll(() => app.text(id));

test('compose lab: chase, facts, find an example, undefined message', async ({ app }) => {
  const page = app.page;
  await app.open(LAB);
  await expect(page.getByText('Composition chaser').first()).toBeVisible();
  await app.fill('cmp-a', '1, 2');
  await app.fill('cmp-b', 'a, b, c');
  await app.fill('cmp-c', 'x, y');
  await app.fill('cmp-f', '1->a, 2->b');
  await app.fill('cmp-g', 'a->x, b->y, c->y');
  await expect(app.byTestId('cmp-dg')).toHaveValue('a, b, c');
  await expect(app.byTestId('cmp-diagram')).toBeVisible();
  await expect(app.byTestId('cmp-gf-diagram')).toBeVisible();
  await app.byTestId('cmp-chase').selectOption({ label: '1' });
  await t(app, 'cmp-chase-line').toBe('(g∘f)(1) = g(f(1)) = g(a) = x');
  await t(app, 'cmp-gf-inj').toBe('Injective (1-1).');
  await t(app, 'cmp-gf-surj').toBe('Surjective (onto): every element of C is hit.');
  await t(app, 'cmp-f-surj').toBe('Not surjective: c is not hit.');
  await t(app, 'cmp-g-inj').toBe('Not injective: g(b) = g(c) = y but b ≠ c.');
  await expect(app.byTestId('cmp-thm-5')).toContainText('Hypothesis does not hold');
  await app.screenshot('functions-5.2-compose-lab');

  // find an example: g∘f injective and onto, f not onto
  await app.byTestId('cmp-want-gf-inj').selectOption('yes');
  await app.byTestId('cmp-want-gf-surj').selectOption('yes');
  await app.byTestId('cmp-want-f-surj').selectOption('no');
  await app.byTestId('cmp-find').click();
  await expect(app.byTestId('cmp-find-msg')).toContainText('Example filled in');
  await expect(app.byTestId('cmp-f-surj')).toContainText('Not surjective');
  await expect(app.byTestId('cmp-gf-inj')).toHaveText('Injective (1-1).');

  // impossible request
  await app.byTestId('cmp-want-f-surj').selectOption('any');
  await app.byTestId('cmp-want-gf-surj').selectOption('any');
  await app.byTestId('cmp-want-f-inj').selectOption('no');
  await app.byTestId('cmp-find').click();
  await t(app, 'cmp-find-msg').toBe('No example exists — this is impossible by Notes §5.2, the proof of Proposition 5.2.0.6 (pp. 111-112), which shows that f is 1-1 using only that g∘f is 1-1.');

  // undefined composite
  await app.fill('cmp-a', '1, 2');
  await app.fill('cmp-b', 'a, b, c');
  await app.fill('cmp-dg', 'a, b');
  await app.fill('cmp-c', 'x, y');
  await app.fill('cmp-f', '1->a, 2->b');
  await app.fill('cmp-g', 'a->x, b->y');
  await t(app, 'cmp-undefined').toBe(
    'g∘f is undefined: the codomain of f is {a, b, c} but the domain of g is {a, b}.');

  // junk input shows an error and recovers
  await app.fill('cmp-g', 'a->q');
  await expect(app.byTestId('cmp-error')).toBeVisible();
  await expect(app.byTestId('cmp-facts')).toHaveCount(0); // no stale results next to an error
  await app.fill('cmp-dg', 'a, b, c');
  await app.fill('cmp-c', 'x, y');
  await app.fill('cmp-g', 'a->x, b->y, c->y');
  await expect(app.byTestId('cmp-error')).toHaveCount(0);
  await app.expectClean();
});

test('compose lab: keyboard changes the chase', async ({ app }) => {
  const page = app.page;
  await app.open(LAB);
  const sel = app.byTestId('cmp-chase');
  await sel.focus();
  await expect(sel).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await t(app, 'cmp-chase-line').toBe('(g∘f)(2) = g(f(2)) = g(b) = y');
  await page.keyboard.press('ArrowUp');
  await t(app, 'cmp-chase-line').toBe('(g∘f)(1) = g(f(1)) = g(a) = x');
  await app.expectClean();
});
