// The Cortex's drawing against content/cortex.json (cortexLayout.ts). A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { PLACES, RIM_R, SECTOR_DEFS, SIZE, linkPoints, links } from '../../src/ui/cortexLayout.ts';
import { content } from '../content.mjs';
import { tally } from './setup.mjs';

// The Cortex's drawing places exactly content's nodes (223): a node added to or renamed in
// content/cortex.json needs its place in cortexLayout.ts.
{
  const tree = content('cortex.json');
  const nodes = tree.filter((r) => r.type === 'node').map((n) => ({ ...n, req: n.req ?? [] }));
  assert.deepEqual([...PLACES.keys()].sort(), nodes.map((n) => n.id).sort());
  // Its grammar (449, 455): a line a joined pair, no two crossing or touching but at a talent they
  // both join, and none within a few units of a talent it doesn't join. No two talents touch,
  // and all sit inside the rim.
  const lines = links(nodes).map((l) => ({ ...l, ps: linkPoints(l.from, l.to) }));
  const pairs = new Set(nodes.flatMap((n) => (n.req.length ? n.req : [null]).map((p) => [p ?? '', n.id].sort().join('|'))));
  assert.equal(lines.length, pairs.size);
  const segs = (ps) => ps.slice(1).map((p, k) => [ps[k], p]);
  /** How near point `p` comes to segment `a`-`b`. */
  const near = (p, [a, b]) => {
    const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1)));
    return Math.hypot(a[0] + t * dx - p[0], a[1] + t * dy - p[1]);
  };
  const side = (a, b, p) => Math.sign((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]));
  const cross = ([a, b], [c, d]) => side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
  const gap = (s, t) => (cross(s, t) ? 0 : Math.min(near(s[0], t), near(s[1], t), near(t[0], s), near(t[1], s)));
  for (const [i, l] of lines.entries()) {
    const name = `${l.from ?? 'core'}>${l.to}`;
    for (const m of lines.slice(i + 1)) {
      const met = [l.from, l.to].filter((x) => x === m.from || x === m.to);
      if (met.length === 0) {
        const g = Math.min(...segs(l.ps).flatMap((s) => segs(m.ps).map((t) => gap(s, t))));
        assert.ok(g > 8, `${name} and ${m.from ?? 'core'}>${m.to} come within ${g.toFixed(1)}`);
      } else {
        const hit = segs(l.ps).some((s) => segs(m.ps).some((t) => cross(s, t)));
        assert.ok(!hit, `${name} crosses ${m.from ?? 'core'}>${m.to}`);
      }
    }
    for (const n of nodes) {
      if (n.id === l.from || n.id === l.to) continue;
      const g = Math.min(...segs(l.ps).map((s) => near(PLACES.get(n.id), s))) - SIZE[n.kind];
      assert.ok(g > 8, `${name} comes within ${g.toFixed(1)} of ${n.id}`);
    }
  }
  for (const [i, n] of nodes.entries()) {
    const [x, y] = PLACES.get(n.id);
    assert.ok(Math.hypot(x, y) + SIZE[n.kind] < RIM_R - 20, `${n.id} is off the wheel`);
    for (const m of nodes.slice(i + 1)) {
      const [u, w] = PLACES.get(m.id);
      const g = Math.hypot(x - u, y - w) - SIZE[n.kind] - SIZE[m.kind];
      assert.ok(g > 12, `${n.id} and ${m.id} are ${g.toFixed(1)} apart`);
    }
  }
  // Knowledge Exchange is one node five times: its glyph is in every sector and nothing else's.
  const glyphs = SECTOR_DEFS.flatMap((sd) => sd.specs.map((sp) => [sp.s, sp.g]));
  assert.deepEqual(glyphs.filter(([s, g]) => s === 'exchange' || g === 'exchange'), SECTOR_DEFS.map(() => ['exchange', 'exchange']));
  tally.n += 2;
}
