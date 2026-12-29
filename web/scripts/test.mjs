// `npm test`, the web fast lane: tsc and every check of `npm run unit`, side by side (547: one
// after another they took ~5.5 s). A check that passes prints its last line, one that fails all it
// said; exits 1 if any failed.
//   node scripts/test.mjs
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const web = fileURLToPath(new URL('../', import.meta.url));
// The page's modules load apart from the other parts of unit.mjs, which they would wait for.
const CHECKS = {
  tsc: ['node_modules/typescript/bin/tsc', '--noEmit'],
  unit: ['scripts/unit.mjs', '--but', 'pageLoads.mjs'],
  pageLoads: ['scripts/unit/pageLoads.mjs'],
  contrast: ['scripts/contrast.mjs'],
  css: ['scripts/css.mjs'],
  testids: ['scripts/testids.mjs'],
  names: ['scripts/names.mjs'],
};

const run = (name, args) =>
  new Promise((done) => {
    const began = performance.now();
    const p = spawn(process.execPath, args, { cwd: web });
    let said = '';
    p.stdout.on('data', (d) => (said += d));
    p.stderr.on('data', (d) => (said += d));
    p.on('error', (e) => (said += `${e}\n`));
    p.on('close', (code) => {
      const s = `${((performance.now() - began) / 1000).toFixed(1)} s`;
      const last = said.trimEnd().split('\n').pop();
      if (code === 0) console.log(`ok     ${name} (${s})${last ? `: ${last}` : ''}`);
      else console.log(`FAILED ${name} (${s}, exit ${code})\n${said}`);
      done(code === 0);
    });
  });

const ok = await Promise.all(Object.entries(CHECKS).map(([name, args]) => run(name, args)));
if (ok.includes(false)) process.exitCode = 1;
