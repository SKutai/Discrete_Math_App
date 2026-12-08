import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/3.1/labs';
const P = 'relation-editor';
const cell = (a, b) => `${P}-cell-${a}-${b}`;

async function verdict(app, name) {
  const el = app.byTestId(`verdict-${name}`);
  return { v: await el.getAttribute('data-verdict'), w: await el.getAttribute('data-witness') };
}
async function expectVerdict(app, name, v, w) {
  await expect(app.byTestId(`verdict-${name}`)).toHaveAttribute('data-verdict', v);
  if (w !== undefined) await expect(app.byTestId(`verdict-${name}`)).toHaveAttribute('data-witness', w);
}
async function open(app) {
  await app.open(LABS, { waitFor: `[data-testid="${P}-grid"]` });
}

test('relation editor: convention is stated and the grid starts at size 3, empty', async ({ app }) => {
  await open(app);
  await expect(app.byTestId(`${P}-convention`)).toContainText('first coordinate');
  await expect(app.byTestId(`${P}-size`)).toHaveText('3');
  await expect(app.byTestId(cell(3, 3))).toHaveAttribute('data-on', 'false');
  await expectVerdict(app, 'symmetric', 'vacuous', '');
  await expect(app.byTestId(`${P}-why`)).toBeVisible();
});

test('relation editor: plan acceptance sequence by mouse', async ({ app }) => {
  await open(app);
  for (const i of [1, 2, 3]) await app.byTestId(cell(i, i)).click();
  await expectVerdict(app, 'reflexive', 'yes');
  await app.byTestId(cell(1, 2)).click();
  await expectVerdict(app, 'symmetric', 'no', '1,2');
  await expect(app.byTestId('verdict-symmetric-answer')).toHaveText('no');
  await app.byTestId(cell(2, 1)).click();
  await expectVerdict(app, 'symmetric', 'yes');
  await app.byTestId(cell(2, 3)).click();
  await expectVerdict(app, 'transitive', 'no', '1,2,3');
  // rows = first coordinate: the pair (2,3) is the cell in row 2, column 3
  await expect(app.byTestId(`${P}-pairs`)).toHaveValue(/\(2,3\)/);
  await app.screenshot('relation-editor-sequence');
});

test('relation editor: presets', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-empty`).click();
  await expectVerdict(app, 'symmetric', 'vacuous');
  await expect(app.byTestId('verdict-symmetric-answer')).toHaveText('yes (vacuously)');
  await expectVerdict(app, 'reflexive', 'no', '1');
  await app.byTestId(`${P}-preset-full`).click();
  await expectVerdict(app, 'reflexive', 'yes');
  await expectVerdict(app, 'symmetric', 'yes');
  await expectVerdict(app, 'transitive', 'yes');
  await expectVerdict(app, 'antisymmetric', 'no', '1,2');
  await expectVerdict(app, 'partial-order', 'no');
  await app.byTestId(`${P}-preset-identity`).click();
  await expectVerdict(app, 'partial-order', 'yes');
  await expectVerdict(app, 'antisymmetric', 'yes');
  await app.byTestId(`${P}-preset-cycle`).click();
  await expectVerdict(app, 'antisymmetric', 'vacuous');
  await expectVerdict(app, 'transitive', 'no', '1,2,3');
  await expectVerdict(app, 'reflexive', 'no', '1');
  await expect(app.byTestId(cell(3, 1))).toHaveAttribute('data-on', 'true');
});

test('relation editor: keyboard only', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-empty`).click();
  await app.byTestId(cell(1, 1)).focus();
  await app.page.keyboard.press('Space');
  await expect(app.byTestId(cell(1, 1))).toHaveAttribute('data-on', 'true');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(cell(1, 2))).toHaveAttribute('data-on', 'true');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown');
  await app.page.keyboard.press('ArrowDown'); // stays in the grid
  await app.page.keyboard.press('Space');
  await expect(app.byTestId(cell(3, 2))).toHaveAttribute('data-on', 'true');
  await app.page.keyboard.press('ArrowLeft');
  await app.page.keyboard.press('ArrowLeft');
  await app.page.keyboard.press('ArrowLeft'); // stays in the grid
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(cell(3, 1))).toHaveAttribute('data-on', 'true');
  await app.page.keyboard.press('ArrowUp');
  await app.page.keyboard.press('Space');
  await expect(app.byTestId(cell(2, 1))).toHaveAttribute('data-on', 'true');
  await app.page.keyboard.press('Space'); // toggles off again
  await expect(app.byTestId(cell(2, 1))).toHaveAttribute('data-on', 'false');
  await expectVerdict(app, 'symmetric', 'no', '1,2');
});

test('relation editor: size 1 and size stepper limits', async ({ app }) => {
  await open(app);
  for (let i = 0; i < 2; i++) await app.byTestId(`${P}-size-dec`).click();
  await expect(app.byTestId(`${P}-size`)).toHaveText('1');
  await expect(app.byTestId(`${P}-size-dec`)).toBeDisabled();
  await app.byTestId(`${P}-preset-empty`).click();
  await expectVerdict(app, 'reflexive', 'no', '1');
  await expectVerdict(app, 'transitive', 'vacuous');
  await app.byTestId(cell(1, 1)).click();
  await expectVerdict(app, 'reflexive', 'yes');
  await expectVerdict(app, 'antisymmetric', 'yes');
  await expectVerdict(app, 'partial-order', 'yes');
  for (let i = 0; i < 5; i++) await app.byTestId(`${P}-size-inc`).click();
  await expect(app.byTestId(`${P}-size`)).toHaveText('6');
  await expect(app.byTestId(`${P}-size-inc`)).toBeDisabled();
  await expect(app.byTestId(cell(6, 6))).toBeVisible();
  await expect(app.byTestId(cell(1, 1))).toHaveAttribute('data-on', 'true'); // kept on resize
  await app.screenshot('relation-editor-size6');
});

test('relation editor: pairs field is in sync, garbage shows a message and is kept', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-empty`).click();
  await app.fill(`${P}-pairs`, '(1,2), (2,3)');
  await expect(app.byTestId(cell(1, 2))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(cell(2, 3))).toHaveAttribute('data-on', 'true');
  await expectVerdict(app, 'transitive', 'no', '1,2,3');
  await expect(app.byTestId(`${P}-pairs-error`)).toHaveCount(0);
  // other syntax: "1 2; 3 3"
  await app.fill(`${P}-pairs`, '1 2; 3 3');
  await expect(app.byTestId(cell(3, 3))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(cell(2, 3))).toHaveAttribute('data-on', 'false');
  // garbage: message, grid kept, text kept
  for (const bad of ['abc', '(1,', '(1,9)', '((1,2))', '(1,2,3)', '💥']) {
    await app.fill(`${P}-pairs`, bad);
    await expect(app.byTestId(`${P}-pairs-error`)).toBeVisible();
    await expect(app.byTestId(`${P}-pairs`)).toHaveValue(bad);
    await expect(app.byTestId(cell(1, 2))).toHaveAttribute('data-on', 'true');
  }
  // typing char by char never wipes the field, and recovery works
  await app.byTestId(`${P}-pairs`).fill('');
  await app.byTestId(`${P}-pairs`).pressSequentially('(2,1', { delay: 10 });
  await expect(app.byTestId(`${P}-pairs`)).toHaveValue('(2,1');
  await expect(app.byTestId(`${P}-pairs-error`)).toBeVisible();
  await app.byTestId(`${P}-pairs`).pressSequentially(')', { delay: 10 });
  await expect(app.byTestId(`${P}-pairs-error`)).toHaveCount(0);
  await expect(app.byTestId(cell(2, 1))).toHaveAttribute('data-on', 'true');
  // clicking a cell rewrites the field from the grid
  await app.byTestId(cell(3, 3)).click();
  await expect(app.byTestId(`${P}-pairs`)).toHaveValue('(2,1), (3,3)');
  await app.screenshot('relation-editor-pairs');
});

test('relation editor: the lesson embeds the lab', async ({ app }) => {
  await app.open('#/s/3.1', { waitFor: `[data-testid="${P}-grid"]` });
  await expect(app.byTestId(`${P}-grid`)).toBeVisible();
  await app.byTestId(cell(1, 1)).click();
  await expect(app.byTestId('verdict-reflexive')).toBeVisible();
  await app.screenshot('relation-editor-lesson');
  await open(app);
  await expect(app.page.getByText('coming soon')).toHaveCount(0);
});

const D = `${P}-digraph`;
const edge = (i, j) => `${D}-edge-${i}-${j}`;

test('relation editor: digraph view stays in sync with the grid and toggles arrows', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-empty`).click();
  await expect(app.byTestId(`${D}-node-2`)).toBeVisible();
  await expect(app.byTestId(edge(0, 1))).toHaveCount(0);
  // grid -> digraph (grid cell (1,2) is the edge 0 -> 1; a loop is drawn too)
  await app.byTestId(cell(1, 2)).click();
  await app.byTestId(cell(3, 3)).click();
  await expect(app.byTestId(edge(0, 1))).toHaveCount(1);
  await expect(app.byTestId(edge(2, 2))).toHaveCount(1);
  // digraph -> grid: click node 2 then node 3 adds (2,3); clicking again removes it
  await app.byTestId(`${D}-node-1`).click();
  await app.byTestId(`${D}-node-2`).click();
  await expect(app.byTestId(cell(2, 3))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(`${P}-pairs`)).toHaveValue(/\(2,3\)/);
  await expectVerdict(app, 'transitive', 'no', '1,2,3');
  await app.byTestId(`${D}-node-1`).click();
  await app.byTestId(`${D}-node-2`).click();
  await expect(app.byTestId(cell(2, 3))).toHaveAttribute('data-on', 'false');
  // same node twice toggles a loop
  await app.byTestId(`${D}-node-0`).click();
  await app.byTestId(`${D}-node-0`).click();
  await expect(app.byTestId(cell(1, 1))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(edge(0, 0))).toHaveCount(1);
  // the size change redraws the graph
  await app.byTestId(`${P}-size-inc`).click();
  await expect(app.byTestId(`${D}-node-3`)).toBeVisible();
  await app.screenshot('relation-editor-digraph');
});

test('relation editor: digraph keyboard alternative', async ({ app }) => {
  await open(app);
  await app.byTestId(`${P}-preset-empty`).click();
  await app.byTestId(`${D}-node-0`).focus();
  await app.page.keyboard.press('Enter');
  await app.page.keyboard.press('ArrowRight');
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(cell(1, 2))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(edge(0, 1))).toHaveCount(1);
});

test('relation editor: Repair it panel (extra, not in the notes)', async ({ app }) => {
  await open(app);
  await expect(app.byTestId(`${P}-repair-tag`)).toContainText('extra, not in the notes');
  await app.byTestId(`${P}-preset-empty`).click();
  await app.byTestId(`${P}-repair-reflexive`).click();
  await expect(app.byTestId(`${P}-repair-summary`)).toHaveAttribute('data-added', '3');
  await expect(app.byTestId(`${P}-repair-summary`)).toContainText('(1,1), (2,2), (3,3)');
  await expect(app.byTestId(`${P}-repair-digraph-edge-0-0`)).toHaveClass(/hl/);
  await app.byTestId(`${P}-repair-apply`).click();
  await expectVerdict(app, 'reflexive', 'yes');
  await expect(app.byTestId(cell(2, 2))).toHaveAttribute('data-on', 'true');
  await expect(app.byTestId(`${P}-repair-apply`)).toHaveAttribute('aria-disabled', 'true');
  // pressing the inert button changes nothing and keeps focus
  await app.byTestId(`${P}-repair-apply`).focus();
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${P}-repair-apply`)).toBeFocused();
  await expect(app.byTestId(`${P}-repair-summary`)).toContainText('Nothing to add');
  // 1 -> 2 -> 3: symmetric, transitive and equivalence closures
  await app.fill(`${P}-pairs`, '(1,2), (2,3)');
  await app.byTestId(`${P}-repair-symmetric`).click();
  await expect(app.byTestId(`${P}-repair-summary`)).toHaveAttribute('data-added', '2');
  await app.byTestId(`${P}-repair-transitive`).click();
  await expect(app.byTestId(`${P}-repair-summary`)).toContainText('(1,3)');
  await expect(app.byTestId(`${P}-repair-digraph-edge-0-2`)).toHaveClass(/hl/);
  await expect(app.byTestId(`${P}-repair-digraph-edge-0-1`)).not.toHaveClass(/hl/);
  await app.byTestId(`${P}-repair-equivalence`).click();
  await expect(app.byTestId(`${P}-repair-summary`)).toHaveAttribute('data-added', '7');
  await app.screenshot('relation-editor-repair');
  await app.byTestId(`${P}-repair-apply`).click();
  await expectVerdict(app, 'reflexive', 'yes');
  await expectVerdict(app, 'symmetric', 'yes');
  await expectVerdict(app, 'transitive', 'yes');
  await expect(app.byTestId(cell(3, 1))).toHaveAttribute('data-on', 'true');
});

test('relation editor: a chosen node is forgotten on resize, and Escape or Cancel drops it', async ({ app }) => {
  await open(app);
  for (let i = 0; i < 3; i++) await app.byTestId(`${P}-size-inc`).click();
  await app.byTestId(`${D}-node-5`).click();
  await expect(app.byTestId(`${D}-hint`)).toContainText('From 6 chosen');
  for (let i = 0; i < 3; i++) await app.byTestId(`${P}-size-dec`).click();
  await expect(app.byTestId(`${D}-hint`)).toContainText('Click a node');
  // the next two clicks make one loop at node 1, not a swallowed click
  await app.byTestId(`${D}-node-0`).click();
  await app.byTestId(`${D}-node-0`).click();
  await expect(app.byTestId(cell(1, 1))).toHaveAttribute('data-on', 'true');
  // Escape drops a pick (keyboard), the Cancel button too
  await app.byTestId(`${D}-node-1`).focus();
  await app.page.keyboard.press('Enter');
  await expect(app.byTestId(`${D}-hint`)).toContainText('From 2 chosen');
  await app.page.keyboard.press('Escape');
  await expect(app.byTestId(`${D}-hint`)).toContainText('Click a node');
  await app.byTestId(`${D}-node-1`).click();
  await app.byTestId(`${D}-cancel`).click();
  await expect(app.byTestId(`${D}-hint`)).toContainText('Click a node');
  await expect(app.byTestId(`${P}-pairs`)).toHaveValue('(1,1)');
  // the 3-cycle preset raises the size: also forgets a pick
  await app.byTestId(`${P}-size-dec`).click();
  await app.byTestId(`${P}-size-dec`).click();
  await app.byTestId(`${D}-node-0`).click();
  await app.byTestId(`${P}-preset-cycle`).click();
  await expect(app.byTestId(`${D}-hint`)).toContainText('Click a node');
});

test('relation editor: classes are listed for an equivalence relation, else the failing witness', async ({ app }) => {
  await open(app);
  const C = `${P}-classes`;
  // empty relation on 3 elements: not reflexive, witness 1
  await expect(app.byTestId(C)).toHaveAttribute('data-verdict', 'no');
  await expect(app.byTestId(C)).toHaveAttribute('data-property', 'reflexive');
  await expect(app.byTestId(C)).toHaveAttribute('data-witness', '1');
  // identity: three singleton classes
  await app.byTestId(`${P}-preset-identity`).click();
  await expect(app.byTestId(C)).toHaveAttribute('data-verdict', 'yes');
  await expect(app.byTestId(C)).toHaveAttribute('data-count', '3');
  await expect(app.byTestId(`${P}-class-2`)).toHaveText('[2] = {2}');
  // add (1,3) alone: not symmetric, witness 1,3
  await app.byTestId(cell(1, 3)).click();
  await expect(app.byTestId(C)).toHaveAttribute('data-property', 'symmetric');
  await expect(app.byTestId(C)).toHaveAttribute('data-witness', '1,3');
  // add (3,1): classes {1,3} and {2}
  await app.byTestId(cell(3, 1)).click();
  await expect(app.byTestId(C)).toHaveAttribute('data-count', '2');
  await expect(app.byTestId(`${P}-class-1`)).toHaveAttribute('data-members', '1,3');
  await expect(app.byTestId(`${P}-class-1`)).toHaveText('[1] = {1, 3}');
  // the text field drives it too; full relation is one class
  await app.byTestId(`${P}-preset-full`).click();
  await expect(app.byTestId(C)).toHaveAttribute('data-count', '1');
  await expect(app.byTestId(`${P}-class-1`)).toHaveAttribute('data-members', '1,2,3');
  // 3-cycle: reflexive fails first
  await app.byTestId(`${P}-preset-cycle`).click();
  await expect(app.byTestId(C)).toHaveAttribute('data-property', 'reflexive');
});
