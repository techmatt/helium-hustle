// Unit checks for the client's pure helpers (Node runs the TypeScript directly): every part in
// scripts/unit/, a topic each, its first line saying what it holds.
//   node scripts/unit.mjs                (npm run unit)
//   node scripts/unit/programEdits.mjs   (one part alone: silent when it passes)
import { readdirSync } from 'node:fs';
import { tally } from './unit/setup.mjs';

for (const f of readdirSync(new URL('./unit/', import.meta.url))) await import(`./unit/${f}`);

console.log(`unit ok (${tally.n} checks)`);
