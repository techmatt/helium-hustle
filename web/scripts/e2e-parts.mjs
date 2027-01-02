// `npm run e2e:parts`: every section of e2e.mjs, in three browsers at once on one served page (about 80 s against
// 3 min in one; 669). HH_URL as for e2e. Each part's output is printed whole as it ends; the exit code is 1 if any
// part failed. A section in no part, or in two, is an error.
import { spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

// 5 leaves a notice that 4 reads: the two stay together.
const PARTS = ['1,2', '3,6,7,8', '9,10,11,12,5,4'];

const here = dirname(fileURLToPath(import.meta.url));
const e2e = resolve(here, 'e2e.mjs');
const sorted = (list) => list.map(Number).sort((a, b) => a - b).join(',');
const sections = [...readFileSync(e2e, 'utf8').matchAll(/^ {2}\[(\d+), \w+\],$/gm)].map((m) => m[1]);
if (sorted(sections) !== sorted(PARTS.join(',').split(','))) {
  console.error(`e2e-parts: PARTS don't hold each of e2e.mjs's sections once (${sorted(sections)})`);
  process.exit(2);
}

const run = (only, i) =>
  new Promise((done) => {
    const env = { ...process.env, HH_ONLY: only, HH_PROFILE: resolve(here, `../../out/e2e-profile-${i + 1}`) };
    const p = spawn(process.execPath, [e2e], { env, stdio: ['ignore', 'pipe', 'pipe'] });
    let out = '';
    for (const s of [p.stdout, p.stderr]) s.setEncoding('utf8').on('data', (d) => (out += d));
    p.on('close', (code) => {
      console.log(`==== sections ${only}: ${code ? 'FAILED' : 'ok'}\n${out}`);
      done(code === 0);
    });
  });
const ok = (await Promise.all(PARTS.map(run))).every(Boolean);
console.log(ok ? 'e2e parts ok' : 'e2e parts FAILED');
process.exit(ok ? 0 : 1);
