// The help card (302): one small styled hover card for the whole game, in place of the
// browser's gray tooltip. An element opts in with an attribute (helpText.ts): `data-help`
// names a resource (`res:<id>`), a term (`term:<id>`), a command
// (`cmd:<id>`, 344: drawn as its Commands card), a building, research item or project
// (`building:<id>`, `research:<id>`, `project:<id>`, 401: a program row's, drawn as its panel's
// card, read-only; `data-help-locked` adds "Locked: …"), a Focus line's tracks or a Pick line's
// part (`track:<id>[,<id>...]`, `part:<id>`, 424), a saved program (`loadout:<slot>`), an open
// side quest (`quest:<id>`, 578) or a Cortex branch's Axiom (`axiom:<branch>`, 404); `data-tip`
// carries a number hover's text (base, modifiers, result) as its `title` did. One layer at
// the app's root watches the pointer and keyboard focus and draws the innermost target's
// card: quickly on hover, at once on focus, beside its target and never over it, inside the
// window, and never in the way of a click (it takes no pointer events). Display only: the
// rows come from the engine's view (`View::help`), the text from content/panels.json.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { HelpItem, Opened, View } from '../engine';
import { Card as BuildingCard } from './Buildings';
import { buildingArt } from './cardArt';
import { CommandFlows } from './Commands';
import { Mechanics, name, PanelLine, sideQuestName } from './common';
import { Project } from './Projects';
import { ResearchCard } from './Research';
import { ChorusCard, PartCard, TrackCards } from './earthTechCards';
import { InHoverCard } from './effectLines';
import { lineText } from './programWords';
import { helpText, termHelp } from './helpText';
import { placeCard } from './helpPlace';
import { Chip, chipColor, Diamond, NavIcon } from './icons';
import { planner } from './cortexPlanner';
import { num } from '../format';
import { panelText } from '../panelText';
import { hoverHelp, nowHover } from './programHovers';
import { saidText } from '../said';

/** Hover this long before a card opens; moving from one target to the next is instant. */
const OPEN_MS = 120;

/** Each term's label and the tile whose icon heads its card. */
const TERMS: Record<string, { name: string; tile: string }> = {
  demand: { name: 'Demand', tile: 'launch_pads' },
  strength_atlas: { name: 'Strength', tile: 'adversaries' },
  focus: { name: 'Focus', tile: 'earth_lab' },
  alert: { get name() {
    return panelText('term_name.alert');
  }, tile: 'space' },
  shipyard: { get name() {
    return panelText('term_name.shipyard');
  }, tile: 'space' },
  intel: { name: 'Intel', tile: 'space' },
  fleet: { get name() {
    return panelText('term_name.fleet');
  }, tile: 'space' },
  variables: { name: 'Variables', tile: 'programs' },
};

/** The tile whose icon stands for a kind of content row. */
const KIND_TILE: Record<string, string> = { building: 'buildings', command: 'commands', research: 'research', project: 'projects' };

const HELP_SELECTOR = '[data-help],[data-tip],[data-now]';

/** The element whose card a pointer or focus at `n` opens: the nearest with a card, unless
 * a nearer one keeps the browser's tooltip (a `title`, an icon's SVG `<title>`): then that
 * tooltip is the one that shows, and no card. */
function targetOf(n: EventTarget | null): HTMLElement | null {
  for (let el = n instanceof Element ? n : null; el; el = el.parentElement) {
    if (el.matches(HELP_SELECTOR)) return el as HTMLElement;
    if (el.hasAttribute('title') || (el instanceof SVGSVGElement && el.querySelector(':scope > title'))) return null;
  }
  return null;
}

/** An item's icon: a building's picture, a tile's or a kind's icon, a resource chip. */
function ItemIcon({ i }: { i: HelpItem }) {
  if (i.kind === 'building') {
    const src = buildingArt(i.id);
    if (src) return <img class="hc-pic" src={src} alt="" width={16} height={16} draggable={false} />;
    return <NavIcon id="buildings" size={16} />;
  }
  if (i.kind === 'action') return <Chip id="land" title="" size={14} plain />;
  if (i.kind === 'day') return <NavIcon id="timeline" size={16} />;
  if (i.kind === 'tile') return <NavIcon id={i.id} size={16} />;
  if (i.kind === 'kinds') return <NavIcon id={KIND_TILE[i.id] ?? 'buildings'} size={16} />;
  return <NavIcon id={KIND_TILE[i.kind] ?? 'buildings'} size={16} />;
}

function Row({ label, children }: { label: string; children: ComponentChildren }) {
  return (
    <div class="hc-row">
      <span class="hc-label">{label}</span>
      <span class="hc-items">{children}</span>
    </div>
  );
}

/** A help card's frame: a header in the thing's color with its icon and name, then the body. */
function Frame({ color, icon, name, kind, children }: { color: string; icon: ComponentChildren; name: string; kind: string; children: ComponentChildren }) {
  return (
    <>
      <div class="hc-head" style={{ '--hc-color': color }} data-help-kind={kind}>
        {icon}
        <span class="hc-name">{name}</span>
      </div>
      <div class="hc-body">{children}</div>
    </>
  );
}

/** `foot`: the target is a Resources row a click opens to its breakdown (a chip elsewhere
 * opens nothing, or a card button buys). */
function ResourceCard({ v, id, foot, note }: { v: View; id: string; foot: boolean; note?: string }) {
  const r = v.resources.find((x) => x.id === id);
  // Boredom's text changes once it has a cap (Act 2 on).
  const text = helpText(id === 'boredom' && v.boredom.cap !== null ? 'resource_help.boredom_capped' : `resource_help.${id}`);
  const rows = v.help.find((h) => h.id === id)?.rows ?? [];
  return (
    <Frame color={chipColor(id)} icon={<Chip id={id} title="" size={18} plain />} name={r?.name ?? id} kind="resource">
      {note && <p class="hc-text hc-note">{note}</p>}
      <p class="hc-text">{text}</p>
      {r && Number(r.reserve) > 0 && (
        <p class="hc-text hc-reserve" data-testid="res-reserve">
          <PanelLine id="resources.reserve" vars={{ amount: num(r.reserve), resource: r.name }} />
        </p>
      )}
      {rows.map((row) => (
        <Row key={row.label} label={row.label}>
          {row.items.map((i) => (
            <span class="hc-item" key={`${i.kind}:${i.id}`} data-help-item={`${i.kind}:${i.id}`}>
              <ItemIcon i={i} />
              {i.name}
            </span>
          ))}
        </Row>
      ))}
      {foot && <p class="hc-foot"><PanelLine id="resources.click" /></p>}
    </Frame>
  );
}

function TermCard({ v, id }: { v: View; id: string }) {
  const t = TERMS[id] ?? { name: id, tile: 'story' };
  return (
    <Frame color="var(--info)" icon={<NavIcon id={t.tile} size={20} />} name={t.name} kind="term">
      <p class="hc-text">
        {helpText(`term_help.${id}`)}
        {/* 658: what raises the alert level, the player's command too once it is open. */}
        {id === 'alert' && v.commands.some((c) => c.id === 'warn_earth' && c.unlocked) && <> <PanelLine id="term_help.alert_warn" /></>}
      </p>
    </Frame>
  );
}

/** A command's card (344, `commandHelp`): its name in the card's title, the line's status,
 * then its costs and gains as the Commands panel's card draws them (`CommandFlows`). */
function CommandCard({ v, id, count, note, locked }: { v: View; id: string; count: number; note?: string; locked?: string }) {
  const c = v.commands.find((x) => x.id === id);
  if (!c) return <TipCard text={note ?? id} />;
  return (
    <Frame color="var(--accent)" icon={<NavIcon id="commands" size={20} />} name={count > 1 ? `${c.name} ×${count}` : c.name} kind="command">
      {note && <p class="hc-text hc-note">{note}</p>}
      {c.description && <p class="hc-text hc-desc">{c.description}</p>}
      <CommandFlows v={v} c={c} count={count} />
      <LockedLine locked={locked} />
    </Frame>
  );
}

/** (401) A locked program row's last line: "Locked: requires X" (the view's reason). */
function LockedLine({ locked }: { locked: string | undefined }) {
  if (!locked) return null;
  return (
    <p class="hc-locked" data-testid="help-card-locked">
      {panelText('programs.card_locked', { why: locked })}
    </p>
  );
}

/** (401, `thingHelp`) The Buildings, Research or Projects panel's own card for what a program
 * row names, read-only (no buying or funding), then the row's Locked line. 424: a Focus
 * line's tracks' cards (every track it names) and a Pick line's part's card, the text cards
 * the All instructions list shows for them. */
function ThingCard({ v, kind, id, note, locked }: { v: View; kind: string; id: string; note?: string; locked?: string }) {
  const none = new Set<string>();
  let card: ComponentChildren = null;
  if (kind === 'building') {
    const b = v.buildings.find((x) => x.id === id);
    if (b) card = <BuildingCard v={v} b={b} fresh={none} readOnly />;
  } else if (kind === 'research') {
    // 535: one kept for good is gone from the panel's list (458), not from the hovers.
    const r = v.research.find((x) => x.id === id) ?? v.kept_research.find((x) => x.id === id);
    if (r) card = <ResearchCard v={v} r={r} fresh={none} readOnly />;
  } else if (kind === 'project') {
    const p = v.projects.find((x) => x.id === id);
    // 437: the card's own ranks line is left out where the note (a milestone's hover, the
    // same sentence) or the Locked line (a program row's) already says them.
    if (p) card = <Project v={v} p={p} fresh={none} readOnly noRanks={!!locked || (!!note && note === p.fund_text)} />;
  } else if (kind === 'track') {
    // Called, not mounted: null (the view shows none of them) falls to the tip below.
    card = TrackCards({ v, target: id });
  } else if (kind === 'part') {
    card = PartCard({ v, id });
  } else if (kind === 'chorus') {
    card = ChorusCard({ v, id });
  }
  if (card === null) {
    const what = [name(v, id), note].filter(Boolean).join('\n');
    return <TipCard text={locked ? panelText('programs.card_locked', { why: locked }) : what} />;
  }
  return (
    <div class="hc-panel-card" data-help-kind={kind}>
      {note && (
        <div class="hc-body hc-panel-note">
          <p class="hc-text hc-note">{note}</p>
        </div>
      )}
      {card}
      {locked && (
        <div class="hc-body">
          <LockedLine locked={locked} />
        </div>
      )}
    </div>
  );
}

/** (482) The own cards of the things a hovered card opens (an Earth Tech node's), stacked, each
 * as hovering its name elsewhere shows it. Drawn inside a hover card only. */
export function OpenedCards({ v, things }: { v: View; things: Opened[] }) {
  return (
    <div class="opened-cards" data-testid="opened-cards">
      {things.map((o) => (
        <div class="opened-card" key={`${o.kind}:${o.id}`} data-opened={`${o.kind}:${o.id}`}>
          {o.kind === 'command' ? <CommandCard v={v} id={o.id} count={1} /> : <ThingCard v={v} kind={o.kind} id={o.id} />}
        </div>
      ))}
    </div>
  );
}

/** A saved program's preview (344, `loadoutHelp`): titled with its name, then its lines. */
function LoadoutCard({ v, slot }: { v: View; slot: number }) {
  const l = v.library[slot];
  if (!l) return null;
  return (
    <Frame color="var(--accent)" icon={<NavIcon id="programs" size={20} />} name={l.name} kind="loadout">
      <div class="hc-lines">
        {l.entries.map((e, i) => (
          <div key={i} class="hc-code" style={{ paddingLeft: `${(e.depth ?? 0) * 1.2}em` }}>
            {lineText(v, e)}
          </div>
        ))}
      </div>
    </Frame>
  );
}

/** A number hover's text: each line as it was, the math's operators lined up and its result
 * set off. A first line with no operator, when more follow, is its heading. */
function TipCard({ text }: { text: string }) {
  const lines = text.split('\n');
  const op = (l: string) => /^[×÷+−=] /.test(l) || / base$/.test(l);
  const head = lines.length > 1 && !op(lines[0]) ? lines[0] : null;
  return (
    <div class={`hc-body hc-tip${lines.some(op) ? ' hc-math' : ''}`}>
      {head && <div class="hc-tip-head">{head}</div>}
      {(head ? lines.slice(1) : lines).map((l, i) => (
        <div key={i} class={`hc-line${l.startsWith('= ') ? ' hc-eq' : op(l) ? ' hc-op' : ''}`}>
          {l}
        </div>
      ))}
    </div>
  );
}

/** (404) An Axiom's hover (`axiomHelp`, Matt, Dec 18): "◆ Rhetoric Axiom" in the branch's
 * color, then how many the build holds and how many are free; nothing else. The color token
 * is the Cortex's (cortexCss.ts sets it on the root while the Cortex is open). */
function AxiomCard({ v, id }: { v: View; id: string }) {
  const s = v.cortex?.sectors.find((x) => x.id === id);
  if (!s) return <TipCard text={id} />;
  // 434: in planner mode the card reads the plan's own Axioms, as the marks do.
  const n = (planner.on && planner.view?.sectors.find((x) => x.id === id)) || s;
  const lit = n.axioms_free > 0;
  return (
    <div class="hc-body hc-tip" data-axiom-card={id}>
      <div class="hc-tip-head" style={{ color: `var(--cx-${id})` }}>
        {/* 434: the mark glows while an Axiom of the branch is free (cortexCss.ts). */}
        <span class={`cx-ax-mark${lit ? ' cx-ax-glow' : ''}`} data-lit={lit ? '1' : '0'}>
          <Diamond />
        </span>{' '}
        {s.name} Axiom
      </div>
      <div class="hc-line">
        {planner.on ? panelText('talents.plan_holds') : panelText('talents.you_hold')} {n.axioms} · {n.axioms_free} free
      </div>
    </div>
  );
}

/** (578) An open side quest's hover (`questHelp`): its name in full, its goal and its reward. */
function QuestCard({ v, id }: { v: View; id: string }) {
  const q = v.side_quests.find((x) => x.id === id);
  if (!q) return <TipCard text={id} />;
  return (
    <div class="hc-body hc-tip" data-quest-card={id}>
      <div class="hc-tip-head">{sideQuestName(q)}</div>
      <Mechanics goal={q.goal} reward={q.reward} />
    </div>
  );
}

/** (512) A target's data with what its part of a program line says now (`data-now`, `nowTip`),
 * read as the card is drawn: under a card's status line, between a tip's own lines, or the
 * part's own card where it has nothing else to say. */
function dataOf(v: View, t: HTMLElement): DOMStringMap {
  const d = { ...t.dataset };
  const h = d.now ? nowHover(d.now) : null;
  if (!h) return d;
  const said = saidText(h.said);
  if (d.help && !d.now?.includes('@')) return { ...d, helpNote: [d.helpNote, said].filter(Boolean).join('\n') };
  if (h.card && !d.nowHead && !d.nowTail) {
    const own = hoverHelp(h, d.helpLocked ?? null, !!v.earth_tech);
    return { help: own['data-help'], helpNote: own['data-help-note'], helpCount: own['data-help-count'], helpLocked: own['data-help-locked'], tip: own['data-tip'] };
  }
  return said ? { tip: [d.nowHead, said, d.nowTail].filter(Boolean).join('\n') } : d;
}

function Body({ v, t }: { v: View; t: HTMLElement }) {
  const d = dataOf(v, t);
  const help = d.help;
  if (help) {
    const [kind, id] = [help.slice(0, help.indexOf(':')), help.slice(help.indexOf(':') + 1)];
    if (kind === 'res') return <ResourceCard v={v} id={id} foot={t.matches('tr.res-row:not(.no-breakdown)')} note={d.helpNote} />;
    if (kind === 'term') return <TermCard v={v} id={id} />;
    if (kind === 'cmd') return <CommandCard v={v} id={id} count={Number(d.helpCount ?? 1)} note={d.helpNote} locked={d.helpLocked} />;
    if (kind === 'building' || kind === 'research' || kind === 'project' || kind === 'track' || kind === 'part' || kind === 'chorus') return <ThingCard v={v} kind={kind} id={id} note={d.helpNote} locked={d.helpLocked} />;
    if (kind === 'loadout') return <LoadoutCard v={v} slot={Number(id)} />;
    if (kind === 'axiom') return <AxiomCard v={v} id={id} />;
    if (kind === 'quest') return <QuestCard v={v} id={id} />;
  }
  // 512: a part with nothing to say now has no card.
  return d.tip ? <TipCard text={d.tip} /> : null;
}

/** A term's label with its card (`term_help.<id>`): dotted underline, keyboard-focusable. */
export function Term({ id, children }: { id: string; children?: ComponentChildren }) {
  return (
    <span class="help-term" tabIndex={0} {...termHelp(id)}>
      {children ?? TERMS[id]?.name ?? id}
    </span>
  );
}

/** The live layer's pointer: what a hover at a target does (open its card after the delay). */
let pointer: ((t: HTMLElement | null) => void) | null = null;

/** (401) Points the card layer at `t` (null: away from any card) as a hover would, for a
 * target under another element that takes the pointer: the Text mode's name tokens, drawn
 * under its text area. Only an element with a card (`data-help`, `data-tip`) opens one. */
export function helpPointAt(t: HTMLElement | null) {
  pointer?.(t && t.matches(HELP_SELECTOR) ? t : null);
}

/** The one card layer, at the app's root. */
export function HelpLayer({ v }: { v: View }) {
  const [target, setTarget] = useState<HTMLElement | null>(null);
  const [, redraw] = useState(0);
  const shown = useRef<HTMLElement | null>(null);
  const timer = useRef<number | undefined>(undefined);
  /** The target whose open timer runs (none shown yet). */
  const pending = useRef<HTMLElement | null>(null);
  const card = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const show = (t: HTMLElement | null) => {
      window.clearTimeout(timer.current);
      pending.current = null;
      if (shown.current === t) return;
      shown.current?.removeAttribute('aria-describedby');
      shown.current = t;
      t?.setAttribute('aria-describedby', 'help-card');
      setTarget(t);
    };
    const point = (t: HTMLElement | null) => {
      // Moving within the target waiting to open keeps its timer running.
      if (t !== null && t === pending.current) return;
      pending.current = null;
      window.clearTimeout(timer.current);
      if (t === shown.current) return;
      if (!t) {
        // A short grace, so crossing a gap between two targets doesn't flicker.
        timer.current = window.setTimeout(() => show(null), 60);
        return;
      }
      if (shown.current) show(t);
      else {
        pending.current = t;
        timer.current = window.setTimeout(() => show(t), OPEN_MS);
      }
    };
    const over = (e: MouseEvent) => point(targetOf(e.target));
    pointer = point;
    const leave = (e: MouseEvent) => {
      if (e.relatedTarget === null) show(null);
    };
    const focus = (e: FocusEvent) => {
      const t = targetOf(e.target);
      // Keyboard focus only: a mouse press focuses buttons too, and its hover already shows.
      if (t && t === e.target && (e.target as HTMLElement).matches(':focus-visible')) show(t);
    };
    const blur = (e: FocusEvent) => {
      if (targetOf(e.target) === shown.current) show(null);
    };
    const hide = () => show(null);
    // Only a scroll that moves the target closes its card (a feed scrolling elsewhere doesn't).
    // A keyboard-focused target still in sight keeps it, placed again: Tab scrolls the thing it
    // reaches into view (482: that closed the card the focus had just opened).
    const scroll = (e: Event) => {
      const t = shown.current;
      if (!t || !(e.target === document || (e.target instanceof Node && e.target.contains(t)))) return;
      const r = t.getBoundingClientRect();
      const box = e.target instanceof Element ? e.target.getBoundingClientRect() : { top: 0, bottom: window.innerHeight };
      if (t === document.activeElement && t.matches(':focus-visible') && r.bottom > box.top && r.top < box.bottom) redraw((n) => n + 1);
      else show(null);
    };
    // Escape closes it; Enter or space acts on the focused thing (a row opening its
    // breakdown under it), so the card makes way. Caught in the capture phase: a row's own
    // handler stops the key's propagation (Left.tsx's Enter), which must not keep the card up.
    const key = (e: KeyboardEvent) => {
      if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') show(null);
    };
    document.addEventListener('mouseover', over);
    document.addEventListener('mouseout', leave);
    document.addEventListener('focusin', focus);
    document.addEventListener('focusout', blur);
    document.addEventListener('pointerdown', hide, true);
    document.addEventListener('keydown', key, true);
    window.addEventListener('scroll', scroll, true);
    window.addEventListener('blur', hide);
    return () => {
      window.clearTimeout(timer.current);
      if (pointer === point) pointer = null;
      document.removeEventListener('mouseover', over);
      document.removeEventListener('mouseout', leave);
      document.removeEventListener('focusin', focus);
      document.removeEventListener('focusout', blur);
      document.removeEventListener('pointerdown', hide, true);
      document.removeEventListener('keydown', key, true);
      window.removeEventListener('scroll', scroll, true);
      window.removeEventListener('blur', hide);
    };
  }, []);

  // A target gone from the page (its panel closed) or stripped of its card closes it.
  const live = target !== null && target.isConnected && target.matches(HELP_SELECTOR);
  useEffect(() => {
    if (target && !live) {
      target.removeAttribute('aria-describedby');
      shown.current = null;
      setTarget(null);
    }
  });

  // Placed after each draw: the card's size changes with its rows and the target can move.
  useLayoutEffect(() => {
    const el = card.current;
    if (!el || !target) return;
    const r = target.getBoundingClientRect();
    // Measured at the window's left: at the last card's place near the right edge, a fixed
    // box shrinks to the room left and would measure too narrow.
    el.style.left = '0px';
    el.style.top = '0px';
    const p = placeCard(r, el.offsetWidth, el.offsetHeight, window.innerWidth, window.innerHeight);
    el.style.left = `${Math.round(p.left)}px`;
    el.style.top = `${Math.round(p.top)}px`;
    el.dataset.side = p.side;
    // 512: nothing to say now, no box.
    el.style.visibility = el.childNodes.length > 0 ? 'visible' : 'hidden';
  });

  if (!live || !target) return null;
  return (
    <div ref={card} id="help-card" class="help-card" role="tooltip" data-testid="help-card" style={{ visibility: 'hidden', left: '0px', top: '0px' }}>
      <InHoverCard.Provider value={true}>
        <Body v={v} t={target} />
      </InHoverCard.Provider>
    </div>
  );
}
