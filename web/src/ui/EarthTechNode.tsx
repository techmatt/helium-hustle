// One Earth Tech upgrade as drawn on its track's chain (EarthTechView.tsx): its node, a split's
// parts, and the card shown while it is hovered or focused; with the tracks' emblems and colors,
// which the view draws its rows with too.

import { useEffect, useLayoutEffect, useRef } from 'preact/hooks';
import type { EarthTechTrackView, EarthTechUpgradeView, EffectGroup } from '../engine';
import { calendarDateText, num, small } from '../format';
import { act, store } from '../store';
import { Act3Mark, hexagon } from './Act3';
import { PanelLine } from './common';
import { GLYPHS } from './cortexGlyphs';
import { EffectGroups, InHoverCard } from './effectLines';
import { OpenedCards } from './HelpCard';
import { placeCard } from './helpPlace';
import { etaDays, etaText, nextUpgrade, upgradeLabel, n } from './earthTechData';
import { panelText } from '../panelText';

// Emblems, on a 24-unit grid: the Cortex's glyphs, and two of this page's own.
const EMBLEMS: Record<string, string> = {
  industry: GLYPHS['crucible.anvil'],
  space: GLYPHS['he3.moon'],
  society: GLYPHS['humanist.person'],
  fringe: '<path fill-rule="evenodd" d="M12 1.2a10.8 10.8 0 1 1 0 21.6 10.8 10.8 0 0 1 0-21.6zm2.2 3a8 8 0 1 0 0 16 8 8 0 0 0 0-16z"/>',
  lock: '<path fill-rule="evenodd" d="M7 10V7a5 5 0 0 1 10 0v3h1.5A1.5 1.5 0 0 1 20 11.5v10a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 21.5v-10A1.5 1.5 0 0 1 5.5 10zm2.6 0h4.8V7a2.4 2.4 0 0 0-4.8 0z"/>',
};

export const emblem = (key: string, size: number) => (
  <g class="et-glyph" transform={`translate(${-size / 2} ${-size / 2}) scale(${(size / 24).toFixed(3)})`} dangerouslySetInnerHTML={{ __html: EMBLEMS[key] ?? '' }} />
);

export const color = (id: string) => `var(--et-${id})`;

/** A track's emblem as drawn, in its color (`tone`, when the glyph `id` isn't the track's): its
 * checkbox (EarthTechView.tsx) and a system card's picture. `lit` needs the view's `Defs`. */
export function EmblemDisc({ id, tone = id, lit = false, size = 56 }: { id: string; tone?: string; lit?: boolean; size?: number }) {
  return (
    <svg viewBox="-32 -32 64 64" width={size} height={size} style={{ color: color(tone) }}>
      {lit && <circle class="et-halo" r="31" style={{ fill: `url(#et-glow-${tone})` }} />}
      <circle class="et-bezel" r="22" />
      <circle class="et-disc" r="19.5" style={lit ? { fill: `url(#et-fill-${tone})` } : undefined} />
      {emblem(id, 22)}
    </svg>
  );
}

/** The calendar the view dates things on. */
export type Cal = { start: number; perYear: number };

/** The node whose card shows (hovered or focused; one at a time), its part under the pointer,
 * and its element, which the card is placed beside. */
export type Open = { id: string; part: number | null; el: HTMLElement };
export type SetOpen = (f: (o: Open | null) => Open | null) => void;

/** (461) A name with a word too long for a slot below 1600 px, and what its node says there
 * instead (style.css .et-short); the hover and the card keep the whole name. */
const SHORT_NAMES: Record<string, string> = { 'Dreadnought-class': 'Dreadnought' };

/** A name as its words, each its own box (style.css .et-word): lines break only at spaces (398:
 * "Overclocki / ng" at 1280) and after a name's own hyphen (458: "Tender-…"). */
const words = (name: string) =>
  name.split(' ').flatMap((w, i) => [i > 0 ? ' ' : null, ...w.split(/(?<=-)/).map((x, k) => <span class={x.length > 12 ? 'et-word et-tight' : 'et-word'} key={`${i}.${k}`}>{x}</span>)]);

/** (664) Both Ways gave a "Pick one" row both its sides. */
const bothSides = (u: EarthTechUpgradeView) => u.parts.length > 1 && u.parts.every((p) => p.picked);

type NodeState = 'reached' | 'waiting' | 'next' | 'seen' | 'unknown' | 'locked';

const stateOf = (t: EarthTechTrackView, u: EarthTechUpgradeView, isNext: boolean): NodeState =>
  t.locked ? 'locked' : u.waiting ? 'waiting' : u.reached ? 'reached' : isNext ? 'next' : upgradeLabel(u).unknown ? 'unknown' : 'seen';

export function Node({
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
  const shownName = branch ? (picked >= 0 && !bothSides(u) ? u.parts[picked].name : known ? u.parts.map((p) => p.name).join(' / ') : '??') : known ? u.name : lab.text;
  const pick = (i: number) => {
    if (u.waiting) act({ type: 'earth_tech_pick', upgrade: u.id, part: u.parts[i].id });
  };
  return (
    <div
      ref={el}
      class={`et-n et-${st}${branch ? ' et-branch' : ''}${u.capstone ? ' et-capstone' : ''}${u.waiting ? ' et-click' : ''}${u.act3 ? ' et-act3' : ''}`}
      style={{ left }}
      data-node={u.id}
      data-state={st}
      data-pick={u.parts.filter((p) => p.picked).map((p) => p.id).join(' ')}
      onMouseEnter={enter}
      onMouseLeave={leave}
      // Keyboard focus only, as the help cards: a click leaves the focus here, and the window
      // coming back would open the card again.
      onFocusIn={(e: FocusEvent) => (e.target as Element).matches(':focus-visible') && enter()}
      onFocusOut={(e: FocusEvent) => !el.current?.contains(e.relatedTarget as globalThis.Node | null) && leave()}
    >
      {/* Matt, Dec 15 (374, parked P1): only while the choice waits to be made. */}
      {u.waiting && <span class="et-pick-one"><PanelLine id="earth_tech.pick_one_tag" /></span>}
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
          const taken = pp.picked;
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
        {u.act3 ? (
          // 665: Act 3's own shape and color, in every state.
          <>
            <path class="et-bezel" d={hexagon(R + 6)} />
            <path class="et-disc" d={hexagon(R + 2.5)} style={st === 'reached' ? { fill: 'currentColor' } : undefined} />
          </>
        ) : (
          <>
            <circle class="et-bezel" r={R + 2.5} />
            <circle class="et-disc" r={R} style={st === 'reached' ? { fill } : undefined} />
          </>
        )}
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
      style={{ color: u.act3 ? 'var(--act3)' : color(t.id) }}
      role="img"
      // A branch's parts take the focus, each with its own card; every other socket takes it
      // whole. Lowercase (482): on an SVG element Preact writes `tabIndex` as it is, which no
      // browser reads, so Tab passed the nodes by.
      tabindex={u.parts.length ? undefined : 0}
      aria-label={`${u.parts.length ? panelText('earth_tech.pick_one_tag') : 'Upgrade'} at ${num(u.threshold)}: ${known ? u.name : '??'}`}
      onMouseEnter={() => !u.parts.length && onPart(null)}
    >
      {glow && !u.act3 && <circle class="et-halo" r="29" style={{ fill: `url(#et-glow-${t.id})` }} />}
      {body}
    </svg>
  );
}

/** The open node's card beside it (below where it fits, never over it), kept inside the window:
 * drawn once at the view's root, so the scrolling takeover can't clip it (482). */
export function NodeCard({ tracks, open, cal, reveal }: { tracks: EarthTechTrackView[]; open: Open; cal: Cal; reveal: boolean }) {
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
  const pp = part !== null ? u.parts[part] : picked >= 0 && !bothSides(u) ? u.parts[picked] : null;
  const branch = u.parts.length > 0;
  const name = !known ? `?? (${branch ? panelText('earth_tech.a_pick') : panelText('earth_tech.an_upgrade')})` : pp ? pp.name : u.name;
  // The prose lines can't say (289: a condition, story text); the effect lines below say the rest.
  const text = !known ? null : pp ? pp.description : branch ? null : u.description;
  const when = (day: number) => calendarDateText(day, cal.start, cal.perYear);
  let line: string | null = null;
  let tone = 'muted';
  // 431: the node's position is its Tech level.
  const level = panelText('earth_tech.tech_level_n', { level: u.row });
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
        branch && part !== null && !u.parts[part].picked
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
  const pickedPart = picked >= 0 && !bothSides(u) ? u.parts[picked] : null;
  return (
    <>
      <span class="et-card-kind" style={{ color: `color-mix(in srgb, ${color(t.id)} var(--et-ink-mix), var(--text))` }}>
        {head}
      </span>
      <span class="et-card-name">
        {u.act3 && <Act3Mark />}
        {name}
      </span>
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
          <PanelLine id="earth_tech.add_on" />
          <EffectGroups v={store.view} groups={u.addon_effects} />
        </span>
      )}
      {u.reached && (
        <span class="et-card-gave" data-testid="et-gave">
          {u.reached_day !== null && panelText('earth_tech.reached_on', { date: when(u.reached_day) })}
          {pickedPart && pickedPart.picked_day !== null && ` ${panelText('earth_tech.picked_on', { name: pickedPart.name, date: when(pickedPart.picked_day) })}`}
        </span>
      )}
      {u.seen_in !== null && !u.reached && <span class="et-card-cost"><PanelLine id="earth_tech.seen_in" vars={{ timeline: u.seen_in }} /></span>}
      {line && <span class={`et-card-why ${tone}`}>{line}</span>}
    </>
  );
}
