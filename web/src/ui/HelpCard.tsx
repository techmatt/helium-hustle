// The help card (302): one small styled hover card for the whole game, in place of the
// browser's gray tooltip. An element opts in with an attribute (helpText.ts): `data-help`
// names a resource (`res:<id>`), a nav tile (`nav:<id>`), a term (`term:<id>`), a command
// (`cmd:<id>`, 344: drawn as its Commands card) or a saved program (`loadout:<slot>`); `data-tip`
// carries a number hover's text (base, modifiers, result) as its `title` did. One layer at
// the app's root watches the pointer and keyboard focus and draws the innermost target's
// card: quickly on hover, at once on focus, beside its target and never over it, inside the
// window, and never in the way of a click (it takes no pointer events). Display only: the
// rows come from the engine's view (`View::help`), the text from content/panels.json.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { HelpItem, View } from '../engine';
import { buildingArt } from './cardArt';
import { CommandFlows } from './Commands';
import { lineText } from './ProgramLogic';
import { helpText, termHelp } from './helpText';
import { placeCard } from './helpPlace';
import { Chip, chipColor, NavIcon } from './icons';
import { tileFlags, tileNow } from './padState';

/** Hover this long before a card opens; moving from one target to the next is instant. */
const OPEN_MS = 120;

/** Each term's label and the tile whose icon heads its card. */
const TERMS: Record<string, { name: string; tile: string }> = {
  demand: { name: 'Demand', tile: 'launch_pads' },
  attention_speculators: { name: 'Attention', tile: 'adversaries' },
  attention_atlas: { name: 'Attention', tile: 'adversaries' },
  focus: { name: 'Focus', tile: 'earth_lab' },
  alert: { name: 'Alert level', tile: 'space' },
  shipyard: { name: 'Shipyard output', tile: 'space' },
  intel: { name: 'Intel', tile: 'space' },
  fleet: { name: 'Fleet strength', tile: 'space' },
  variables: { name: 'Variables', tile: 'programs' },
};

/** The tile whose icon stands for a kind of content row. */
const KIND_TILE: Record<string, string> = { building: 'buildings', command: 'commands', research: 'research', project: 'projects' };

const HELP_SELECTOR = '[data-help],[data-tip]';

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
function ResourceCard({ v, id, foot }: { v: View; id: string; foot: boolean }) {
  const r = v.resources.find((x) => x.id === id);
  // Boredom's text changes once it has a cap (Act 2 on).
  const text = helpText(id === 'boredom' && v.boredom.cap !== null ? 'resource_help.boredom_capped' : `resource_help.${id}`);
  const rows = v.help.find((h) => h.id === id)?.rows ?? [];
  return (
    <Frame color={chipColor(id)} icon={<Chip id={id} title="" size={18} plain />} name={r?.name ?? id} kind="resource">
      <p class="hc-text">{text}</p>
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
      {foot && <p class="hc-foot">Click for where it comes from and goes.</p>}
    </Frame>
  );
}

function TileCard({ v, id }: { v: View; id: string }) {
  const t = v.nav.find((x) => x.id === id);
  const now = tileNow(tileFlags(v), id);
  return (
    <Frame color="var(--accent)" icon={<NavIcon id={id} size={20} />} name={t?.name ?? id} kind="tile">
      <p class="hc-text">{helpText(`nav_help.${id}`)}</p>
      {now.length > 0 && (
        <Row label="Now">
          {now.map((n) => (
            <span class="hc-item hc-now" key={n}>
              <span class="hc-dot" />
              {n}
            </span>
          ))}
        </Row>
      )}
    </Frame>
  );
}

function TermCard({ id }: { id: string }) {
  const t = TERMS[id] ?? { name: id, tile: 'story' };
  return (
    <Frame color="var(--info)" icon={<NavIcon id={t.tile} size={20} />} name={t.name} kind="term">
      <p class="hc-text">{helpText(`term_help.${id}`)}</p>
    </Frame>
  );
}

/** A command's card (344, `commandHelp`): its name in the card's title, the line's status,
 * then its costs and gains as the Commands panel's card draws them (`CommandFlows`). */
function CommandCard({ v, id, count, note }: { v: View; id: string; count: number; note: string | undefined }) {
  const c = v.commands.find((x) => x.id === id);
  if (!c) return <TipCard text={note ?? id} />;
  return (
    <Frame color="var(--accent)" icon={<NavIcon id="commands" size={20} />} name={count > 1 ? `${c.name} ×${count}` : c.name} kind="command">
      {note && <p class="hc-text hc-note">{note}</p>}
      <CommandFlows v={v} c={c} count={count} />
    </Frame>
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

function Body({ v, t }: { v: View; t: HTMLElement }) {
  const help = t.dataset.help;
  if (help) {
    const [kind, id] = [help.slice(0, help.indexOf(':')), help.slice(help.indexOf(':') + 1)];
    if (kind === 'res') return <ResourceCard v={v} id={id} foot={t.matches('tr.res-row:not(.no-breakdown)')} />;
    if (kind === 'nav') return <TileCard v={v} id={id} />;
    if (kind === 'term') return <TermCard id={id} />;
    if (kind === 'cmd') return <CommandCard v={v} id={id} count={Number(t.dataset.helpCount ?? 1)} note={t.dataset.helpNote} />;
    if (kind === 'loadout') return <LoadoutCard v={v} slot={Number(id)} />;
  }
  return <TipCard text={t.dataset.tip ?? ''} />;
}

/** A term's label with its card (`term_help.<id>`): dotted underline, keyboard-focusable. */
export function Term({ id, children }: { id: string; children?: ComponentChildren }) {
  return (
    <span class="help-term" tabIndex={0} {...termHelp(id)}>
      {children ?? TERMS[id]?.name ?? id}
    </span>
  );
}

/** The one card layer, at the app's root. */
export function HelpLayer({ v }: { v: View }) {
  const [target, setTarget] = useState<HTMLElement | null>(null);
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
    const over = (e: MouseEvent) => {
      const t = targetOf(e.target);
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
    const scroll = (e: Event) => {
      const t = shown.current;
      if (t && (e.target === document || (e.target instanceof Node && e.target.contains(t)))) show(null);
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
    el.style.visibility = 'visible';
  });

  if (!live || !target) return null;
  return (
    <div ref={card} id="help-card" class="help-card" role="tooltip" data-testid="help-card" style={{ visibility: 'hidden', left: '0px', top: '0px' }}>
      <Body v={v} t={target} />
    </div>
  );
}
