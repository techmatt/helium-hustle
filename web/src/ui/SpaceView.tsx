// The Space screen (225; reworked in 241 and 250): the swarm's scouts round Earth and
// Earth's warships hunting them, on the calendar, and the arrival's waves fought here. One
// fixed, close framing (`spaceDraw.ts`): Earth large, the Moon to one side, every point a
// scout can reach in view. The engine's `swarm` view says where each unit is (a point, or
// under way between two by the calendar day), each scout's hull, the swarm's intel and
// the shipyard output; this view only draws and words it. Targeting is automatic: nothing
// here is a player's action.
//
// 250 (Matt's gravitas ruling, docs/ui/space.md): a column of cards left of Earth, each a
// big headline number, one plain sentence and a dropdown with the breakdown, Earth's blue
// and the Swarm's red: the shipyard output, the shipyards (ships under construction, the
// fleet), the strength matchup and the scouts here. 355 (Matt): the countdown and the alert
// level moved onto the Earth view as an overlay (`Overlay`), each opening its breakdown.
// On an arrival wave's day the battle is fought here (`ArrivalBattle`, embedded): the cards
// give way to a slim strip of battle cards and the fight takes the rest. The `space` nav
// tile (the first scout's career flag) opens it as a takeover. Rules: docs/rules/scouts.md.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import type { Part, ScoutView, SwarmView, View } from '../engine';
import { alertPercent, mult, num, small, span, yearOf } from '../format';
import { arrivalBattleDone, clickingThrough, playerPaused, waveBattleDone, type Store } from '../store';
import { Bar, PanelLine, navShown } from './common';
import { ArrivalBattle } from './ArrivalBattle';
import { summaryFor } from './BattleSummary';
import { artUrl, typeDoes, typeName } from './spaceDraw';
import { SpaceFleet } from './flock/space';
import type { Takeover } from './Takeover';
import { Term } from './HelpCard';
import { tip } from './helpText';

/** The takeover the `space` nav tile opens (its tile shows from the career's first scout). */
export const spaceTakeover: Takeover = {
  id: 'space',
  label: 'Space',
  title: (
    <>
      Space <span class="draft-tag">PLACEHOLDER</span>
    </>
  ),
  intro: 'space.intro',
  noStrip: true,
  shown: (s) => navShown(s.view, 'space'),
  render: (s) => <SpaceView s={s} />,
};

/** An arrival wave being fought now (232; 250: on this screen): the wave beaten and
 * replayed, or a timeline's last wave before its fall or win. */
export function battleNow(s: Store): boolean {
  return !s.summary && (!!s.wave || (s.fall?.phase === 'battle' && s.fall.summary.end.battles.length > 0));
}

const year = (sw: SwarmView, v: View, day: number) => yearOf(day, v.saga.start_year, sw.days_per_year);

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
    const fleet = new SpaceFleet();
    let wall = performance.now();
    const loop = () => {
      // The next frame first: a throw in this one can't stop the loop.
      raf = requestAnimationFrame(loop);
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
        // 357: paused by the player, the tween's day stands still too.
        const paused = playerPaused();
        if (paused) clock.at += now - wall;
        wall = now;
        if (w > 1 && h > 1) fleet.draw(ctx, w, h, latest.current, dayNow(clock, latest.current.day, now), now, paused);
      }
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, []);
  return <canvas ref={canvas} class="space-canvas" data-testid="space-canvas" />;
}

/** A type's picture (its picked art) with its name and what it does on hover. */
function Art({ id, size = 'small' }: { id: string; size?: 'small' | 'big' }) {
  const url = artUrl(id);
  const hover = tip(`${typeName(id)}: ${typeDoes(id)}`);
  return url ? <img class={`space-art space-art-${size}`} src={url} alt={typeName(id)} {...hover} /> : <span class="space-art" {...hover} />;
}

/** A card: a title, a big headline, one plain sentence, what else it shows, and a dropdown
 * with the breakdown. `side`: Earth's read blue, the Swarm's red. */
function Card({
  id,
  side,
  title,
  term,
  big,
  unit,
  sentence,
  children,
  more,
}: {
  id: string;
  side: 'earth' | 'swarm' | 'both';
  title: string;
  /** The term whose help card the title opens (302), if any. */
  term?: string;
  big: ComponentChildren;
  unit?: string;
  sentence: ComponentChildren;
  children?: ComponentChildren;
  more?: ComponentChildren;
}) {
  return (
    <section class={`space-card space-card-${side}`} data-testid={`space-card-${id}`}>
      <div class="space-card-title">{term ? <Term id={term}>{title}</Term> : title}</div>
      <div class="space-card-big">
        {big}
        {unit && <span class="space-card-unit"> {unit}</span>}
      </div>
      <div class="space-card-sentence">{sentence}</div>
      {children}
      {more && (
        <details class="space-card-more" data-testid={`space-more-${id}`}>
          <summary>Breakdown</summary>
          <div class="space-card-detail">{more}</div>
        </details>
      )}
    </section>
  );
}

/** A breakdown's lines: each label with its amount (`fmt`), and an optional total. */
function Parts({ parts, fmt, total }: { parts: Part[]; fmt: (x: string) => string; total?: [string, string] }) {
  return (
    <table class="space-parts">
      <tbody>
        {parts.map((p) => (
          <tr key={p.label}>
            <td>{p.label}</td>
            <td class="num">{fmt(p.amount)}</td>
          </tr>
        ))}
        {total && (
          <tr class="space-parts-total">
            <td>{total[0]}</td>
            <td class="num">{total[1]}</td>
          </tr>
        )}
      </tbody>
    </table>
  );
}

/** The countdown's breakdown (355: the panel its overlay opens). */
function CountdownMore({ sw, v }: { sw: SwarmView; v: View }) {
  const b = sw.battle;
  const last = b.fights[b.fights.length - 1];
  return (
    <>
      {b.begun && (
        <div>
          {last ? `Wave ${last.wave} of ${b.waves} ${last.outcome === 'won' ? 'beaten' : 'lost'} in ${year(sw, v, last.day)}.` : 'The swarm is here.'}
        </div>
      )}
      <div>
        The swarm arrives in {v.saga.arrival_year} in {b.waves} waves; the Resonator comes in the last. Earth falls if its fleet is wiped out, or if a wave is still undecided at the battle's time limit.
      </div>
      <div class="muted">
        This timeline: {sw.arrived} scouts came in {sw.waves} {sw.waves === 1 ? 'flight' : 'flights'}, {sw.destroyed} destroyed, {sw.escaped}{' '}
        teleported away.
      </div>
      {b.begun && (
        <div class="muted">
          <PanelLine
            id="space.between_waves"
            vars={{ repair: span(b.repair_days, sw.days_per_year), gap: span(b.gap_days, sw.days_per_year), waves: String(b.waves) }}
          />
        </div>
      )}
    </>
  );
}

/** The alert level's breakdown (355: the panel its overlay bar opens). */
function ConcernMore({ sw }: { sw: SwarmView }) {
  if (sw.concern_since === null) return <div>Earth isn't worried yet: its alert level hasn't started.</div>;
  const full = Number(sw.concern) >= Number(sw.concern_max);
  return (
    <>
      <div>
        The shipyards run at <b>{alertPercent(sw.concern_fill)}</b> of their output.
      </div>
      {/* 329: each part and the total at two places (the Telescope's 0.274 read "+0.3"
          and a scout's 10 "+10" over a total "+10"). */}
      <Parts parts={sw.concern_parts} fmt={(x) => `+${num(x, 2)}`} total={['A day', full ? 'full' : `+${num(sw.concern_per_day, 2)}`]} />
      {sw.concern_built.length > 0 && (
        <>
          <div class="muted">What built it so far:</div>
          <Parts parts={sw.concern_built} fmt={(x) => num(x, 0)} total={['Now', num(sw.concern, 0)]} />
        </>
      )}
      <div class="muted">
        {num(sw.concern, 0)} of {num(sw.concern_max, 0)}. It never falls; a fall starts it over.
      </div>
    </>
  );
}

/** The alert bar's hover (Matt, Dec 14): each source's rate a day now, then what each built
 * of the level so far. */
function alertHover(sw: SwarmView): string {
  if (sw.concern_since === null) return "Earth isn't worried yet: its alert level hasn't started.";
  const full = Number(sw.concern) >= Number(sw.concern_max);
  const day = sw.concern_parts.map((p) => `${p.label}: +${num(p.amount, 2)} a day`);
  const built = sw.concern_built.map((p) => `${p.label}: ${num(p.amount, 0)}`);
  return [
    full ? 'Full: it rises no further.' : `It rises +${num(sw.concern_per_day, 2)} a day:`,
    ...(full ? [] : day),
    '',
    `What built the ${num(sw.concern, 0)} so far:`,
    ...built,
  ].join('\n');
}

/** How far the countdown has shifted toward the swarm's red (355, Matt): none until the
 * last decade, then gradually to full red at the arrival. Display only. */
function countdownHeat(sw: SwarmView, v: View): number {
  if (sw.battle.begun) return 1;
  const left = v.saga.days_left;
  if (left == null) return 0;
  return Math.max(0, Math.min(1, 1 - left / sw.days_per_year / 10));
}

type Pop = 'countdown' | 'alert';

/** The overlay on the Earth view (355, Matt: dramatic but restrained): the countdown top
 * left over space, the alert level a glowing labeled bar top right (Matt, Dec 14), its hover
 * saying what built it; clicking either opens its breakdown as a small panel over the view
 * (Esc, a click outside or a second click closes it). */
function Overlay({ sw, v }: { sw: SwarmView; v: View }) {
  const [open, setOpen] = useState<Pop | null>(null);
  const root = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const key = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      // Esc closes only the panel: the Space takeover listens on the window, after this.
      e.stopPropagation();
      setOpen(null);
    };
    const down = (e: MouseEvent) => {
      if (root.current && !root.current.contains(e.target as Node)) setOpen(null);
    };
    document.addEventListener('keydown', key);
    document.addEventListener('mousedown', down);
    return () => {
      document.removeEventListener('keydown', key);
      document.removeEventListener('mousedown', down);
    };
  }, [open]);
  const toggle = (p: Pop) => setOpen((o) => (o === p ? null : p));
  const b = sw.battle;
  const now = year(sw, v, sw.day);
  // As before: "18 days" at the end, never "0 years".
  const clock = b.begun
    ? b.next !== null
      ? `${span(b.next - sw.day, sw.days_per_year)} to wave ${b.fights.length + 1} · ${now}`
      : `The swarm is here · ${now}`
    : v.saga.days_left != null
      ? `${span(v.saga.days_left, sw.days_per_year)} until arrival · ${v.saga.arrival_year}`
      : `${now}`;
  const heat = countdownHeat(sw, v);
  const started = sw.concern_since !== null;
  const pct = alertPercent(sw.concern_fill);
  return (
    <div class="space-overlay" ref={root}>
      <button
        type="button"
        class={`space-ov-clock${open === 'countdown' ? ' open' : ''}`}
        style={{ '--heat': `${Math.round(heat * 100)}%` }}
        data-testid="space-arrival-clock"
        aria-expanded={open === 'countdown'}
        onClick={() => toggle('countdown')}
      >
        {clock}
      </button>
      {open === 'countdown' && (
        <div class="space-ov-panel space-ov-panel-top" data-testid="space-more-countdown">
          <div class="space-card-title space-swarm-text">{b.begun ? 'The arrival' : 'Countdown'}</div>
          <div class="space-card-detail">
            <CountdownMore sw={sw} v={v} />
          </div>
        </div>
      )}
      {open === 'alert' && (
        <div class="space-ov-panel space-ov-panel-alert" data-testid="space-more-concern">
          <div class="space-card-title">
            <Term id="alert">Alert level</Term>
          </div>
          <div class="space-card-detail">
            <ConcernMore sw={sw} />
          </div>
        </div>
      )}
      <button
        type="button"
        class={`space-ov-alert${open === 'alert' ? ' open' : ''}`}
        data-testid="space-alert"
        aria-expanded={open === 'alert'}
        onClick={() => toggle('alert')}
        {...tip(alertHover(sw))}
      >
        <span class="space-ov-alert-fill" style={{ width: `${Math.max(0, Math.min(1, Number(sw.concern_fill))) * 100}%` }} />
        <span class="space-ov-alert-label">{started ? `Alert ${pct} · shipyards at ${pct} output` : "Alert not started: Earth isn't worried yet"}</span>
      </button>
    </div>
  );
}

function Production({ sw }: { sw: SwarmView }) {
  if (sw.concern_since === null) return null;
  return (
    <Card
      id="production"
      side="earth"
      title="Shipyard output"
      term="shipyard"
      big={<span data-testid="space-output">{num(sw.output_per_year, 0)}</span>}
      unit="ship points a year"
      sentence={
        <>
          Full output of <b data-testid="space-production">{num(sw.points_per_year, 0)}</b> a year, times the alert level.
        </>
      }
      more={
        <>
          <Parts parts={sw.production_parts} fmt={(x) => num(x, 0)} />
          {sw.production_mult_parts.length > 0 && <Parts parts={sw.production_mult_parts} fmt={mult} />}
          <Parts parts={[]} fmt={mult} total={['Full output a year',num(sw.points_per_year, 0)]} />
          <div class="muted" data-testid="space-production-growth">
            It grows <b>{num(sw.production_growth_per_year, 1)}</b> a year by the calendar.
          </div>
          <div class="muted">
            Times the alert level ({alertPercent(sw.concern_fill)}): {num(sw.output_per_year, 0)} a year go to the shipyards. Industry's track
            passive, Total Mobilization, the launches and a Cortex talent multiply it at once.
          </div>
        </>
      }
    />
  );
}

function Shipyards({ sw }: { sw: SwarmView }) {
  const fleet = Object.entries(sw.fleet);
  const times = Object.entries(sw.build_days)
    .sort((a, b) => a[1] - b[1])
    .map(([id, d]) => `${typeName(id)} ${num(d / sw.days_per_year, 1)}`)
    .join(', ');
  const hurt = sw.ships.filter((u) => Number(u.hull) < Number(u.max_hull)).length;
  return (
    <Card
      id="shipyards"
      side="earth"
      title="Shipyards"
      big={<span data-testid="space-building-count">{sw.building.length}</span>}
      unit={sw.building.length === 1 ? 'ship building' : 'ships building'}
      sentence={`Each type has its own build time (${times} years); a new keel is laid whenever production can fund another.`}
      more={
        <>
          <div data-testid="space-open-types">
            Earth builds: {sw.open.map(typeName).join(', ')} (Earth Tech opens more types); each new ship is drawn from them, cheap ones more
            often.
          </div>
          {sw.next_ship && (
            <div class="muted">
              Next keel: {typeName(sw.next_ship)}, laid once the unspent points (now {num(sw.points, 0)}) cover its first day's draw of{' '}
              {num(sw.next_ship_per_day, 1)}, after the ships already building take theirs.
            </div>
          )}
          {hurt > 0 && <div class="muted">{hurt} {hurt === 1 ? 'ship' : 'ships'} mending after the last wave.</div>}
          <div class="muted">The ships pick their targets themselves and fight only where they are.</div>
        </>
      }
    >
      {sw.building.length > 0 && (
        <div class="space-keels" data-testid="space-keels">
          {sw.building.map((k, i) => (
            <div key={`${k.laid}-${i}`} class="space-keel" data-testid="space-keel" {...tip(`${typeName(k.kind)}: ${typeDoes(k.kind)}`)}>
              <Art id={k.kind} />
              <span class="space-keel-name">{typeName(k.kind)}</span>
              <Bar frac={Number(k.done) / Number(k.cost)} tone="blue" />
              <span class="space-keel-eta">{k.eta_days === null ? 'waiting' : span(k.eta_days, sw.days_per_year)}</span>
            </div>
          ))}
        </div>
      )}
      <div class="space-fleet" data-testid="space-fleet">
        <div class="space-fleet-head">
          Fleet: <b data-testid="space-fleet-count">{sw.ships.length}</b> {sw.ships.length === 1 ? 'ship' : 'ships'}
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
          <div class="muted small">None launched yet.</div>
        )}
      </div>
    </Card>
  );
}

function Matchup({ sw }: { sw: SwarmView }) {
  const rankStart = Number(sw.rank_at);
  const intelFrac = Number(sw.next_rank_at) > rankStart ? (Number(sw.intel) - rankStart) / (Number(sw.next_rank_at) - rankStart) : 0;
  const n = sw.scouts.length;
  // The engine's: the Jammer's take stops at 0 (252: "-6 a day" showed with intel at 0).
  const net = Number(sw.intel_change_per_day);
  return (
    <Card
      id="matchup"
      side="both"
      title="Strength matchup"
      term="fleet"
      big={
        // 258: the fleet strength estimate (each ship's √(hull × fire) times its type's fitted
        // worth, 319; at the hull it has now, 344) against the next wave at today's intel.
        <span {...tip("An estimate: each ship's hull and fire, at the hull it has now, times its type's measured worth")}>
          <span class="space-earth-text" data-testid="space-fleet-strength">
            Our fleet {num(sw.fleet_strength, 0)}
          </span>
          {sw.next_wave > 0 && (
            <>
              <span class="space-vs"> · </span>
              <span class="space-swarm-text" data-testid="space-next-wave-strength">
                Wave {sw.next_wave} ≈ {num(sw.next_wave_strength, 0)}
              </span>
            </>
          )}
        </span>
      }
      sentence={
        <>
          Swarm intel rank <b data-testid="space-intel-rank">{sw.rank}</b>: {net >= 0 ? '+' : ''}
          {small(net, 1)} a day from {n} {n === 1 ? 'scout' : 'scouts'}
          {Number(sw.jammer_per_day) > 0 ? ' and the Swarm Jammer' : ''}.
        </>
      }
      more={
        <>
          <div class="muted">
            Strength is an estimate: each ship's √(hull × fire) times its type's measured worth (which folds in
            counters, reach and pairs), summed at its side's multiplier; a wave's is times its threat. Our ships
            count at the hull they have now (damage carries between waves); the next wave's grows with intel.
          </div>
          <div class="space-earth-text" data-testid="space-ship-tech">
            Our ships: combat strength {mult(sw.combat_strength)}, Earth's base times ship tech (Aerospace track) {mult(sw.ship_tech)}
          </div>
          <div class="space-swarm-text">
            Swarm ships: {mult(sw.arrival_strength)} at the arrival, its own strength times intel rank {sw.rank}'s {mult(sw.strength)}
          </div>
          {sw.ship_tech_parts.length > 0 ? (
            <Parts parts={sw.ship_tech_parts} fmt={mult} total={['Ship tech, on hull and fire', mult(sw.ship_tech)]} />
          ) : (
            <div class="muted">No ship tech yet: the Aerospace track's ship tech rows and the nodes it reaches raise it.</div>
          )}
          <div class="space-swarm-text">Swarm: intel</div>
          <Parts
            parts={[
              { label: `${n} ${n === 1 ? 'scout' : 'scouts'} here`, amount: sw.intel_per_day },
              ...(Number(sw.jammer_per_day) > 0 ? [{ label: 'Swarm Jammer', amount: `-${sw.jammer_per_day}` }] : []),
            ]}
            fmt={(x) => `${Number(x) >= 0 ? '+' : ''}${small(x, 1)} a day`}
          />
          <div class="muted">
            <PanelLine id="space.intel" vars={{ per_day: small(sw.intel_per_day) }} /> Each intel rank multiplies the swarm's hull and fire
            against our ships; ship tech multiplies ours.
          </div>
        </>
      }
    >
      <Bar frac={intelFrac} tone="red" label={`intel ${num(sw.intel, 0)} / ${num(sw.next_rank_at, 0)} to rank ${sw.rank + 1}`} />
    </Card>
  );
}

function ScoutRow({ sw, s }: { sw: SwarmView; s: ScoutView }) {
  const darting = s.land > sw.day;
  const status = darting ? 'darting' : s.ships_here > 0 ? `${s.ships_here} fighting` : s.hunters > 0 ? `${s.hunters} on the way` : 'unopposed';
  const hover = [
    `Flight ${s.wave}.`,
    s.ships_here > 0 ? `${s.ships_here} ${s.ships_here === 1 ? 'warship' : 'warships'} fighting it: ${small(s.damage_per_day, 2)} hull a day.` : 'No warship fighting it now.',
  ].join(' ');
  return (
    <div class="space-scout" data-testid={`space-scout-${s.number}`} {...tip(hover)}>
      <Art id={s.kind} />
      <div class="space-scout-body">
        <div class="space-scout-head">
          <b>
            {s.name} #{s.number}
          </b>
          <span class="space-where">{status}</span>
        </div>
        <Bar frac={Number(s.hull) / Number(s.max_hull)} tone="red" label={`hull ${num(s.hull, 0)} / ${num(s.max_hull, 0)}`} />
        <div class="space-scout-leaves">teleports away in {span(Math.max(0, s.escapes - sw.day), sw.days_per_year)}</div>
      </div>
    </div>
  );
}

function Scouts({ sw, v }: { sw: SwarmView; v: View }) {
  const n = sw.scouts.length;
  return (
    <Card
      id="scouts"
      side="swarm"
      title="Scouts here"
      big={n}
      sentence={n === 0 ? 'None now. Each scout here feeds the swarm intel every day.' : 'Each one feeds the swarm intel every day until destroyed or gone.'}
      more={
        sw.gone.length > 0 && (
          <div data-testid="space-gone">
            {sw.gone
              .slice()
              .reverse()
              .map((g) => (
                <div key={g.number}>
                  {typeName(g.kind)} #{g.number}: {g.outcome === 'destroyed' ? 'destroyed' : 'teleported away'} in {year(sw, v, g.left)}, after{' '}
                  {span(g.left - g.arrived, sw.days_per_year)}
                </div>
              ))}
          </div>
        )
      }
    >
      <div data-testid="space-scouts">
        {sw.scouts.map((x) => (
          <ScoutRow key={x.number} sw={sw} s={x} />
        ))}
      </div>
    </Card>
  );
}

/** The arrival wave being fought now, on this screen (250). */
function Battle({ s }: { s: Store }) {
  if (s.wave)
    return (
      <ArrivalBattle
        key={`wave-${s.wave.wave}-${s.wave.day}`}
        year={yearOf(s.wave.day, s.view.saga.start_year, s.view.saga.days_per_year)}
        fight={s.wave}
        onDone={waveBattleDone}
        auto={clickingThrough()}
        held={s.storyPages.length > 0}
        embedded
        {...summaryFor(s, s.wave)}
      />
    );
  const end = s.fall?.summary.end;
  if (!end || end.battles.length === 0) return null;
  const fight = end.battles[end.battles.length - 1];
  return (
    <ArrivalBattle
      key="fall"
      year={end.year}
      fight={fight}
      onDone={arrivalBattleDone}
      auto={clickingThrough()}
      ending
      embedded
      {...summaryFor(s, fight)}
    />
  );
}

export function SpaceView({ s }: { s: Store }) {
  if (battleNow(s)) return <Battle s={s} />;
  const v = s.view;
  const sw = v.swarm;
  if (!sw)
    return (
      <p class="muted">
        <PanelLine id="space.no_scout" />
      </p>
    );
  return (
    <div class="space" data-testid="space-view">
      <div class="space-cards">
        <Production sw={sw} />
        <Shipyards sw={sw} />
        <Matchup sw={sw} />
        <Scouts sw={sw} v={v} />
        <div class="muted small">Placeholder: names and numbers.</div>
      </div>
      <div class="space-main">
        <Field sw={sw} />
        <Overlay sw={sw} v={v} />
      </div>
    </div>
  );
}
