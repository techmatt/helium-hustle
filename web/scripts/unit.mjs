// Unit checks for the client's pure helpers (Node runs the TypeScript directly): every part in
// scripts/unit/, a topic each, its first line saying what it holds.
//   node scripts/unit.mjs                (npm run unit)
//   node scripts/unit.mjs --but pageLoads.mjs   (all but one part: scripts/test.mjs runs that beside it)
//   node scripts/unit/programEdits.mjs   (one part alone: silent when it passes)
import { readdirSync } from 'node:fs';
import { tally } from './unit/setup.mjs';

const parts = readdirSync(new URL('./unit/', import.meta.url));
const [flag, but] = process.argv.slice(2);
if (flag && (flag !== '--but' || !parts.includes(but))) throw new Error(`unit.mjs: unknown arguments ${process.argv.slice(2).join(' ')}`);
for (const f of parts) if (f !== but) await import(`./unit/${f}`);

console.log(`unit ok (${tally.n} checks)`);
