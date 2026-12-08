// Starts the static server before the tests; the URL is passed on through DM_E2E_BASE_URL
// (worker processes inherit the environment).
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { startStaticServer } from './static-server.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
export const DIST = process.env.DM_E2E_DIST || path.resolve(here, '../../crates/dm-web/dist');

export default async function globalSetup() {
  if (!fs.existsSync(path.join(DIST, 'index.html'))) {
    throw new Error(`No ${DIST}/index.html: run "trunk build" in crates/dm-web first.`);
  }
  const port = process.env.DM_E2E_PORT ? Number(process.env.DM_E2E_PORT) : 0;
  const { server, url } = await startStaticServer(DIST, port);
  process.env.DM_E2E_BASE_URL = url;
  console.log(`[e2e] serving ${DIST} at ${url}`);
  return async () => {
    await new Promise((r) => server.close(r));
  };
}
