// The Programs view's "All instructions" panel (334): one entry per instruction shape, by
// group, as the engine lists them (`program_instructions`: revealed and not locked this run,
// `else` only where it fits at the caret), in two columns (359). The list doesn't grow with
// content: a shape (`build <building> [up to N]`, an optional part in brackets, 359) inserts
// its line filled with defaults, and the row's dropdowns
// (Blocks) or its words (Text) pick the rest. The filter box at the top matches shapes and
// the things they name ("solar" lists `build solar panel`),
// filled in. Clicking an entry inserts it below the caret's line (TextEditor.tsx) or the
// selected row (Programs.tsx); hovering one shows, beside the list, what a click does and its
// card: a shape with a thing slot shows what its verb does, whatever it names (420: never one
// choice's card); a filled-in line (a plain command, a filter match) the card its Commands,
// Buildings, Research or Projects panel shows, drawn live from the view.

import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { engine, type CodeToken, type InstructionGroup, type View } from '../engine';
import { codeWords } from './codeColors';
import { programInstructions, type Store } from '../store';
import { Card } from './Buildings';
import { CommandBody } from './Commands';
import { ResearchCard } from './Research';
import { Project } from './Projects';
import { besideList } from './helpPlace';
import { name, panelText } from './common';
import { rowsFor, type Row } from './instructionRows';
import { PartCard, TextCard, TrackCards } from './earthTechCards';
import { InHoverCard } from './effectLines';

/** Re-ask the engine at most this often as the game plays (what is revealed changes). */
const REFRESH_MS = 1000;

const NO_FRESH = new Set<string>();

export function InstructionPanel({ s, text, cursor, insert }: { s: Store; text: string; cursor: number; insert: (line: string) => void }) {
  // The game redraws every day: ask again on a new draft or caret line, or a second later.
  const tick = Math.floor(performance.now() / REFRESH_MS);
  const groups = useMemo<InstructionGroup[]>(() => {
    try {
      return programInstructions(text, cursor);
    } catch {
      return [];
    }
  }, [text, cursor, tick]);
  const [q, setQ] = useState('');
  const shown = rowsFor(groups, q);
  // 387: each entry in the Text mode's colors, so the list doubles as their legend.
  const lines = shown.flatMap((g) => g.rows.map((r) => r.shown)).join('\n');
  const colors = useMemo(() => {
    const cut = (() => {
      try {
        return engine.programTokens(lines);
      } catch {
        return [];
      }
    })();
    const out = new Map<string, CodeToken[]>();
    lines.split('\n').forEach((l, k) => out.set(l, cut[k] ?? []));
    return out;
  }, [lines]);
  const panel = useRef<HTMLDivElement>(null);
  // The hovered entry by its key: its line and card are read from this draw's rows (a
  // shape's default follows what is affordable now), and it goes when the filter drops it.
  const [hover, setHover] = useState<{ key: string; top: number; bottom: number } | null>(null);
  const hovered = hover ? shown.flatMap((g) => g.rows).find((r) => r.key === hover.key) : undefined;
  // 425: the card is placed for the window as it was: a resize takes it down (the next
  // hover places it afresh), or it could sit past the new edge.
  useEffect(() => {
    const close = () => setHover(null);
    window.addEventListener('resize', close);
    return () => window.removeEventListener('resize', close);
  }, []);
  return (
    <div class="te-instructions" data-testid="instructions" ref={panel} onMouseLeave={() => setHover(null)}>
      <h3>All instructions</h3>
      <input
        type="search"
        class="ins-filter"
        data-testid="instructions-filter"
        aria-label="Filter instructions"
        placeholder="Filter"
        value={q}
        onInput={(ev) => setQ(ev.currentTarget.value)}
        onKeyDown={(ev) => {
          // Enter inserts the first match; Escape clears.
          if (ev.key === 'Enter' && q.trim() && shown[0]) insert(shown[0].rows[0].text);
          if (ev.key === 'Escape') setQ('');
        }}
      />
      <div class="ins-cols">
      {shown.map((g) => (
        <div key={g.name} class="ins-group" data-group={g.name}>
          <h4>{g.name}</h4>
          <ul>
            {g.rows.map((row) => (
              <li key={row.key}>
                <button
                  type="button"
                  class={`ins-item${row.unavailable ? ' unavailable' : ''}`}
                  data-instruction={row.text.trim()}
                  data-shape={row.shown}
                  // Keep the caret in the text area.
                  onMouseDown={(ev) => ev.preventDefault()}
                  onClick={() => insert(row.text)}
                  onMouseEnter={(ev) => {
                    const r = ev.currentTarget.getBoundingClientRect();
                    setHover({ key: row.key, top: r.top, bottom: r.bottom });
                  }}
                >
                  <code>{codeWords(row.shown, colors.get(row.shown))}</code>
                </button>
              </li>
            ))}
          </ul>
        </div>
      ))}
      </div>
      {hover && hovered && panel.current && <Beside v={s.view} row={hovered} top={hover.top} bottom={hover.bottom} list={panel.current} />}
    </div>
  );
}

/** The `help:<id>` cards: each one's title and its text's panels row (374 `until done:`, 410 inline code, 416 `breakpoint`, 463 `continue` and `break`; 420: a
 * shape's own card, what its verb does whatever it names; 424: the entries that name no
 * card-bearing thing too). The text is the panels row `programs.<id>_help`. */
const HELP_CARDS: Record<string, { title: string; text: string }> = {
  assign: { title: 'Change a variable', text: 'programs.assign_help' },
  list: { title: 'Write a list', text: 'programs.list_help' },
  lookup: { title: 'Read a list', text: 'programs.lookup_help' },
  until_done: { title: 'Until done', text: 'programs.until_done_help' },
  continue: { title: 'Continue', text: 'programs.continue_help' },
  break: { title: 'Break', text: 'programs.break_help' },
  breakpoint: { title: 'Breakpoint', text: 'programs.breakpoint_help' },
  load_inline: { title: 'Load inline lines', text: 'programs.load_inline_help' },
  focus: { title: 'Focus', text: 'programs.focus_help' },
  pick: { title: 'Pick', text: 'programs.pick_help' },
  build: { title: 'Build', text: 'programs.build_help' },
  run: { title: 'Run', text: 'programs.run_help' },
  research: { title: 'Research', text: 'programs.research_help' },
  fund: { title: 'Fund a project', text: 'programs.fund_help' },
  fund_resource: { title: 'Fund one resource', text: 'programs.fund_resource_help' },
  fund_ideology: { title: 'Fund an ideology', text: 'programs.fund_ideology_help' },
  buy: { title: 'Buy', text: 'programs.buy_help' },
  promote: { title: 'Promote', text: 'programs.promote_help' },
  overclock: { title: 'Overclock', text: 'programs.overclock_help' },
  load_talents: { title: 'Load talents', text: 'programs.load_talents_help' },
  buy_land: { title: 'Buy land', text: 'programs.buy_land_help' },
  set_pads: { title: 'Set pads', text: 'programs.set_pads_help' },
  pay_atlas: { title: 'Pay ATLAS', text: 'programs.pay_atlas_help' },
  load_program: { title: 'Load a program', text: 'programs.load_program_help' },
  assign_processors: { title: 'Assign processors', text: 'programs.assign_processors_help' },
  set_speed: { title: 'Set speed', text: 'programs.set_speed_help' },
  if: { title: 'If', text: 'programs.if_help' },
  while: { title: 'While', text: 'programs.while_help' },
};

/** The hovered entry's note and card, beside the list (never over it or the hovered line),
 * kept inside the window: measured after each draw and placed by `besideList`. */
function Beside({ v, row, top, bottom, list }: { v: View; row: Row; top: number; bottom: number; list: HTMLElement }) {
  const el = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const box = el.current;
    if (!box) return;
    box.style.left = '0px';
    box.style.top = '0px';
    const p = besideList(list.getBoundingClientRect(), { top, bottom }, box.offsetWidth, box.offsetHeight, window.innerWidth, window.innerHeight);
    box.style.left = `${Math.round(p.left)}px`;
    box.style.top = `${Math.round(p.top)}px`;
    box.dataset.side = p.side;
    box.style.visibility = 'visible';
  });
  const body = row.card ? cardBody(v, row.card) : null;
  return (
    <div ref={el} class="ins-card" data-testid="instruction-card" data-card={row.card ?? ''} style={{ visibility: 'hidden', left: '0px', top: '0px' }}>
      <p class="ins-hint small" data-testid="instruction-hint">
        Insert below the cursor: <code>{row.text.trim()}</code>
      </p>
      <InHoverCard.Provider value={true}>{body}</InHoverCard.Provider>
    </div>
  );
}

/** The card an entry names, from the view now (live). */
function cardBody(v: View, card: string) {
  const [kind, id] = card.split(/:(.*)/s);
  if (kind === 'command') {
    const c = v.commands.find((x) => x.id === id);
    if (c)
      return (
        <div class="card command" data-id={c.id}>
          <div class="card-head">
            <h3>{c.name}</h3>
          </div>
          <CommandBody v={v} c={c} />
        </div>
      );
  } else if (kind === 'building') {
    const b = v.buildings.find((x) => x.id === id);
    if (b) return <Card v={v} b={b} tags={false} fresh={NO_FRESH} />;
  } else if (kind === 'research') {
    const r = v.research.find((x) => x.id === id);
    if (r) return <ResearchCard v={v} r={r} fresh={NO_FRESH} />;
    // 458: one kept for good has left the Research panel.
    return (
      <TextCard title={name(v, id)}>
        <p>Researched for good</p>
      </TextCard>
    );
  } else if (kind === 'project') {
    const p = v.projects.find((x) => x.id === id);
    if (p) return <Project v={v} p={p} fresh={NO_FRESH} />;
  } else if (kind === 'track') {
    // 293: `focus <track>`.
    return <TrackCards v={v} target={id} />;
  } else if (kind === 'part') {
    // 293: `pick <part>`, with its "Pick one" row.
    return <PartCard v={v} id={id} />;
  } else if (kind === 'funnel' && v.earth_tech) {
    return (
      <TextCard title="Send science">
        <p>The Earth Tech funnel: this share of science income goes to Earth, 1:1, in steps of {v.earth_tech.funnel_step}%.</p>
        <p class="muted">Now: {v.earth_tech.funnel}%.</p>
      </TextCard>
    );
  } else if (kind === 'help' && HELP_CARDS[id]) {
    // A line's own help, from content/panels.json.
    return (
      <TextCard title={HELP_CARDS[id].title}>
        <p>{panelText(HELP_CARDS[id].text)}</p>
      </TextCard>
    );
  } else if (kind === 'cortex_setup') {
    const t = v.cortex?.talents.find((x) => x.name === id);
    if (t)
      return (
        <TextCard title={`Load talents: ${t.name}`}>
          <p>Loads this saved talent setup, as the Cortex's Load button does: a free respec into it. Its list becomes the plan, and each new point goes to its first entry the build can take.</p>
          <p class="muted">{t.points} talent{t.points === 1 ? '' : 's'}.</p>
        </TextCard>
      );
  }
  return null;
}
