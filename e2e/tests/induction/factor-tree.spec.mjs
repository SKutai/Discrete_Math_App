import { test, expect } from '../../lib/fixtures.mjs';

const ROUTE = '#/s/4.2/labs';
const P = 'factor-tree-';

test('factor tree: 360 split as 18 x 20 and finished gives 2·2·2·3·3·5', async ({ app }) => {
  await app.open(ROUTE);
  await expect(app.byTestId(`${P}n`)).toHaveValue('360');
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-kind', 'composite');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-value', '360');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await expect(app.byTestId(`${P}result`)).toHaveCount(0);
  await app.byTestId(`${P}split-18`).click();
  await expect(app.byTestId(`${P}node-1`)).toHaveAttribute('data-value', '18');
  await expect(app.byTestId(`${P}node-2`)).toHaveAttribute('data-value', '20');
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-kind', 'split');
  await expect.poll(() => app.text(`${P}leaves`)).toBe('18 · 20');
  // the selection moved to the first open leaf, 18; split it as 2 x 9
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-value', '18');
  await expect(app.byTestId(`${P}why`)).toContainText('18 is not prime');
  await app.byTestId(`${P}split-2`).click();
  await expect.poll(() => app.text(`${P}leaves`)).toBe('2 · 9 · 20');
  await expect(app.byTestId(`${P}node-3`)).toHaveAttribute('data-kind', 'prime');
  await app.byTestId(`${P}auto-all`).click();
  await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-complete', 'true');
  await expect.poll(() => app.text(`${P}primes`)).toBe('2 · 2 · 2 · 3 · 3 · 5');
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '2^3*3^2*5');
  await expect(app.byTestId(`${P}result`)).toContainText('360');
  await expect(app.byTestId(`${P}check`)).toContainText('the same primes as plain trial division finds: yes');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await expect(app.byTestId(`${P}why`)).toContainText('Euclid');
  await expect(app.byTestId(`${P}routes-summary`)).toContainText('1 different finished tree for 360, 1 multiset');
  await app.screenshot('induction-factor-tree-360');
  // another route: a different tree, the same primes
  await app.byTestId(`${P}reset`).click();
  await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-complete', 'false');
  await app.byTestId(`${P}split-12`).click();
  await app.byTestId(`${P}auto-all`).click();
  await expect.poll(() => app.text(`${P}primes`)).toBe('2 · 2 · 2 · 3 · 3 · 5');
  await expect(app.byTestId(`${P}routes-summary`)).toContainText('2 different finished trees for 360, 1 multiset of primes');
  await expect(app.byTestId(`${P}route-0`)).toContainText('2 · 2 · 2 · 3 · 3 · 5');
  await expect(app.byTestId(`${P}route-1`)).toContainText('2 · 2 · 2 · 3 · 3 · 5');
  await app.screenshot('induction-factor-tree-two-routes');
  await app.expectClean();
});

test('factor tree: typed divisor with Enter, selecting a node with the keyboard', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}n`, '360');
  await app.type(`${P}a`, '12');
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${P}node-1`)).toHaveAttribute('data-value', '12');
  await expect(app.byTestId(`${P}node-2`)).toHaveAttribute('data-value', '30');
  // typing the larger factor gives the same pair
  await app.byTestId(`${P}node-2`).focus();
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${P}selected`)).toHaveAttribute('data-value', '30');
  await app.type(`${P}a`, '15');
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${P}node-3`)).toHaveAttribute('data-value', '2');
  await expect(app.byTestId(`${P}node-4`)).toHaveAttribute('data-value', '15');
  await expect(app.byTestId(`${P}node-3`)).toHaveAttribute('data-kind', 'prime');
  // select the split root: the why panel says how it was split
  await app.byTestId(`${P}node-0`).focus();
  await app.page.keyboard.press('Space');
  await expect(app.byTestId(`${P}why`)).toContainText('360 was split as 12 · 30');
  await expect(app.byTestId(`${P}split-error`)).toHaveCount(0);
  // Auto on the selected composite leaf (12)
  await app.byTestId(`${P}node-1`).click();
  await app.byTestId(`${P}auto`).click();
  await expect(app.byTestId(`${P}node-5`)).toHaveAttribute('data-value', '2');
  await expect(app.byTestId(`${P}node-6`)).toHaveAttribute('data-value', '6');
  // arrow keys in the n field
  await app.byTestId(`${P}n`).click();
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}n`)).toHaveValue('361');
  await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-n', '361');
  await expect(app.byTestId(`${P}split-19`)).toBeVisible();
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-n', '359');
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-kind', 'prime');
  await app.screenshot('induction-factor-tree-keyboard');
  await app.expectClean();
});

test('factor tree: edge cases 2, 4, a large prime, 2^29 and 10^9', async ({ app }) => {
  await app.open(ROUTE);
  await app.fill(`${P}n`, '2');
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-kind', 'prime');
  await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-complete', 'true');
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '2');
  await expect.poll(() => app.text(`${P}primes`)).toBe('2');
  await expect(app.byTestId(`${P}why`)).toContainText('2 is prime');
  await app.fill(`${P}n`, '4');
  await expect(app.byTestId(`${P}split-2`)).toBeVisible();
  await expect(app.byTestId(`${P}split-4`)).toHaveCount(0);
  await app.byTestId(`${P}split-2`).click();
  await expect.poll(() => app.text(`${P}primes`)).toBe('2 · 2');
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '2^2');
  await app.fill(`${P}n`, '999999937');
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-kind', 'prime');
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '999999937');
  await app.fill(`${P}n`, '536870912');
  await app.byTestId(`${P}auto-all`).click();
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '2^29');
  await expect.poll(() => app.text(`${P}primes`)).toBe(Array(29).fill('2').join(' · '));
  await app.fill(`${P}n`, '1000000000');
  await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-complete', 'false');
  await app.byTestId(`${P}auto-all`).click();
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '2^9*5^9');
  await expect.poll(() => app.text(`${P}primes`)).toBe(
    [...Array(9).fill('2'), ...Array(9).fill('5')].join(' · '),
  );
  await expect(app.byTestId(`${P}check`)).toContainText('= n = 1000000000');
  await app.screenshot('induction-factor-tree-billion');
  await app.fill(`${P}n`, '999999999');
  await app.byTestId(`${P}auto-all`).click();
  await expect(app.byTestId(`${P}result`)).toHaveAttribute('data-factorisation', '3^4*37*333667');
  await app.expectClean();
});

test('factor tree: junk in n and in the divisor gives messages, then recovers', async ({ app }) => {
  await app.open(ROUTE);
  for (const junk of ['abc', '', '1e3', '0', '1', '-5', '1000000001', '1.5', '1234567890123456789012345']) {
    await app.fill(`${P}n`, junk);
    await expect(app.byTestId(`${P}error`)).toBeVisible();
    await expect(app.byTestId(`${P}tree`)).toHaveCount(0);
    await expect(app.byTestId(`${P}why`)).toBeVisible();
  }
  await app.fill(`${P}n`, '1');
  await expect(app.byTestId(`${P}error`)).toContainText('n > 1');
  await app.screenshot('induction-factor-tree-error');
  await app.fill(`${P}n`, '360');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}node-0`)).toHaveAttribute('data-value', '360');
  for (const junk of ['', 'x', '0', '-2', '1', '360', '361', '7', '2.5', '99999999999999999999999']) {
    await app.fill(`${P}a`, junk);
    await app.byTestId(`${P}split`).click();
    await expect(app.byTestId(`${P}split-error`)).toBeVisible();
    await expect(app.byTestId(`${P}tree`)).toHaveAttribute('data-leaves', '360');
  }
  await app.fill(`${P}a`, '7');
  await app.byTestId(`${P}split`).click();
  await expect(app.byTestId(`${P}split-error`)).toContainText('does not divide');
  await app.screenshot('induction-factor-tree-bad-divisor');
  await app.fill(`${P}a`, '9');
  await app.byTestId(`${P}split`).click();
  await expect(app.byTestId(`${P}split-error`)).toHaveCount(0);
  await expect.poll(() => app.text(`${P}leaves`)).toBe('9 · 40');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  // a prime node cannot be split and says why
  await app.byTestId(`${P}auto-all`).click();
  await app.byTestId(`${P}node-5`).click();
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await app.expectClean();
});

test('section 4.2 lesson embeds the factor tree lab', async ({ app }) => {
  await app.open('#/s/4.2');
  await expect(app.byTestId('lab-factor-tree')).toBeVisible();
  await app.expectClean();
});
