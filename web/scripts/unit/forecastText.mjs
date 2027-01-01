// The Retirement page's forecast in words and its axes (ui/forecastText.ts, 643). A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { axisTicks, heldEnd, roughTime } from '../../src/ui/forecastText.ts';
import { tally } from './setup.mjs';

const times = [
  [1, '1 day'],
  [45, '45 days'],
  [60, '60 days'],
  [61, '2 months'],
  [200, '7 months'],
  [360, '1 year'],
  [480, '1 year, 4 months'],
  [730, '2 years'],
  [761, '2 years, 1 month'],
];
for (const [days, text] of times) assert.equal(roughTime(days, 365), text, `${days} days`);

// A pace whose average wobbles (a Dream every seventh day) never turns the text back.
const order = new Map();
let held = null;
let last = Infinity;
for (let today = 0; today < 900; today++) {
  held = heldEnd(held, '1:2', 1000 + (today % 7), today, 365);
  const shown = held.day - today;
  assert.ok(shown < last, `day ${today}: ${shown} after ${last}`);
  last = shown;
  order.set(roughTime(shown, 365), today);
}
assert.ok(order.size < 60, 'a text for each month');
// A real move shows at once, another run starts afresh, and a held day is never in the past.
const at = (day, on) => ({ run: '1:2', day, on });
assert.equal(heldEnd(at(1000, 499), '1:2', 1100, 500, 365).day, 1100);
assert.equal(heldEnd(at(1000, 499), '1:2', 1010, 500, 365).day, 1000);
assert.equal(heldEnd(at(1000, 499), '1:3', 1005, 500, 365).day, 1005);
assert.equal(heldEnd(at(1000, 501), '1:2', 1005, 500, 365).day, 1005, 'an earlier day: another game');
assert.equal(heldEnd(at(1000, 999), '1:2', 1001, 1000, 365).day, 1001);
// A held day two weeks off comes in before the text counts days, and by a few days at most once it does.
held = at(950, 0);
for (let today = 1; today < 964; today++) {
  const before = held.day;
  held = heldEnd(held, '1:2', 964, today, 365);
  if (964 - today < 61) assert.ok(Math.abs(held.day - before) <= 5 && Math.abs(held.day - 964) <= 5, `day ${today}`);
}

assert.deepEqual(axisTicks(0, 1000, 4), [0, 500, 1000]);
assert.deepEqual(axisTicks(498, 1670, 5), [500, 1000, 1500]);
assert.deepEqual(axisTicks(3, 4, 7), [3, 4]);
tally.n += times.length + 10;
