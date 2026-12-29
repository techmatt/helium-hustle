// Every ship and enemy type of configs/battle.json has a look (ui/battleData.ts `LOOK`). A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { tally } from './setup.mjs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const battle = JSON.parse(read('../configs/battle.json'));
// Read as text: the module takes the config through Vite's `?raw`, which Node can't load.
const table = read('src/ui/battleData.ts').match(/export const LOOK[^\n]*\n([\s\S]*?)\n\};/)[1];
const rows = [...table.matchAll(/^ {2}(\w+): \{.*\bpx: \d+, shown: \d+/gm)].map((m) => m[1]);
const types = [...battle.ships, ...battle.enemies].map((x) => x.id);
assert.deepEqual([...rows].sort(), [...types].sort(), 'a look for each battle type, and no more');
tally.n += 1;
