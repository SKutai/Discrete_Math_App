// Static file server for crates/dm-web/dist, bound to 127.0.0.1 only.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.ico': 'image/x-icon',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.ttf': 'font/ttf',
  '.txt': 'text/plain; charset=utf-8',
  '.map': 'application/json; charset=utf-8',
};

/** Start the server. port 0 = OS-assigned. Resolves to { server, port, url }. */
export function startStaticServer(root, port = 0) {
  const rootAbs = path.resolve(root);
  const server = http.createServer((req, res) => {
    let pathname;
    try {
      pathname = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    } catch {
      res.writeHead(400).end('bad request');
      return;
    }
    let file = path.join(rootAbs, pathname);
    if (file !== rootAbs && !file.startsWith(rootAbs + path.sep)) {
      res.writeHead(403).end('forbidden');
      return;
    }
    try {
      if (fs.statSync(file).isDirectory()) file = path.join(file, 'index.html');
    } catch { /* fall through to the not-found handling below */ }
    fs.readFile(file, (err, data) => {
      if (err) {
        if (pathname === '/favicon.ico') {
          res.writeHead(204).end();
        } else if (path.extname(pathname) === '') {
          // SPA fallback for extension-less paths
          fs.readFile(path.join(rootAbs, 'index.html'), (e2, html) => {
            if (e2) return res.writeHead(404).end('not found');
            res.writeHead(200, { 'content-type': MIME['.html'], 'cache-control': 'no-store' }).end(html);
          });
        } else {
          res.writeHead(404).end('not found');
        }
        return;
      }
      res.writeHead(200, {
        'content-type': MIME[path.extname(file).toLowerCase()] || 'application/octet-stream',
        'cache-control': 'no-store',
      }).end(data);
    });
  });
  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(port, '127.0.0.1', () => {
      const p = server.address().port;
      resolve({ server, port: p, url: `http://127.0.0.1:${p}` });
    });
  });
}

// Manual use: node lib/static-server.mjs [dir] [port]
if (import.meta.url === `file://${process.argv[1]}`) {
  const dir = process.argv[2] || new URL('../../crates/dm-web/dist', import.meta.url).pathname;
  const { url } = await startStaticServer(dir, Number(process.argv[3] || 0));
  console.log(`serving ${dir} at ${url}`);
}
