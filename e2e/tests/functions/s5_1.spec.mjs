// §5.1 Arrow-diagram lab (fn-arrow): function / injective / surjective / bijective verdicts.
import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/5.1/labs';

async function setLab(app, a, b, pairs) {
  await app.fill('fn-a', a);
  await app.fill('fn-b', b);
  await app.fill('fn-pairs', pairs);
}
const verdict = (app, id) => expect.poll(() => app.text(id));

test('arrow lab: nine-step walk-through', async ({ app }) => {
  const page = app.page;
  // 1
  await app.open(ROUTE);
  await expect(page.getByText('Arrow-diagram lab')).toBeVisible();
  // 2
  await setLab(app, '1, 2, 3', 'a, b', '1->a, 2->a, 3->b');
  await verdict(app, 'fn-verdict').toBe('f is a function from A to B.');
  await verdict(app, 'inj-verdict').toBe('Not injective: f(1) = f(2) = a but 1 ≠ 2.');
  await verdict(app, 'surj-verdict').toBe('Surjective (onto): every element of B is hit.');
  await verdict(app, 'bij-verdict').toBe('Not bijective.');
  await verdict(app, 'fn-image').toBe('Im f = {a, b}');
  await expect(app.byTestId('inj-verdict')).toHaveAttribute('data-state', 'no');
  await expect(app.byTestId('surj-verdict')).toHaveAttribute('data-state', 'yes');
  // the witness is highlighted in the diagram
  await expect(page.locator('[data-testid="fn-diagram"] [data-witness="true"]').first()).toBeAttached();
  await expect(page.getByLabel('Arrow from 1 to a (witness)')).toBeAttached();
  await expect(page.getByRole('button', { name: 'Domain element 1 (witness)' })).toBeVisible();
  // 3
  await app.fill('fn-pairs', '1->a, 2->b');
  await verdict(app, 'fn-verdict').toBe('Not a function: 3 has no arrow (totality fails).');
  await verdict(app, 'inj-verdict').toBe('Not applicable: f is not a function.');
  await expect(app.byTestId('inj-verdict')).toHaveAttribute('data-state', 'na');
  await expect(app.byTestId('fn-verdict')).toHaveAttribute('data-state', 'no');
  // 4
  await app.fill('fn-pairs', '1->a, 1->b, 2->a, 3->b');
  await verdict(app, 'fn-verdict').toBe(
    'Not a function: 1 has two arrows, to a and to b (well-definedness fails).');
  // 5
  await setLab(app, '1, 2', 'a, b, c', '1->a, 2->b');
  await verdict(app, 'inj-verdict').toBe('Injective (1-1).');
  await verdict(app, 'surj-verdict').toBe('Not surjective: c is not hit.');
  // 6
  await app.fill('fn-b', 'a, b');
  await app.fill('fn-pairs', '1->b, 2->a');
  await verdict(app, 'bij-verdict').toBe('Bijective.');
  await expect(app.byTestId('bij-verdict')).toHaveAttribute('data-state', 'yes');
  // 7
  await app.fill('fn-pairs', '1->z');
  await expect(app.byTestId('fn-error')).toHaveText('z is not in the codomain B.');
  await expect(app.byTestId('fn-pairs')).toHaveAttribute('aria-invalid', 'true');
  // the old diagram stays, dimmed and labelled; the old verdicts are hidden
  await expect(app.byTestId('fn-diagram')).toBeVisible();
  await expect(app.byTestId('fn-stale')).toHaveText('Last valid input');
  await expect(app.byTestId('bij-verdict')).toHaveCount(0);
  await app.expectClean();
  await app.fill('fn-pairs', '1->a, 2->b');
  await expect(app.byTestId('fn-error')).toHaveCount(0);
  // 8
  await page.getByRole('button', { name: 'empty domain', exact: true }).click();
  await verdict(app, 'fn-verdict').toBe('f is a function from A to B.');
  await verdict(app, 'inj-verdict').toBe('Injective (1-1).');
  await app.screenshot('functions-5.1-arrow-lab-empty-domain');
  await app.expectClean();
});

test('arrow lab: clicking dots toggles an arrow and rewrites the field', async ({ app }) => {
  const page = app.page;
  await app.open(ROUTE);
  await setLab(app, '1, 2', 'a, b', '1->a');
  await verdict(app, 'fn-verdict').toBe('Not a function: 2 has no arrow (totality fails).');
  await page.getByRole('button', { name: 'Domain element 2' }).click();
  await page.getByRole('button', { name: 'Codomain element b' }).click();
  await expect(app.byTestId('fn-pairs')).toHaveValue('1->a, 2->b');
  await verdict(app, 'fn-verdict').toBe('f is a function from A to B.');
  await verdict(app, 'bij-verdict').toBe('Bijective.');
  // click the same pair again: the arrow is removed
  await page.getByRole('button', { name: 'Domain element 2' }).click();
  await page.getByRole('button', { name: 'Codomain element b' }).click();
  await expect(app.byTestId('fn-pairs')).toHaveValue('1->a');
  await verdict(app, 'fn-verdict').toBe('Not a function: 2 has no arrow (totality fails).');
});

test('arrow lab: junk input shows an error and recovers', async ({ app }) => {
  await app.open(ROUTE);
  await setLab(app, '1, 2, 3', 'a, b', '1->a, 2->a, 3->b');
  await app.fill('fn-a', '1,2,3,4,5,6,7,8,9');
  await expect(app.byTestId('fn-error')).toHaveText('At most 8 elements.');
  await app.fill('fn-a', '%%%');
  await expect(app.byTestId('fn-error')).toBeVisible();
  await app.fill('fn-a', '1, 2, 3');
  await expect(app.byTestId('fn-error')).toHaveCount(0);
  await verdict(app, 'fn-verdict').toBe('f is a function from A to B.');
  await app.expectClean();
});

test('arrow lab: keyboard reaches the fields and every preset', async ({ app }) => {
  const page = app.page;
  await app.open(ROUTE);
  await page.locator('#fn-a').focus();
  await expect(page.locator('#fn-a')).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(page.locator('#fn-b')).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(page.locator('#fn-pairs')).toBeFocused();
  for (const name of ['a function', 'not total', 'not well-defined', 'a bijection', 'empty domain']) {
    await page.keyboard.press('Tab');
    await expect(page.getByRole('button', { name, exact: true })).toBeFocused();
  }
  // Enter on the focused preset applies it
  await page.keyboard.press('Enter');
  await expect(app.byTestId('fn-pairs')).toHaveValue('');
  // diagram dots are reachable too
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: 'Codomain element a' })).toBeFocused();
});

test('arrow lab: clicking dots while the text is invalid does not rewrite the fields', async ({ app }) => {
  const page = app.page;
  await app.open(ROUTE);
  await setLab(app, '1, 2', 'a, b', '1->a, 2->b');
  await app.fill('fn-pairs', '1->');
  await expect(app.byTestId('fn-error')).toContainText('not a valid arrow');
  await page.getByRole('button', { name: 'Domain element 1' }).click();
  await page.getByRole('button', { name: 'Codomain element b' }).click();
  await expect(app.byTestId('fn-pairs')).toHaveValue('1->');
  await app.expectClean();
});

test('arrow lab: on a parse error the old verdicts are hidden and the diagram is labelled stale', async ({ app }) => {
  await app.open(ROUTE);
  await setLab(app, '1, 2, 3', 'a, b', '1->a, 2->a, 3->b');
  await verdict(app, 'fn-verdict').toBe('f is a function from A to B.');
  await expect(app.byTestId('fn-stale')).toHaveCount(0);
  await app.fill('fn-pairs', 'abc');
  await expect(app.byTestId('fn-error')).toBeVisible();
  for (const id of ['fn-verdict', 'inj-verdict', 'surj-verdict', 'bij-verdict', 'inv-verdict', 'fn-image']) {
    await expect(app.byTestId(id)).toHaveCount(0);
  }
  await expect(app.byTestId('fn-stale')).toHaveText('Last valid input');
  await expect(app.byTestId('fn-diagram-wrap')).toHaveAttribute('data-stale', 'true');
  await app.fill('fn-pairs', '1->a, 2->a, 3->b');
  await expect(app.byTestId('fn-stale')).toHaveCount(0);
  await verdict(app, 'inj-verdict').toBe('Not injective: f(1) = f(2) = a but 1 ≠ 2.');
  await app.expectClean();
});

test('arrow lab: names may start with a minus sign (ASCII or Unicode)', async ({ app }) => {
  await app.open(ROUTE);
  await setLab(app, '0, -1, 1', 'a, b', '-1->a, 0->b, 1->a');
  await expect(app.byTestId('fn-error')).toHaveCount(0);
  await verdict(app, 'fn-verdict').toBe('f is a function from A to B.');
  await verdict(app, 'inj-verdict').toBe('Not injective: f(-1) = f(1) = a but -1 ≠ 1.');
  await app.fill('fn-a', '0, \u22121, 1');
  await app.fill('fn-pairs', '(\u22121, a), (0, b), 1->a');
  await expect(app.byTestId('fn-error')).toHaveCount(0);
  await verdict(app, 'fn-verdict').toBe('f is a function from A to B.');
  await app.expectClean();
});

test('arrow lab: inverse line (injective or the collision)', async ({ app }) => {
  await app.open(ROUTE);
  await setLab(app, '1, 2, 3', 'a, b', '1->a, 2->a, 3->b');
  await verdict(app, 'inv-verdict').toBe(
    'No inverse function: f(1) = f(2) = a, so reversing the arrows gives 1 and 2 for a.');
  await setLab(app, '1, 2', 'a, b, c', '1->c, 2->a');
  await expect(app.byTestId('inv-verdict')).toContainText('f⁻¹ : Im f → A');
  await expect(app.byTestId('inv-verdict')).toContainText('(a, 2), (c, 1)');
  await expect(app.byTestId('inv-verdict')).toContainText('Proposition 5.1.0.11');
  await app.fill('fn-b', 'a, b');
  await app.fill('fn-pairs', '1->b, 2->a');
  await expect(app.byTestId('inv-verdict')).toContainText('f⁻¹ : B → A');
  await app.expectClean();
});
