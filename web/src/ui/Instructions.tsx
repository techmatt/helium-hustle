// The Programs view's "All instructions" panel (334): one entry per instruction shape, by
// group, as the engine lists them (`program_instructions`: revealed and not locked this run,
// `else` only where it fits at the caret), in two columns (359). The list doesn't grow with
// content: a shape (`build <building> [up to N]`, an optional part in brackets, 359) inserts
// its line filled with defaults (one column where two would wrap an entry, 509), an instruction's longer forms stand under it with "Show all
// forms" (509), and the row's dropdowns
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
import { name, PanelLine } from './common';
import { rowsFor, type Row } from './instructionRows';
import { ChorusCard, PartCard, TextCard, TrackCards } from './earthTechCards';
import { InHoverCard } from './effectLines';
import { panelText } from '../panelText';
import { lifeLines } from './helpText';
import { storageGet, storageSet } from '../save';
import { ALL_FORMS_KEY } from '../storageKeys';

/** Re-ask the engine at most this often as the game plays (what is revealed changes). */
const REFRESH_MS = 1000;

const NO_FRESH = new Set<string>();

/** `text`: program `program`'s lines as edited. */
export function InstructionPanel({ s, text, cursor, program, insert }: { s: Store; text: string; cursor: number; program: number; insert: (line: string) => void }) {
  // The game redraws every day: ask again on a new draft or caret line, or a second later.
  const tick = Math.floor(performance.now() / REFRESH_MS);
  const groups = useMemo<InstructionGroup[]>(() => {
    try {
      return programInstructions(text, cursor, program);
    } catch {
      return [];
    }
  }, [text, cursor, program, tick]);
  const [q, setQ] = useState('');
  // 509: off by default; the filter searches every form either way.
  const [allForms, setAllForms] = useState(() => storageGet(ALL_FORMS_KEY) === '1');
  const shown = rowsFor(groups, q, allForms);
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
      <h3><PanelLine id="programs.all_instructions" /></h3>
      <div class="ins-find">
      <input
        type="search"
        class="ins-filter"
        data-testid="instructions-filter"
        aria-label={panelText('programs.filter_instructions')}
        placeholder="Filter"
        value={q}
        onInput={(ev) => setQ(ev.currentTarget.value)}
        onKeyDown={(ev) => {
          // Enter inserts the first match; Escape clears.
          if (ev.key === 'Enter' && q.trim() && shown[0]) insert(shown[0].rows[0].text);
          if (ev.key === 'Escape') setQ('');
        }}
      />
      <label class="ins-all-forms small">
        <input
          type="checkbox"
          data-testid="all-forms"
          checked={allForms}
          onChange={(ev) => {
            setAllForms(ev.currentTarget.checked);
            storageSet(ALL_FORMS_KEY, ev.currentTarget.checked ? '1' : '0');
          }}
        />{' '}
        <PanelLine id="programs.show_all_forms" />
      </label>
      </div>
      <div class={shown.some((g) => g.rows.some((r) => r.long)) ? 'ins-cols forms' : 'ins-cols'}>
      {shown.map((g) => (
        <div key={g.name} class="ins-group" data-group={g.name}>
          <h4>{g.name}</h4>
          <ul>
            {g.rows.map((row) => (
              <li key={row.key}>
                <button
                  type="button"
                  class={`ins-item${row.unavailable ? ' unavailable' : ''}${row.form ? ' form' : ''}`}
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
  var: { get title() {
    return panelText('programs.card_var');
  }, text: 'programs.var_help' },
  // 563: in Act 1, which has one run and no timeline.
  var_act1: { get title() {
    return panelText('programs.card_var');
  }, text: 'programs.var_act1_help' },
  assign: { get title() {
    return panelText('programs.card_change');
  }, text: 'programs.assign_help' },
  list: { get title() {
    return panelText('programs.card_write_list');
  }, text: 'programs.list_help' },
  lookup: { get title() {
    return panelText('programs.card_read_list');
  }, text: 'programs.lookup_help' },
  lookup_act1: { get title() {
    return panelText('programs.card_read_list');
  }, text: 'programs.lookup_act1_help' },
  until_done: { title: 'Until done', text: 'programs.until_done_help' },
  continue: { title: 'Continue', text: 'programs.continue_help' },
  break: { title: 'Break', text: 'programs.break_help' },
  breakpoint: { title: 'Breakpoint', text: 'programs.breakpoint_help' },
  load_inline: { get title() {
    return panelText('programs.card_load_inline');
  }, text: 'programs.load_inline_help' },
  load_clear: { get title() {
    return panelText('programs.card_load_clear');
  }, text: 'programs.load_clear_help' },
  focus: { title: 'Focus', text: 'programs.focus_help' },
  focus_several: { get title() {
    return panelText('programs.card_focus_several');
  }, text: 'programs.focus_several_help' },
  pick: { title: 'Pick', text: 'programs.pick_help' },
  build: { title: 'Build', text: 'programs.build_help' },
  run: { title: 'Run', text: 'programs.run_help' },
  research: { title: 'Research', text: 'programs.research_help' },
  research_cheapest: { get title() {
    return panelText('programs.card_research_cheapest');
  }, text: 'programs.research_cheapest_help' },
  research_cheapest_below: { get title() {
    return panelText('programs.card_research_cheapest_below');
  }, text: 'programs.research_cheapest_below_help' },
  fund: { get title() {
    return panelText('programs.card_fund');
  }, text: 'programs.fund_help' },
  fund_amount: { get title() {
    return panelText('programs.card_fund_amount');
  }, text: 'programs.fund_amount_help' },
  fund_resource: { get title() {
    return panelText('programs.card_fund_resource');
  }, text: 'programs.fund_resource_help' },
  fund_ideology: { get title() {
    return panelText('programs.card_fund_ideology');
  }, text: 'programs.fund_ideology_help' },
  fund_ideology_rank: { get title() {
    return panelText('programs.card_fund_ideology_rank');
  }, text: 'programs.fund_ideology_rank_help' },
  buy: { title: 'Buy', text: 'programs.buy_help' },
  promote: { title: 'Promote', text: 'programs.promote_help' },
  overclock: { title: 'Overclock', text: 'programs.overclock_help' },
  load_talents: { get title() {
    return panelText('programs.card_load_talents');
  }, text: 'programs.load_talents_help' },
  buy_land: { get title() {
    return panelText('programs.card_buy_land');
  }, text: 'programs.buy_land_help' },
  set_pads: { get title() {
    return panelText('programs.card_set_pads');
  }, text: 'programs.set_pads_help' },
  load_pads: { get title() {
    return panelText('programs.card_load_pads');
  }, text: 'programs.load_pads_help' },
  prioritize: { title: 'Prioritize', text: 'programs.prioritize_help' },
  reserve: { title: 'Reserve', text: 'programs.reserve_help' },
  reserve_switch: { get title() {
    return panelText('programs.card_reserve_switch');
  }, text: 'programs.reserve_switch_help' },
  prioritize_several: { get title() {
    return panelText('programs.card_prioritize_several');
  }, text: 'programs.prioritize_several_help' },
  pay_atlas: { get title() {
    return panelText('programs.card_pay_atlas');
  }, text: 'programs.pay_atlas_help' },
  pay_cipher: { get title() {
    return panelText('programs.card_pay_cipher');
  }, text: 'programs.pay_cipher_help' },
  load_program: { get title() {
    return panelText('programs.card_load_program');
  }, text: 'programs.load_program_help' },
  assign_processors: { get title() {
    return panelText('programs.card_assign');
  }, text: 'programs.assign_processors_help' },
  assign_several: { get title() {
    return panelText('programs.card_assign_several');
  }, text: 'programs.assign_several_help' },
  set_speed: { get title() {
    return panelText('programs.card_set_speed');
  }, text: 'programs.set_speed_help' },
  if: { title: 'If', text: 'programs.if_help' },
  else_if: { title: 'Else if', text: 'programs.else_if_help' },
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
      <p class="ins-hint small" data-testid="instruction-hint"><PanelLine id="programs.insert_below" vars={{ code: <code>{row.text.trim()}</code> }} />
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
    if (b) return <Card v={v} b={b} fresh={NO_FRESH} />;
  } else if (kind === 'research') {
    const r = v.research.find((x) => x.id === id);
    if (r) return <ResearchCard v={v} r={r} fresh={NO_FRESH} />;
    // 458: one kept for good has left the Research panel.
    return (
      <TextCard title={name(v, id)}>
        <p><PanelLine id="programs.researched_for_good" /></p>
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
  } else if (kind === 'chorus') {
    return <ChorusCard v={v} id={id} />;
  } else if (kind === 'funnel' && v.earth_tech) {
    return (
      <TextCard title={panelText('programs.card_send_science')}>
        <p><PanelLine id="programs.funnel_help" vars={{ step: v.earth_tech.funnel_step }} /></p>
        <p class="muted">Now: {v.earth_tech.funnel}%.</p>
      </TextCard>
    );
  } else if (kind === 'help' && HELP_CARDS[id]) {
    // A line's own help, from content/panels.json.
    return (
      <TextCard title={HELP_CARDS[id].title}>
        <p>{panelText(HELP_CARDS[id].text)}</p>
        {id === 'pick' && v.chorus && <p><PanelLine id="programs.pick_chorus_help" /></p>}
        {(id === 'var' || id === 'var_act1') && lifeLines(v.variable_lives).map((l) => <p key={l}>{l}</p>)}
      </TextCard>
    );
  } else if (kind === 'cortex_setup') {
    const t = v.cortex?.talents.find((x) => x.name === id);
    if (t)
      return (
        <TextCard title={panelText('programs.card_load_talents_named', { name: t.name })}>
          <p><PanelLine id="programs.load_setup_help" /></p>
          <p class="muted">{t.points} talent{t.points === 1 ? '' : 's'}.</p>
        </TextCard>
      );
  }
  return null;
}
