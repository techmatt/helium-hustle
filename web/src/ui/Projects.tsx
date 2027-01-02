// The Projects panel: each unlocked project's card, its funding steps (held buttons
// repeat) and progress. Shows what the view has.

import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import type { ProjectView, View } from '../engine';
import { daysText, num, numBelow } from '../format';
import { act, justMoved, seen, store, type Store } from '../store';
import { HIDE_COMPLETED_PROJECTS_KEY } from '../storageKeys';
import { Bar, PanelHeader, PanelLine, ResChip, Section, freshClass, name, useHideCompleted } from './common';
import { EffectGroups } from './effectLines';
import { panelEntries } from './resourceOrder';
import { projectArt } from './cardArt';
import { ScopeIcon } from './icons';
import { tip } from './helpText';
import { projectGroups } from './pickerGroups';
import { color } from './EarthTechNode';
import { FleetMix, ShipColor } from './FleetMix';
import { panelText } from '../panelText';
import { Reserves } from './Reserves';

export function Projects({ s }: { s: Store }) {
  const v = s.view;
  // The screen's groups (`projectGroups`: Global, Ships, Forever in the engine's order;
  // shared with Blocks' Fund dropdown, 402). Timelines go unnamed until the swarm's reveal:
  // nothing upcoming is telegraphed (ui.md). A group's note is for special behavior only:
  // Global has none (353), nor Forever (558: its cards say it).
  const notes: Record<string, string> = { ships: panelText('projects.scope_ships') };
  const groups: [string, (p: ProjectView) => boolean, string, string | null][] = projectGroups(v).map(([k, member, title]) => [k, member, title, notes[k] ?? null]);
  // Finished one-offs show as done cards unless hidden (the default).
  const hide = useHideCompleted(HIDE_COMPLETED_PROJECTS_KEY, true);
  // 613: once the Power Export Treaty sells energy past its cap, the switch's hover says projects get none.
  const excessHint = [panelText('projects.excess_hint'), ...v.excess_sales.map((x) => panelText('projects.excess_sold', x))].join(' ');
  return (
    <div class="panel" data-panel="projects">
      <PanelHeader title="Projects" help="projects.intro">
        {/* 299: one global switch, on by default, kept through retirements and falls; in the
            header beside Hide completed since 415. */}
        <label class="hide-completed" {...tip(excessHint)} data-testid="projects-excess">
          <input
            type="checkbox"
            checked={v.excess_to_projects}
            onChange={() => act({ type: 'set_excess_funding', on: !v.excess_to_projects })}
          />{' '}
          <PanelLine id="projects.excess" />
        </label>
        {hide.box}
      </PanelHeader>
      <Reserves v={v} />
      {!v.projects.some((p) => p.unlocked) && (
        <p class="muted hint">
          <PanelLine id="projects.empty" />
        </p>
      )}
      {groups.map(([group, member, title, note]) => {
        // What can be funded now, and finished one-offs unless hidden; never a locked card
        // (ui.md) but one (437, Matt): a faction project opened this timeline whose funding
        // the run's rank locks (the engine's `fund_text` is set only once opened).
        const items = v.projects.filter((p) => member(p) && (p.unlocked || p.completed || p.fund_text !== null) && hide.shows(p.id, p.completed && !p.unlocked));
        if (items.length === 0) return null;
        const ships = group === 'ships';
        return (
          <Section key={group} title={`${title} (${items.length})`} dark testid={`projects-group-${group}`}>
            {ships && <FleetMix m={v.fleet_mix} />}
            {note && <p class="muted small">{note}</p>}
            <div class={ships ? 'cards' : 'cards wide'}>
              {items.map((p) => (
                <Project key={p.id} v={v} p={p} fresh={s.fresh} />
              ))}
            </div>
          </Section>
        );
      })}
    </div>
  );
}

// Holding a funding −/+ keeps stepping: one step on press, repeating after HOLD_DELAY_MS
// every HOLD_EVERY_MS; held past HOLD_FAST_MS each repeat is 5 steps, past HOLD_FASTER_MS 10.
const HOLD_DELAY_MS = 400;
const HOLD_EVERY_MS = 100;
const HOLD_FAST_MS = 1500;
const HOLD_FASTER_MS = 3000;

/** A button that steps once on press and keeps stepping while held. `step(n)` takes `n`
 *  steps and returns false at its bound (0 or the cap), which ends the hold. */
function HoldButton({ disabled, step, children }: { disabled: boolean; step: (n: number) => boolean; children: ComponentChildren }) {
  const [timer] = useState<{ id?: number; t0: number }>({ t0: 0 });
  const stop = () => {
    if (timer.id !== undefined) window.clearTimeout(timer.id);
    timer.id = undefined;
  };
  const tick = () => {
    const held = performance.now() - timer.t0;
    const n = held >= HOLD_FASTER_MS ? 10 : held >= HOLD_FAST_MS ? 5 : 1;
    timer.id = step(n) ? window.setTimeout(tick, HOLD_EVERY_MS) : undefined;
  };
  const down = (e: PointerEvent) => {
    // Not a press landing just after a modal moved (App's click guard sees only clicks).
    if (e.button !== 0 || justMoved()) return;
    stop();
    // Captured, the press stays the button's when a step moves it (a card's line coming
    // or a row of cards reflowing): it ends on release, not because the button slid away
    // under a still pointer (122: a hold from 0 gave one step).
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    timer.t0 = performance.now();
    if (step(1)) timer.id = window.setTimeout(tick, HOLD_DELAY_MS);
  };
  useEffect(() => stop, []);
  return (
    <button
      type="button"
      class="tiny"
      disabled={disabled}
      onPointerDown={down}
      onPointerUp={stop}
      onPointerCancel={stop}
      onLostPointerCapture={stop}
      // A click no pointer press began (keyboard, assistive tech, a script's click()) steps
      // once; a mouse or touch click's step already came on its press.
      onClick={(e) => e.detail === 0 && step(1)}
    >
      {children}
    </button>
  );
}

/** The Max button's hover: the most a day the project takes of a cost, and what raises it (499). */
function maxHow(p: ProjectView, max: string): string {
  return [panelText('projects.max_rate', { max: num(max) }), ...p.max_factors.map((f) => `+${num((Number(f.value) - 1) * 100)}%: ${f.label}`)].join('\n');
}

/** A project's card. A Ships-group one is `compact` on every surface (299): the class, its
 * ship's picture (480), its color and what it beats (542), how many built this timeline and the funding rows, with no
 * effect lines. `readOnly` (401, a program row's hover card; 423, an Ideologies milestone's): no funding
 * buttons, and no Locked line (the hover card adds its own); one not open yet lists its costs. */
export function Project({ v, p, fresh, readOnly = false, noRanks = false }: { v: View; p: ProjectView; fresh: Set<string>; readOnly?: boolean; noRanks?: boolean }) {
  const key = `project:${p.id}`;
  const compact = p.group === 'ships';
  // Moves the rate by `by` (clamped to 0..max); false once it sits at that bound.
  const step = (res: string, by: number): boolean => {
    // From the engine's rate now, not this render's: quick clicks and held repeats must each count.
    const cur = store.view.projects.find((x) => x.id === p.id) ?? p;
    const now = Number(cur.rates[res] ?? '0');
    const max = Number(cur.max_rates[res] ?? '0');
    const next = Math.max(0, Math.min(max, now + by));
    // Six places, as the engine reads a number: float sums of a max like 1.666667 carry
    // more (0.6666669999999999), which it refuses.
    if (next !== now && !act({ type: 'set_project_rate', project: p.id, resource: res, rate: next.toFixed(6) })) return false;
    return next > 0 && next < max;
  };
  const locked = !p.unlocked && !p.completed;
  // 437: the one locked card the panel draws (opened this timeline, under the funding
  // rank): its progress shows, with no rate and no buttons.
  const held = locked && !readOnly && p.fund_text !== null;
  // Funded by a set rate, or (299) fed by the last day's excess production.
  const fromExcess = Object.values(p.excess_rates).some((r) => Number(r) > 0);
  const funded = p.unlocked && (Object.values(p.rates).some((r) => Number(r) > 0) || fromExcess);
  const state = p.completed && !p.unlocked ? ' done' : locked ? ' locked' : '';
  const art = projectArt(p.id);
  return (
    <div class={`card project${compact ? ' compact' : ''}${p.ship?.color ? ' fleet-card' : ''}${state}${freshClass(fresh, key)}`} style={p.ship?.color ? { '--fleet': color(p.ship.color.id) } : undefined} data-id={p.id} onMouseEnter={readOnly ? undefined : () => seen(key)}>
      <div class="card-head">
        <h3>{p.name}</h3>
        {p.completed && !p.repeatable && <span class="ok">✓ Complete</span>}
        {/* 352: only a project kept past a timeline's end is tagged (the engine's `keep`). */}
        {!compact && <ScopeIcon keep={p.keep} line={panelText('projects.kept')} />}
      </div>
      {/* 334: the building card's layout. The picture sits under the title beside the
          effect lines (full sentences) and the status; the description runs the card's full
          width below them, then the funding rows. */}
      <div class="card-body">
        {art && <img class="card-art" src={art} alt="" width={96} height={96} draggable={false} />}
        <div class="card-text">
          {compact && p.description && <p class="desc">{p.description}</p>}
          {p.ship && <ShipColor ship={p.ship} short={v.fleet_mix?.short ?? []} />}
          {/* 357 (Matt): before its first completion, one "When completed:" heading over its
              effects as bullets. (552) A repeatable one's stay what one completion gives, so
              after its first they stand under "Each completion:". */}
          {!compact && (p.completions === 0 || p.repeatable) && p.effects.length > 0 && (
            <div class="effect-heading" data-testid="project-when-completed">
              <PanelLine id={p.completions === 0 ? 'projects.when_completed' : 'projects.each_completion'} />
            </div>
          )}
          {!compact && <EffectGroups v={v} groups={p.effects} sentences bullets={p.completions === 0 || p.repeatable} />}
          {/* 437: a faction project opened this timeline says both ranks, and the player's
              own while under the funding rank (locked then), in the milestone hover's words. */}
          {locked && !readOnly && !p.fund_text && <p class="muted small">{panelText('programs.card_locked', { why: p.unlock_text })}</p>}
          {p.fund_text && !noRanks && (p.unlocked || locked) && (
            <p class="muted small" data-testid="project-fund-rank">
              {p.fund_text}
            </p>
          )}
          {compact ? (
            <p class={`small${p.completions > 0 ? ' ok' : ' muted'}`} data-testid="ship-built"><PanelLine id="projects.built" vars={{ count: p.completions }} />
            </p>
          ) : (
            p.repeatable &&
            p.completions > 0 && (
              <p class="ok small">
                Completed {p.completions} {p.completions === 1 ? 'time' : 'times'}
              </p>
            )
          )}
          {/* 558 (Matt): said on the card itself, hover cards included, before anything is paid. */}
          {p.one_timeline && (
            <p class="small one-timeline" data-testid="project-one-timeline">
              <PanelLine id="projects.one_timeline" />
            </p>
          )}
          {/* Always there on a card that can be funded, so the first step doesn't grow the
              card and move its rows (and the button being pressed) down. */}
          {p.unlocked && (
            <p class="muted small" data-testid="project-status">
              {!funded
                ? panelText('projects.not_funded')
                : p.days_to_done !== null
                ? panelText('projects.done_in', { time: daysText(p.days_to_done) })
                : p.starved
                  ? (
                      // 297: the resource the stock supplies none of, by name.
                      p.held.includes(p.starved) ? (
                        <PanelLine id="projects.stalled_reserve" vars={{ resource: <ResChip v={v} id={p.starved} />, name: name(v, p.starved) }} />
                      ) : (
                        <PanelLine id="projects.stalled" vars={{ resource: <ResChip v={v} id={p.starved} />, is_not: name(v, p.starved) }} />
                      )
                    )
                  : panelText('projects.not_all_funded')}
            </p>
          )}
        </div>
      </div>
      {!compact && p.description && <p class="desc project-desc">{p.description}</p>}
      {/* 423: a read-only card of a project not open yet (a milestone's or a program row's
          hover) has no funding rows: its costs on one line. */}
      {readOnly && locked && (
        <p class="small proj-cost" data-testid="project-cost">
          Costs:{' '}
          <span class="cost-line">
            {panelEntries(v.resources, p.costs).map(([res, cost]) => (
              <span class="cost-item" key={res}>
                <ResChip v={v} id={res} /> {num(cost)}
              </span>
            ))}
          </span>
        </p>
      )}
      {(p.unlocked || held) &&
        panelEntries(v.resources, p.costs).map(([res, cost]) => {
          const got = p.progress[res] ?? '0';
          const rate = p.rates[res] ?? '0';
          const max = p.max_rates[res] ?? '0';
          const actual = p.actual_rates[res] ?? rate;
          const short = Number(rate) > 0 && Number(actual) < Number(rate);
          const excess = p.excess_rates[res];
          // 409: a line paid in full draws nothing until the next completion empties it (its
          // rate is kept for then): a plain mark in place of its rate and buttons.
          const full = p.funded.includes(res);
          return (
            <div class="proj-row" key={res}>
              <span class="proj-res">
                <ResChip v={v} id={res} /> {name(v, res)}
              </span>
              {/* 299: what excess production added on the last day, under its bar (the row's
                  grid keeps its columns). */}
              <div class="proj-bar">
                <Bar frac={Number(got) / Number(cost)} label={`${numBelow(got, cost)} / ${num(cost)}`} />
                {!full && !held && excess && Number(excess) > 0 && (
                  <span class="proj-excess ok small" data-testid="project-excess" {...tip(panelText('projects.from_excess_help'))}><PanelLine id="projects.from_excess" vars={{ excess: num(excess) }} /></span>
                )}
              </div>
              {held ? (
                <span class="proj-rate" />
              ) : full ? (
                <span class="proj-rate proj-funded ok" data-testid="project-funded">
                  ✓ Funded
                </span>
              ) : short ? (
                <span class="proj-rate" data-short {...(p.short_percents[res] !== undefined ? tip(panelText(p.held.includes(res) ? 'projects.reserve_short' : 'projects.stock_short', { resource: name(v, res), percent: num(p.short_percents[res]) })) : {})}>
                  <span class="neg">{num(actual)}</span> / {num(rate)} per day
                </span>
              ) : (
                <span class={`proj-rate${Number(rate) > 0 ? ' ok' : ''}`}>{num(rate)}/day</span>
              )}
              {!readOnly && (full || held) && (
                // Unseen stand-ins hold the buttons' columns, so this row's bar keeps the
                // width of the card's other rows (each row is its own grid).
                <>
                  {['−', '+', 'Max'].map((t) => (
                    <button key={t} type="button" class="tiny proj-gap" disabled tabIndex={-1} aria-hidden="true">
                      {t}
                    </button>
                  ))}
                </>
              )}
              {!readOnly && !full && !held && (
                <>
                  <HoldButton disabled={Number(rate) <= 0} step={(n) => step(res, -n)}>
                    −
                  </HoldButton>
                  <HoldButton disabled={Number(rate) >= Number(max)} step={(n) => step(res, n)}>
                    +
                  </HoldButton>
                  <button type="button" class="tiny" {...tip(maxHow(p, max))} onClick={() => step(res, Number(max))}>
                    Max
                  </button>
                </>
              )}
            </div>
          );
        })}
    </div>
  );
}
