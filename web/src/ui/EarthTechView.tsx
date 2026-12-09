// The Earth Tech view (179, reworked to Matt's rulings of 2026-12-03 in 220, wired to the
// engine in 224; spec: docs/ui/earth-tech.md, rules: docs/rules/earth_tech.md): Earth's
// research by track, each track's upgrades as a chain of nodes in the rows every track
// shares (268: slots aligned across tracks, empty ones drawn, one threshold scale), drawn in the Cortex's
// language (Cortex.tsx: track colors, round sockets with glyphs, split "Pick one" sockets,
// lit lines, hover cards) so the two views read as one family; its look is copied from the
// Cortex's, not imported. Every number is the engine's (`View.earth_tech`); the funnel, a
// track's tick and a pick are engine actions. The `earth_lab` nav tile opens it as a takeover.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { EarthTechTrackView, EarthTechUpgradeView, EarthTechView as ETView, View } from '../engine';
import { capitalize, num } from '../format';
import { act, store, type Store } from '../store';
import { PanelLine, Section, navShown } from './common';
import { EffectGroups, groupText } from './effectLines';
import { Term } from './HelpCard';
import {
  calendarText,
  funnelStep,
  newlyReached,
  hiddenTrack,
  nextUpgrade,
  reachedIds,
  shownTracks,
  slotsOf,
  targetNames,
  toGoText,
  upgradeLabel,
  waitsOn,
} from './earthTechData';
import type { Takeover } from './Takeover';
import { tip } from './helpText';

/** The takeover the `earth_lab` nav tile opens (its tile shows from quest 1.6, the reveal). */
export const earthTechTakeover: Takeover = {
  id: 'earth_lab',
  label: 'Earth Tech',
  title: <>Earth Tech</>,
  noStrip: true,
  shown: (s) => navShown(s.view, 'earth_lab'),
  render: (s) => <EarthTechView s={s} />,
};

/** A day rate, one decimal ("2.4/day"); two below 1 ("0.48/day"). */
const rate = (r: number) => `${r < 0.1 && r > 0 ? r.toFixed(3) : r < 1 && r > 0 ? r.toFixed(2) : r.toFixed(1)}/day`;
const n = (x: string) => Number(x);

// Emblems, on a 24-unit grid, copied from the Cortex's glyph set (placeholders there too).
const EMBLEMS: Record<string, string> = {
  industry: '<path d="M1.5 5h15.6c0 3 2 4.6 5.4 4.6v1.6h-6.3v3l3.1 3.8v2.6H5.7V18l3.1-3.8v-3H5.8C3.4 11.2 1.5 8.5 1.5 5z"/>',
  space: '<path d="M14.6 2.3A10 10 0 1 0 21.7 16.7 8 8 0 0 1 14.6 2.3z"/><circle cx="18.6" cy="6.8" r="2.7"/>',
  society: '<circle cx="12" cy="6.6" r="4.6"/><path d="M3.2 22.5a8.8 8.8 0 0 1 17.6 0z"/>',
  fringe: '<path fill-rule="evenodd" d="M12 1.2a10.8 10.8 0 1 1 0 21.6 10.8 10.8 0 0 1 0-21.6zm2.2 3a8 8 0 1 0 0 16 8 8 0 0 0 0-16z"/>',
  lock: '<path fill-rule="evenodd" d="M7 10V7a5 5 0 0 1 10 0v3h1.5A1.5 1.5 0 0 1 20 11.5v10a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 21.5v-10A1.5 1.5 0 0 1 5.5 10zm2.6 0h4.8V7a2.4 2.4 0 0 0-4.8 0z"/>',
};

const emblem = (key: string, size: number) => (
  <g class="et-glyph" transform={`translate(${-size / 2} ${-size / 2}) scale(${(size / 24).toFixed(3)})`} dangerouslySetInnerHTML={{ __html: EMBLEMS[key] ?? '' }} />
);

const color = (id: string) => `var(--et-${id})`;

type Popup = { key: number; name: string; text: string; track: string };

/** How long an upgrade's popup stays, in ms. */
const POPUP_MS = 6000;

/** The calendar the view dates things on. */
type Cal = { start: number; perYear: number };

function EarthTechView({ s }: { s: Store }) {
  const v = s.view;
  const et = v.earth_tech;
  const [popup, setPopup] = useState<Popup | null>(null);
  // Upgrades reached at the last render: one reached since pops up (a new view starts afresh).
  const reached = useRef<Set<string> | null>(null);
  useEffect(() => {
    if (!et) {
      reached.current = null;
      return;
    }
    const fresh = newlyReached(reached.current, et);
    reached.current = reachedIds(et);
    const last = fresh[fresh.length - 1];
    // A plain row's popup says what it does: its effect lines in words, then its prose (289
    // cut the prose to what the lines can't say; 292).
    const says = (u: EarthTechUpgradeView) => [u.effects.map(groupText).join('; '), u.description].filter(Boolean).join('. ');
    if (last) setPopup({ key: Date.now(), name: last.u.name, text: last.u.parts.length ? 'Pick one: ' + last.u.parts.map((p) => p.name).join(' or ') : says(last.u), track: last.t.name });
  }, [et]);
  useEffect(() => {
    if (!popup) return;
    const id = window.setTimeout(() => setPopup(null), POPUP_MS);
    return () => window.clearTimeout(id);
  }, [popup]);
  if (!et) {
    return (
      <div class="xv et-view" data-view="earth-tech">
        <p class="muted">
          <PanelLine id={v.saga.victory ? 'earth_tech.after_victory' : 'earth_tech.inactive'} />
        </p>
      </div>
    );
  }
  const cal: Cal = { start: v.saga.start_year, perYear: v.saga.days_per_year };
  // Cheats on (Matt, 289): everything a player sees as "??" shows, marked, and a hidden track
  // too; display only, from the view (no action, nothing recorded as seen).
  const reveal = s.cheatsEnabled;
  const tracks = shownTracks(et, reveal);
  const open = et.tracks.filter((t) => !t.locked);
  const anyTicked = open.some((t) => t.ticked);
  const goesTo = targetNames(et).join(', ');
  // The rows every track shares (268): each track's slots line up with the others'.
  const slots = Math.max(1, et.thresholds.length);
  return (
    <div class="xv et-view" data-view="earth-tech">
      <Defs tracks={tracks} />
      <Header v={v} et={et} />
      {!anyTicked ? (
        <p class="et-hint" data-testid="et-hint">
          <PanelLine id="earth_tech.unticked" vars={{ tracks: goesTo }} />
        </p>
      ) : (
        <p class="et-hint" data-testid="et-targets">
          <PanelLine id="earth_tech.ticked" vars={{ tracks: goesTo }} />
        </p>
      )}
      {reveal && (
        <p class="et-hint et-cheat-note" data-testid="et-cheat-note">
          Cheats: what a player doesn't see yet shows dimmed and marked; display only.
        </p>
      )}
      <div class="et-rows">
        <Scale et={et} />
        {tracks.map((t) => (
          <TrackRow key={t.id} t={t} slots={slots} cal={cal} reveal={reveal} />
        ))}
      </div>
      <Breakdown et={et} tracks={tracks} />
      {popup && (
        <div class="et-popup card" role="status" data-testid="et-popup" key={popup.key}>
          <div class="et-popup-head">
            <span class="xv-kicker">Upgrade reached · {popup.track}</span>
            <button type="button" class="tiny" onClick={() => setPopup(null)} aria-label="Close">
              ×
            </button>
          </div>
          <h3>{popup.name}</h3>
          <p class="muted small">{popup.text}</p>
        </div>
      )}
    </div>
  );
}

/** Each track's fill and glow, as the Cortex draws an owned node's: referenced by id from
 * every socket's SVG. */
function Defs({ tracks }: { tracks: EarthTechTrackView[] }) {
  return (
    <svg class="et-defs" width="0" height="0" aria-hidden="true">
      <defs>
        {tracks.map((t) => (
          <g key={t.id}>
            <radialGradient id={`et-glow-${t.id}`}>
              <stop offset="40%" style={{ stopColor: color(t.id), stopOpacity: 'var(--et-glow-a)' }} />
              <stop offset="100%" style={{ stopColor: color(t.id), stopOpacity: 0 }} />
            </radialGradient>
            <radialGradient id={`et-fill-${t.id}`} cx="40%" cy="35%" r="70%">
              <stop offset="0%" style={{ stopColor: `color-mix(in srgb, ${color(t.id)} var(--et-hi-mix), #ffffff)` }} />
              <stop offset="55%" style={{ stopColor: color(t.id) }} />
              <stop offset="100%" style={{ stopColor: color(t.id), stopOpacity: 'var(--et-fill-edge-a)' }} />
            </radialGradient>
          </g>
        ))}
      </defs>
    </svg>
  );
}

/** A percent of a 0-1 share ("3%", "2.5%"). */
const pct = (x: number) => `${+(x * 100).toFixed(2)}%`;

/** The Rationalist multiplier on Active (the funnel's and Proving Grounds'), as a chip. */
function ActiveMult({ et }: { et: ETView }) {
  const m = n(et.active_mult);
  return (
    <span
      class="et-mult"
      data-testid="et-active-mult"
      {...tip(`Active (funnel and Proving Grounds) reaches Earth times ${m.toFixed(3).replace(/\.?0+$/, '')}: +${pct(n(et.active_per_rank))} per positive Rationalist rank, and a Cortex Theorem's part per positive rank on any faction. Passive and Focus are not multiplied.`)}
    >
      ×{m.toFixed(3).replace(/\.?0+$/, '')} Rationalist
    </span>
  );
}

/** Four tiles: Passive, Focus, the Funnel (its setting), Proving Grounds. */
/** Why Focus goes nowhere: nothing ticked, or only tracks that take no Focus (Fringe, 248). */
function noFocus(et: ETView): string {
  return et.tracks.some((t) => t.ticked) ? 'no checked track takes Focus' : 'nothing checked';
}

function Header({ v, et }: { v: View; et: ETView }) {
  const setFunnel = (percent: number) => act({ type: 'set_earth_tech_funnel', percent });
  const pg = v.buildings.find((b) => b.id === 'proving_grounds');
  const share = n(et.focus_share);
  const none = et.checked.length === 0;
  return (
    <div class="et-head" data-testid="et-head">
      <div class="et-tile" data-tile="passive">
        <span class="xv-kicker">Passive</span>
        <span class="et-tile-num" data-testid="et-passive">
          {rate(n(et.passive))}
        </span>
        <span class="muted small">
          {rate(n(et.passive_per_day))} on each of the {et.passive_tracks} open tracks that grow on their own (not counted as sent)
          {n(et.focus) > 0 && `, less Focus's ${pct(share)}`}
        </span>
      </div>
      <div class="et-tile" data-tile="focus">
        <span class="xv-kicker">
          <Term id="focus" />
        </span>
        <span class="et-tile-num" data-testid="et-focus">
          {pct(share)} <span class="et-tile-sub" data-testid="et-focus-rate">{rate(n(et.focus))}</span>
        </span>
        <span class="muted small">
          {none ? `${noFocus(et)}: passive stays even` : `of passive, to the ${et.checked.length} checked`} · {pct(n(et.focus_base))} from your Earth Tech record, plus {pct(n(et.focus_per_rank))} per positive ideology rank
        </span>
      </div>
      <div class="et-tile" data-tile="funnel">
        <span class="xv-kicker">Funnel</span>
        <span class="et-tile-num et-funnel">
          <button
            type="button"
            class="tiny"
            data-testid="et-funnel-down"
            aria-label="Funnel less science"
            disabled={et.funnel <= 0}
            onClick={() => setFunnel(funnelStep(et, -1))}
          >
            −
          </button>
          <span data-testid="et-funnel">{et.funnel}%</span>
          <button
            type="button"
            class="tiny"
            data-testid="et-funnel-up"
            aria-label="Funnel more science"
            disabled={et.funnel >= 100}
            onClick={() => setFunnel(funnelStep(et, 1))}
          >
            +
          </button>{' '}
          <span class="et-tile-sub" data-testid="et-funnel-rate">
            {rate(n(et.from_funnel))}
          </span>{' '}
          <ActiveMult et={et} />
        </span>
        <span class="muted small">
          of your science income goes to Earth Tech instead, 1:1 (steps of {et.funnel_step}%) ·{' '}
          <span data-testid="et-made">{num(et.made)}</span> sent this timeline, Proving Grounds' included
        </span>
      </div>
      <div class="et-tile" data-tile="proving-grounds">
        <span class="xv-kicker">Proving Grounds</span>
        <span class="et-tile-num" data-testid="et-pg">
          {rate(n(et.from_proving_grounds))}
        </span>
        <span class="muted small">{pg && pg.owned > 0 ? `from ${pg.owned} Proving Grounds` : 'none built'}</span>
      </div>
    </div>
  );
}

function TrackRow({ t, slots, cal, reveal }: { t: EarthTechTrackView; slots: number; cal: Cal; reveal: boolean }) {
  const next = nextUpgrade(t);
  const toGo = toGoText(t, cal.perYear);
  const pts = n(t.points);
  // A slot's center: its row's (268), the same in every track.
  const x = (row: number) => ((row - 0.5) * 100) / slots;
  // The lit line runs to the last reached node, then on toward the next by the points'
  // share of the way (not toward one that waits on its quest); from the row's start
  // before the first. Empty slots on the way are passed over.
  const lastReached = t.upgrades.reduce((a, u, i) => (u.reached ? i : a), -1);
  let lit = 0;
  if (!t.locked) {
    const last = lastReached >= 0 ? t.upgrades[lastReached] : null;
    const from = last ? n(last.threshold) : 0;
    const x0 = last ? x(last.row) : 0;
    const nx = t.upgrades[lastReached + 1];
    const frac = nx && !waitsOn(t, nx) ? Math.max(0, Math.min(1, (pts - from) / (n(nx.threshold) - from))) : 0;
    lit = nx ? x0 + frac * (x(nx.row) - x0) : x0;
  }
  // A track with no upgrades draws no chain.
  const end = t.upgrades.length ? x(t.upgrades[t.upgrades.length - 1].row) : 0;
  return (
    <div class={`et-row${t.ticked ? ' checked' : ''}${t.locked ? ' locked' : ''}${hiddenTrack(t) ? ' et-cheat' : ''}`} data-category={t.id} style={{ '--cat': color(t.id) }}>
      <div class="et-label">
        <Emblem t={t} />
        <div class="et-label-text">
          <span class="et-name" {...tip(t.description)}>
            {t.name}
          </span>
          <span class="et-rate" data-testid={`et-rate-${t.id}`} {...tip(`${rate(n(t.from_passive))} passive + ${rate(n(t.from_focus))} focus + ${rate(n(t.from_funnel))} funnel + ${rate(n(t.from_proving_grounds))} Proving Grounds${n(t.from_project) > 0 ? ` + ${rate(n(t.from_project))} project` : ''}`)}>
            {t.locked ?? rate(n(t.rate))}
          </span>
          <span class="muted small" data-testid={`et-points-${t.id}`}>
            {num(t.points)} pts
          </span>
          {hiddenTrack(t) && (
            <span class="cheat-tag" data-testid={`et-cheat-hidden-${t.id}`} {...tip("Cheats: a player doesn't see this track until it opens")}>
              cheats: hidden, not open
            </span>
          )}
          {!t.locked && (
            <span class="muted small et-lever" data-testid={`et-lever-${t.id}`} {...tip(t.lever_text)}>
              {t.lever_rows > 0 ? `${t.lever_text}: ×${n(t.lever).toFixed(2)}` : t.lever_text}
            </span>
          )}
          {!t.passive && !t.locked && (
            <span class="muted small et-no-passive" data-testid={`et-no-passive-${t.id}`}>
              no growth of its own, no Focus
            </span>
          )}
        </div>
      </div>
      <div class="et-chain" style={{ '--slots': slots }}>
        {t.upgrades.length === 0 && (
          <p class="muted small et-empty">
            <PanelLine id="earth_tech.no_upgrades" />
          </p>
        )}
        <svg class="et-lines" viewBox="0 0 100 10" preserveAspectRatio="none" aria-hidden="true" hidden={t.upgrades.length === 0}>
          <line class="et-line" x1="0" y1="5" x2={end} y2="5" />
          {lit > 0 && (
            <>
              <line class="et-line-glow" x1="0" y1="5" x2={lit} y2="5" />
              <line class="et-line-lit" x1="0" y1="5" x2={lit} y2="5" />
              <line class="et-line-pulse" x1="0" y1="5" x2={lit} y2="5" />
            </>
          )}
        </svg>
        {slotsOf(t, slots).map((u, i) =>
          u ? (
            <Node
              key={u.id}
              t={t}
              u={u}
              left={`${x(u.row)}%`}
              side={i < slots / 2 ? 'l' : 'r'}
              isNext={u === next}
              behind={u === next && waitsOn(t, u) !== null}
              toGo={u === next ? toGo : null}
              cal={cal}
              reveal={reveal}
            />
          ) : (
            <EmptySlot key={`empty-${i + 1}`} row={i + 1} left={`${x(i + 1)}%`} />
          ),
        )}
      </div>
    </div>
  );
}

/** The rows' thresholds, shown once above the tracks (268): the scale every track's slots
 * share, each row's number over its column. */
function Scale({ et }: { et: ETView }) {
  const slots = Math.max(1, et.thresholds.length);
  return (
    <div class="et-scale" data-testid="et-scale" aria-label="Each row's threshold, shared by every track">
      <span class="et-scale-label muted small">Row threshold</span>
      <div class="et-scale-marks" style={{ '--slots': slots }}>
        {et.thresholds.map((th, i) => (
          <span key={i} class="et-scale-mark" style={{ left: `${((i + 0.5) * 100) / slots}%` }} data-row={i + 1} {...tip(`Row ${i + 1}: ${num(th)} points`)}>
            {num(th)}
          </span>
        ))}
      </div>
    </div>
  );
}

/** A row the track leaves empty (268): a dim, dashed socket holding its place in the grid. */
function EmptySlot({ row, left }: { row: number; left: string }) {
  return (
    <div class="et-slot-empty" style={{ left }} data-slot={row} data-testid="et-slot-empty" role="img" aria-label={`Row ${row}: empty`} {...tip(`Row ${row}: empty`)}>
      <svg viewBox="-30 -30 60 60" width="52" height="52" aria-hidden="true">
        <circle r="19.5" />
      </svg>
    </div>
  );
}

/** The track's checkbox, drawn as its emblem: lit (filled and glowing) when ticked. */
function Emblem({ t }: { t: EarthTechTrackView }) {
  const toggle = () => {
    if (!t.locked) act({ type: 'set_earth_tech_track', track: t.id, on: !t.ticked });
  };
  const hint = t.locked ?? (t.ticked ? 'Ticked: gets the funnel’s and Proving Grounds’ Earth Tech. Click to untick.' : 'Click to tick: the funnel’s and Proving Grounds’ Earth Tech goes to the ticked tracks.');
  return (
    <button
      type="button"
      role="checkbox"
      class={`et-emblem${t.ticked ? ' lit' : ''}`}
      aria-checked={t.ticked}
      aria-label={`${t.name}: ${t.locked ?? (t.ticked ? 'ticked' : 'not ticked')}`}
      {...tip(hint)}
      disabled={!!t.locked}
      data-testid={`et-emblem-${t.id}`}
      data-checked={t.ticked ? '1' : '0'}
      onClick={toggle}
    >
      <svg viewBox="-32 -32 64 64" width="56" height="56" style={{ color: color(t.id) }}>
        {t.ticked && <circle class="et-halo" r="31" style={{ fill: `url(#et-glow-${t.id})` }} />}
        <circle class="et-bezel" r="22" />
        <circle class="et-disc" r="19.5" style={t.ticked ? { fill: `url(#et-fill-${t.id})` } : undefined} />
        {emblem(t.locked ? 'lock' : t.id, 22)}
      </svg>
    </button>
  );
}

/** `behind`: the next upgrade, held behind its quest. */
type NodeState = 'reached' | 'waiting' | 'next' | 'behind' | 'seen' | 'unknown' | 'locked';

function Node({
  t,
  u,
  left,
  side,
  isNext,
  behind,
  toGo,
  cal,
  reveal,
}: {
  t: EarthTechTrackView;
  u: EarthTechUpgradeView;
  left: string;
  side: 'l' | 'r';
  isNext: boolean;
  behind: boolean;
  toGo: string | null;
  cal: Cal;
  reveal: boolean;
}) {
  const [part, setPart] = useState<number | null>(null);
  const lab = upgradeLabel(u);
  const branch = u.parts.length > 0;
  const st: NodeState = t.locked ? 'locked' : u.waiting ? 'waiting' : u.reached ? 'reached' : behind ? 'behind' : isNext ? 'next' : lab.unknown ? 'unknown' : 'seen';
  // Cheats' reveal (289): a "??" node shows its name, parts and text, marked `et-cheat`.
  const cheat = reveal && lab.unknown;
  const known = !lab.unknown || cheat;
  const picked = u.parts.findIndex((p) => p.picked);
  const shownName = branch ? (picked >= 0 ? u.parts[picked].name : known ? u.parts.map((p) => p.name).join(' / ') : '??') : cheat ? u.name : lab.text;
  const pick = (i: number) => {
    if (u.waiting) act({ type: 'earth_tech_pick', upgrade: u.id, part: u.parts[i].id });
  };
  return (
    <div
      class={`et-n et-${st}${branch ? ' et-branch' : ''}${u.capstone ? ' et-capstone' : ''}${u.waiting ? ' et-click' : ''}${cheat ? ' et-cheat' : ''} side-${side}`}
      style={{ left }}
      data-node={u.id}
      data-state={st}
      data-pick={picked >= 0 ? u.parts[picked].id : ''}
      onMouseLeave={() => setPart(null)}
    >
      {branch && <span class="et-pick-one">Pick one</span>}
      {u.capstone && <span class="et-pick-one et-capstone-tag">Capstone</span>}
      <Socket t={t} u={u} st={st} known={known} picked={picked} hover={part} onPart={setPart} onPick={pick} />
      <span class="et-nlabel">
        <span class="et-nname" {...tip(shownName)}>
          {shownName}
        </span>
        {lab.seen && <span class="et-seen-in" {...tip(`seen in timeline ${u.seen_in}`)}>seen in timeline {u.seen_in}</span>}
        {cheat && (
          <span class="cheat-tag" {...tip('Cheats: a player sees ?? here')}>
            cheats: ??
          </span>
        )}
        {toGo && (
          <span class={`et-togo${behind ? ' behind' : ''}`} data-testid="et-togo">
            {toGo}
          </span>
        )}
      </span>
      <Card t={t} u={u} st={st} known={known} cheat={cheat} picked={picked} part={part} cal={cal} />
    </div>
  );
}

/** A node's socket, as the Cortex draws one: bezel, disc, glyph; a branch as two slices, each
 * marked with its part's initial. */
function Socket({
  t,
  u,
  st,
  known,
  picked,
  hover,
  onPart,
  onPick,
}: {
  t: EarthTechTrackView;
  u: EarthTechUpgradeView;
  st: NodeState;
  known: boolean;
  picked: number;
  hover: number | null;
  onPart: (p: number | null) => void;
  onPick: (p: number) => void;
}) {
  const R = 17;
  const fill = `url(#et-fill-${t.id})`;
  const glow = st === 'reached' || st === 'waiting';
  let body;
  if (u.parts.length > 0) {
    // Two quarter arcs through the side, not one half arc, whose side is ambiguous. Every
    // "Pick one" in content has two parts.
    const half = (p: number) => {
      const [s, x] = p === 0 ? [0, -R] : [1, R];
      return `M 0 ${-R} A ${R} ${R} 0 0 ${s} ${x} 0 A ${R} ${R} 0 0 ${s} 0 ${R} Z`;
    };
    body = (
      <>
        <circle class="et-bezel" r={R + 3} />
        {u.parts.slice(0, 2).map((pp, p) => {
          const taken = picked === p;
          return (
            <g
              key={pp.id}
              class={`et-part${taken ? ' taken' : picked >= 0 ? ' other' : ''}${hover === p ? ' hov' : ''}`}
              data-part={pp.id}
              transform={`translate(${p === 0 ? -1.6 : 1.6} 0)`}
              role={st === 'waiting' ? 'button' : undefined}
              tabIndex={st === 'waiting' ? 0 : undefined}
              aria-label={st === 'waiting' ? `Pick ${pp.name}${pp.description ? `: ${pp.description}` : ''}` : undefined}
              onMouseEnter={() => onPart(p)}
              onFocus={() => onPart(p)}
              // Keyboard focus only (292): a hovered part left behind by focus outlived it.
              onBlur={() => onPart(null)}
              onMouseDown={(e: MouseEvent) => e.preventDefault()}
              onClick={() => onPick(p)}
              onKeyDown={(e: KeyboardEvent) => {
                if (e.key !== 'Enter' && e.key !== ' ') return;
                e.preventDefault();
                e.stopPropagation();
                onPick(p);
              }}
            >
              <path class="et-slice" d={half(p)} style={taken ? { fill } : undefined} />
              <text class="et-q" x={p === 0 ? -R * 0.45 : R * 0.45} y={4.5}>
                {known ? pp.name.charAt(0) : '?'}
              </text>
              {/* On top: the slice's half of the socket takes the pointer, letter included. A
                  rect, since Chrome misses a path's fill on the row through its vertex. */}
              <rect class="et-hit" x={p === 0 ? -R : 0} y={-R} width={R} height={2 * R} fill="transparent" />
            </g>
          );
        })}
      </>
    );
  } else {
    body = (
      <>
        <circle class="et-bezel" r={R + 2.5} />
        <circle class="et-disc" r={R} style={st === 'reached' ? { fill } : undefined} />
        {known ? (
          emblem(t.id, 17)
        ) : (
          <text class="et-q" y={4.5}>
            ??
          </text>
        )}
      </>
    );
  }
  return (
    <svg
      class="et-socket"
      viewBox="-30 -30 60 60"
      width="52"
      height="52"
      style={{ color: color(t.id) }}
      role="img"
      // A waiting branch's parts take the focus; every other socket takes it whole (its card).
      tabIndex={u.waiting ? undefined : 0}
      aria-label={`${u.parts.length ? 'Pick one' : 'Upgrade'} at ${num(u.threshold)}: ${known ? u.name : '??'}`}
      onMouseEnter={() => !u.parts.length && onPart(null)}
    >
      {glow && <circle class="et-halo" r="29" style={{ fill: `url(#et-glow-${t.id})` }} />}
      {body}
    </svg>
  );
}

/** The hover card, in the Cortex's: track and threshold, name, the effect, what it needs,
 * when it was reached, the state line, and the placeholder mark. */
function Card({
  t,
  u,
  st,
  known,
  cheat,
  picked,
  part,
  cal,
}: {
  t: EarthTechTrackView;
  u: EarthTechUpgradeView;
  st: NodeState;
  known: boolean;
  cheat: boolean;
  picked: number;
  part: number | null;
  cal: Cal;
}) {
  const pp = part !== null ? u.parts[part] : picked >= 0 ? u.parts[picked] : null;
  const branch = u.parts.length > 0;
  const name = !known ? `?? (${branch ? 'a pick of two' : 'an upgrade'})` : pp ? pp.name : u.name;
  // The prose lines can't say (289: a condition, story text); the effect lines below say the rest.
  const text = !known ? null : pp ? pp.description : branch ? null : u.description;
  const when = (day: number) => calendarText(day, cal.start, cal.perYear);
  let line: string;
  let tone = 'muted';
  switch (st) {
    case 'locked':
      line = `${t.locked}: its points start when it opens.`;
      break;
    case 'waiting':
      line =
        part === null
          ? `Reached: pick one. The choice holds for this timeline; until you pick, this row gives nothing (${t.name}'s later upgrades go on).`
          : `Click to pick ${u.parts[part].name}. It holds for this timeline.`;
      tone = 'ok';
      break;
    case 'reached':
      // Not "always on" (252): every row goes with a fall.
      line =
        branch && part !== null && part !== picked
          ? 'Not picked: the choice holds for this timeline.'
          : 'Reached: on for the rest of this timeline.';
      tone = 'own';
      break;
    default: {
      // An upgrade held back by its quest waits whatever its points.
      const w = waitsOn(t, u);
      line = w
        ? `${capitalize(w)}: ${t.name} banks points meanwhile (${num(t.points)} now).`
        : `${num(Math.max(0, n(u.threshold) - n(t.points)))} points to go.`;
    }
  }
  const pickedPart = picked >= 0 ? u.parts[picked] : null;
  return (
    <span class="et-card" role="tooltip">
      <span class="et-card-kind" style={{ color: `color-mix(in srgb, ${color(t.id)} var(--et-ink-mix), var(--text))` }}>
        {t.name} · {branch ? 'Pick one' : u.capstone ? 'Capstone' : u.axiom ? `${u.axiom} Axiom` : 'Upgrade'} · Row {u.row} · {num(u.threshold)} pts
      </span>
      <span class="et-card-name">{name}</span>
      {branch && known && (
        <span class="et-card-parts">
          {u.parts.map((q, i) => (
            <span key={q.id} class={`${i === part ? 'cur' : ''}${q.picked ? ' picked' : ''}`}>
              {q.name}
            </span>
          ))}
        </span>
      )}
      {text && <span class="et-card-text">{text}</span>}
      {/* What it does, as effect lines (289): the hovered or picked part's, else each part's
          under its name, else the row's. */}
      {known && (
        <span class="et-card-lines" data-testid="et-lines">
          {pp ? (
            <EffectGroups v={store.view} groups={pp.effects} />
          ) : branch ? (
            u.parts.map((q) => (
              <span class="et-card-part" key={q.id}>
                <span class="et-card-part-name">{q.name}</span>
                {q.description && <span class="et-card-text">{q.description}</span>}
                <EffectGroups v={store.view} groups={q.effects} />
              </span>
            ))
          ) : (
            <EffectGroups v={store.view} groups={u.effects} />
          )}
        </span>
      )}
      {known && u.addon_effects.length > 0 && (
        <span class="et-card-addon" data-testid="et-addon">
          + add-on{u.addon ? `: ${u.addon}` : ''}
          <EffectGroups v={store.view} groups={u.addon_effects} />
        </span>
      )}
      {u.requires && (
        <span class="et-card-cost">
          Needs the quest {u.requires}
          {u.requires_met ? ' (done)' : ''}
        </span>
      )}
      {u.reached && (
        <span class="et-card-gave" data-testid="et-gave">
          {u.reached_day !== null && `Reached ${when(u.reached_day)}`}
          {pickedPart && pickedPart.picked_day !== null && ` · picked ${pickedPart.name} ${when(pickedPart.picked_day)}`}
        </span>
      )}
      {u.seen_in !== null && !u.reached && <span class="et-card-cost">Seen in timeline {u.seen_in}</span>}
      <span class={`et-card-why ${tone}`}>{line}</span>
      {u.placeholder && <span class="et-card-ph">Placeholder: numbers</span>}
      {cheat && <span class="et-card-ph cheat-tag">Cheats: a player sees ?? here</span>}
    </span>
  );
}

/** The income breakdown, folded like Stats' sections: the next day's Earth Tech (projected,
 * 234) by source, then each track's. */
function Breakdown({ et, tracks }: { et: ETView; tracks: EarthTechTrackView[] }) {
  const open = et.passive_tracks;
  // Every open passive track keeps the same passive, and Focus splits evenly over the
  // checked ones: the engine's per-track values, read off the first of each.
  const kept = et.tracks.find((t) => !t.locked && t.passive)?.from_passive ?? '0';
  const focusEach = et.tracks.find((t) => et.checked.includes(t.id))?.from_focus ?? '0';
  const row = (label: string, value: string, cls = '') => (
    <tr class={cls} key={label}>
      <td>{label}</td>
      <td class="num">{value}</td>
    </tr>
  );
  const goesTo = targetNames(et).join(', ') || 'no open track';
  return (
    <Section title="Income breakdown" open={false} testid="et-breakdown" cls="card et-breakdown">
      <p class="muted hint">
        <PanelLine id="earth_tech.breakdown" vars={{ made: num(et.made) }} />
      </p>
      <div class="breakdown-grid">
        <div class="breakdown-card" data-source="passive">
          <h4>Passive</h4>
          <table class="breakdown-table">
            <tbody>
              {row('Passive in all', rate(n(et.passive)))}
              {n(et.focus) > 0 && row(`Less Focus (${pct(n(et.focus_share))})`, `−${rate(n(et.focus))}`)}
              {row(`Each of ${open} open tracks that grow on their own`, rate(n(kept)), 'et-sum')}
              {tracks.filter((t) => t.locked).map((t) => row(`${t.name} (locked)`, rate(0)))}
              {tracks.filter((t) => !t.locked && !t.passive).map((t) => row(`${t.name} (no growth of its own)`, rate(0)))}
            </tbody>
          </table>
        </div>
        <div class="breakdown-card" data-source="focus">
          <h4>
            <Term id="focus" />
          </h4>
          <table class="breakdown-table">
            <tbody>
              {row(`Earth Tech record (${num(n(et.focus_record))} made in your best timeline)`, `+${pct(n(et.focus_base))}`)}
              {et.ranks.map((r) =>
                row(`${capitalize(r.axis)} rank ${r.rank < 0 ? `−${-r.rank} (negative gives nothing)` : r.rank}`, n(r.share) > 0 ? `+${pct(n(r.share))}` : '0%'),
              )}
              {row('Focus share', pct(n(et.focus_share)), 'et-sum')}
              {row(`Of passive ${rate(n(et.passive))}`, et.checked.length ? rate(n(et.focus)) : `${noFocus(et)}: 0`)}
              {et.checked.length > 0 && row(`Each of ${et.checked.length} checked`, rate(n(focusEach)), 'et-sum')}
            </tbody>
          </table>
        </div>
        <div class="breakdown-card" data-source="funnel">
          <h4>Funnel</h4>
          <table class="breakdown-table">
            <tbody>
              {row('Share of science income', `${et.funnel}%`)}
              {row('Funnel in all', rate(n(et.from_funnel)), 'et-sum')}
              {row('Goes evenly to', goesTo)}
            </tbody>
          </table>
        </div>
        <div class="breakdown-card" data-source="proving-grounds">
          <h4>Proving Grounds</h4>
          <table class="breakdown-table">
            <tbody>
              {row('Proving Grounds in all', rate(n(et.from_proving_grounds)), 'et-sum')}
              {row('Goes evenly to', goesTo)}
            </tbody>
          </table>
        </div>
        <div class="breakdown-card" data-source="active">
          <h4>Active</h4>
          <table class="breakdown-table">
            <tbody>
              {row('Funnel and Proving Grounds', rate(n(et.from_funnel) + n(et.from_proving_grounds)))}
              {row(`Active multiplier (Rationalist +${pct(n(et.active_per_rank))} a positive rank; Cortex)`, `×${+n(et.active_mult).toFixed(3)}`)}
              {row('Active in all', rate(n(et.active)), 'et-sum')}
            </tbody>
          </table>
        </div>
        <div class="breakdown-card et-bycat" data-source="tracks">
          <h4>By track</h4>
          <table class="breakdown-table">
            <thead>
              <tr>
                <th />
                <th>Passive</th>
                <th>Focus</th>
                <th>Funnel</th>
                <th>Proving Grounds</th>
                <th>Project</th>
                <th>Total</th>
              </tr>
            </thead>
            <tbody>
              {tracks.map((t) => (
                <tr key={t.id} data-category={t.id}>
                  <td>
                    <span class="xv-swatch" style={{ background: color(t.id) }} /> {t.name}
                  </td>
                  <td class="num">{n(t.from_passive).toFixed(3)}</td>
                  <td class="num">{n(t.from_focus).toFixed(3)}</td>
                  <td class="num">{n(t.from_funnel).toFixed(2)}</td>
                  <td class="num">{n(t.from_proving_grounds).toFixed(2)}</td>
                  <td class="num">{n(t.from_project).toFixed(2)}</td>
                  <td class="num et-sum">{n(t.rate).toFixed(3)}</td>
                </tr>
              ))}
              <tr class="et-sum">
                <td>All tracks</td>
                <td class="num">{tracks.reduce((a, t) => a + n(t.from_passive), 0).toFixed(3)}</td>
                <td class="num">{n(et.focus).toFixed(3)}</td>
                <td class="num" colSpan={2}>
                  {n(et.active).toFixed(2)} (Active, ×{+n(et.active_mult).toFixed(3)})
                </td>
                <td class="num">{tracks.reduce((a, t) => a + n(t.from_project), 0).toFixed(2)}</td>
                <td class="num" />
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </Section>
  );
}
