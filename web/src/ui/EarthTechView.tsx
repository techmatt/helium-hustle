// The Earth Tech view (179, reworked to Matt's rulings of 2026-12-03 in 220, wired to the
// engine in 224; spec: docs/ui/earth-tech.md, rules: docs/rules/earth_tech.md): Earth's
// research by track, each track's upgrades as a chain of nodes in the rows every track
// shares (268: slots aligned across tracks, empty ones drawn, one threshold scale), drawn in the Cortex's
// language (Cortex.tsx: track colors, round sockets with glyphs, split "Pick one" sockets,
// lit lines, hover cards) so the two views read as one family; its look is copied from the
// Cortex's, not imported. Every number is the engine's (`View.earth_tech`); the funnel, a
// track's tick and a pick are engine actions. The `earth_lab` nav tile opens it as a takeover.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { EarthTechTrackView, EarthTechView as ETView, EffectGroup, View } from '../engine';
import { andList, mult, num, numDown, sharePercent as pct } from '../format';
import { act, type Store } from '../store';
import { PanelLine, Section, navShown } from './common';
import { EffectGroups } from './effectLines';
import { Term } from './HelpCard';
import { dayTotals, newlyReached, nextUpgrade, reachedIds, shownTracks, slotsOf, targetNames, toGoText, n } from './earthTechData';
import type { Takeover } from './Takeover';
import { tip } from './helpText';
import { recordSource } from './timelineData';
import { panelText } from '../panelText';
import { Node, NodeCard, color, emblem, type Cal, type Open, type SetOpen } from './EarthTechNode';

/** The takeover the `earth_lab` nav tile opens (its tile shows from the reveal, Deep Space Telescope's completion). */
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

/** A day rate, one decimal ("2.4/day"); two below 1 ("0.48/day"), three below 0.1. */
const rate = (r: number) => `${r < 0.1 && r > 0 ? r.toFixed(3) : r < 1 && r > 0 ? r.toFixed(2) : r.toFixed(1)}/day`;

type Popup = { key: number; name: string; text: string; effects: EffectGroup[]; track: string };

/** How long an upgrade's popup stays, in ms. */
const POPUP_MS = 6000;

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
      const text = pick ? `${panelText('earth_tech.pick_one_of')} ` + last.u.parts.map((p) => p.name).join(' or ') : last.u.description;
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
            <span class="xv-kicker"><PanelLine id="earth_tech.upgrade_reached" vars={{ track: popup.track }} /></span>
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
    [panelText('earth_tech.from_earth'), t.from_passive],
    ['Focus', t.from_focus],
    ['funnel', t.from_funnel],
    ['Proving Grounds', t.from_proving_grounds],
    ['project', t.from_project],
    [panelText('earth_tech.fund_commands'), t.from_funds],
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
        {et.start && (
          <p class="muted small" data-testid="et-start">
            <PanelLine id="earth_tech.start" vars={{ points: num(n(et.start.points)), tracks: andList(et.start.tracks), year: String(et.start.year) }} />
          </p>
        )}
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
            <span class="et-part-head"><PanelLine id="earth_tech.other_income" /></span>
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
      <span class="et-scale-label muted small"><PanelLine id="earth_tech.tech_level" /></span>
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
      aria-label={`${t.name}: ${t.locked ?? (t.ticked ? 'ticked' : panelText('earth_tech.not_ticked'))}`}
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

/** The breakdown by track, folded like Stats' sections (368: the rest moved to the top): each
 * track's Earth Tech a day by source, the engine's parts (projected, 234). */
function Breakdown({ tracks }: { tracks: EarthTechTrackView[] }) {
  const cols: [string, (t: EarthTechTrackView) => string][] = [
    [panelText('earth_tech.from_earth'), (t) => t.from_passive],
    ['Focus', (t) => t.from_focus],
    ['Funnel', (t) => t.from_funnel],
    ['Proving Grounds', (t) => t.from_proving_grounds],
    ['Project', (t) => t.from_project],
  ];
  if (tracks.some((t) => n(t.from_funds) > 0)) cols.push([panelText('earth_tech.fund_commands'), (t) => t.from_funds]);
  const sum = (f: (t: EarthTechTrackView) => string) => tracks.reduce((a, t) => a + n(f(t)), 0);
  return (
    <Section title={panelText('earth_tech.by_track')} open={false} testid="et-breakdown" cls="card et-breakdown">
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
            <td><PanelLine id="earth_tech.all_tracks" /></td>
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
