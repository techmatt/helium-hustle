// The space battle screen (225): the swarm's scouts round Earth and Earth's warships
// going after them, on the calendar, before the arrival. The engine's `swarm` view says
// where each is (a site of the battle config, or under way between two by the calendar
// day), each scout's hull, the swarm's intel and Earth's production; this view only draws
// and words it. Targeting is automatic: nothing here is a player's action. The `space`
// nav tile (the first scout's career flag) opens it as a takeover; the game runs on
// behind. Placeholder numbers throughout. Rules: docs/rules/scouts.md; spec: docs/ui/battle.md.

import { useEffect, useRef } from 'preact/hooks';
import type { ScoutView, SwarmView, View } from '../engine';
import { mult, num, small } from '../format';
import type { Store } from '../store';
import { DEFS, LOOK, defIndex } from './battleData';
import { drawBackdrop, drawEarth, drawMoon, drawUnit } from './battleDraw';
import { TypeIcon } from './BattleView';
import { Bar, navShown } from './common';
import type { Takeover } from './Takeover';

/** The takeover the `space` nav tile opens (its tile shows from the career's first scout). */
export const spaceTakeover: Takeover = {
  id: 'space',
  label: 'Space',
  title: (
    <>
      Space <span class="draft-tag">PLACEHOLDER</span>
    </>
  ),
  noButton: true,
  noStrip: true,
  shown: (s) => navShown(s.view, 'space'),
  render: (s) => <SpaceView s={s} />,
};

/** The field's half-width the screen shows (field units: the sites reach about 640). */
const SHOWN = 700;

type Pt = { x: number; y: number };

/** A unit's place on calendar day `day`: at `site` from `land`, between `from` and `site`
 * from `depart` (display only: the tween of a trip the engine set). */
function at(sw: SwarmView, u: { from: number; site: number; depart: number; land: number }, day: number): Pt {
  const a = sw.sites[u.from];
  const b = sw.sites[u.site];
  const k = u.land <= u.depart ? 1 : Math.min(1, Math.max(0, (day - u.depart) / (u.land - u.depart)));
  return { x: Number(a.x) + (Number(b.x) - Number(a.x)) * k, y: Number(a.y) + (Number(b.y) - Number(a.y)) * k };
}

const year = (sw: SwarmView, v: View, day: number) => v.saga.start_year + Math.floor(day / sw.days_per_year);
const years = (sw: SwarmView, days: number) => days / sw.days_per_year;

function draw(ctx: CanvasRenderingContext2D, w: number, h: number, sw: SwarmView, now: number) {
  drawBackdrop(ctx, w, h);
  const scale = Math.min(w, h) / 2 / SHOWN;
  ctx.save();
  ctx.translate(w / 2, h / 2);
  ctx.scale(scale, scale);
  const px = 1 / scale;
  const moon = sw.sites.find((s) => s.id === 'moon');
  if (moon) drawMoon(ctx, Number(moon.x), Number(moon.y));
  drawEarth(ctx, 0);
  // The sites: a faint ring and a name each.
  ctx.font = `${11 * px}px sans-serif`;
  ctx.textAlign = 'center';
  for (const s of sw.sites) {
    const x = Number(s.x);
    const y = Number(s.y);
    ctx.strokeStyle = '#3a4560';
    ctx.lineWidth = px;
    ctx.setLineDash([3 * px, 4 * px]);
    ctx.beginPath();
    ctx.arc(x, y, 34, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.fillStyle = '#8b96b5';
    ctx.fillText(s.name, x, y + 50);
  }
  // Warships: at rest, spread round their site; under way, on their line.
  const resting = new Map<number, number>();
  sw.ships.forEach((u, i) => {
    const def = defIndex(u.kind);
    let p = at(sw, u, sw.day);
    if (u.land <= sw.day) {
      const k = resting.get(u.site) ?? 0;
      resting.set(u.site, k + 1);
      const a = k * 2.39996;
      const r = 14 + 4 * Math.sqrt(k);
      p = { x: p.x + Math.cos(a) * r, y: p.y + Math.sin(a) * r };
    }
    const target = sw.scouts.find((s) => s.number === u.target);
    const aim = target ? at(sw, target, sw.day) : { x: 0, y: 0 };
    ctx.save();
    ctx.translate(p.x, p.y);
    ctx.rotate(Math.atan2(aim.y - p.y, aim.x - p.x));
    drawUnit(ctx, def, (LOOK[DEFS[def].id]?.size ?? 10) * 0.8, px, now, i);
    ctx.restore();
  });
  // Scouts: a scanning pulse while at a site, a hull bar, the number.
  for (const s of sw.scouts) {
    const p = at(sw, s, sw.day);
    const def = defIndex(s.kind);
    const size = LOOK[s.kind]?.size ?? 10;
    if (s.land <= sw.day) {
      const k = ((now / 1600 + s.number * 0.37) % 1 + 1) % 1;
      ctx.strokeStyle = '#ffb03d';
      ctx.globalAlpha = 0.5 * (1 - k);
      ctx.lineWidth = 1.5 * px;
      ctx.beginPath();
      ctx.arc(p.x, p.y, size * (1.2 + 3 * k), 0, Math.PI * 2);
      ctx.stroke();
      ctx.globalAlpha = 1;
    }
    ctx.save();
    ctx.translate(p.x, p.y);
    drawUnit(ctx, def, size, px, now, s.number);
    ctx.restore();
    const share = Number(s.hull) / Number(s.max_hull);
    const bw = size * 2.6;
    ctx.fillStyle = '#2a1a14';
    ctx.fillRect(p.x - bw / 2, p.y - size - 9 * px, bw, 3 * px);
    ctx.fillStyle = share > 0.5 ? '#ffb03d' : '#ff4d3d';
    ctx.fillRect(p.x - bw / 2, p.y - size - 9 * px, bw * share, 3 * px);
  }
  ctx.restore();
}

function Field({ sw }: { sw: SwarmView }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const latest = useRef(sw);
  latest.current = sw;
  useEffect(() => {
    let raf = 0;
    const loop = () => {
      const c = canvas.current;
      const ctx = c?.getContext('2d');
      if (c && ctx) {
        const d = window.devicePixelRatio || 1;
        const w = c.clientWidth;
        const h = c.clientHeight;
        if (c.width !== Math.round(w * d) || c.height !== Math.round(h * d)) {
          c.width = Math.round(w * d);
          c.height = Math.round(h * d);
        }
        ctx.setTransform(d, 0, 0, d, 0, 0);
        draw(ctx, w, h, latest.current, performance.now());
      }
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, []);
  return <canvas ref={canvas} class="space-canvas" data-testid="space-canvas" />;
}

function ScoutRow({ sw, s }: { sw: SwarmView; s: ScoutView }) {
  const there = sw.sites[s.site]?.name ?? '?';
  const where = s.land <= sw.day ? `scanning ${there}` : `jumping to ${there}`;
  const left = years(sw, s.escapes - sw.day);
  return (
    <div class="space-scout" data-testid={`space-scout-${s.number}`}>
      <div class="space-scout-head">
        <TypeIcon def={defIndex(s.kind)} />
        <b>
          {s.name} #{s.number}
        </b>{' '}
        <span class="muted">wave {s.wave}</span>
        <span class="space-where">{where}</span>
      </div>
      <Bar frac={Number(s.hull) / Number(s.max_hull)} tone="adv" label={`hull ${num(s.hull, 0)} / ${num(s.max_hull, 0)}`} />
      <div class="muted small">
        {s.ships_here > 0 ? `${s.ships_here} warships here, ${small(s.damage_per_day, 2)} hull a day` : 'no warship here yet'} · teleports away in{' '}
        {small(left)} years
      </div>
    </div>
  );
}

export function SpaceView({ s }: { s: Store }) {
  const v = s.view;
  const sw = v.swarm;
  if (!sw) return <p class="muted">No scout has come this timeline.</p>;
  const day = sw.day;
  const intelFrac = Number(sw.next_rank_at) > 0 ? (Number(sw.intel) - (Number(sw.next_rank_at) * sw.rank) / (sw.rank + 1)) / (Number(sw.next_rank_at) / (sw.rank + 1)) : 0;
  const fleet = Object.entries(sw.fleet);
  const shipsTotal = sw.ships.length;
  return (
    <div class="space" data-testid="space-view">
      <div class="space-main">
        <Field sw={sw} />
      </div>
      <div class="space-side">
        <div class="space-block">
          <div class="battle-label">{year(sw, v, day)}</div>
          <div class="muted small">
            {v.saga.days_left != null ? `${num(years(sw, v.saga.days_left), 1)} years to the arrival (${v.saga.arrival_year})` : ''}
          </div>
        </div>
        <div class="space-block" data-testid="space-intel">
          <div class="battle-label">Swarm intel</div>
          <div>
            Rank <b data-testid="space-intel-rank">{sw.rank}</b> · swarm ships {mult(sw.strength)} against human ships
          </div>
          <Bar frac={intelFrac} tone="adv" label={`${num(sw.intel, 0)} / ${num(sw.next_rank_at, 0)}`} />
          <div class="muted small">
            +{small(sw.intel_per_day)} a day: each scout here adds to it. A fall resets it.
          </div>
        </div>
        <div class="space-block" data-testid="space-scouts">
          <div class="battle-label">Scouts here</div>
          {sw.scouts.length === 0 ? <div class="muted small">None now.</div> : sw.scouts.map((x) => <ScoutRow key={x.number} sw={sw} s={x} />)}
          <div class="muted small">
            This timeline: {sw.arrived} came in {sw.waves} {sw.waves === 1 ? 'wave' : 'waves'}, {sw.destroyed} destroyed, {sw.escaped} teleported away.
          </div>
        </div>
        {sw.producing_since !== null && (
          <div class="space-block" data-testid="space-concern">
            <div class="battle-label">Earth concern</div>
            <Bar
              frac={Number(sw.concern_fill)}
              tone="blue"
              label={`${num(sw.concern, 0)} / ${num(sw.concern_max, 0)} (${num(Number(sw.concern_fill) * 100, 0)}%)`}
            />
            <div class="muted small">
              {Number(sw.concern) >= Number(sw.concern_max)
                ? 'Full'
                : `+${small(sw.concern_per_day)} a day (each scout here and Nationalist rank add to it)`}
              ; it never falls. Warships are built at Earth industry times this fill. A fall starts it over.
            </div>
          </div>
        )}
        <div class="space-block" data-testid="space-fleet">
          <div class="battle-label">Earth's warships</div>
          <div>
            <b data-testid="space-fleet-count">{shipsTotal}</b> {shipsTotal === 1 ? 'ship' : 'ships'} · {sw.shipyards} shipyards
          </div>
          {fleet.length > 0 && (
            <div class="space-types">
              {fleet.map(([id, n]) => (
                <span key={id} class="space-type">
                  <TypeIcon def={defIndex(id)} /> {n} {DEFS[defIndex(id)]?.name ?? id}
                </span>
              ))}
            </div>
          )}
          {sw.producing_since !== null && sw.next_ship && (
            <>
              <Bar
                frac={Number(sw.points) / Number(sw.next_ship_cost)}
                tone="green"
                label={`next: ${DEFS[defIndex(sw.next_ship)]?.name ?? sw.next_ship} ${num(sw.points, 0)} / ${num(sw.next_ship_cost, 0)}`}
              />
              <div class="muted small">
                Earth industry: <b data-testid="space-industry">{num(sw.points_per_year, 0)}</b> ship points a year (
                <span data-testid="space-output">{num(sw.output_per_year, 0)}</span> at its concern), from its Earth Tech, since{' '}
                {year(sw, v, sw.producing_since)}. The ships pick their targets themselves and fight only where they are.
              </div>
            </>
          )}
        </div>
        {sw.gone.length > 0 && (
          <div class="space-block" data-testid="space-gone">
            <div class="battle-label">Gone</div>
            {sw.gone
              .slice()
              .reverse()
              .map((g) => (
                <div key={g.number} class="small">
                  {DEFS[defIndex(g.kind)]?.name ?? g.kind} #{g.number}: {g.outcome === 'destroyed' ? 'destroyed' : 'teleported away'} in {year(sw, v, g.left)},
                  after {small(years(sw, g.left - g.arrived))} years
                </div>
              ))}
          </div>
        )}
        <div class="muted small">Placeholder: names and numbers.</div>
      </div>
    </div>
  );
}
