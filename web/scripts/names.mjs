// Name check over web/scripts/*.mjs and scripts/unit/, which web/tsconfig.json leaves out: an unused import or
// local, or a name nothing defines (found otherwise only when a browser run reaches it). TypeScript
// reads the scripts as untyped JavaScript, so only those errors are kept; the rest is noise.
//   node scripts/names.mjs   (npm run unit runs it)
import { spawnSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const scripts = ['scripts', 'scripts/unit'].flatMap((d) => readdirSync(resolve(web, d)).filter((f) => f.endsWith('.mjs')).map((f) => `${d}/${f}`));
const flags =
  '--ignoreConfig --allowJs --checkJs --noEmit --noUnusedLocals --skipLibCheck --module esnext --moduleResolution bundler --target es2022 --lib es2022,dom,dom.iterable --types node,vite/client --allowImportingTsExtensions --jsx react-jsx --jsxImportSource preact';
const r = spawnSync(process.execPath, [resolve(web, 'node_modules/typescript/bin/tsc'), ...flags.split(' '), ...scripts], { cwd: web, encoding: 'utf8', maxBuffer: 1 << 28 });
/** Unused (6133, 6192, 6196, 6198) and undefined (2304, 2552) names. */
const KEEP = /^scripts\/.*error TS(6133|6192|6196|6198|2304|2552):/;
const lines = r.stdout.split('\n').map((l) => l.replaceAll('\\', '/'));
const bad = lines.filter((l) => KEEP.test(l));
for (const l of bad) console.error(l);
// An error with no file is tsc refusing its flags: nothing was checked.
const refused = lines.find((l) => /^error TS/.test(l));
if (r.error || refused) console.error(`names: tsc did not run: ${r.error ?? refused}`);
if (bad.length || r.error || refused) process.exit(1);
console.log(`names: no unused or undefined name in ${scripts.length} scripts`);
