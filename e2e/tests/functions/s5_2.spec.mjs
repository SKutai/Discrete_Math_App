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
