// The splash screen's motion over an hour of its clock (637, docs/rulings/art.md): one thing moves
// at a time, every piece keeps to its place, no light jumps, goes dark or moves with all the rest.
// A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { registerHooks } from 'node:module';
import { splashMotion, stillFrame } from '../../src/ui/splashMotion.ts';
import { tally } from './setup.mjs';

// Node has no loader for the pictures the scene names.
registerHooks({
  load: (url, ctx, next) => (url.endsWith('.webp') ? { format: 'module', shortCircuit: true, source: `export default ${JSON.stringify(url)};` } : next(url, ctx)),
});
const { MOTION, SCENE } = await import('../../src/ui/splashScene.ts');

const at = splashMotion(SCENE, MOTION);
const x = SCENE.excavator;
const STEP = MOTION.stepMs / 1000;
// It opens as the still picture is: nothing jumps as the pieces appear.
let last = at(0);
assert.deepEqual(last.lights, stillFrame(SCENE, MOTION).lights);
assert.equal(last.excavator.x, stillFrame(SCENE, MOTION).excavator.x);
const crossings = [];
const seen = new Set();
let spread = 1;
for (let t = STEP; t < 3600; t += STEP) {
  const f = at(t);
  const moved = {
    travel: f.excavator.x !== last.excavator.x,
    arm: f.excavator.arm !== last.excavator.arm,
    shuttle: f.shuttle !== null,
  };
  const n = Object.values(moved).filter(Boolean).length;
  assert.ok(n <= 1 || f.doing !== last.doing, `one thing moves at a time (${t.toFixed(2)} s: ${JSON.stringify(moved)})`);
  assert.ok(f.excavator.x >= x.from - 1e-9 && f.excavator.x + x.w <= x.to + 1e-9, `the excavator keeps to its ground (${t.toFixed(2)} s: ${f.excavator.x})`);
  assert.ok(Math.abs(f.excavator.x - last.excavator.x) <= MOTION.excavator.speed * STEP * 1.1, `it creeps (${t.toFixed(2)} s)`);
  f.lights.forEach((v, i) => {
    const l = SCENE.lights[i];
    assert.ok(v >= 0 && v <= MOTION.lights[l.kind].dim, `${l.id} stays in its range`);
    assert.ok(Math.abs(v - last.lights[i]) < 0.04, `${l.id} never jumps`);
  });
  const shares = f.lights.map((v, i) => v / MOTION.lights[SCENE.lights[i].kind].dim);
  if (t > MOTION.wake) spread = Math.min(spread, Math.max(...shares) - Math.min(...shares));
  if (f.shuttle && !last.shuttle) crossings.push(t);
  seen.add(f.doing);
  last = f;
}
assert.ok(spread > 0.2, `the lights are never all alike (${spread.toFixed(2)})`);
assert.deepEqual([...seen].sort(), ['dig', 'rest', 'shuttle', 'travel']);
const gaps = crossings.slice(1).map((t, i) => t - crossings[i]);
assert.ok(crossings.length > 5 && Math.min(...gaps) >= MOTION.shuttle.every - STEP, `a shuttle every few minutes (${gaps.map(Math.round)})`);
const still = stillFrame(SCENE, MOTION);
assert.ok(still.shuttle === null && still.lights.every((v) => v === 0), 'nothing moving: an empty sky, the lights as painted');
tally.n += 1;
if (process.argv[1]?.endsWith('splashMotion.mjs') && process.argv.includes('--say')) console.log({ spread, crossings: crossings.map(Math.round) });
