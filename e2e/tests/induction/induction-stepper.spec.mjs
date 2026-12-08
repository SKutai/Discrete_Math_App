import { test, expect } from '../../lib/fixtures.mjs';

const LABS = '#/s/4.1/labs';
const P = 'induction-stepper-';
const CLAIMS = [
  'sum-first-n',
  'sum-cubes',
  'telescoping',
  'power-ineq',
  'rational-ineq',
  'seven-pow',
  'four-pow',
  'sum-4i-minus-1',
  'two-pow-gt-square',
];

async function pick(app, slug) {
  await app.byTestId(`${P}claim-${slug}`).check();
}

test('stepper: rational inequality from a = 1 has least failure m = 2, from a = 7 every domino is green', async ({ app }) => {
  await app.open(LABS);
  await pick(app, 'rational-ineq');
  await app.fill(`${P}start`, '1');
  await expect(app.byTestId(`${P}least-failure`)).toHaveText('2');
  await expect(app.byTestId(`${P}banner`)).toContainText('least failure m = 2');
  await expect(app.byTestId(`${P}banner`)).toContainText('P(1) holds and P(2) fails');
  await expect(app.byTestId(`${P}base`)).toContainText('P(1) is true');
  await expect(app.byTestId(`${P}domino-1`)).toHaveAttribute('data-state', 'base');
  await expect(app.byTestId(`${P}domino-2`)).toHaveAttribute('data-state', 'fails');
  await expect(app.byTestId(`${P}domino-3`)).toHaveAttribute('data-state', 'not-reached');
  await app.screenshot('induction-stepper-rational-a1');

  // step a up with the + button until 7
  for (let a = 2; a <= 7; a++) {
    await app.byTestId(`${P}up`).click();
    await expect(app.byTestId(`${P}start`)).toHaveValue(String(a));
  }
  await expect(app.byTestId(`${P}least-failure`)).toHaveText('none');
  const states = await app.byTestId(`${P}dominoes`).locator('li').evaluateAll((els) => els.map((e) => e.getAttribute('data-state')));
  expect(states.length).toBeGreaterThan(5);
  for (const s of states) expect(['base', 'follows']).toContain(s);
  await expect(app.byTestId(`${P}domino-7`)).toHaveAttribute('data-state', 'base');
  await app.screenshot('induction-stepper-rational-a7');
});

test('stepper: keyboard stepping and the why panel with the hypothesis highlighted', async ({ app }) => {
  await app.open(LABS);
  await pick(app, 'rational-ineq');
  await app.byTestId(`${P}start`).click();
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}start`)).toHaveValue('6');
  await app.page.keyboard.press('ArrowUp');
  await expect(app.byTestId(`${P}start`)).toHaveValue('7');
  await app.byTestId(`${P}down`).focus();
  await app.page.keyboard.press('ArrowLeft');
  await expect(app.byTestId(`${P}start`)).toHaveValue('6');
  await expect(app.byTestId(`${P}least-failure`)).toHaveText('6');
  await expect(app.byTestId(`${P}why`)).toContainText('no base case');
  await app.fill(`${P}start`, '1');
  await expect(app.byTestId(`${P}why`)).toBeVisible();
  await expect(app.byTestId(`${P}why`)).toContainText('least element');
  await expect(app.byTestId(`${P}why`)).toContainText('outside that range');
  await expect(app.byTestId(`${P}step`)).toBeVisible();
  const hyp = app.byTestId(`${P}step`).locator('[data-hypothesis="true"]');
  expect(await hyp.count()).toBeGreaterThan(0);
  await expect(hyp.first()).toBeVisible();
  await expect(app.byTestId(`${P}table`)).toBeVisible();
  await app.screenshot('induction-stepper-why');
  // claim list by keyboard (radio group arrow keys)
  await app.byTestId(`${P}claim-rational-ineq`).focus();
  await app.page.keyboard.press('ArrowDown');
  await expect(app.byTestId(`${P}claim-seven-pow`)).toBeChecked();
});

test('stepper: start 0 for a sum claim is a clear message, not a crash', async ({ app }) => {
  await app.open(LABS);
  await pick(app, 'sum-first-n');
  await app.fill(`${P}start`, '0');
  await expect(app.byTestId(`${P}error`)).toBeVisible();
  await expect(app.byTestId(`${P}error`)).toContainText('not available');
  // a claim that does make sense at 0 works there
  await pick(app, 'seven-pow');
  await app.fill(`${P}start`, '0');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}base`)).toContainText('P(0) is true');
  await expect(app.byTestId(`${P}least-failure`)).toHaveText('none');
  // four-pow is false at 0 only: no base case
  await pick(app, 'four-pow');
  await app.fill(`${P}start`, '0');
  await expect(app.byTestId(`${P}least-failure`)).toHaveText('0');
  await expect(app.byTestId(`${P}banner`)).toContainText('base case P(0) is false');
  await app.expectClean();
});

test('stepper: junk start input shows a message and the lab recovers', async ({ app }) => {
  await app.open(LABS);
  await pick(app, 'two-pow-gt-square');
  for (const junk of ['abc', '', '1e3', '1234567890123456789012345', '-3', '31']) {
    await app.fill(`${P}start`, junk);
    await expect(app.byTestId(`${P}error`)).toBeVisible();
  }
  await app.fill(`${P}start`, '5');
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await expect(app.byTestId(`${P}least-failure`)).toHaveText('none');
  await app.fill(`${P}start`, '2');
  await expect(app.byTestId(`${P}banner`)).toContainText('base case P(2) is false');
  // buttons still work after junk
  await app.fill(`${P}start`, 'zzz');
  await app.byTestId(`${P}up`).click();
  await expect(app.byTestId(`${P}error`)).toHaveCount(0);
  await app.screenshot('induction-stepper-recovered');
  await app.expectClean();
});

test('stepper: every claim renders its statement and step text', async ({ app }) => {
  await app.open(LABS);
  for (const slug of CLAIMS) {
    await pick(app, slug);
    await expect(app.byTestId(`${P}statement`)).toBeVisible();
    await expect(app.byTestId(`${P}error`)).toHaveCount(0);
    await expect(app.byTestId(`${P}dominoes`)).toBeVisible();
    expect(await app.byTestId(`${P}step`).locator('[data-testid^="induction-stepper-step-line-"]').count()).toBeGreaterThanOrEqual(5);
    expect(await app.byTestId(`${P}step`).locator('.katex').count()).toBeGreaterThanOrEqual(5);
    expect(await app.byTestId(`${P}step`).locator('[data-hypothesis="true"]').count()).toBeGreaterThan(0);
    await expect(app.byTestId(`${P}why`)).toBeVisible();
    // start at the stated start: the proof chain holds (no failure)
    await expect(app.byTestId(`${P}least-failure`)).toHaveText('none');
  }
  await app.screenshot('induction-stepper-last-claim');
  await app.expectClean();
});

test('section 4.1 puzzle: the induction proof of 1 + ... + n checks as correct', async ({ app }) => {
  await app.open('#/s/4.1/puzzles');
  const puzzle = app.byTestId('puzzle-sum-first-n');
  await expect(puzzle).toBeVisible();
  for (const id of ['s1', 's2', 's3', 's4', 's5', 's6', 's7']) {
    await puzzle.locator(`.pool-step[data-step="${id}"] .step-add`).click();
  }
  await puzzle.getByTestId('puzzle-check').click();
  await expect(puzzle.getByTestId('puzzle-result')).toContainText('Correct');
  await app.screenshot('induction-puzzle-solved');
});

test('section 4.1 practice: a wrong answer is marked "Not quite"', async ({ app }) => {
  await app.open('#/s/4.1/practice');
  const gen = app.byTestId('practice-base-value');
  await expect(gen).toBeVisible();
  await gen.getByTestId('practice-input').fill('-99999');
  await gen.getByTestId('practice-check').click();
  await expect(gen.getByTestId('practice-feedback')).toContainText('Not quite');
  await app.screenshot('induction-practice-wrong');
});
