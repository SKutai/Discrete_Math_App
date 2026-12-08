import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/3.3/labs';
const P = 'relation-partition';
const cell = (a, b) => `${P}-cell-${a}-${b}`;
const elem = (l) => `${P}-elem-${l}`;

async function open(app) {
  await app.open(LABS, { waitFor: `[data-testid="${P}-grid"]` });
  // fresh state each test: relation mode, n = 3 (the lab's start)
  await app.byTestId(`${P}-mode-relation`).click();
}
async function setSize(app, n) {
  for (let i = 0; i < 8; i++) {
    const cur = Number(await app.byTestId(`${P}-size`).textContent());
    if (cur === n) return;
    await app.byTestId(`${P}-size-${cur < n ? 'inc' : 'dec'}`).click();
  }
}
const blocks = (app) => app.byTestId('blocks');

test('relation partition: plan acceptance, partition mode n = 4, {a,b,c},{d}', async ({ app }) => {
  await open(app);
  await setSize(app, 4);
  await app.byTestId(`${P}-mode-partition`).click();
  await app.byTestId(`${P}-preset-singletons`).click();
  await expect(app.byTestId('pair-count')).toHaveText('4');
  // keyboard: select b, digit 1; select c, digit 1
  await app.byTestId(elem('b')).focus();
  await app.page.keyboard.press('1');
  await expect(app.byTestId(elem('b'))).toHaveAttribute('data-slot', '1');
  await expect(app.byTestId(elem('b'))).toBeFocused();
  await app.byTestId(elem('c')).focus();
  await app.page.keyboard.press('1');
  await expect(blocks(app)).toHaveAttribute('data-block-count', '2');
  await expect(app.byTestId('pair-count')).toHaveText('10');
  await expect(app.byTestId('pair-count')).toHaveAttribute('data-count', '10');
  await expect(app.byTestId('pair-count-line')).toContainText('Σ|A|² = 10');
  await expect(app.byTestId(cell(1, 3))).toHaveAttribute('data-on', 'true'); // (a,c)
  await expect(app.byTestId(cell(3, 1))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(cell(1, 4))).toHaveAttribute('data-on', 'false'); // (a,d)
  await app.screenshot('relation-partition-partition-mode');
});

test('relation partition: the move menu works without digit keys', async ({ app }) => {
  await open(app);
  await setSize(app, 4);
  await app.byTestId(`${P}-mode-partition`).click();
  await app.byTestId(`${P}-preset-singletons`).click();
  await expect(app.byTestId(`${P}-move-menu`)).toBeDisabled();
  await app.byTestId(elem('d')).click();
  await expect(app.byTestId(`${P}-selected`)).toContainText('d');
  await app.byTestId(`${P}-move-menu`).selectOption('2');
  await expect(app.byTestId(elem('d'))).toHaveAttribute('data-slot', '2');
  await expect(app.byTestId('block-2')).toContainText('b');
  await expect(app.byTestId('pair-count')).toHaveText('6'); // {a} {b,d} {c}: 1 + 4 + 1
  await expect(app.byTestId(cell(2, 4))).toHaveAttribute('data-on', 'true');
  // a digit beyond n and a digit with nothing selected change nothing
  await app.byTestId(elem('d')).focus();
  await app.page.keyboard.press('7');
  await expect(app.byTestId(elem('d'))).toHaveAttribute('data-slot', '2');
  await app.page.keyboard.press('x');
  await expect(app.byTestId('pair-count')).toHaveText('6');
});

test('relation partition: relation mode, full on n = 3 is one block', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-full`).click();
  await expect(blocks(app)).toHaveAttribute('data-verdict', 'yes');
  await expect(blocks(app)).toHaveAttribute('data-block-count', '1');
  await expect(blocks(app)).toContainText('{a, b, c}');
  await expect(app.byTestId('block-1')).toHaveText('{a, b, c}');
  await app.screenshot('relation-partition-full');
  // turn off (b,b): not reflexive, witness b
  await app.byTestId(cell(2, 2)).click();
  await expect(blocks(app)).toHaveAttribute('data-verdict', 'no');
  await expect(blocks(app)).toHaveAttribute('data-property', 'reflexive');
  await expect(blocks(app)).toHaveAttribute('data-witness', 'b');
  await expect(blocks(app)).toContainText('(b,b)');
  await app.screenshot('relation-partition-not-reflexive');
});

test('relation partition: symmetric and transitive failures name a witness', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-identity`).click();
  await expect(blocks(app)).toHaveAttribute('data-block-count', '3');
  await app.byTestId(cell(1, 2)).click(); // (a,b) without (b,a)
  await expect(blocks(app)).toHaveAttribute('data-property', 'symmetric');
  await expect(blocks(app)).toHaveAttribute('data-witness', 'a,b');
  await app.byTestId(cell(2, 1)).click();
  await expect(blocks(app)).toHaveAttribute('data-verdict', 'yes');
  await expect(blocks(app)).toHaveAttribute('data-block-count', '2');
  await app.byTestId(cell(2, 3)).click();
  await app.byTestId(cell(3, 2)).click(); // a~b, b~c, but not a~c
  await expect(blocks(app)).toHaveAttribute('data-property', 'transitive');
  await expect(blocks(app)).toHaveAttribute('data-witness', 'a,b,c');
});

test('relation partition: grid is keyboard operable in relation mode', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-empty`).click();
  await expect(blocks(app)).toHaveAttribute('data-property', 'reflexive');
  await expect(blocks(app)).toHaveAttribute('data-witness', 'a');
  await app.byTestId(cell(1, 1)).focus();
  await app.page.keyboard.press('Space');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(cell(1, 1))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(cell(2, 2))).toHaveAttribute('data-on', 'true');
  await expect(blocks(app)).toHaveAttribute('data-witness', 'c');
});

test('relation partition: n = 1', async ({ app }) => {
  await open(app);
  await setSize(app, 1);
  await expect(app.byTestId(`${P}-size-dec`)).toBeDisabled();
  await app.byTestId(`${P}-preset-empty`).click();
  await expect(blocks(app)).toHaveAttribute('data-property', 'reflexive');
  await expect(blocks(app)).toHaveAttribute('data-witness', 'a');
  await app.byTestId(cell(1, 1)).click();
  await expect(blocks(app)).toHaveAttribute('data-verdict', 'yes');
  await expect(blocks(app)).toHaveAttribute('data-block-count', '1');
  await expect(app.byTestId('block-1')).toHaveText('{a}');
  await app.byTestId(`${P}-mode-partition`).click();
  await expect(app.byTestId('pair-count')).toHaveText('1');
  await expect(app.byTestId(cell(1, 1))).toHaveAttribute('data-on', 'true');
  await app.byTestId(elem('a')).focus();
  await app.page.keyboard.press('1');
  await app.page.keyboard.press('2'); // no block 2 when n = 1
  await expect(app.byTestId('pair-count')).toHaveText('1');
});

test('relation partition: all singletons and one block, n = 7', async ({ app }) => {
  await open(app);
  await setSize(app, 7);
  await expect(app.byTestId(`${P}-size-inc`)).toBeDisabled();
  await app.byTestId(`${P}-mode-partition`).click();
  await app.byTestId(`${P}-preset-singletons`).click();
  await expect(blocks(app)).toHaveAttribute('data-block-count', '7');
  await expect(app.byTestId('pair-count')).toHaveText('7');
  await expect(app.byTestId(cell(7, 7))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(cell(1, 2))).toHaveAttribute('data-on', 'false');
  await app.byTestId(`${P}-preset-one`).click();
  await expect(blocks(app)).toHaveAttribute('data-block-count', '1');
  await expect(app.byTestId('pair-count')).toHaveText('49');
  await expect(app.byTestId(cell(1, 7))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(elem('g'))).toHaveAttribute('data-slot', '1');
  await expect(app.byTestId('block-2')).toHaveAttribute('data-empty', 'true');
  await app.screenshot('relation-partition-one-block');
});

test('relation partition: resizing keeps both modes consistent', async ({ app }) => {
  await open(app);
  await setSize(app, 5);
  await app.byTestId(`${P}-mode-partition`).click();
  await app.byTestId(`${P}-preset-one`).click();
  await setSize(app, 2);
  await expect(app.byTestId('pair-count')).toHaveText('4');
  await setSize(app, 4);
  await expect(blocks(app)).toHaveAttribute('data-block-count', '3'); // {a,b} and new singletons c, d
  await expect(app.byTestId('pair-count')).toHaveText('6');
  await app.byTestId(`${P}-mode-relation`).click();
  await expect(app.byTestId(cell(4, 4))).toBeVisible();
  await expect(app.byTestId(`${P}-why`)).toBeVisible();
});

test('relation partition: edits survive a mode switch; no console errors', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-full`).click();
  await app.byTestId(`${P}-mode-partition`).click();
  await expect(blocks(app)).toHaveAttribute('data-mode', 'partition');
  await app.byTestId(`${P}-mode-relation`).click();
  await expect(blocks(app)).toHaveAttribute('data-mode', 'relation');
  await expect(blocks(app)).toContainText('{a, b, c}');
  await app.expectNoRawDollar();
  await app.assertNoConsoleErrors();
});
