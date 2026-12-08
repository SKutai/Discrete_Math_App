#!/usr/bin/env node
// Usage: cargo run -q -p dm-catalog -- tex > f.jsonl; node e2e/validate-tex.mjs f.jsonl
//        (stdin also works, read in chunks, but the gate uses a file)
// Reads JSON lines {"where": ..., "tex": ..., "display": bool}; renders each with
// katex.renderToString(tex, { throwOnError: true, displayMode: display }).
// Prints every failure with its "where"; exits 1 if any failed (or if there was nothing to check).
import fs from 'node:fs';
import katex from 'katex';

const file = process.argv[2];
async function readStdin() {
  const chunks = [];
  for await (const c of process.stdin) chunks.push(c);
  return Buffer.concat(chunks).toString('utf8');
}
const input = file ? fs.readFileSync(file, 'utf8') : await readStdin();

let total = 0;
let checked = 0;
let failures = 0;
const seen = new Set();

for (const [i, line] of input.split('\n').entries()) {
  if (!line.trim()) continue;
  total++;
  let item;
  try {
    item = JSON.parse(line);
  } catch (e) {
    failures++;
    console.log(`BAD JSON on line ${i + 1}: ${e.message}: ${line.slice(0, 120)}`);
    continue;
  }
  const { where = `line ${i + 1}`, tex, display = false } = item;
  if (typeof tex !== 'string') {
    failures++;
    console.log(`FAIL [${where}] missing "tex" string`);
    continue;
  }
  const key = `${display ? 'D' : 'I'}:${tex}`;
  if (seen.has(key)) continue; // identical fragment already rendered OK
  try {
    katex.renderToString(tex, { throwOnError: true, displayMode: !!display });
    seen.add(key);
    checked++;
  } catch (e) {
    failures++;
    console.log(`FAIL [${where}] ${display ? 'display' : 'inline'}: ${tex}\n     ${String(e.message).split('\n')[0]}`);
  }
}

if (total === 0) {
  console.log('validate-tex: no TeX fragments on input (is dm-catalog printing anything?)');
  process.exit(1);
}
console.log(`validate-tex: ${total} fragments, ${checked} distinct rendered OK, ${failures} failed (katex ${katex.version ?? ''})`);
process.exit(failures ? 1 : 0);
