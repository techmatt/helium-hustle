// The Earth Tech view (179, reworked to Matt's rulings of 2026-12-03 in 220; spec:
// docs/ui/earth-tech.md): Earth's research points by category, each category's unlocks as a
// chain of nodes, drawn in the Cortex mock's language (CortexMock.tsx: sector colors, round
// sockets with glyphs, split "Pick one" sockets, lit lines, hover cards) so the two views
// read as one family. UI only, on placeholder data behind cheats: it reads an
// `EarthTechSource` (earthTechData.ts), so wiring in the real system swaps the source. Its
// look is copied, not imported, so deleting the Cortex mock stays its whole cleanup.

import { useEffect, useState } from 'preact/hooks';
import { num } from '../format';
import { Section } from './common';
import {
  bare,
  gaveText,
  heldBy,
  income,
  isWaiting,
  nextNode,
  nodeLabel,
  nodeToFire,
  toGoText,
  type BranchPart,
  type EarthTechData,
  type EarthTechSource,
  type Income,
  type TechCategory,
  type TechNode,
} from './earthTechData';
import { KIND_NAMES, KindGlyph, KindIcon } from './kindIcons';
import { MockBar, useMock } from './MockBar';
import { Hidden } from './TimelineView';
import { mockChanged, pickBranch, viewsMock } from './viewsMock';

/** A day rate, one decimal ("2.4/day"); two below 1 ("0.48/day"). */
const rate = (r: number) => `${r < 1 && r > 0 ? r.toFixed(2) : r.toFixed(1)}/day`;
const pct = (x: number) => `${Math.round(x * 100)}%`;

// Emblems, on a 24-unit grid, copied from the Cortex mock's glyph set (placeholders there too).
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

/** A calendar point as "year 2127, day 140". */
function when(year: number, daysPerYear: number): string {
  const y = Math.floor(year);
  return `year ${y}, day ${Math.min(daysPerYear, Math.floor((year - y) * daysPerYear) + 1)}`;
}

type Popup = { key: number; kind: string; name: string; unlocks: string; category: string };

/** How long an unlock's popup stays, in ms. */
const POPUP_MS = 6000;

export function EarthTechView({ source, daysPerYear, openPanel }: { source: EarthTechSource; daysPerYear: number; openPanel: (id: string) => void }) {
  useMock();
  const d = source.read();
  const [popup, setPopup] = useState<Popup | null>(null);
  useEffect(() => {
    if (!popup) return;
    const id = window.setTimeout(() => setPopup(null), POPUP_MS);
    return () => window.clearTimeout(id);
  }, [popup]);
  if (!d) return <Hidden view="Earth Tech" />;
  const inc = income(d);
  const fire = () => {
    const f = nodeToFire(d);
    if (!f) return;
    viewsMock.fired.add(f.n.id);
    mockChanged();
    // A blueprint or project pops up.
    if (f.n.kind === 'blueprint' || f.n.kind === 'project')
      setPopup({ key: Date.now(), kind: KIND_NAMES[f.n.kind], name: bare(f.n.name), unlocks: f.n.unlocks, category: f.c.name });
  };
  const slots = Math.max(...d.categories.map((c) => c.nodes.length));
  return (
    <div class="xv et-view" data-view="earth-tech">
      <MockBar>
        <button type="button" class="tiny" data-testid="mock-fire" disabled={!nodeToFire(d)} onClick={fire}>
          Fire an unlock
        </button>
        <label class="xv-mock-check">
          <input
            type="checkbox"
            data-testid="mock-max-ideology"
            checked={viewsMock.maxIdeology}
            onChange={(e) => {
              viewsMock.maxIdeology = (e.target as HTMLInputElement).checked;
              mockChanged();
            }}
          />{' '}
          Ideology 20/20/20
        </label>
        <span class="muted small">Earth Tech · timeline {d.timeline}</span>
      </MockBar>
      <Defs d={d} />
      <Header d={d} inc={inc} />
      {inc.checked.length === 0 && (
        <p class="et-hint" data-testid="et-hint">
          Nothing checked: Focus redirects nothing and Active spreads evenly across all {inc.open.length} open categories ({rate(inc.active / inc.open.length)}{' '}
          each). Check a category's emblem to focus it.
        </p>
      )}
      <div class="et-rows">
        {d.categories.map((c) => (
          <CategoryRow key={c.id} c={c} inc={inc} slots={slots} daysPerYear={daysPerYear} openPanel={openPanel} />
        ))}
      </div>
      <Breakdown d={d} inc={inc} />
      {popup && (
        <div class="et-popup card" role="status" data-testid="et-popup" key={popup.key}>
          <div class="et-popup-head">
            <span class="xv-kicker">
              {popup.kind} unlocked · {popup.category}
            </span>
            <button type="button" class="tiny" onClick={() => setPopup(null)} aria-label="Close">
              ×
            </button>
          </div>
          <h3>{popup.name}</h3>
          <p class="muted small">{popup.unlocks}</p>
        </div>
      )}
    </div>
  );
}

/** Each category's fill and glow, as the Cortex draws an owned node's: referenced by id from
 * every socket's SVG. */
function Defs({ d }: { d: EarthTechData }) {
  return (
    <svg class="et-defs" width="0" height="0" aria-hidden="true">
      <defs>
        {d.categories.map((c) => (
          <g key={c.id}>
            <radialGradient id={`et-glow-${c.id}`}>
              <stop offset="40%" style={{ stopColor: color(c.id), stopOpacity: 'var(--et-glow-a)' }} />
              <stop offset="100%" style={{ stopColor: color(c.id), stopOpacity: 0 }} />
            </radialGradient>
            <radialGradient id={`et-fill-${c.id}`} cx="40%" cy="35%" r="70%">
              <stop offset="0%" style={{ stopColor: `color-mix(in srgb, ${color(c.id)} var(--et-hi-mix), #ffffff)` }} />
              <stop offset="55%" style={{ stopColor: color(c.id) }} />
              <stop offset="100%" style={{ stopColor: color(c.id), stopOpacity: 'var(--et-fill-edge-a)' }} />
            </radialGradient>
          </g>
        ))}
      </defs>
    </svg>
  );
}

/** Three tiles: Passive, Focus, Active. */
function Header({ d, inc }: { d: EarthTechData; inc: Income }) {
  const none = inc.checked.length === 0;
  return (
    <div class="et-head" data-testid="et-head">
      <div class="et-tile" data-tile="passive">
        <span class="xv-kicker">Passive</span>
        <span class="et-tile-num">{rate(d.passive)}</span>
        <span class="muted small">
          spread evenly over the {inc.open.length} open categories
          {inc.focus > 0 && `, less Focus's ${pct(inc.share)}`}
        </span>
      </div>
      <div class="et-tile" data-tile="focus">
        <span class="xv-kicker">Focus</span>
        <span class="et-tile-num" data-testid="et-focus">
          {pct(inc.share)} <span class="et-tile-sub">{rate(inc.focus)}</span>
        </span>
        <span class="muted small">{none ? 'nothing checked: passive stays even' : `of passive, to the ${inc.checked.length} checked`} · 1% per positive ideology rank</span>
      </div>
      <div class="et-tile" data-tile="active">
        <span class="xv-kicker">Active</span>
        <span class="et-tile-num" data-testid="et-active">
          {rate(inc.active)}{' '}
          {d.rationalist !== 1 && (
            <span class="et-mult" title={`${rate(inc.activeRaw)} produced, times the Rationalist multiplier`}>
              ×{d.rationalist.toFixed(2).replace(/0$/, '')} Rationalist
            </span>
          )}
        </span>
        <span class="muted small">{none ? 'spread across all open categories' : `split evenly over the ${inc.checked.length} checked`}</span>
      </div>
    </div>
  );
}

function CategoryRow({ c, inc, slots, daysPerYear, openPanel }: { c: TechCategory; inc: Income; slots: number; daysPerYear: number; openPanel: (id: string) => void }) {
  const r = inc.byCategory[c.id];
  const next = nextNode(c);
  const held = heldBy(c);
  const toGo = toGoText(c, r.total, daysPerYear);
  const x = (i: number) => ((i + 0.5) * 100) / slots;
  // The lit line runs to the last reached node, then on toward the next by the points'
  // share of the way (not past a waiting branch); from the row's start before the first.
  const lastReached = c.nodes.reduce((a, n, i) => (n.reached ? i : a), -1);
  let lit = 0;
  if (!c.locked) {
    const from = lastReached >= 0 ? c.nodes[lastReached].threshold : 0;
    const x0 = lastReached >= 0 ? x(lastReached) : 0;
    const nx = c.nodes[lastReached + 1];
    const frac = nx && !held ? Math.max(0, Math.min(1, (c.points - from) / (nx.threshold - from))) : 0;
    lit = nx ? x0 + frac * (x(lastReached + 1) - x0) : x0;
  }
  const end = x(c.nodes.length - 1);
  return (
    <div class={`et-row${c.checked ? ' checked' : ''}${c.locked ? ' locked' : ''}`} data-category={c.id} style={{ '--cat': color(c.id) }}>
      <div class="et-label">
        <Emblem c={c} />
        <div class="et-label-text">
          <span class="et-name">{c.name}</span>
          <span class="et-rate" title={`${rate(r.passive)} passive + ${rate(r.focus)} focus + ${rate(r.active)} active`}>
            {c.locked ? bare(c.locked) : rate(r.total)}
          </span>
          <span class="muted small">{num(c.points)} pts</span>
        </div>
      </div>
      <div class="et-chain">
        <svg class="et-lines" viewBox="0 0 100 10" preserveAspectRatio="none" aria-hidden="true">
          <line class="et-line" x1="0" y1="5" x2={end} y2="5" />
          {lit > 0 && (
            <>
              <line class="et-line-glow" x1="0" y1="5" x2={lit} y2="5" />
              <line class="et-line-lit" x1="0" y1="5" x2={lit} y2="5" />
              <line class="et-line-pulse" x1="0" y1="5" x2={lit} y2="5" />
            </>
          )}
        </svg>
        {c.nodes.map((n, i) => (
          <Node
            key={n.id}
            c={c}
            n={n}
            left={`${x(i)}%`}
            side={i < slots / 2 ? 'l' : 'r'}
            isNext={n === next}
            isHeld={!!held && !n.reached && n === next}
            toGo={n === next ? toGo : null}
            daysPerYear={daysPerYear}
            openPanel={openPanel}
          />
        ))}
      </div>
    </div>
  );
}

/** The category's checkbox, drawn as its emblem: lit (filled and glowing) when checked. */
function Emblem({ c }: { c: TechCategory }) {
  const toggle = () => {
    if (c.locked) return;
    if (viewsMock.checked.has(c.id)) viewsMock.checked.delete(c.id);
    else viewsMock.checked.add(c.id);
    mockChanged();
  };
  return (
    <button
      type="button"
      role="checkbox"
      class={`et-emblem${c.checked ? ' lit' : ''}`}
      aria-checked={c.checked}
      aria-label={`${c.name}: ${c.locked ? bare(c.locked) : c.checked ? 'checked, gets Focus and Active' : 'unchecked'}`}
      title={c.locked ? bare(c.locked) : c.checked ? 'Checked: gets Focus and Active. Click to uncheck.' : 'Click to check: Focus and Active go to the checked categories.'}
      disabled={!!c.locked}
      data-testid={`et-emblem-${c.id}`}
      data-checked={c.checked ? '1' : '0'}
      onClick={toggle}
    >
      <svg viewBox="-32 -32 64 64" width="56" height="56" style={{ color: color(c.id) }}>
        {c.checked && <circle class="et-halo" r="31" style={{ fill: `url(#et-glow-${c.id})` }} />}
        <circle class="et-bezel" r="22" />
        <circle class="et-disc" r="19.5" style={c.checked ? { fill: `url(#et-fill-${c.id})` } : undefined} />
        {emblem(c.locked ? 'lock' : c.id, 22)}
      </svg>
    </button>
  );
}

type NodeState = 'reached' | 'waiting' | 'next' | 'held' | 'seen' | 'unknown' | 'locked';

function Node({
  c,
  n,
  left,
  side,
  isNext,
  isHeld,
  toGo,
  daysPerYear,
  openPanel,
}: {
  c: TechCategory;
  n: TechNode;
  left: string;
  side: 'l' | 'r';
  isNext: boolean;
  isHeld: boolean;
  toGo: string | null;
  daysPerYear: number;
  openPanel: (id: string) => void;
}) {
  const [part, setPart] = useState<0 | 1 | null>(null);
  const lab = nodeLabel(n);
  const waiting = isWaiting(n);
  const st: NodeState = c.locked
    ? 'locked'
    : waiting
      ? 'waiting'
      : n.reached
        ? 'reached'
        : isHeld
          ? 'held'
          : isNext
            ? 'next'
            : lab.unknown
              ? 'unknown'
              : 'seen';
  const known = !lab.unknown;
  const shownName = n.parts ? (n.picked !== null ? bare(n.parts[n.picked].name) : known ? n.parts.map((p) => bare(p.name)).join(' / ') : '??') : lab.text === '??' ? '??' : bare(lab.text);
  const clickable = (n.reached && !n.parts && n.link) || waiting;
  const onClick = (p: 0 | 1 | null) => {
    if (waiting && p !== null) pickBranch(n.id, p);
    else if (n.reached && !n.parts && n.link) openPanel(n.link.panel);
  };
  return (
    <div
      class={`et-n et-${st}${n.parts ? ' et-branch' : ''}${clickable ? ' et-click' : ''} side-${side}`}
      style={{ left }}
      data-node={n.id}
      data-state={st}
      data-pick={n.picked ?? ''}
      onMouseLeave={() => setPart(null)}
    >
      {n.parts && <span class="et-pick-one">Pick one</span>}
      <Socket c={c} n={n} st={st} known={known} hover={part} onPart={setPart} onClick={onClick} />
      <span class="et-nlabel">
        <span class="et-nname">{shownName}</span>
        <span class="et-nmeta">
          {lab.unknown && !n.parts && <KindIcon kind={n.kind} size={11} />} {num(n.threshold)}
        </span>
        {lab.seen && <span class="et-seen-in">seen in timeline {n.seenIn}</span>}
        {toGo && (
          <span class={`et-togo${isHeld ? ' held' : ''}`} data-testid="et-togo">
            {toGo}
          </span>
        )}
      </span>
      <Card c={c} n={n} st={st} known={known} part={part} daysPerYear={daysPerYear} />
    </div>
  );
}

/** A node's socket, as the Cortex draws one: bezel, disc, glyph; a branch as two slices. */
function Socket({
  c,
  n,
  st,
  known,
  hover,
  onPart,
  onClick,
}: {
  c: TechCategory;
  n: TechNode;
  st: NodeState;
  known: boolean;
  hover: 0 | 1 | null;
  onPart: (p: 0 | 1 | null) => void;
  onClick: (p: 0 | 1 | null) => void;
}) {
  const R = 17;
  const fill = `url(#et-fill-${c.id})`;
  const glow = st === 'reached' || st === 'waiting';
  const keys = (p: 0 | 1 | null) => (e: KeyboardEvent) => {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    e.preventDefault();
    e.stopPropagation();
    onClick(p);
  };
  let body;
  if (n.parts) {
    // Two quarter arcs through the side, not one half arc, whose side is ambiguous.
    const half = (p: 0 | 1) => {
      const [s, x] = p === 0 ? [0, -R] : [1, R];
      return `M 0 ${-R} A ${R} ${R} 0 0 ${s} ${x} 0 A ${R} ${R} 0 0 ${s} 0 ${R} Z`;
    };
    body = (
      <>
        <circle class="et-bezel" r={R + 3} />
        {n.parts.map((pp: BranchPart, i) => {
          const p = i as 0 | 1;
          const taken = n.picked === p;
          return (
            <g
              key={p}
              class={`et-part${taken ? ' taken' : n.picked !== null ? ' other' : ''}${hover === p ? ' hov' : ''}`}
              data-part={p}
              transform={`translate(${p === 0 ? -1.6 : 1.6} 0)`}
              role={st === 'waiting' ? 'button' : undefined}
              tabIndex={st === 'waiting' ? 0 : undefined}
              aria-label={st === 'waiting' ? `Pick ${bare(pp.name)}: ${pp.unlocks}` : undefined}
              onMouseEnter={() => onPart(p)}
              onFocus={() => onPart(p)}
              onClick={() => onClick(p)}
              onKeyDown={keys(p)}
            >
              <path class="et-slice" d={half(p)} style={taken ? { fill } : undefined} />
              {known ? (
                <KindGlyph kind={pp.kind} x={p === 0 ? -R * 0.45 : R * 0.45} y={0} size={11} />
              ) : (
                <text class="et-q" x={p === 0 ? -R * 0.45 : R * 0.45} y={4}>
                  ?
                </text>
              )}
              {/* On top: the slice's half of the socket takes the pointer, glyph included. A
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
          <KindGlyph kind={n.kind} x={0} y={0} size={16} />
        ) : (
          <text class="et-q" y={4.5}>
            ??
          </text>
        )}
      </>
    );
  }
  const plainClick = !n.parts && st === 'reached' && n.link;
  return (
    <svg
      class="et-socket"
      viewBox="-30 -30 60 60"
      width="52"
      height="52"
      style={{ color: color(c.id) }}
      role={plainClick ? 'button' : 'img'}
      // A waiting branch's parts take the focus; every other socket takes it whole (its card).
      tabIndex={n.parts && st === 'waiting' ? undefined : 0}
      aria-label={`${n.parts ? 'Pick one' : KIND_NAMES[n.kind]} at ${num(n.threshold)}: ${known ? bare(n.name) : '??'}`}
      onMouseEnter={() => !n.parts && onPart(null)}
      onClick={() => !n.parts && onClick(null)}
      onKeyDown={n.parts ? undefined : keys(null)}
    >
      {glow && <circle class="et-halo" r="29" style={{ fill: `url(#et-glow-${c.id})` }} />}
      {body}
    </svg>
  );
}

/** The hover card, in the Cortex's: kind line, name, what it unlocks, what it gave and when,
 * the state line, and the placeholder mark. */
function Card({ c, n, st, known, part, daysPerYear }: { c: TechCategory; n: TechNode; st: NodeState; known: boolean; part: 0 | 1 | null; daysPerYear: number }) {
  const pp = n.parts && part !== null ? n.parts[part] : n.parts && n.picked !== null ? n.parts[n.picked] : null;
  const kind = n.parts ? 'Pick one' : KIND_NAMES[n.kind];
  const name = !known ? `?? (${n.parts ? 'a pick of two' : `a ${KIND_NAMES[n.kind].toLowerCase()}`})` : pp ? bare(pp.name) : bare(n.name);
  const text = !known ? null : pp ? pp.unlocks : n.parts ? n.parts.map((q) => `${bare(q.name)}: ${q.unlocks}`).join(' · ') : n.unlocks;
  let line: string;
  let tone = 'muted';
  switch (st) {
    case 'locked':
      line = `${bare(c.locked ?? '')}: its points start when it opens.`;
      break;
    case 'waiting':
      line =
        part === null
          ? `Reached: pick one. The choice holds for this timeline; until you pick, ${c.name} banks points and its next node waits.`
          : `Click to pick ${bare(n.parts![part].name)}. It holds for this timeline.`;
      tone = 'ok';
      break;
    case 'reached':
      if (n.parts && part !== null && part !== n.picked) line = 'Not picked: the choice holds for this timeline.';
      else line = n.link ? `Reached: click to open ${n.link.label}.` : 'Reached: always on.';
      tone = 'own';
      break;
    case 'held':
      line = `Waits for the pick at ${num(heldBy(c)?.threshold ?? 0)}: ${c.name} banks points meanwhile (${num(c.points)} now).`;
      break;
    default:
      line = `${num(Math.max(0, n.threshold - c.points))} points to go.`;
  }
  return (
    <span class="et-card" role="tooltip">
      <span class="et-card-kind" style={{ color: `color-mix(in srgb, ${color(c.id)} var(--et-ink-mix), var(--text))` }}>
        {c.name} · {kind} · {num(n.threshold)} pts
      </span>
      <span class="et-card-name">{name}</span>
      {n.parts && known && (
        <span class="et-card-parts">
          {n.parts.map((q, i) => (
            <span key={i} class={`${i === part ? 'cur' : ''}${n.picked === i ? ' picked' : ''}`}>
              {bare(q.name)}
            </span>
          ))}
        </span>
      )}
      {text && <span class="et-card-text">{text}</span>}
      {n.gaveYear !== null && (
        <span class="et-card-gave" data-testid="et-gave">
          Gave {gaveText(n)} · {when(n.gaveYear, daysPerYear)}
        </span>
      )}
      {n.seenIn !== null && !n.reached && <span class="et-card-cost">Seen in timeline {n.seenIn}</span>}
      <span class={`et-card-why ${tone}`}>{line}</span>
      <span class="et-card-ph">Placeholder: names and numbers</span>
    </span>
  );
}

/** The income breakdown, folded like Stats' sections: each source's parts, then each
 * category's total. */
function Breakdown({ d, inc }: { d: EarthTechData; inc: Income }) {
  const row = (label: string, value: string, cls = '') => (
    <tr class={cls} key={label}>
      <td>{label}</td>
      <td class="num">{value}</td>
    </tr>
  );
  const nOpen = inc.open.length;
  const nChecked = inc.checked.length;
  return (
    <Section title="Income breakdown" open={false} testid="et-breakdown" cls="card et-breakdown">
      <p class="muted hint">Points a day, by source (placeholder numbers), then each category's total.</p>
      <div class="breakdown-grid">
        <div class="breakdown-card" data-source="passive">
          <h4>Passive</h4>
          <table class="breakdown-table">
            <tbody>
              {row('Passive in all', rate(d.passive))}
              {inc.focus > 0 && row(`Less Focus (${pct(inc.share)})`, `−${rate(inc.focus)}`)}
              {row(`Each of ${nOpen} open categories`, rate((d.passive - inc.focus) / nOpen), 'et-sum')}
              {d.categories.filter((c) => c.locked).map((c) => row(`${c.name} (locked)`, rate(0)))}
            </tbody>
          </table>
        </div>
        <div class="breakdown-card" data-source="focus">
          <h4>Focus</h4>
          <table class="breakdown-table">
            <tbody>
              {d.ranks.map((r) => row(`${r.axis} rank ${r.rank < 0 ? `−${-r.rank} (negative gives nothing)` : r.rank}`, r.rank > 0 ? `+${r.rank}%` : '0%'))}
              {row('Focus share', pct(inc.share), 'et-sum')}
              {row(`Of passive ${rate(d.passive)}`, nChecked ? rate(inc.focus) : 'nothing checked: 0')}
              {nChecked > 0 && row(`Each of ${nChecked} checked`, rate(inc.focus / nChecked), 'et-sum')}
            </tbody>
          </table>
        </div>
        <div class="breakdown-card" data-source="active">
          <h4>Active</h4>
          <table class="breakdown-table">
            <tbody>
              {d.active.map((s) => row(bare(s.source), rate(s.perDay)))}
              {row('Produced', rate(inc.activeRaw), 'et-sum')}
              {row('× Rationalist multiplier', `×${d.rationalist.toFixed(3).replace(/0+$/, '').replace(/\.$/, '')}`)}
              {row('Active', rate(inc.active), 'et-sum')}
              {row(`Each of ${inc.activeOver.length} ${nChecked ? 'checked' : 'open (nothing checked)'}`, rate(inc.active / inc.activeOver.length))}
            </tbody>
          </table>
        </div>
        <div class="breakdown-card et-bycat" data-source="categories">
          <h4>By category</h4>
          <table class="breakdown-table">
            <thead>
              <tr>
                <th />
                <th>Passive</th>
                <th>Focus</th>
                <th>Active</th>
                <th>Total</th>
              </tr>
            </thead>
            <tbody>
              {d.categories.map((c) => {
                const b = inc.byCategory[c.id];
                return (
                  <tr key={c.id} data-category={c.id}>
                    <td>
                      <span class="xv-swatch" style={{ background: color(c.id) }} /> {c.name}
                    </td>
                    <td class="num">{b.passive.toFixed(2)}</td>
                    <td class="num">{b.focus.toFixed(2)}</td>
                    <td class="num">{b.active.toFixed(2)}</td>
                    <td class="num et-sum">{b.total.toFixed(2)}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </div>
    </Section>
  );
}
