// The Earth Tech view (179, reworked to Matt's rulings of 2026-12-03 in 220, wired to the
// engine in 224; spec: docs/ui/earth-tech.md, rules: docs/rules/earth_tech.md): Earth's
// research by track, each track's upgrades as a chain of nodes in the rows every track
// shares (268: slots aligned across tracks, empty ones drawn, one threshold scale), drawn in the Cortex's
// language (Cortex.tsx: track colors, round sockets with glyphs, split "Pick one" sockets,
// lit lines, hover cards) so the two views read as one family; its look is copied from the
// Cortex's, not imported. Every number is the engine's (`View.earth_tech`); the funnel, a
// track's tick and a pick are engine actions. The `earth_lab` nav tile opens it as a takeover.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { EarthTechTrackView, EarthTechUpgradeView, EarthTechView as ETView, EffectGroup, View } from '../engine';
import { andList, calendarDateText, mult, num, numDown, sharePercent as pct, small } from '../format';
import { act, store, type Store } from '../store';
import { PanelLine, Section, navShown } from './common';
import { EffectGroups, InHoverCard } from './effectLines';
import { OpenedCards, Term } from './HelpCard';
import { placeCard } from './helpPlace';
import {
  dayTotals,
  etaDays,
  etaText,
  newlyReached,
  nextUpgrade,
  reachedIds,
  shownTracks,
  slotsOf,
  targetNames,
  toGoText,
  upgradeLabel,
} from './earthTechData';
import type { Takeover } from './Takeover';
import { tip } from './helpText';
import { recordSource } from './timelineData';
import { panelText } from '../panelText';

/** The takeover the `earth_lab` nav tile opens (its tile shows from quest 1.7, the reveal). */
export const earthTechTakeover: Takeover = {
  id: 'earth_lab',
  label: 'Earth Tech',
  title: <>Earth Tech</>,
  intro: 'earth_tech.intro',
  // 415: the day's total Earth Tech (the head's `et-total` before), its split on hover.
  chip: (s) => {
    const et = s.view.earth_tech;
    if (!et) return null;
    return (
      <span data-testid="et-total">
        Earth Tech <b>{rate(dayTotals(shownTracks(et, s.cheatsEnabled)).total)}</b>
      </span>
    );
  },
  chipTip: (s) => {
    const et = s.view.earth_tech;
    if (!et) return undefined;
    const tot = dayTotals(shownTracks(et, s.cheatsEnabled));
    return panelText('earth_tech.total', { own: rate(tot.own), directed: rate(tot.directed) });
  },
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

type Popup = { key: number; name: string; text: string; effects: EffectGroup[]; track: string };

/** How long an upgrade's popup stays, in ms. */
const POPUP_MS = 6000;

/** The calendar the view dates things on. */
type Cal = { start: number; perYear: number };

/** The node whose card shows (hovered or focused; one at a time), its part under the pointer,
 * and its element, which the card is placed beside. */
type Open = { id: string; part: number | null; el: HTMLElement };
type SetOpen = (f: (o: Open | null) => Open | null) => void;

function EarthTechView({ s }: { s: Store }) {
  const v = s.view;
  const et = v.earth_tech;
  const [popup, setPopup] = useState<Popup | null>(null);
  const [open, setOpen] = useState<Open | null>(null);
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
    // A plain row's popup says what it does: its effect lines (482: drawn as a card's, so the
    // names of what it opens hover to their cards), then its prose (292).
    if (last) {
      const pick = last.u.parts.length > 0;
      const text = pick ? 'Pick one: ' + last.u.parts.map((p) => p.name).join(' or ') : last.u.description;
      setPopup({ key: Date.now(), name: last.u.name, text, effects: pick ? [] : last.u.effects, track: last.t.name });
    }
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
  // Cheats on (Matt, 289): everything a player sees as "??" shows, unmarked, and a hidden track
  // too; display only, from the view (no action, nothing recorded as seen).
  const reveal = s.cheatsEnabled;
  const tracks = shownTracks(et, reveal);
  // The rows every track shares (268): each track's slots line up with the others'.
  const slots = Math.max(1, et.thresholds.length);
  return (
    <div class="xv et-view" data-view="earth-tech">
      <Defs tracks={tracks} />
      <Header v={v} et={et} tracks={tracks} />
      <div class="et-rows">
        <Scale et={et} />
        {tracks.map((t) => (
          <TrackRow key={t.id} t={t} slots={slots} cal={cal} reveal={reveal} open={open} setOpen={setOpen} />
        ))}
      </div>
      {open && <NodeCard tracks={tracks} open={open} cal={cal} reveal={reveal} />}
      <Breakdown tracks={tracks} />
      {popup && (
        <div class="et-popup card" role="status" data-testid="et-popup" key={popup.key}>
          <div class="et-popup-head">
            <span class="xv-kicker">Upgrade reached · {popup.track}</span>
            <button type="button" class="tiny" onClick={() => setPopup(null)} aria-label="Close">
              ×
            </button>
          </div>
          <h3>{popup.name}</h3>
          <EffectGroups v={v} groups={popup.effects} />
          {popup.text && <p class="muted small">{popup.text}</p>}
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

/** A track's rate by source, for its hover (the engine's parts). */
function rateParts(t: EarthTechTrackView): string {
  const parts: [string, string][] = [
    ["Earth's own", t.from_passive],
    ['Focus', t.from_focus],
    ['funnel', t.from_funnel],
    ['Proving Grounds', t.from_proving_grounds],
    ['project', t.from_project],
    ['Fund commands', t.from_funds],
  ];
  const some = parts.filter(([, x]) => n(x) > 0);
  return some.length ? some.map(([k, x]) => `${rate(n(x))} ${k}`).join(' + ') : panelText('earth_tech.nothing_reaches');
}

/** A Cortex Theorem's multiplier on the Earth Tech you direct (Focus's since 448, the funnel's and
 * the Proving Grounds'; 446: not a track's own project), as a chip beside Focus and the funnel;
 * none without it. */
function ActiveMult({ et, id }: { et: ETView; id: string }) {
  if (n(et.active_mult) === 1) return null;
  return (
    <span
      class="et-mult"
      data-testid={id}
      {...tip(panelText('earth_tech.directed_mult', { mult: mult(et.active_mult) }))}
    >
      Theorem {mult(et.active_mult)}
    </span>
  );
}

/** The top (368): Earth's own research and the group you direct (Focus, the funnel, Other
 * income, where it goes); the day's total is the header's chip (415). */
function Header({ v, et, tracks }: { v: View; et: ETView; tracks: EarthTechTrackView[] }) {
  const setFunnel = (percent: number) => act({ type: 'set_earth_tech_funnel', percent });
  const pg = v.buildings.find((b) => b.id === 'proving_grounds');
  const share = n(et.focus_share);
  const tot = dayTotals(tracks);
  // 444: Fringe too while Focus sends it a share.
  const own = andList(tracks.filter((t) => !t.locked && (t.passive || n(t.from_focus) > 0)).map((t) => t.name));
  const projects = tracks.filter((t) => !t.locked && n(t.from_project) > 0);
  const targets = targetNames(et);
  return (
    <div class="et-head" data-testid="et-head">
      <div class="et-group" data-group="own">
        <h3 class="xv-kicker"><PanelLine id="earth_tech.own_title" /></h3>
        <p data-testid="et-own"><PanelLine id="earth_tech.own" vars={{ amount: rate(tot.own), between: own && panelText('earth_tech.own_between', { tracks: own }) }} /></p>
        {et.own_sources.length > 1 && (
          <ul class="et-sources muted small" data-testid="et-own-sources">
            {et.own_sources.map((x) => (
              <li key={x.source} data-source={x.source}>
                {x.name}: +{rate(n(x.per_day))}
              </li>
            ))}
          </ul>
        )}
      </div>
      <div class="et-group et-directed" data-group="directed">
        <h3 class="xv-kicker"><PanelLine id="earth_tech.directed_title" /></h3>
        <div class="et-parts">
          <div class="et-part" data-part="focus">
            <span class="et-part-head">
              <Term id="focus" />{' '}
              <span class="et-part-num" data-testid="et-focus">
                {pct(share)}
              </span>{' '}
              <span class="et-part-rate" data-testid="et-focus-rate">
                {rate(n(et.focus))}
              </span>{' '}
              <ActiveMult et={et} id="et-focus-mult" />
            </span>
            <span class="small">{et.checked.length ? panelText('earth_tech.focus_share') : panelText('earth_tech.focus_none')}</span>
            <ul class="et-sources muted small" data-testid="et-focus-sources">
              <li {...tip(et.focus_record.timeline > 0 ? `${num(n(et.focus_record.value))} made: ${recordSource(et.focus_record)}` : panelText('earth_tech.focus_no_record'))}><PanelLine id="earth_tech.focus_record" vars={{ share: pct(n(et.focus_base)) }} />
              </li>
              {et.focus_projects.map((p) => (
                <li key={p.project} data-source={p.project}>
                  {p.name}: +{pct(n(p.share))}
                </li>
              ))}
            </ul>
          </div>
          <div class="et-part" data-part="funnel">
            <span class="et-part-head">
              <span>Funnel</span>{' '}
              <span class="et-part-num" data-testid="et-funnel">
                {et.funnel}%
              </span>{' '}
              <span class="et-part-rate" data-testid="et-funnel-rate">
                {rate(tot.funnel)}
              </span>{' '}
              <ActiveMult et={et} id="et-active-mult" />
            </span>
            <input
              type="range"
              class="et-funnel-slider"
              data-testid="et-funnel-slider"
              aria-label={panelText('earth_tech.funnel_label')}
              min={0}
              max={100}
              step={et.funnel_step}
              value={et.funnel}
              onInput={(e) => {
                const p = Number((e.currentTarget as HTMLInputElement).value);
                if (p !== et.funnel) setFunnel(p);
              }}
            />
            <span class="small"><PanelLine id="earth_tech.funnel" /></span>
          </div>
          <div class="et-part" data-part="other">
            <span class="et-part-head">Other income</span>
            <ul class="et-sources small" data-testid="et-other">
              <li data-source="proving-grounds">
                {pg && pg.owned > 0 ? `Proving Grounds ×${pg.owned}: +${rate(tot.provingGrounds)}` : panelText('earth_tech.no_proving_grounds')}
              </li>
              {projects.map((t) => (
                <li key={t.id} data-source={`project-${t.id}`}>
                  {t.name}'s project: +{rate(n(t.from_project))}
                </li>
              ))}
              {tracks.filter((t) => !t.locked && n(t.from_funds) > 0).map((t) => (
                <li key={`funds-${t.id}`} data-source={`funds-${t.id}`}>
                  <PanelLine id="earth_tech.from_funds" vars={{ rate: rate(n(t.from_funds)), track: t.name }} />
                </li>
              ))}
            </ul>
            <span class="muted small"><PanelLine id="earth_tech.sent" vars={{ made: <span data-testid="et-made">{num(et.made)}</span> }} />
            </span>
          </div>
        </div>
        <p class="et-where small" data-testid="et-targets">
          <PanelLine id={targets.length === 1 ? 'earth_tech.target_one' : 'earth_tech.targets'} vars={{ tracks: andList(targets) || panelText('earth_tech.no_open_track') }} />
        </p>
        {et.gains.map((g) => (
          <p class="et-where muted small" key={`${g.source}.${g.track}`} data-testid="et-gain">
            {g.track === null
              ? panelText('earth_tech.gain_all', { source: g.source, mult: mult(g.value) })
              : panelText('earth_tech.gain_track', { source: g.source, track: g.track, mult: mult(g.value) })}
          </p>
        ))}
      </div>
    </div>
  );
}

function TrackRow({ t, slots, cal, reveal, open, setOpen }: { t: EarthTechTrackView; slots: number; cal: Cal; reveal: boolean; open: Open | null; setOpen: SetOpen }) {
  const next = nextUpgrade(t);
  const toGo = toGoText(t, cal.perYear);
  const pts = n(t.points);
  // A slot's center: its row's (268), the same in every track.
  const x = (row: number) => ((row - 0.5) * 100) / slots;
  // The lit line runs to the last reached node, then on toward the next by the points'
  // share of the way (not toward one that waits on its quest); from the row's start
  // before the first. Empty slots on the way are passed over.
  const lastReached = t.upgrades.reduce((a, u, i) => (u.reached ? i : a), -1);
  // 446: never up to a threshold not reached yet ("500K" at 499,900); once one is, no less than
  // the scale writes it (166,667 reads 167K on both).
  const reachedAt = lastReached >= 0 ? num(t.upgrades[lastReached].threshold) : null;
  const ptsText = num(pts) === reachedAt ? reachedAt : numDown(pts);
  let lit = 0;
  if (!t.locked) {
    const last = lastReached >= 0 ? t.upgrades[lastReached] : null;
    const from = last ? n(last.threshold) : 0;
    const x0 = last ? x(last.row) : 0;
    const nx = t.upgrades[lastReached + 1];
    const frac = nx ? Math.max(0, Math.min(1, (pts - from) / (n(nx.threshold) - from))) : 0;
    lit = nx ? x0 + frac * (x(nx.row) - x0) : x0;
  }
  // A track with no upgrades draws no chain.
  const end = t.upgrades.length ? x(t.upgrades[t.upgrades.length - 1].row) : 0;
  return (
    <div class={`et-row${t.ticked ? ' checked' : ''}${t.locked ? ' locked' : ''}`} data-category={t.id} style={{ '--cat': color(t.id) }}>
      <div class="et-label">
        <Emblem t={t} />
        <div class="et-label-text">
          <span class="et-name" {...tip(t.description)}>
            {t.name}
          </span>
          <span class="et-rate" data-testid={`et-rate-${t.id}`} {...tip(rateParts(t))}>
            {t.locked ?? rate(n(t.rate))}
          </span>
          <span class="muted small" data-testid={`et-points-${t.id}`}>
            {ptsText} pts
          </span>
          {!t.locked && (
            <span class="muted small et-lever" data-testid={`et-lever-${t.id}`}><PanelLine id="earth_tech.each_node" vars={{ effect: t.lever_text }} />
              {t.lever_rows > 0 && ` (now ×${n(t.lever).toFixed(2)})`}
            </span>
          )}
          {!t.passive && !t.locked && (
            <span class="muted small et-no-passive" data-testid={`et-no-passive-${t.id}`}><PanelLine id="earth_tech.fringe_grows" /></span>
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
              isNext={u === next}
              toGo={u === next ? toGo : null}
              reveal={reveal}
              part={open?.id === u.id ? open.part : null}
              setOpen={setOpen}
            />
          ) : (
            <EmptySlot key={`empty-${i + 1}`} row={i + 1} left={`${x(i + 1)}%`} />
          ),
        )}
      </div>
    </div>
  );
}

/** The rows' scale, shown once above the tracks (268): the one every track's slots share.
 * 431 (Matt): each position's Tech level, 1 to the capstone's, and under it the points a
 * track needs to reach that level. */
function Scale({ et }: { et: ETView }) {
  const slots = Math.max(1, et.thresholds.length);
  const left = (i: number) => `${((i + 0.5) * 100) / slots}%`;
  return (
    <div class="et-scale" data-testid="et-scale" aria-label={panelText('earth_tech.levels')}>
      <span class="et-scale-label muted small">Tech level</span>
      <div class="et-scale-marks et-scale-levels" data-testid="et-levels" style={{ '--slots': slots }}>
        {et.thresholds.map((th, i) => (
          <span key={i} class="et-scale-mark" style={{ left: left(i) }} data-level={i + 1} {...tip(panelText('earth_tech.level', { level: i + 1, points: num(th) }))}>
            {i + 1}
          </span>
        ))}
      </div>
      <span class="et-scale-label muted small"><PanelLine id="earth_tech.points_to_reach" /></span>
      <div class="et-scale-marks" style={{ '--slots': slots }}>
        {et.thresholds.map((th, i) => (
          <span key={i} class="et-scale-mark" style={{ left: left(i) }} data-row={i + 1} {...tip(panelText('earth_tech.level', { level: i + 1, points: num(th) }))}>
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
    <div class="et-slot-empty" style={{ left }} data-slot={row} data-testid="et-slot-empty" role="img" aria-label={panelText('earth_tech.level_empty', { level: row })} {...tip(panelText('earth_tech.level_empty', { level: row }))}>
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
  const hint = t.locked ?? (t.ticked ? panelText('earth_tech.ticked') : panelText('earth_tech.unticked'));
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

/** (461) A name with a word too long for a slot below 1600 px, and what its node says there
 * instead (style.css .et-short); the hover and the card keep the whole name. */
const SHORT_NAMES: Record<string, string> = { 'Dreadnought-class': 'Dreadnought' };

/** A name as its words, each its own box (style.css .et-word): lines break only at spaces (398:
 * "Overclocki / ng" at 1280) and after a name's own hyphen (458: "Tender-…"). */
const words = (name: string) =>
  name.split(' ').flatMap((w, i) => [i > 0 ? ' ' : null, ...w.split(/(?<=-)/).map((x, k) => <span class={x.length > 12 ? 'et-word et-tight' : 'et-word'} key={`${i}.${k}`}>{x}</span>)]);

type NodeState = 'reached' | 'waiting' | 'next' | 'seen' | 'unknown' | 'locked';

const stateOf = (t: EarthTechTrackView, u: EarthTechUpgradeView, isNext: boolean): NodeState =>
  t.locked ? 'locked' : u.waiting ? 'waiting' : u.reached ? 'reached' : isNext ? 'next' : upgradeLabel(u).unknown ? 'unknown' : 'seen';

function Node({
  t,
  u,
  left,
  isNext,
  toGo,
  reveal,
  part,
  setOpen,
}: {
  t: EarthTechTrackView;
  u: EarthTechUpgradeView;
  left: string;
  isNext: boolean;
  toGo: string | null;
  reveal: boolean;
  part: number | null;
  setOpen: SetOpen;
}) {
  const el = useRef<HTMLDivElement>(null);
  // No part: only this node's card changes (a blur here can follow another node's hover).
  const setPart = (p: number | null) => setOpen((o) => (p === null ? (o?.id === u.id ? { ...o, part: null } : o) : el.current && { id: u.id, part: p, el: el.current }));
  // Entered by the pointer or the keyboard: a part already under it stays.
  const enter = () => setOpen((o) => (o?.id === u.id ? o : el.current && { id: u.id, part: null, el: el.current }));
  const leave = () => setOpen((o) => (o?.id === u.id ? null : o));
  const lab = upgradeLabel(u);
  const branch = u.parts.length > 0;
  const st = stateOf(t, u, isNext);
  // Cheats' reveal (289): a "??" node shows its name, parts and text as a player sees them once
  // known, unmarked (Matt, Dec 14).
  const known = !lab.unknown || reveal;
  const picked = u.parts.findIndex((p) => p.picked);
  const shownName = branch ? (picked >= 0 ? u.parts[picked].name : known ? u.parts.map((p) => p.name).join(' / ') : '??') : known ? u.name : lab.text;
  const pick = (i: number) => {
    if (u.waiting) act({ type: 'earth_tech_pick', upgrade: u.id, part: u.parts[i].id });
  };
  return (
    <div
      ref={el}
      class={`et-n et-${st}${branch ? ' et-branch' : ''}${u.capstone ? ' et-capstone' : ''}${u.waiting ? ' et-click' : ''}`}
      style={{ left }}
      data-node={u.id}
      data-state={st}
      data-pick={picked >= 0 ? u.parts[picked].id : ''}
      onMouseEnter={enter}
      onMouseLeave={leave}
      // Keyboard focus only, as the help cards: a click leaves the focus here, and the window
      // coming back would open the card again.
      onFocusIn={(e: FocusEvent) => (e.target as Element).matches(':focus-visible') && enter()}
      onFocusOut={(e: FocusEvent) => !el.current?.contains(e.relatedTarget as globalThis.Node | null) && leave()}
    >
      {/* Matt, Dec 15 (374, parked P1): only while the choice waits to be made. */}
      {u.waiting && <span class="et-pick-one">Pick one</span>}
      {u.capstone && <span class="et-pick-one et-capstone-tag">Capstone</span>}
      <Socket t={t} u={u} st={st} known={known} picked={picked} hover={part} onPart={setPart} onPick={pick} />
      <span class="et-nlabel">
        <span class="et-nname">
          {SHORT_NAMES[shownName] ? (
            <>
              <span class="et-long">{words(shownName)}</span>
              <span class="et-short">{words(SHORT_NAMES[shownName])}</span>
            </>
          ) : (
            words(shownName)
          )}
        </span>
        {lab.seen && <span class="et-seen-in"><PanelLine id="earth_tech.seen_in_note" vars={{ timeline: u.seen_in }} /></span>}
        {toGo && (
          <span class="et-togo" data-testid="et-togo">
            {toGo}
          </span>
        )}
      </span>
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
              role={st === 'waiting' ? 'button' : 'img'}
              tabindex={0}
              aria-label={st === 'waiting' ? `Pick ${pp.name}${pp.description ? `: ${pp.description}` : ''}` : known ? pp.name : '??'}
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
      // A branch's parts take the focus, each with its own card; every other socket takes it
      // whole. Lowercase (482): on an SVG element Preact writes `tabIndex` as it is, which no
      // browser reads, so Tab passed the nodes by.
      tabindex={u.parts.length ? undefined : 0}
      aria-label={`${u.parts.length ? 'Pick one' : 'Upgrade'} at ${num(u.threshold)}: ${known ? u.name : '??'}`}
      onMouseEnter={() => !u.parts.length && onPart(null)}
    >
      {glow && <circle class="et-halo" r="29" style={{ fill: `url(#et-glow-${t.id})` }} />}
      {body}
    </svg>
  );
}

/** The open node's card beside it (below where it fits, never over it), kept inside the window:
 * drawn once at the view's root, so the scrolling takeover can't clip it (482). */
function NodeCard({ tracks, open, cal, reveal }: { tracks: EarthTechTrackView[]; open: Open; cal: Cal; reveal: boolean }) {
  const card = useRef<HTMLDivElement>(null);
  const place = () => {
    const c = card.current;
    if (!c || !open.el.isConnected) return;
    c.style.left = '0px';
    c.style.top = '0px';
    const p = placeCard(open.el.getBoundingClientRect(), c.offsetWidth, c.offsetHeight, window.innerWidth, window.innerHeight);
    c.style.left = `${Math.round(p.left)}px`;
    c.style.top = `${Math.round(p.top)}px`;
    c.style.visibility = 'visible';
  };
  // After each draw: its size changes with its cards, and the node can move.
  useLayoutEffect(place);
  useEffect(() => {
    window.addEventListener('scroll', place, true);
    window.addEventListener('resize', place);
    return () => {
      window.removeEventListener('scroll', place, true);
      window.removeEventListener('resize', place);
    };
  }, [open.el]);
  const t = tracks.find((x) => x.upgrades.some((u) => u.id === open.id));
  const u = t?.upgrades.find((x) => x.id === open.id);
  if (!t || !u) return null;
  return (
    <div ref={card} class="et-card" role="tooltip" data-testid="et-card" data-card={u.id} style={{ visibility: 'hidden', left: '0px', top: '0px' }}>
      <InHoverCard.Provider value={true}>
        <Card
          t={t}
          u={u}
          st={stateOf(t, u, u === nextUpgrade(t))}
          known={!upgradeLabel(u).unknown || reveal}
          picked={u.parts.findIndex((p) => p.picked)}
          part={open.part}
          cal={cal}
        />
      </InHoverCard.Provider>
    </div>
  );
}

/** What a node or part does (482): its own effects as lines, then the own card of each thing
 * it opens in place of its "Opens ..." line. */
function Gives({ groups }: { groups: EffectGroup[] }) {
  const opened = groups.flatMap((g) => g.items.flatMap((i) => i.opens ?? []));
  return (
    <>
      <EffectGroups v={store.view} groups={groups.filter((g) => !g.items.some((i) => i.opens))} />
      {opened.length > 0 && <OpenedCards v={store.view} things={opened} />}
    </>
  );
}

/** The hover card, in the Cortex's: the track and, for a row still to come, the time to it and
 * the points left (Matt, Dec 15; 373: one line, less text), name, the effect, when it was
 * reached, and the state line. */
function Card({
  t,
  u,
  st,
  known,
  picked,
  part,
  cal,
}: {
  t: EarthTechTrackView;
  u: EarthTechUpgradeView;
  st: NodeState;
  known: boolean;
  picked: number;
  part: number | null;
  cal: Cal;
}) {
  const pp = part !== null ? u.parts[part] : picked >= 0 ? u.parts[picked] : null;
  const branch = u.parts.length > 0;
  const name = !known ? `?? (${branch ? panelText('earth_tech.a_pick') : 'an upgrade'})` : pp ? pp.name : u.name;
  // The prose lines can't say (289: a condition, story text); the effect lines below say the rest.
  const text = !known ? null : pp ? pp.description : branch ? null : u.description;
  const when = (day: number) => calendarDateText(day, cal.start, cal.perYear);
  let line: string | null = null;
  let tone = 'muted';
  // 431: the node's position is its Tech level.
  const level = `Tech level ${u.row}`;
  let head = `${t.name} · ${level}`;
  switch (st) {
    case 'locked':
      line = panelText('earth_tech.track_locked', { why: t.locked ?? '' });
      break;
    case 'waiting':
      line =
        part === null
          ? panelText('earth_tech.pick_one', { track: t.name })
          : panelText('earth_tech.pick_click', { name: u.parts[part].name });
      tone = 'ok';
      break;
    case 'reached':
      // Not "always on" (252): every row goes with a fall.
      line =
        branch && part !== null && part !== picked
          ? panelText('earth_tech.pick_not_taken')
          : panelText('earth_tech.reached');
      tone = 'own';
      break;
    default: {
      // The time at the track's rate now (as its row's "to go"), then the points left; a
      // positive remainder never reads "0 points to go" (small: "<0.1").
      const days = etaDays(t, u, n(t.rate));
      const time = days === null ? panelText('earth_tech.eta_not_growing') : etaText(days, cal.perYear);
      head = panelText('earth_tech.to_go', { track: t.name, level, time, points: small(Math.max(0, n(u.threshold) - n(t.points))) });
    }
  }
  const pickedPart = picked >= 0 ? u.parts[picked] : null;
  return (
    <>
      <span class="et-card-kind" style={{ color: `color-mix(in srgb, ${color(t.id)} var(--et-ink-mix), var(--text))` }}>
        {head}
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
      {/* What it does (289, 482): the hovered or picked part's effect lines and the cards of what
          it opens, else each part's lines under its name, else the row's lines and cards. */}
      {known && (
        <div class="et-card-lines" data-testid="et-lines">
          {pp ? (
            <Gives groups={pp.effects} />
          ) : branch ? (
            u.parts.map((q) => (
              <span class="et-card-part" key={q.id}>
                <span class="et-card-part-name">{q.name}</span>
                {q.description && <span class="et-card-text">{q.description}</span>}
                <EffectGroups v={store.view} groups={q.effects} />
              </span>
            ))
          ) : (
            <Gives groups={u.effects} />
          )}
        </div>
      )}
      {known && u.addon_effects.length > 0 && (
        <span class="et-card-addon" data-testid="et-addon">
          + add-on{u.addon ? `: ${u.addon}` : ''}
          <EffectGroups v={store.view} groups={u.addon_effects} />
        </span>
      )}
      {u.reached && (
        <span class="et-card-gave" data-testid="et-gave">
          {u.reached_day !== null && `Reached ${when(u.reached_day)}`}
          {pickedPart && pickedPart.picked_day !== null && ` · picked ${pickedPart.name} ${when(pickedPart.picked_day)}`}
        </span>
      )}
      {u.seen_in !== null && !u.reached && <span class="et-card-cost"><PanelLine id="earth_tech.seen_in" vars={{ timeline: u.seen_in }} /></span>}
      {line && <span class={`et-card-why ${tone}`}>{line}</span>}
    </>
  );
}

/** The breakdown by track, folded like Stats' sections (368: the rest moved to the top): each
 * track's Earth Tech a day by source, the engine's parts (projected, 234). */
function Breakdown({ tracks }: { tracks: EarthTechTrackView[] }) {
  const cols: [string, (t: EarthTechTrackView) => string][] = [
    ["Earth's own", (t) => t.from_passive],
    ['Focus', (t) => t.from_focus],
    ['Funnel', (t) => t.from_funnel],
    ['Proving Grounds', (t) => t.from_proving_grounds],
    ['Project', (t) => t.from_project],
  ];
  if (tracks.some((t) => n(t.from_funds) > 0)) cols.push(['Fund commands', (t) => t.from_funds]);
  const sum = (f: (t: EarthTechTrackView) => string) => tracks.reduce((a, t) => a + n(f(t)), 0);
  return (
    <Section title="By track" open={false} testid="et-breakdown" cls="card et-breakdown">
      <p class="muted hint">
        <PanelLine id="earth_tech.breakdown" />
      </p>
      <table class="breakdown-table et-bycat">
        <thead>
          <tr>
            <th />
            {cols.map(([h]) => (
              <th key={h}>{h}</th>
            ))}
            <th>Total</th>
          </tr>
        </thead>
        <tbody>
          {tracks.map((t) => (
            <tr key={t.id} data-category={t.id}>
              <td>
                <span class="xv-swatch" style={{ background: color(t.id) }} /> {t.name}
              </td>
              {cols.map(([h, f]) => (
                <td key={h} class="num">
                  {n(f(t)).toFixed(2)}
                </td>
              ))}
              <td class="num et-sum">{n(t.rate).toFixed(2)}</td>
            </tr>
          ))}
          <tr class="et-sum">
            <td>All tracks</td>
            {cols.map(([h, f]) => (
              <td key={h} class="num">
                {sum(f).toFixed(2)}
              </td>
            ))}
            <td class="num">{sum((t) => t.rate).toFixed(2)}</td>
          </tr>
        </tbody>
      </table>
    </Section>
  );
}
