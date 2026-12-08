// Makes sure a browser is available for Playwright; prints which one: "chromium" or "chrome".
// 1. Playwright's Chromium (downloaded once into ~/Library/Caches/ms-playwright, shared by all worktrees)
// 2. else the installed Google Chrome (channel "chrome").
// Exit 1 if neither works.
import fs from 'node:fs';
import { spawnSync } from 'node:child_process';
import { chromium } from '@playwright/test';

const chromiumOk = () => {
  try { return fs.existsSync(chromium.executablePath()); } catch { return false; }
};
const chromeOk = () => fs.existsSync('/Applications/Google Chrome.app');

if (process.env.DM_E2E_CHANNEL === 'chrome' && chromeOk()) {
  console.log('chrome');
} else if (chromiumOk()) {
  console.log('chromium');
} else {
  const r = spawnSync('npx', ['playwright', 'install', 'chromium'], { stdio: ['ignore', 2, 2] });
  if (r.status === 0 && chromiumOk()) console.log('chromium');
  else if (chromeOk()) {
    console.error('[e2e] playwright install chromium failed; falling back to installed Google Chrome');
    console.log('chrome');
  } else {
    console.error('[e2e] no browser available (chromium download failed, no Google Chrome)');
    process.exit(1);
  }
}
