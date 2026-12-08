import { defineConfig } from '@playwright/test';
import fs from 'node:fs';
import { chromium } from '@playwright/test';

let chromiumInstalled = false;
try { chromiumInstalled = fs.existsSync(chromium.executablePath()); } catch { /* ignore */ }
// Use Playwright's Chromium when present, else the installed Google Chrome.
const channel = process.env.DM_E2E_CHANNEL
  || (chromiumInstalled ? undefined : 'chrome');

export default defineConfig({
  testDir: './tests',
  testMatch: '**/*.spec.*',
  outputDir: './test-results',
  globalSetup: './lib/global-setup.mjs',
  fullyParallel: true,
  // Up to 8 gates may run at once on this machine: stay modest.
  workers: Number(process.env.DM_E2E_WORKERS || 2),
  retries: 0,
  // above app.open()'s 60 s wait for the first render (a loaded machine can be slow)
  timeout: 120_000,
  expect: { timeout: 10_000 },
  reporter: [['list']],
  use: {
    channel,
    headless: true,
    viewport: { width: 1280, height: 900 },
    trace: 'off',
  },
});
