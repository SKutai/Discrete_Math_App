// Lab fn-preimage (Notes §5.2): images and pre-images of subsets.
import { test, expect } from '../../lib/fixtures.mjs';

const LAB = '#/s/5.2/labs';
const t = (app, id) => expect.poll(() => app.text(id));

test('preimage lab: image, pre-image, smaller image of an intersection, bad input', async ({ app }) => {
  const page = app.page;
  await app.open(LAB);
  await expect(page.getByText('Images and pre-images of sets').first()).toBeVisible();

  await app.fill('pre-a', '1, 2');
  await app.fill('pre-b', 'a, b');
  await app.fill('pre-f', '1->a, 2->a');
  await expect(app.byTestId('pre-diagram')).toBeVisible();

  // S = {1}, T = {a}
  await app.byTestId('pre-s-0').check();
  await app.byTestId('pre-t-0').check();
  await t(app, 'pre-image-line').toBe('f({1}) = {a}');
  await t(app, 'pre-preimage-line').toBe('f⁻¹({a}) = {1, 2}');
  await app.byTestId('pre-t-0').uncheck();
  await t(app, 'pre-preimage-line').toBe('f⁻¹(∅) = ∅');

  // the constant map: image of an intersection is smaller
  await app.byTestId('pre-find').click();
  await t(app, 'pre-find-msg').toBe('f({1} ∩ {2}) = ∅ but f({1}) ∩ f({2}) = {a}');

  // an injective map has no such case
  await app.fill('pre-f', '1->a, 2->b');
  await app.byTestId('pre-find').click();
  await expect(app.byTestId('pre-find-msg')).toContainText('injective');

  // not a function, and a bad token: messages, no crash
  await app.fill('pre-f', '1->a');
  await expect(app.byTestId('pre-notfn')).toContainText('2 has no arrow');
  await app.fill('pre-f', '1->z');
  await expect(app.byTestId('pre-error')).toBeVisible();
  await app.screenshot('functions-5.2-preimage-lab');
  await app.expectClean();
});
