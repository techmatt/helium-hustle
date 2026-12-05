// The space battle screen (225; reworked in 241): the swarm's scouts round Earth and
// Earth's warships hunting them, on the calendar, before the arrival. One fixed, close
// framing (`spaceDraw.ts`): Earth large in the middle, the Moon to one side, every point a
// scout can reach in view. The engine's `swarm` view says where each unit is (a point, or
// under way between two by the calendar day), each scout's hull, the swarm's intel and
// Earth's production; this view only draws and words it. Targeting is automatic: nothing
// here is a player's action. The side panel shows the essentials (years to the arrival,
// Earth concern, the fleet, the scouts here); a Details checkbox adds the breakdowns. The
// `space` nav tile (the first scout's career flag) opens it as a takeover; the game runs on
// behind. Rules: docs/rules/scouts.md; spec: docs/ui/battle.md.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { ScoutView, SwarmView, View } from '../engine';
import { mult, num, small, span } from '../format';
import { storageGet, storageSet } from '../save';
import type { Store } from '../store';
import { Bar, PanelLine, navShown } from './common';
import { artUrl, drawSpace, typeDoes, typeName } from './spaceDraw';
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
  noStrip: true,
  shown: (s) => navShown(s.view, 'space'),
  render: (s) => <SpaceView s={s} />,
};

const year = (sw: SwarmView, v: View, day: number) => v.saga.start_year + Math.floor(day / sw.days_per_year);

/** The calendar day with a fraction, for the tween: the time since the view's day last
 * moved over the time a day has been taking (display only; never past the next day). */
type Clock = { day: number; at: number; per: number };
function dayNow(c: Clock, day: number, now: number): number {
  if (day !== c.day) {
    const moved = day - c.day;
    if (moved > 0 && moved < 60) c.per = Math.min(4000, Math.max(16, 0.5 * c.per + (0.5 * (now - c.at)) / moved));
    c.day = day;
    c.at = now;
  }
  return day + Math.min(1, (now - c.at) / c.per);
}

function Field({ sw }: { sw: SwarmView }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const latest = useRef(sw);
  latest.current = sw;
  useEffect(() => {
    let raf = 0;
    const clock: Clock = { day: latest.current.day, at: performance.now(), per: 1000 };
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
        const now = performance.now();
        drawSpace(ctx, w, h, latest.current, dayNow(clock, latest.current.day, now), now);
      }
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, []);
  return <canvas ref={canvas} class="space-canvas" data-testid="space-canvas" />;
}

/** A type's picture (its picked art) with its name and what it does on hover. */
function Art({ id, size = 'small' }: { id: string; size?: 'small' | 'big' }) {
  const url = artUrl(id);
  const tip = `${typeName(id)}: ${typeDoes(id)}`;
  return url ? <img class={`space-art space-art-${size}`} src={url} alt={typeName(id)} title={tip} /> : <span class="space-art" title={tip} />;
}

function ScoutRow({ sw, s }: { sw: SwarmView; s: ScoutView }) {
  const darting = s.land > sw.day;
  const status = darting ? 'darting' : s.ships_here > 0 ? `${s.ships_here} fighting` : s.hunters > 0 ? `${s.hunters} on the way` : 'unopposed';
  const tip = [
    `Wave ${s.wave}.`,
    s.ships_here > 0 ? `${s.ships_here} warships fighting it: ${small(s.damage_per_day, 2)} hull a day.` : 'No warship fighting it now.',
    `Teleports away in ${span(s.escapes - sw.day, sw.days_per_year)} unless destroyed.`,
  ].join(' ');
  return (
    <div class="space-scout" data-testid={`space-scout-${s.number}`} title={tip}>
      <Art id={s.kind} />
      <div class="space-scout-body">
        <div class="space-scout-head">
          <b>
            {s.name} #{s.number}
          </b>
          <span class="space-where">{status}</span>
        </div>
        <Bar frac={Number(s.hull) / Number(s.max_hull)} tone="adv" label={`hull ${num(s.hull, 0)} / ${num(s.max_hull, 0)}`} />
      </div>
    </div>
  );
}

/** The Details checkbox: kept per browser (off by default), as the Ideologies view's. */
const DETAILS_KEY = 'hh.spaceDetails';

function Details({ sw, v }: { sw: SwarmView; v: View }) {
  const rankStart = (Number(sw.next_rank_at) * sw.rank) / (sw.rank + 1);
  const intelFrac = Number(sw.next_rank_at) > 0 ? (Number(sw.intel) - rankStart) / (Number(sw.next_rank_at) - rankStart) : 0;
  const hurt = sw.ships.filter((u) => Number(u.hull) < Number(u.max_hull)).length;
  return (
    <>
      <div class="space-block" data-testid="space-intel">
        <div class="battle-label">Swarm intel</div>
        <div>
          Rank <b data-testid="space-intel-rank">{sw.rank}</b> · swarm ships {mult(sw.strength)} against human ships
        </div>
        <Bar frac={intelFrac} tone="adv" label={`${num(sw.intel, 0)} / ${num(sw.next_rank_at, 0)}`} />
        <div class="muted small">
          <PanelLine id="space.intel" vars={{ per_day: small(sw.intel_per_day) }} />
        </div>
      </div>
      {sw.concern_since !== null && (
        <div class="space-block">
          <div class="battle-label">Earth concern</div>
          <div class="muted small">
            {Number(sw.concern) >= Number(sw.concern_max)
              ? 'Full'
              : `+${small(sw.concern_per_day)} a day (each scout here and Nationalist rank add to it)`}
            ; it never falls. Warships are built at Earth industry times this fill. A fall starts it over.
          </div>
        </div>
      )}
      <div class="space-block" data-testid="space-production">
        <div class="battle-label">Production</div>
        {sw.concern_since !== null && sw.next_ship && (
          <>
            <Bar
              frac={Number(sw.points) / Number(sw.next_ship_cost)}
              tone="green"
              label={`next: ${typeName(sw.next_ship)} ${num(sw.points, 0)} / ${num(sw.next_ship_cost, 0)}`}
            />
            <div class="muted small">
              Earth industry: <b data-testid="space-industry">{num(sw.points_per_year, 0)}</b> ship points a year (
              <span data-testid="space-output">{num(sw.output_per_year, 0)}</span> at its concern), from its Earth Tech, since{' '}
              {year(sw, v, sw.concern_since)}; {sw.shipyards} shipyards{hurt > 0 && <>; {hurt} ships mending</>}.
            </div>
          </>
        )}
        <div class="muted small" data-testid="space-open-types">
          Earth builds: {sw.open.map(typeName).join(', ')} (Earth Tech opens more types). The ships pick their targets
          themselves and fight only where they are.
        </div>
      </div>
      <div class="space-block muted small">
        This timeline: {sw.arrived} scouts came in {sw.waves} {sw.waves === 1 ? 'wave' : 'waves'}, {sw.destroyed} destroyed,{' '}
        {sw.escaped} teleported away.
      </div>
      {sw.gone.length > 0 && (
        <div class="space-block" data-testid="space-gone">
          <div class="battle-label">Gone</div>
          {sw.gone
            .slice()
            .reverse()
            .map((g) => (
              <div key={g.number} class="small">
                {typeName(g.kind)} #{g.number}: {g.outcome === 'destroyed' ? 'destroyed' : 'teleported away'} in {year(sw, v, g.left)},
                after {span(g.left - g.arrived, sw.days_per_year)}
              </div>
            ))}
        </div>
      )}
    </>
  );
}

export function SpaceView({ s }: { s: Store }) {
  const [details, setDetails] = useState(() => storageGet(DETAILS_KEY) === '1');
  const v = s.view;
  const sw = v.swarm;
  if (!sw)
    return (
      <p class="muted">
        <PanelLine id="space.no_scout" />
      </p>
    );
  const day = sw.day;
  const fleet = Object.entries(sw.fleet);
  const shipsTotal = sw.ships.length;
  const b = sw.battle;
  const last = b.fights[b.fights.length - 1];
  const toggle = (on: boolean) => {
    setDetails(on);
    storageSet(DETAILS_KEY, on ? '1' : '0');
  };
  return (
    <div class="space" data-testid="space-view">
      <div class="space-main">
        <Field sw={sw} />
      </div>
      <div class="space-side">
        <div class="space-block" data-testid="space-arrival-clock">
          {b.begun ? (
            <div class="space-years">The swarm is here</div>
          ) : (
            v.saga.days_left != null && (
              <div class="space-years">
                <b>{num(v.saga.days_left / sw.days_per_year, 1)}</b> years to the arrival
              </div>
            )
          )}
          <div class="muted small">
            {year(sw, v, day)}; the arrival in {v.saga.arrival_year}
          </div>
        </div>
        {b.begun && (
          <div class="space-block" data-testid="space-arrival">
            <div class="battle-label">The arrival</div>
            <div>
              {last ? `Wave ${last.wave} of ${b.waves} ${last.outcome === 'won' ? 'beaten' : 'lost'} in ${year(sw, v, last.day)}` : 'The swarm is here'}
              {b.next !== null && (
                <>
                  {' '}
                  · wave {b.fights.length + 1} in <b data-testid="space-next-wave">{span(b.next - day, sw.days_per_year)}</b>
                </>
              )}
            </div>
            {details && (
              <div class="muted small">
                <PanelLine
                  id="space.between_waves"
                  vars={{ repair: span(b.repair_days, sw.days_per_year), gap: span(b.gap_days, sw.days_per_year), waves: String(b.waves) }}
                />
              </div>
            )}
          </div>
        )}
        {sw.concern_since !== null && (
          <div
            class="space-block"
            data-testid="space-concern"
            title="Earth's warships are built at Earth industry times this bar's fill. Each scout here and Nationalist rank raise it; it never falls."
          >
            <div class="battle-label">Earth concern</div>
            <Bar
              frac={Number(sw.concern_fill)}
              tone="blue"
              label={`${num(sw.concern, 0)} / ${num(sw.concern_max, 0)} (${num(Number(sw.concern_fill) * 100, 0)}%)`}
            />
          </div>
        )}
        <div class="space-block" data-testid="space-fleet">
          <div class="battle-label">
            Earth's fleet: <b data-testid="space-fleet-count">{shipsTotal}</b> {shipsTotal === 1 ? 'ship' : 'ships'}
          </div>
          {fleet.length > 0 ? (
            <div class="space-types">
              {fleet.map(([id, n]) => (
                <span key={id} class="space-type" data-testid={`space-type-${id}`}>
                  <Art id={id} size="big" />
                  <span class="space-type-count">{n}</span>
                </span>
              ))}
            </div>
          ) : (
            <div class="muted small">None yet: Earth's shipyards are at work.</div>
          )}
        </div>
        <div class="space-block" data-testid="space-scouts">
          <div class="battle-label">Scouts here</div>
          {sw.scouts.length === 0 ? <div class="muted small">None now.</div> : sw.scouts.map((x) => <ScoutRow key={x.number} sw={sw} s={x} />)}
        </div>
        <label class="space-details-toggle">
          <input type="checkbox" checked={details} onChange={(e) => toggle((e.target as HTMLInputElement).checked)} data-testid="space-details" />{' '}
          Details
        </label>
        {details && <Details sw={sw} v={v} />}
        <div class="muted small">Placeholder: names and numbers.</div>
      </div>
    </div>
  );
}
