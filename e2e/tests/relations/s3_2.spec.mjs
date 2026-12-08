import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/3.2/labs';
const P = 'congruence-explorer';
const int = (a) => `${P}-int-${a}`;

async function open(app) {
  await app.open(LABS, { waitFor: `[data-testid="${P}-n"]` });
  await app.fill(`${P}-n`, '3');
  await app.fill(`${P}-lo`, '-10');
  await app.fill(`${P}-hi`, '10');
}
const result = (app) => app.byTestId('congruence-result');

test('congruence explorer: plan acceptance, n = 3', async ({ app }) => {
  await open(app);
  await app.byTestId(int(-4)).click();
  await app.byTestId(int(2)).click();
  await expect(result(app)).toHaveAttribute('data-verdict', 'yes');
  await expect(result(app)).toHaveAttribute('data-quotient', '-2');
  await expect(result(app)).toContainText('since');
  await expect(app.byTestId('class-list')).toHaveAttribute('data-rep', '2');
  await expect(app.byTestId(int(-4))).toHaveAttribute('data-class', '2');
  await expect(app.byTestId(int(-4))).toContainText('[2]'); // class shown by text as well as colour
  await app.screenshot('congruence-explorer-yes');
  // a third pick starts over: a = 7, then b = 5
  await app.byTestId(int(7)).click();
  await expect(result(app)).toHaveAttribute('data-verdict', 'none');
  await app.byTestId(int(5)).click();
  await expect(result(app)).toHaveAttribute('data-verdict', 'no');
  await expect(result(app)).toHaveAttribute('data-remainder', '2');
  await expect(result(app)).toContainText('not congruent: remainder 2');
  await expect(app.byTestId('class-list')).toHaveAttribute('data-rep', '1');
  await app.screenshot('congruence-explorer-no');
});

test('congruence explorer: Z_n lists representatives 0..n-1', async ({ app }) => {
  await open(app);
  await expect(app.byTestId(`${P}-zn`).locator('li')).toHaveCount(3);
  for (const r of [0, 1, 2]) await expect(app.byTestId(`${P}-zn-${r}`)).toHaveAttribute('data-rep', String(r));
  await expect(app.byTestId(`${P}-zn-2`)).toHaveAttribute('data-members', '-10,-7,-4,-1,2,5,8');
  await app.fill(`${P}-n`, '30');
  await expect(app.byTestId(`${P}-zn`).locator('li')).toHaveCount(30);
  await expect(app.byTestId(`${P}-zn-29`)).toHaveAttribute('data-rep', '29');
  await expect(app.byTestId(int(-1))).toHaveAttribute('data-class', '29');
});

test('congruence explorer: n = 1 is one class', async ({ app }) => {
  await open(app);
  await app.fill(`${P}-n`, '1');
  await expect(app.byTestId(`${P}-n-error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}-zn`).locator('li')).toHaveCount(1);
  await expect(app.byTestId(int(-7))).toHaveAttribute('data-class', '0');
  await expect(app.byTestId(int(9))).toHaveAttribute('data-class', '0');
  await app.byTestId(int(-7)).click();
  await app.byTestId(int(9)).click();
  await expect(result(app)).toHaveAttribute('data-verdict', 'yes');
  await expect(result(app)).toHaveAttribute('data-quotient', '-16');
});

test('congruence explorer: n <= 0, empty and garbage give a message, never a crash', async ({ app }) => {
  await open(app);
  for (const bad of ['0', '-3', '', '   ', 'abc', '1.5', '3x', '💥', '−2', '31', '99999999999999999999999999']) {
    await app.fill(`${P}-n`, bad);
    await expect(app.byTestId(`${P}-n-error`)).toBeVisible();
    if (bad !== '31' && bad !== '99999999999999999999999999') {
      await expect(app.byTestId(`${P}-n-error`)).toHaveText('n must be a positive integer');
    }
    await expect(app.byTestId(`${P}-window`)).toHaveCount(0);
    await expect(result(app)).toHaveAttribute('data-verdict', 'none');
  }
  await app.fill(`${P}-n`, '4'); // recovery
  await expect(app.byTestId(`${P}-n-error`)).toHaveCount(0);
  await expect(app.byTestId(int(0))).toBeVisible();
});

test('congruence explorer: window limits and garbage', async ({ app }) => {
  await open(app);
  await app.fill(`${P}-lo`, '0');
  await app.fill(`${P}-hi`, '60'); // exactly 61 integers
  await expect(app.byTestId(`${P}-window-error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}-window`).locator('button')).toHaveCount(61);
  await app.fill(`${P}-hi`, '61'); // 62 integers
  await expect(app.byTestId(`${P}-window-error`)).toContainText('at most 61');
  await expect(app.byTestId(`${P}-window`)).toHaveCount(0);
  for (const bad of ['', 'x', '5.5', '💥']) {
    await app.fill(`${P}-hi`, bad);
    await expect(app.byTestId(`${P}-window-error`)).toBeVisible();
  }
  await app.fill(`${P}-hi`, '-1'); // lo > hi
  await expect(app.byTestId(`${P}-window-error`)).toBeVisible();
  await app.fill(`${P}-lo`, '-9223372036854775808');
  await app.fill(`${P}-hi`, '9223372036854775807');
  await expect(app.byTestId(`${P}-window-error`)).toContainText('at most 61');
  await app.fill(`${P}-lo`, '9223372036854775747');
  await expect(app.byTestId(`${P}-window`).locator('button')).toHaveCount(61);
});

test('congruence explorer: keyboard only', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-reset`).click();
  await app.byTestId(int(-1)).focus();
  await app.page.keyboard.press('Enter'); // a = -1
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('ArrowRight'); // 3
  await expect(app.byTestId(int(3))).toBeFocused();
  await app.page.keyboard.press('Space'); // b = 3
  await expect(result(app)).toHaveAttribute('data-verdict', 'no'); // -1 - 3 = -4 leaves remainder 2 mod 3
  await expect(result(app)).toHaveAttribute('data-remainder', '2');
  await expect(result(app)).toHaveAttribute('data-a', '-1');
});

test('congruence explorer: the lesson embeds the lab', async ({ app }) => {
  await app.open('#/s/3.2', { waitFor: `[data-testid="${P}-n"]` });
  await expect(app.byTestId(`${P}-window`)).toBeVisible();
  await expect(app.byTestId(`${P}-why`)).toBeVisible();
  await open(app);
  await expect(app.page.getByText('coming soon')).toHaveCount(0);
});
