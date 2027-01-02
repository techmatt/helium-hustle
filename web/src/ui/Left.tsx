// Left column: title, nav grid, speed controls, Resources, Ideology and the Adversaries
// tracker (the scene picture sits at the right panel's foot: Right.tsx).

import { Fragment, type ComponentChildren } from 'preact';
import type { CortexView } from '../engine';
import { speedsOffered } from '../clock';
import { boredomRate, capitalize, compact, held, num, perDay, signed } from '../format';
import { BATTLE_SPEEDS, type BattleSpeed, battleNow, navHasNews, playerSetSpeed, seen, setBattleSpeed, type Store } from '../store';
import { useEffect, useRef, useState } from 'preact/hooks';
import { Breakdown } from './Breakdown';
import { Section, navShown, risingIsBad, PanelLine } from './common';
import { RateCell, isCapped, surplusUsed } from './rates';
import { AdversaryTracker } from './adversaries';
import { Chip, NavIcon } from './icons';
import { HackedMark } from './Processors';
import { navSlots } from './navSlots';
import { DOT_TEXT, shortOfFuelText, tileFlags } from './padState';
import { resHelp, tip, buttonTip } from './helpText';
import { planWaitText } from './planWait';
import { FIRST_GROUP } from './resourceOrder';
import { panelText } from '../panelText';

/** The Resources panel's two groups: `FIRST_GROUP` (resourceOrder.ts, the order every card's
 * resource list follows), then every other resource in the engine's order. */
function resourceGroups<R extends { id: string }>(shown: R[]): R[][] {
  const first = FIRST_GROUP.flatMap((id) => shown.filter((r) => r.id === id));
  const rest = shown.filter((r) => !FIRST_GROUP.includes(r.id));
  return [first, rest].filter((g) => g.length > 0);
}

/** A Game Speed button's tip (415): pause names Space; a speed names its key, the inverse of
 * App.tsx's `keySpeed` (keys 1-9 pick `game_speeds[1..9]`), when it has one. */
function speedTip(speeds: readonly number[], sp: number): string {
  if (sp === 0) return panelText('speed.pause');
  const key = speeds.indexOf(sp);
  const text = panelText('speed.days', { count: sp, days: sp === 1 ? 'day' : 'days' });
  return key >= 1 && key <= 9 ? panelText('speed.key', { speed: text, key }) : text;
}

/** The same during an arrival wave's battle (612). */
const battleTip = (sp: BattleSpeed): string => panelText(sp === 0 ? 'speed.pause' : sp === 1 ? 'speed.battle_1' : 'speed.battle_3');

/** The speed bar: the game's speeds, or while an arrival wave is fought on screen the battle's
 * own (612, Matt). */
function SpeedBar({ s }: { s: Store }) {
  const v = s.view;
  const battle = battleNow(s);
  const buttons = battle
    ? BATTLE_SPEEDS.map((sp) => ({ sp, on: s.battleSpeed === sp, says: battleTip(sp), pick: () => setBattleSpeed(sp) }))
    : speedsOffered(v).map((sp) => ({ sp, on: s.speed === sp, says: speedTip(v.game_speeds, sp), pick: () => playerSetSpeed(sp) }));
  return (
    <div class="speed" data-testid="speed-bar" data-for={battle ? 'battle' : 'game'}>
      <div class="label"><PanelLine id={battle ? 'speed.battle' : 'speed.title'} /></div>
      <div class="speeds" id="speeds" role="group" aria-label="Speed">
        {buttons.map((b) => (
          <button type="button" key={b.sp} data-speed={b.sp} aria-pressed={b.on} {...buttonTip(b.says)} onClick={b.pick}>
            {b.sp === 0 ? '❚❚' : `${b.sp}x`}
          </button>
        ))}
      </div>
    </div>
  );
}

/** Below this window height Ideology starts folded, so a late career's column fits
 * without scrolling (at 768 px it was about one row over); a click opens it. */
const IDEOLOGY_OPEN_MIN_HEIGHT = 800;

export function Left({
  s,
  panel,
  open,
}: {
  s: Store;
  /** The panel shown, or the open takeover. */
  panel: string;
  open: (id: string) => void;
}) {
  const v = s.view;
  // One layout all game (109): two columns, the open tiles packed in content order, no blank
  // cells; a panel that opens takes its place and the utility tiles after it move down.
  const slots = navSlots(v.nav);
  // A tile that turns visible while the column is up (an unlock, a later run reopening a
  // per-run panel) fades in; the tiles shown when it first draws don't. `fading` keeps the
  // class until the tile hides again, so a later render never cuts the fade short.
  const lastShown = useRef<Set<string> | null>(null);
  const fading = useRef(new Set<string>());
  const shown = new Set(v.nav.filter((t) => t.visible).map((t) => t.id));
  if (lastShown.current !== null) for (const id of shown) if (!lastShown.current.has(id)) fading.current.add(id);
  for (const id of fading.current) if (!shown.has(id)) fading.current.delete(id);
  lastShown.current = shown;
  // The tiles' dots (padState.ts). Full pads short of propellant or energy: yellow (140, 405); a
  // "Pick one" Earth Tech upgrade waiting for the player (224): green, as a ready pad.
  const { padReady, padNoCargo, padsNoFuel, etWaiting, cortexPoint, coreFree } = tileFlags(v);
  // 250: the Space tile pulses while scouts are here.
  const scoutsHere = (v.swarm?.scouts.length ?? 0) > 0;
  // The one resource row expanded to its breakdown, if any.
  const [expanded, setExpanded] = useState<string | null>(null);
  // A resource hidden (a new run) closes its breakdown, so it never reopens by itself.
  const expandedShown = v.resources.some((r) => r.visible && r.id === expanded);
  useEffect(() => {
    if (expanded !== null && !expandedShown) setExpanded(null);
  }, [expanded, expandedShown]);
  return (
    <aside class="col-left">
      {/* split-glow (077's pick): HELIUM in ink, HUSTLE in glowing amber, a glowing rule. */}
      <h1 class="title split-glow">
        <span class="lt-a">Helium</span> <span class="lt-b">Hustle</span>
      </h1>
      <nav class="nav-grid" aria-label="Panels">
        {slots.map((t) => (
          <button
            type="button"
            key={t.id}
            class={`nav-tile${panel === t.id ? ' active' : ''}${fading.current.has(t.id) ? ' fresh' : ''}${t.id === 'space' && scoutsHere ? ' nav-pulse' : ''}`}
            data-nav={t.id}
            // No hover (Matt, 349): each view's intro line says what it does. Only a dot
            // shows its words, on the dot itself.
            onClick={() => {
              seen(`nav:${t.id}`);
              open(t.id);
            }}
          >
            <NavIcon id={t.id} />
            {/* A plain title only while the column cuts the name (398, 381's "Achievem…"):
                set or cleared as the pointer enters, so a whole name has no hover (349). */}
            <span
              class="nav-name"
              // 399: audit.mjs reads the name as carried by this hover title.
              data-hover-title={t.name}
              onMouseEnter={(e) => {
                const el = e.currentTarget;
                if (el.scrollWidth > el.clientWidth) el.title = t.name;
                else el.removeAttribute('title');
              }}
            >
              {t.name}
            </span>
            {/* Each dot's words on hovering the dot (349: the tiles' cards, which listed them
                in a "Now" row, are gone). */}
            {navHasNews(t.id) && <span class="dot dot-new" title={panelText('nav.something_new')} />}
            {t.id === 'launch_pads' && padReady && <span class="dot dot-ready" data-testid="pads-ready" aria-label={DOT_TEXT.padReady} {...tip(DOT_TEXT.padReady)} />}
            {t.id === 'launch_pads' && padNoCargo && <span class="dot dot-cargo" data-testid="pads-no-cargo" aria-label={DOT_TEXT.padNoCargo} {...tip(DOT_TEXT.padNoCargo)} />}
            {t.id === 'launch_pads' && padsNoFuel > 0 && <span class="dot dot-fuel" data-testid="pads-no-fuel" aria-label={shortOfFuelText(padsNoFuel)} {...tip(shortOfFuelText(padsNoFuel))} />}
            {t.id === 'earth_lab' && etWaiting && <span class="dot dot-ready" data-testid="et-waiting-dot" aria-label={DOT_TEXT.etWaiting} {...tip(DOT_TEXT.etWaiting)} />}
            {t.id === 'cortex' && cortexPoint && <span class="dot dot-ready" data-testid="cortex-point-dot" aria-label={DOT_TEXT.cortexPoint} {...tip(DOT_TEXT.cortexPoint)} />}
            {t.id === 'chorus' && coreFree && <span class="dot dot-ready" data-testid="chorus-core-dot" aria-label={DOT_TEXT.coreFree} {...tip(DOT_TEXT.coreFree)} />}
          </button>
        ))}
      </nav>
      <SpeedBar s={s} />
      <Section title="Resources" testid="resources">
        <table class="res-table">
          {resourceGroups(v.resources.filter((r) => r.visible)).map((group, gi) => (
          <tbody key={gi} data-res-group={gi}>
            {group.map((r) => {
                const amt = Number(r.amount);
                const cap = r.cap === null ? null : Number(r.cap);
                const full = cap !== null && amt >= cap;
                const empty = amt <= 0;
                // Boredom's rate reads as the status bar shows it (format.ts, boredomRate); its
                // amount and cap compact here only ("1.2K / 2K", 398: a four-digit cap cut
                // every name in the column at 1280). The status bar keeps the full figures.
                const bored = r.id === 'boredom';
                const amount = bored ? compact(r.amount) : held(r.amount);
                let shown = r.cap === null ? amount : `${amount} / ${bored ? compact(r.cap, true) : num(r.cap)}`;
                // The rate is the engine's (tomorrow's). At its
                // cap it reads the surplus the cap throws away, muted and marked; capped
                // Energy's surplus is spare energy, good news: it shows green. Short, it reads
                // the demand left unmet, marked.
                const capped = isCapped(r);
                // The plain rate's text (null when capped, its surplus used, or short), or the text that replaces it.
                let text: string | null = capped || surplusUsed(r) || Number(r.unmet) > 0 ? null : bored ? boredomRate(r.per_day) : perDay(r.per_day);
                if (r.id === 'processors') {
                  shown = `${v.processors - v.processors_free} / ${v.processors}`;
                  // Data Centers short of upkeep: fewer run than are assigned.
                  text = v.processors_running < v.processors - v.processors_free ? panelText('resources.running', { count: v.processors_running }) : panelText('resources.free', { count: v.processors_free });
                }
                // 444 (Matt): its stock goes to Earth every day, so it always read a red 0.
                const flowOnly = r.id === 'earth_tech_points';
                if (flowOnly) shown = '';
                if (r.id === 'land') text = 'free';
                // The next day retires the run: its rates (all 0) say nothing.
                else if (v.retires_next && r.id !== 'processors') text = '—';
                const rate: ComponentChildren = text ?? <RateCell r={r} compact />;
                // 666: those CIPHER holds, greyed beside the name, the one cell with room.
                const hacked = r.id === 'processors' && v.processors_hacked > 0;
                // Boredom rising is bad news: its rate reads the other way round.
                // A rate too small to show reads "0/day", uncolored.
                const rateNum = capped || text === '0/day' ? 0 : Number(r.per_day) * (risingIsBad(r.id) ? -1 : 1);
                const isOpen = expanded === r.id;
                // Processors are counted from buildings, not made or spent: no breakdown.
                const opens = r.id !== 'processors';
                return (
                  <Fragment key={r.id}>
                  <tr
                    data-res={r.id}
                    data-amount={r.amount}
                    // The exact cap for scripts (boredom's shows compact, 398).
                    data-cap={r.cap ?? undefined}
                    class={`res-row${opens ? '' : ' no-breakdown'}${isOpen ? ' open' : ''}${s.fresh.has(`resource:${r.id}`) ? ' is-new' : ''}`}
                    // The name whole, should the column cut it (329): a resource's card
                    // (data-help) names it and wins; a row without one shows this tooltip.
                    {...tip(opens ? panelText('resources.row', { name: r.name }) : r.name)}
                    {...resHelp(r.id)}
                    tabIndex={0}
                    aria-expanded={opens ? isOpen : undefined}
                    onMouseEnter={() => seen(`resource:${r.id}`)}
                    onClick={() => opens && setExpanded(isOpen ? null : r.id)}
                    onKeyDown={(e) => {
                      if (opens && e.key === 'Enter') {
                        e.preventDefault();
                        e.stopPropagation();
                        setExpanded(isOpen ? null : r.id);
                      }
                    }}
                  >
                    <td class="res-name">
                      {/* One line (329: "Circuit Boards" wrapped at 1280): a name the
                          column can't hold ends in an ellipsis, whole in the row's card. */}
                      <Chip id={r.id} title={r.name} /> {r.name}
                      {hacked && (
                        <>
                          {' '}
                          <HackedMark v={v} n={v.processors_hacked} testid="res-hacked" />
                        </>
                      )}
                    </td>
                    <td class={`num ${r.id === 'boredom' || flowOnly ? '' : full ? 'at-cap' : empty ? 'empty' : ''}`}>{shown}</td>
                    <td class={`num rate ${r.id === 'processors' || r.id === 'land' ? '' : rateNum > 0 ? 'pos' : rateNum < 0 ? 'neg' : ''}`}>{rate}</td>
                  </tr>
                  {r.id === 'insight' && v.cortex && <InsightMeter cx={v.cortex} />}
                  {isOpen && (
                    <tr class="res-breakdown" data-res-breakdown={r.id}>
                      <td colSpan={3}>
                        <Breakdown v={v} id={r.id} />
                      </td>
                    </tr>
                  )}
                  </Fragment>
                );
              })}
          </tbody>
          ))}
        </table>
      </Section>
      {navShown(v, 'ideologies') && (
        <Section title="Ideology" testid="ideology-summary" open={window.innerHeight >= IDEOLOGY_OPEN_MIN_HEIGHT}>
          <table class="res-table">
            <tbody>
              {v.ideology.map((a) => (
                <tr key={a.axis} class="ideo-row" data-testid={`left-axis-${a.axis}`}>
                  <td class={`axis-${a.axis}`}>
                    <Chip id={a.axis} title={capitalize(a.axis)} /> {capitalize(a.axis)}
                  </td>
                  <td class="ideo-rank">
                    Rank {signed(a.rank)}
                  </td>
                  <td class="num muted ideo-score">
                    {/* The sign as the score shows it (a score showing 0 reads "0/39"). */}
                    {signed(a.score)}/{signed(a.score).startsWith('−') ? '−' : ''}
                    {num(a.next_rank_score)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </Section>
      )}
      <AdversaryTracker v={v} open={open} />
    </aside>
  );
}

/** Under Insight in Resources: the Insight still to go to the next talent point, as a meter
 * (the engine's numbers, View.cortex; 223), and under it the unspent points when there are
 * any (Matt, Dec 15; 373: "4 unspent points", nothing at 0), with why while a talent setup is
 * loaded (598). */
function InsightMeter({ cx }: { cx: CortexView }) {
  const cost = Number(cx.next_cost);
  const unspent = { count: cx.free, points: cx.free === 1 ? 'point' : 'points' };
  const why = planWaitText(cx);
  const pct = cost > 0 ? Math.min(100, (100 * Number(cx.next_progress)) / cost) : 0;
  return (
    <tr class="res-meter" data-res-meter="insight" {...tip(panelText('resources.talent_points', { free: cx.free, points: cx.points }))}>
      <td colSpan={3}>
        <span class="muted small"><PanelLine id="resources.next_talent" /></span> <b data-testid="insight-to-next">{held(cx.to_next)}</b>
        <span class="res-meter-track">
          <span class="res-meter-fill" style={{ width: `${pct}%` }} />
        </span>
        {cx.free > 0 && (
          <div class="res-meter-unspent small" data-testid="insight-unspent">
            {why ? <PanelLine id="cortex.unspent_why" vars={{ ...unspent, why }} /> : <PanelLine id="cortex.unspent" vars={unspent} />}
          </div>
        )}
      </td>
    </tr>
  );
}
