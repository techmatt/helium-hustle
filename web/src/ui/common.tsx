// Small shared pieces: resource chips, bars, collapsible sections, amount lists.

import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { type Amounts, type CommandView, type Fx, type HandAct, type HandStep, type LineMath, type ProgressView, type QuestRunView, type QuestView, type SentCredits, type ShortView, type SideQuestView, type View } from '../engine';
import { boredomAmount, capitalize, held, heldSome, intelMult, num, numBelow, percentChange, timeLeft } from '../format';
import { fillParts, panelRow, panelText } from '../panelText';
import { storageGet, storageSet } from '../save';
import { justMoved, pauseOffered } from '../store';
import { Chip } from './icons';
import { inPanelOrder, panelEntries } from './resourceOrder';
import { tip } from './helpText';

/** The unit after a shown amount of ship points. */
export const shipPoints = (shown: string) => (shown === '1' ? 'ship point' : 'ship points');

/** (526) "You send your last N credits to Earth…", the ship points on hover; nothing when none went. */
export function LastCredits({ sent, testid }: { sent: SentCredits | null | undefined; testid: string }) {
  if (!sent) return null;
  const [n, points] = [held(sent.credits), heldSome(sent.points)];
  return (
    <p data-testid={testid}>
      <span {...tip(panelText('retirement.last_credits_points', { points, ship_points: shipPoints(points) }))}>
        <PanelLine id="retirement.last_credits" vars={{ n, credits: n === '1' ? 'credit' : 'credits' }} />
      </span>
    </p>
  );
}

/** A panel's intro or help line (content/panels.json), placeholders filled by text or nodes
 * (a chip). Renders the bare text: the caller's element gives it its class. */
export function PanelLine({ id, vars }: { id: string; vars?: Record<string, ComponentChildren> }) {
  return <>{fillParts<ComponentChildren>(panelRow(id).text, vars)}</>;
}

/** Every panel's and takeover's header (Matt, Dec 20; 415): one row, **Title** · its help
 * line (a `content/panels.json` row, `help` its id; none on the Menu), then an optional stat
 * chip (Research, Earth Tech, Cortex, Achievements only), then optional right-side controls
 * (`children`). Nothing here repeats the left resource panel or the bottom bar. */
export function PanelHeader({
  title,
  help,
  vars,
  chip,
  chipTip,
  children,
}: {
  title: ComponentChildren;
  help?: string;
  vars?: Record<string, ComponentChildren>;
  chip?: ComponentChildren;
  chipTip?: string;
  children?: ComponentChildren;
}) {
  return (
    <div class="panel-head" data-testid="panel-head">
      <h2>{title}</h2>
      {help && (
        <span class="panel-help muted" data-testid="panel-help">
          <span class="panel-help-sep" aria-hidden="true">
            ·{' '}
          </span>
          <PanelLine id={help} vars={vars} />
        </span>
      )}
      {chip != null && chip !== false && (
        <span class="panel-chip" data-testid="panel-chip" {...tip(chipTip)}>
          {chip}
        </span>
      )}
      {children != null && children !== false && <span class="panel-controls">{children}</span>}
    </div>
  );
}

/** A resource's chip, its name as the tooltip. */
export function ResChip({ v, id, size }: { v: View; id: string; size?: number }) {
  return <Chip id={id} title={name(v, id)} size={size} />;
}

/** The icon of the ideology axis whose boredom tool the figure beside it is (its chip), with
 * what its rank does to it on hover. `bare`: no percentage, for a figure the rank scales twice
 * (Theorize's Science, as a tool and as Science: the figure's own hover has both). Nothing until
 * Ideologies opens. */
export function AxisMark({ v, axis, bare = false }: { v: View; axis: string; bare?: boolean }) {
  if (!navShown(v, 'ideologies')) return null;
  const m = v.ideology.find((a) => a.axis === axis)?.tool;
  return (
    <span class="axis-mark" data-axis-mark={axis}>
      <Chip id={axis} title={panelText('cards.scaled_by', { axis: capitalize(axis), share: m !== undefined && !bare ? ` (${percentChange(m)})` : '' })} size={14} />
    </span>
  );
}

/** A view's "Hide completed" checkbox (Research, Projects): kept per browser under `key`
 * (a UI preference like the Programs mode, not game state, so it outlives reloads, runs
 * and resets). Something completed while the view is open stays shown until the player
 * leaves the view (the component unmounts). `shows(id, done)`: whether a card shows. */
export function useHideCompleted(key: string, byDefault: boolean) {
  const [hide, setHide] = useState(() => {
    const s = storageGet(key);
    return s === null ? byDefault : s === '1';
  });
  // Ids seen not yet completed during this visit to the view.
  const open = useRef(new Set<string>());
  const set = (on: boolean) => {
    // Ticking it hides everything completed, this visit's too.
    open.current.clear();
    setHide(on);
    // A private window may refuse storage: the setting still applies for now.
    storageSet(key, on ? '1' : '0');
  };
  const shows = (id: string, done: boolean): boolean => {
    if (!done) {
      open.current.add(id);
      return true;
    }
    return !hide || open.current.has(id);
  };
  const box = (
    <label class="hide-completed" data-testid="hide-completed">
      <input type="checkbox" checked={hide} onChange={(e) => set((e.target as HTMLInputElement).checked)} /> <PanelLine id="projects.hide_completed" />
    </label>
  );
  return { shows, box };
}

/** Whether a resource going up is bad news (Boredom): its rates read the other way round. */
export function risingIsBad(id: string): boolean {
  return id === 'boredom';
}

/** A quest's mechanics text, apart from its narrative in the mechanics style (the UI font
 * one size smaller on a faint warm tint, each line led by its label (`MechKey`);
 * docs/rulings/story-ui.md, *Quest mechanics text*): its goal (the same "Goal:" done or not: a ✓
 * on the card's title says it) and what completing it does; or a one-off event's effect.
 * `children` (a progress bar, sub-objectives) sit under the goal. */
export function Mechanics({
  goal,
  reward,
  effect,
  children,
}: {
  goal?: string;
  reward?: string;
  /** A one-off event's: what it does. */
  effect?: string;
  children?: ComponentChildren;
}) {
  if (!goal && !reward && !effect) return null;
  const line = (of: MechKind, text: string) => (
    <span class={`mech-line mech-${of}`}>
      <MechKey of={of} /> {text}
    </span>
  );
  return (
    <span class="mechanics" data-testid="mechanics">
      {goal && line('goal', goal)}
      {children}
      {reward && line('reward', reward)}
      {effect && line('effect', effect)}
    </span>
  );
}

const MECH_LABEL = { goal: 'Goal', reward: 'Reward', effect: 'Effect' };
type MechKind = keyof typeof MECH_LABEL;

/** A mechanics line's label, colon included: "Goal:" in the quest amber and "Reward:" in the gains'
 * green, both bold (578, Matt); "Effect:" small and muted. */
export function MechKey({ of }: { of: MechKind }) {
  return <span class={`mech-key is-${of}`}>{MECH_LABEL[of]}:</span>;
}

/** A side quest's name without its number ("2.i — Electric Sheep"). */
export function sideQuestName(q: SideQuestView): string {
  const number = `${q.beat} — `;
  return q.title.startsWith(number) ? q.title.slice(number.length) : q.title;
}

/** An adversary card's chip: whether it is here. */
export function AdvStatus({ active }: { active: boolean }) {
  return <span class={`adv-status adv-${active ? 'active' : 'away'}`}>{active ? 'Active' : 'Away'}</span>;
}

/** The main quest in the quest box (Right.tsx): its title, its goal as one plain line in
 * the UI font, and its progress; no reward, no how-to steps (Matt, docs/rulings/story-ui.md,
 * *Quest mechanics text*). */
export function Quest({ v }: { v: View }) {
  const q = v.quest;
  if (!q) return null;
  return (
    <div class="quest" data-testid="quest" data-quest={q.id}>
      <div class="quest-title">
        <QuestTitle q={q} />
      </div>
      <div class="quest-goal" data-testid="quest-goal">
        {q.goal}
      </div>
      <QuestProgress q={q} />
    </div>
  );
}

/** The main quest's place while there is none (609, the view's `no_quest`): one plain line, how long
 * until the swarm comes or that the story is to be continued. */
export function NoQuest({ v }: { v: View }) {
  if (v.no_quest === 'story_over') return <PanelLine id="quests.story_over" />;
  if (v.no_quest !== 'swarm_coming') return null;
  return <PanelLine id="quests.swarm_coming" vars={{ time: timeLeft(v.saga.days_left ?? 0, v.saga.days_per_year) }} />;
}

/** The main-story quest's title, with its sub-objective count when it has some. */
export function QuestTitle({ q }: { q: QuestView }) {
  const subs = q.sub_objectives;
  return (
    <>
      {q.title}
      {subs.length > 0 && ` [${subs.filter((x) => x.done).length}/${subs.length}]`}
    </>
  );
}

/** What the player did by hand, as a `panels.json` row's id. */
export const HAND_TEXT: Record<HandAct, string> = {
  program: 'achievements.hand_program',
  load: 'achievements.hand_load',
  processors: 'achievements.hand_processors',
  variable: 'achievements.hand_variable',
  building: 'achievements.hand_building',
  running: 'achievements.hand_running',
  land: 'achievements.hand_land',
  research: 'achievements.hand_research',
  fund: 'achievements.hand_fund',
  atlas: 'achievements.hand_atlas',
  cipher: 'achievements.hand_cipher',
  earth_tech: 'achievements.hand_earth_tech',
  chorus_tech: 'achievements.hand_chorus',
  talents: 'achievements.hand_talents',
  launch: 'achievements.hand_launch',
  pads: 'achievements.hand_pads',
  loading_priority: 'achievements.hand_loading_priority',
  mass_driver: 'achievements.hand_mass_driver',
  retire: 'achievements.hand_retire',
  reserve: 'achievements.hand_reserve',
};

/** What ended a hands-free run, when, and that the next can be one: the marker's hover (532). */
export function handRunText(step: HandStep): string {
  return panelText('achievements.run_ended_why', { what: panelText(HAND_TEXT[step.what]), day: step.day });
}

/** Each standing of a run toward such a quest, but `by_hand`, as a `panels.json` row's id. */
const RUN_TEXT: Record<Exclude<QuestRunView['standing'], 'by_hand'>, string> = {
  counts: 'quests.run_counts',
  before_quest: 'quests.run_before_quest',
  locked: 'quests.run_locked',
  not_yet: 'quests.run_not_yet',
  no_startup: 'quests.run_no_startup',
  not_loaded: 'quests.run_not_loaded',
};

const NEEDS_TEXT: Record<NonNullable<QuestRunView['needs']>, string> = {
  save_over: 'quests.run_first_day_save_over',
  load: 'quests.run_first_day_load',
  mark: 'quests.run_first_day_mark',
  mark_load: 'quests.run_first_day_mark_load',
  save_mark: 'quests.run_first_day_save_mark',
  write: 'quests.run_first_day_write',
  startup: 'quests.run_needs_startup',
  save: 'quests.run_needs_save',
};

/** (564) Under a quest done in one hands-free run on the startup program: whether this run
 * counts, or why it can't and that a later one can; `before_quest`'s sentence stands alone (595). */
function QuestRun({ run }: { run: QuestRunView }) {
  const text = run.standing === 'by_hand' ? handRunText(run.ended!) : panelText(RUN_TEXT[run.standing]);
  return (
    <div class={`quest-run${run.standing === 'counts' ? '' : ' is-out'}`} data-testid="quest-run" data-standing={run.standing}>
      {run.standing === 'counts' ? '✓' : run.standing === 'not_yet' ? '○' : '✗'} {text}
      {run.needs && ` ${panelText(NEEDS_TEXT[run.needs])}`}
    </div>
  );
}

/** After a wave's strength, how intel raised it (599, Matt): "(130 × 1.05 from intel)", kept whole, so
 * it goes to the line below where there is no room. Nothing at rank 0. */
export function FromIntel({ base, mult }: { base: Fx | number; mult: Fx }) {
  if (Number(mult) <= 1) return null;
  return (
    <>
      {' '}
      <span class="from-intel" data-testid="from-intel">
        {panelText('space.from_intel', { base: num(base, 0), mult: intelMult(mult) })}
      </span>
    </>
  );
}

/** The main-story quest's progress: its bar, or its sub-objectives, and whether this run counts
 * where the goal takes a hands-free one (564). Busy Skies' target says what intel did to it (599). */
export function QuestProgress({ q }: { q: QuestView }) {
  const subs = q.sub_objectives;
  return (
    <>
      {q.progress && subs.length === 0 && (
        <ProgressBar p={q.progress} />
      )}
      {q.progress && q.intel && (
        <p class="small muted" data-testid="quest-intel">
          {panelText('battle.wave_row', { wave: 1 })} ≈ {num(q.progress.target)}
          <FromIntel base={q.intel.base} mult={q.intel.mult} />
        </p>
      )}
      {subs.map((x) => (
        <div key={x.id} class={`sub ${x.done ? 'done' : ''}`}>
          {x.done ? '✓' : '○'} {x.label}
          {!x.done && x.progress && (
            <span class="muted">
              {' '}
              {numBelow(x.progress.now, x.progress.target)} / {num(x.progress.target)}
            </span>
          )}
        </div>
      ))}
      {q.run && <QuestRun run={q.run} />}
    </>
  );
}

/** A fill bar; `frac` is clamped to 0..1. */
export function Bar({ frac, tone = 'green', label }: { frac: number; tone?: string; label?: string }) {
  const f = Math.max(0, Math.min(1, Number.isFinite(frac) ? frac : 0));
  return (
    <span class={`bar bar-${tone}`}>
      <span class="fill" style={{ width: `${f * 100}%` }} />
      {label !== undefined && <span class="bar-label">{label}</span>}
    </span>
  );
}

/** A quest's progress toward its target, labeled `now / target` (short of it, never shown
 * equal: numBelow). */
export function ProgressBar({ p }: { p: ProgressView }) {
  return <Bar frac={Number(p.now) / Number(p.target)} label={`${numBelow(p.now, p.target)} / ${num(p.target)}`} />;
}

/** Boredom against its cap (the status bar). `full`: shown at the cap
 * (a forced retirement's summary over its last day, which stood just under it). */
export function BoredomBar({ v, full = false }: { v: View; full?: boolean }) {
  // Act 1 has no cap (288): a plain number, nothing that reads as a threat.
  if (v.boredom.cap === null) {
    return (
      <span class="status-boredom-plain" data-testid="boredom-plain">
        {boredomAmount(v.boredom.amount)}
      </span>
    );
  }
  const amount = full ? v.boredom.cap : v.boredom.amount;
  return <Bar frac={Number(amount) / Number(v.boredom.cap)} tone="red" label={`${boredomAmount(amount)} / ${num(v.boredom.cap)}`} />;
}

/** How long an open section must be on screen before its unread items count as read. */
const READ_MS = 1000;

/** A header that folds its body; open by default. With `unread`, the header carries an
 * unread count (like unread mail), and `onRead` runs once the section has been open and on
 * screen, with the page visible, for about a second; a folded section keeps its count. */
export function Section({
  title,
  children,
  open: initial = true,
  dark = false,
  testid,
  unread = 0,
  onRead,
  onToggle,
  cls = '',
}: {
  title: ComponentChildren;
  children: ComponentChildren;
  open?: boolean;
  /** An extra class on the section (layout hooks). */
  cls?: string;
  dark?: boolean;
  testid?: string;
  unread?: number;
  onRead?: () => void;
  /** Told each fold or unfold (a caller that keeps the state beyond this mount). */
  onToggle?: (open: boolean) => void;
}) {
  const [open, setOpenState] = useState(initial);
  const setOpen = (o: boolean) => {
    setOpenState(o);
    onToggle?.(o);
  };
  const body = useRef<HTMLDivElement>(null);
  const [onScreen, setOnScreen] = useState(false);
  const read = useRef(onRead);
  read.current = onRead;
  const tracks = onRead !== undefined;
  useEffect(() => {
    const el = body.current;
    if (!open || !tracks || !el) {
      setOnScreen(false);
      return;
    }
    const io = new IntersectionObserver(([e]) => setOnScreen(e.isIntersecting));
    io.observe(el);
    return () => io.disconnect();
  }, [open, tracks]);
  const pending = open && onScreen && unread > 0;
  useEffect(() => {
    if (!pending) return;
    // Seen time counts only while the page is visible.
    let seenMs = 0;
    const step = 250;
    const t = window.setInterval(() => {
      if (document.visibilityState === 'visible') seenMs += step;
      if (seenMs >= READ_MS) {
        clearInterval(t);
        read.current?.();
      }
    }, step);
    return () => clearInterval(t);
  }, [pending]);
  return (
    <section class={`fold ${dark ? 'fold-dark' : ''} ${cls}`} data-testid={testid} data-unread={tracks ? unread : undefined}>
      <button type="button" class="fold-head" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span class="caret">{open ? '▼' : '▶'}</span> {title}
        {unread > 0 && (
          <span class="unread" {...tip(`${unread} unread`)}>
            {unread}
          </span>
        )}
      </button>
      {open && (
        <div class="fold-body" ref={body}>
          {children}
        </div>
      )}
    </section>
  );
}

/** Measures an element's width. */
export function useWidth<T extends HTMLElement>(): [preact.RefObject<T | null>, number] {
  const ref = useRef<T>(null);
  const [w, setW] = useState(0);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setW(el.clientWidth));
    ro.observe(el);
    setW(el.clientWidth);
    return () => ro.disconnect();
  }, []);
  return [ref, w];
}

/** Whether the nav tile (and so the panel) `id` shows. */
export function navShown(v: View, id: string): boolean {
  return v.nav.some((t) => t.id === id && t.visible);
}

export function name(v: View, id: string): string {
  return v.names[id] ?? id;
}

/** (351) The command row a program line runs: a parameterized command's (Buy, Promote) by
 * its group and target, any other by its id (393: a pad command's whatever good its line names). */
export function lineCommand(v: View, e: { command: string; target?: string | null }): CommandView | undefined {
  return v.commands.find((c) =>
    e.target ? (c.group === e.command && c.target_id === e.target) || (c.pads && c.id === e.command) : c.id === e.command && !c.group,
  );
}

/** A command line's command by name ("Buy Ice"; 351: a grouped command's target's row; 393: a
 * pad line's good after it, "Load Pads Helium-3"). */
export function commandName(v: View, e: { command: string; target?: string | null }): string {
  const c = lineCommand(v, e);
  if (c?.pads && e.target) return `${c.name} ${name(v, e.target)}`;
  return c?.name ?? (e.target ? `${name(v, e.command)} ${name(v, e.target)}` : name(v, e.command));
}

/** A price past its resource's cap is refused even when the stock covers it (267). */
export const needsStorage = (v: View, ids: string[]): string =>
  panelText('resources.needs_storage', { resources: ids.map((r) => name(v, r)).join(' and ') });

/** The small ▲ on a figure something changed, its math on the hover beside it. */
export function ModMark() {
  return (
    <span class="mod-mark" aria-label="modified">
      ▲
    </span>
  );
}

/** Lines like "+5 Energy/day" (`sign` 1) or "−2 Energy/day" (`sign` −1), in the Resources
 * panel's order; an amount something changed (`math`) with its ▲ and breakdown on hover, and one a
 * boredom tool's axis scales (`mark`) with that axis's icon. */
export function FlowLines({
  v,
  amounts,
  sign,
  suffix = '/day',
  math,
  mark,
}: {
  v: View;
  amounts: Amounts;
  sign: 1 | -1;
  suffix?: string;
  math?: Record<string, LineMath>;
  mark?: { res: string; axis: string };
}) {
  return (
    <>
      {panelEntries(v.resources, amounts).map(([res, amt]) => {
        const m = math?.[res];
        const how = m && mathText(m, (x) => num(x, 2));
        return (
          <div class={`flow ${sign < 0 ? 'neg' : 'pos'}${how ? ' modified' : ''}`} key={res} data-flow={res} {...tip(how)}>
            <ResChip v={v} id={res} /> {`${sign < 0 ? '−' : '+'}${num(amt, 2)} ${name(v, res)}${suffix}`}
            {how && <ModMark />}
            {mark?.res === res && (
              <>
                {' '}
                <AxisMark v={v} axis={mark.axis} bare />
              </>
            )}
          </div>
        );
      })}
    </>
  );
}

/** What a short source had, never shown equal to what it needed ("needs 150, had 150"
 * for 149.6): floored to two decimals then, or "under" the need. */
function hadText(s: ShortView): string {
  return numBelow(s.had, s.need);
}

/** A shortfall's short form, "needs ⚡2, had 0" (the chip for the resource). */
export function ShortNote({ v, s }: { v: View; s: ShortView }) {
  return (
    <span class="short-note">
      <PanelLine id="resources.short_note" vars={{ resource: <ResChip v={v} id={s.resource} />, need: num(s.need), had: hadText(s) }} />
    </span>
  );
}

/** The share a short building or line ran at, floored (99.6% must not read 100%), the
 * same everywhere it shows: card status, tooltip, breakdown. */
export function ranPercent(ran: Fx): string {
  const p = Math.floor(Number(ran) * 100 + 1e-9);
  return p < 1 ? '<1%' : `${p}%`;
}

/** A shortfall in full words, for tooltips. */
export function shortText(v: View, s: ShortView): string {
  const need = panelText('resources.needed', { need: num(s.need), resource: name(v, s.resource), had: hadText(s) });
  const ran = Number(s.ran) > 0 ? panelText('resources.ran_at', { share: ranPercent(s.ran) }) : panelText('resources.did_not_run');
  return `${s.label} ${ran}: ${need}`;
}

/** A card value's breakdown for its hover (the engine's math, display only): the base, one
 * line per factor naming its source, then the result, each shown by `show`. None for a value
 * nothing modifies. */
export function mathText(m: LineMath, show: (x: Fx) => string, digits = 3): string | undefined {
  if (m.factors.length === 0) return undefined;
  return [
    `${show(m.base)} base`,
    // A negative add (Dream's Gardens, 289) reads "− 0.8", not "+ -0.8".
    ...m.factors.map((f) => {
      const neg = f.add && Number(f.value) < 0;
      const op = f.add ? (neg ? '−' : '+') : '×';
      return `${op} ${num(neg ? -Number(f.value) : f.value, digits)} (${f.label})`;
    }),
    `= ${show(m.value)}`,
  ].join('\n');
}

/** Whether a price's shown math multiplies out to other than its whole-unit price (the
 * engine rounds it: `economy::price`). Display only. */
export function rounded(m: LineMath): boolean {
  const exact = m.factors.reduce(
    (x, f) => (f.add ? x + Number(f.value) : x * Number(f.value)),
    Number(m.base),
  );
  return Math.abs(exact - Number(m.value)) > 1e-6;
}

/** A cost on one wrapping line: each resource's chip (its name on hover) and amount, red
 * where short, in the Resources panel's order; `land`, when given (a building's land), in
 * Land's place there. */
export function CostLine({
  v,
  cost,
  short = [],
  land,
  math,
}: {
  v: View;
  cost: Amounts;
  short?: string[];
  land?: number;
  /** Each price's math (a building's `cost_math`): its hover breaks the price down. */
  math?: Record<string, LineMath>;
}) {
  const items: [string, string][] = Object.entries(cost).map(([res, amt]) => [res, num(amt)]);
  // No land chip for a building that takes none (the Lava-Tube Vault read "0 land").
  if (land !== undefined && land !== 0) items.push(['land', String(land)]);
  return (
    <span class="cost-line">
      {inPanelOrder(v.resources, items, ([res]) => res).map(([res, amt]) => {
        const m = math?.[res];
        const how = m && mathText(m, (x) => num(x), 4);
        return (
          <span
            key={res}
            class={`cost-item${short.includes(res) ? ' short' : ''}${how ? ' modified' : ''}`}
            data-res={res}
            {...tip(how ? `${name(v, res)}\n${how}${rounded(m) ? ` ${panelText('resources.rounded')}` : ''}` : name(v, res))}
          >
            <ResChip v={v} id={res} /> {amt}
          </span>
        );
      })}
    </span>
  );
}

/** (475, Matt) Pause, beside a popup's button that plays on: closes the popup as that button
 * does (`onPause`) and leaves the game paused. Drawn only where that button would play on
 * (`pauseOffered`); the same guards against a click or Enter not meant for it. */
export function PopupPause({ onPause }: { onPause: () => void }) {
  if (!pauseOffered()) return null;
  return (
    <button
      type="button"
      class="big popup-pause"
      data-testid="popup-pause"
      onClick={(e) => {
        // A scene's slide reads on at a click anywhere else on it.
        e.stopPropagation();
        if (e.detail > 0 && justMoved()) return;
        onPause();
      }}
      onKeyDown={(e) => {
        if (e.key === 'Enter' && (e.repeat || justMoved())) e.preventDefault();
      }}
    >
      Pause
    </button>
  );
}

/** Whether a key press is the popup's Pause button's own (reached with Tab). */
export function onPopupPause(e: Event): boolean {
  return !!(e.target as Element | null)?.closest?.('.popup-pause');
}

/** The card's own controls, which keep their jobs inside a clickable card. */
const CONTROLS = 'button, a, input, select, textarea, label';

/** Props that make a card the button for its action (building and research cards): a click
 * anywhere but its own controls calls `buy(times)` (Shift: `shiftTimes`), as do Enter and
 * space when the card has keyboard focus. `buy` must read the engine's view at call time,
 * not a render's, so two quick clicks count twice and never more. */
export function cardButton(buy: (times: number) => void, shiftTimes = 1) {
  return {
    role: 'button' as const,
    tabIndex: 0,
    onClick: (e: MouseEvent) => {
      if ((e.target as HTMLElement).closest(CONTROLS)) return;
      // The second click of a double-click on a story's OK or the summary's Continue lands
      // on whatever slid under the pointer: not a buy. (Pointer clicks only: a click with
      // no pointer behind it, detail 0, was aimed.)
      if (e.detail > 0 && justMoved()) return;
      buy(e.shiftKey ? shiftTimes : 1);
    },
    // A mouse press neither focuses the card nor selects text: focus would turn the next
    // space (the pause key) into a second buy, and a double- or Shift-click would select
    // text (its clicks still buy). Tab still focuses it for the keyboard.
    onMouseDown: (e: MouseEvent) => {
      if (!(e.target as HTMLElement).closest(CONTROLS)) e.preventDefault();
    },
    onKeyDown: (e: KeyboardEvent) => {
      if (e.target === e.currentTarget && (e.key === 'Enter' || e.key === ' ')) {
        e.preventDefault();
        e.stopPropagation(); // the space key is also pause
        buy(e.shiftKey ? shiftTimes : 1);
      }
    },
  };
}

/** A short hint on a card that clears itself (why a gray card buys nothing). */
export function useHint(): [string | null, (text: string) => void] {
  const [hint, setHint] = useState<string | null>(null);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const show = (text: string) => {
    setHint(text);
    clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setHint(null), 1800);
  };
  return [hint, show];
}

/** A small "new" accent: rendered as a class on the element it marks. */
export function freshClass(fresh: Set<string>, key: string): string {
  return fresh.has(key) ? ' is-new' : '';
}
