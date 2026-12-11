// The Buildings panel: the Land bar, then the categories' sections packed into rows by fit
// (144), each row one collapsible header ("CORE · CAPACITY") over its cards.

import type { RefObject } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';

import type { BuildingView, EffectLine, Fx, View } from '../engine';
import { capitalize, num } from '../format';
import { act, actAll, gameEpoch, seen, store, type Store } from '../store';
import { buildingArt } from './cardArt';
import { AxisMark, CostLine, ResChip, Section, cardButton, freshClass, mathText, name, navShown, needsStorage, ranPercent, shortText, useHint } from './common';
import { EffectGroups } from './effectLines';
import { Chip } from './icons';
import { padsShortOfFuel, shortOfFuelText } from './padState';
import { inPanelOrder } from './resourceOrder';
import { grownSizes, packSections } from './sectionPack';
import { tip, buttonTip } from './helpText';

/** The building whose copies are the pads (`v.pads`). */
const LAUNCH_PAD = 'launch_pad';

/** `?all-cards` in the URL (the QA checker's): every building's card, revealed or not, so
 * every card picture can be looked at. Display only; off in normal use. */
const ALL_CARDS = new URLSearchParams(location.search).has('all-cards');

/** Capacity (storage and boredom caps) is the second section, after Core (Matt, 140).
 * Display only: the building rows keep their content order, which the engine resolves in. */
function sectionOrder(cats: string[]): string[] {
  const rest = cats.filter((c) => c !== 'core' && c !== 'capacity');
  return [...cats.filter((c) => c === 'core'), ...cats.filter((c) => c === 'capacity'), ...rest];
}

/** This run's memory for the packing (144), display only: each category's buildings shown
 * so far (sizes only grow), and when each row of the last layout appeared (its fade-in). A
 * new run, a new game or a load (`gameEpoch`) starts it again; a page reload rebuilds it
 * from what is shown. */
const pack = { epoch: -1, run: -1, seen: new Map<string, Set<string>>(), born: new Map<string, number>(), laidOut: false };
/** A row that appears after the run's first layout fades in for this long (style.css `row-in`). */
const ROW_IN_MS = 400;
/** The categories folded, so a fold holds while rows re-pack (a resize, an unlock): a row
 * is folded while every section in it is; its header folds or unfolds them all. */
const folded = new Set<string>();
/** The categories the last layout showed: one new to it that joins a row whose others are
 * all folded is folded too, so the row stays folded (165: it unfolded). */
let laidCats = new Set<string>();

function packMemory(v: View) {
  if (v.run !== pack.run || gameEpoch !== pack.epoch) {
    pack.epoch = gameEpoch;
    pack.run = v.run;
    pack.seen = new Map();
    pack.born = new Map();
    pack.laidOut = false;
  }
  return pack;
}

/** The cards grid's column count at the panel's width now: a hidden, empty `.cards` grid's
 * resolved tracks (auto-fill), so the packing follows the stylesheet's card width. */
function useColumns(): [RefObject<HTMLDivElement | null>, number] {
  const probe = useRef<HTMLDivElement>(null);
  const [cols, setCols] = useState(0);
  useLayoutEffect(() => {
    const el = probe.current;
    if (!el) return;
    const measure = () => {
      const tracks = getComputedStyle(el).gridTemplateColumns.split(' ').filter((t) => t && t !== 'none').length;
      setCols(Math.max(1, tracks));
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  return [probe, cols];
}

export function Buildings({ s }: { s: Store }) {
  const v = s.view;
  const land = v.resources.find((r) => r.id === 'land');
  const shown = v.buildings.filter((b) => b.visible || b.owned > 0 || ALL_CARDS);
  // Categories in content order of their first building, but Capacity right after Core (140).
  const categories = sectionOrder([...new Set(v.buildings.map((b) => b.category))]);
  const tags = navShown(v, 'ideologies');
  // Sections packed into rows by fit (144): sized by what the run has shown, never fewer.
  const [probe, cols] = useColumns();
  const mem = packMemory(v);
  const sizes = grownSizes(mem.seen, shown);
  const rows = cols > 0 ? packSections(categories.map((cat) => ({ cat, size: sizes.get(cat) ?? 0 })), cols) : [];
  // A row not in the last layout (an unlock or a narrower window split it off) fades in.
  const now = performance.now();
  const born = new Map(rows.map((r) => [r.key, mem.born.get(r.key) ?? (mem.laidOut ? now : -Infinity)]));
  if (rows.length > 0) {
    mem.born = born;
    mem.laidOut = true;
    for (const r of rows) {
      const old = r.cats.filter((c) => laidCats.has(c));
      if (old.length > 0 && old.length < r.cats.length && old.every((c) => folded.has(c))) r.cats.forEach((c) => folded.add(c));
    }
    laidCats = new Set(rows.flatMap((r) => r.cats));
  }
  return (
    <div class="panel" data-panel="buildings">
      <h2>Buildings</h2>
      {/* The whole row buys land, like a green building card (the engine's view at click
          time, so quick clicks each count once). */}
      <div
        class={`land-bar${v.can_buy_land ? ' can-buy' : ''}`}
        data-testid="land-bar"
        aria-disabled={!v.can_buy_land}
        {...tip(v.can_buy_land ? 'Click to buy land' : undefined)}
        {...cardButton(() => {
          if (store.view.can_buy_land) act({ type: 'buy_land' });
        })}
      >
        <ResChip v={v} id="land" size={16} />
        <strong>Land</strong>
        <span class="muted">{num(land?.amount ?? '0')} free</span>
        <span class="land-offer">
          +{num(v.land_per_purchase)} land for {num(v.land_price)} credits
        </span>
        <button type="button" data-testid="buy-land" disabled={!v.can_buy_land} onClick={() => act({ type: 'buy_land' })}>
          Buy Land
        </button>
      </div>
      {/* The packing's ruler: an empty, hidden cards grid at the rows' width. */}
      <div class="cards-probe" aria-hidden="true">
        <div class="cards" ref={probe} />
      </div>
      {rows.map((r) => {
        // A row keeps its place (its header and fold) while its cards come and go.
        const cards = r.cats.flatMap((cat) => shown.filter((b) => b.category === cat));
        const fresh = now - (born.get(r.key) ?? -Infinity) < ROW_IN_MS;
        const open = !r.cats.every((c) => folded.has(c));
        const fold = (o: boolean) => r.cats.forEach((c) => (o ? folded.delete(c) : folded.add(c)));
        return (
          <div key={r.key} class={`building-row${fresh ? ' row-in' : ''}`} data-cats={r.cats.join(' ')}>
            {/* Keyed by its fold, so a row re-packed under a header takes the fold it should. */}
            <Section key={open ? 'open' : 'folded'} title={r.cats.map((c) => c.toUpperCase()).join(' · ')} dark open={open} onToggle={fold}>
              <div class="cards">
                {cards.map((b) => (
                  <Card key={b.id} v={v} b={b} tags={tags} fresh={s.fresh} />
                ))}
              </div>
            </Section>
          </div>
        );
      })}
      {s.cheatsEnabled && <CheatCard v={v} />}
    </div>
  );
}

/** The cheat building (`Cheat::CheatBuilding`, crates/hh-core/src/cheat.rs): only while
 * Options → Debug → Cheats is on. 1 credit; each one adds 1000 credits a day, 10 a day to
 * every other shown income and takes 10 a day off boredom for the rest of the run. Buying one marks the game cheated. */
function CheatCard({ v }: { v: View }) {
  const c = v.cheat_building;
  const ok = c.affordable;
  const buy = (times: number) => {
    for (let i = 0; i < times; i++) {
      if (!store.view.cheat_building.affordable || !act({ type: 'cheat', cheat: { kind: 'cheat_building' } })) return;
    }
  };
  return (
    <Section title="CHEATS" dark>
      <div class="cards">
        <div
          class={`card building cheat-card ${ok ? 'can-buy' : 'cannot-buy'}`}
          data-id="cheat_building"
          data-owned={c.owned}
          data-short={ok ? '' : 'credits'}
          data-testid="buy-cheat_building"
          aria-disabled={!ok}
          {...tip(ok ? 'CHEAT: click to build one (Shift-click: up to 10)' : undefined)}
          {...cardButton(buy, 10)}
        >
          <div class="card-head">
            <h3>
              <span class="cheat-icon" aria-hidden="true">
                🃏
              </span>{' '}
              Cheat Fountain
            </h3>
            <span class="cheated">CHEAT</span>
            <span class="owned" {...tip('owned this run')}>
              ({c.owned})
            </span>
          </div>
          <div class="card-body">
            <div class="card-text">
              <p class="desc">A debug cheat, not part of the game. Marks the game as cheated for good.</p>
              <div class="effects">
                <p>+{num(c.credits_rate)} / day credits</p>
                <p>+{num(c.rate)} / day to every other income</p>
                <p>−{num(c.rate)} / day boredom</p>
              </div>
            </div>
          </div>
          <div class="card-actions card-cost">
            <CostLine v={v} cost={{ credits: c.cost }} short={ok ? [] : ['credits']} />
          </div>
        </div>
      </div>
    </Section>
  );
}

/** How each kind of effect line reads: its sign, its suffix. */
const LINE_KINDS: Record<EffectLine['kind'], { sign: '+' | '−'; suffix: string; neg?: boolean }> = {
  produces: { sign: '+', suffix: '/day' },
  upkeep: { sign: '−', suffix: '/day', neg: true },
  stores: { sign: '+', suffix: ' cap' },
  grants: { sign: '+', suffix: '' },
};

/** A card's effect lines (the engine's `lines`): what one copy gives this run, lasting
 * modifiers in (145). A modified line carries a small ▲ and its math on hover; a day's
 * stall keeps its own chip below and never changes these numbers. */
function EffectLines({ v, b }: { v: View; b: BuildingView }) {
  const kinds = Object.keys(LINE_KINDS) as EffectLine['kind'][];
  return (
    <>
      {kinds.flatMap((kind) =>
        inPanelOrder(
          v.resources,
          b.lines.filter((l) => l.kind === kind),
          (l) => l.resource,
        ).map((l) => {
          const k = LINE_KINDS[kind];
          const show = (x: Fx) => `${k.sign}${num(x, 1)}`;
          const how = mathText(l, show);
          // A tagged building's boredom store is × its axis: its icon beside it.
          const axis = l.resource === 'boredom' && kind === 'stores' ? b.ideology : null;
          return (
            <div
              class={`flow ${k.neg ? 'neg' : 'pos'}${how ? ' modified' : ''}`}
              key={`${kind}:${l.resource}`}
              data-line={`${kind}:${l.resource}`}
              {...tip(how)}
            >
              <ResChip v={v} id={l.resource} /> {`${show(l.value)} ${name(v, l.resource)}${k.suffix}`}
              {how && (
                <span class="mod-mark" aria-label="modified">
                  ▲
                </span>
              )}
              {axis && (
                <>
                  {' '}
                  <AxisMark v={v} axis={axis} />
                </>
              )}
            </div>
          );
        }),
      )}
    </>
  );
}

/** When a building type's last copy was last sold (performance.now()): no building card buys
 * for `SOLD_OUT_MS` after. Its Sell buttons go with it, and a card no longer shown takes its
 * row's place, so the rest of a double-click on Sell 1 lands on a card (134: it bought that
 * copy back, or the card that slid under the pointer). */
let soldOutAt = -Infinity;
const SOLD_OUT_MS = 500;

/** Sells one copy, noting a sell-out (by the engine's count now, not a render's). */
function sell1(id: string) {
  const owned = store.view.buildings.find((x) => x.id === id)?.owned ?? 0;
  if (act({ type: 'sell', building: id }) && owned <= 1) soldOutAt = performance.now();
}

/** Why a gray card buys nothing, in a few words. */
function whyNot(v: View, b: BuildingView): string {
  if (b.at_limit) return 'At its limit.';
  if (!b.unlocked) return 'Locked.';
  if (b.over_cap.length > 0) return `${needsStorage(v, b.over_cap)}.`;
  if (b.short.length === 0) return 'Not affordable.';
  return `Short of ${b.short.map((r) => name(v, r)).join(', ')}.`;
}

export function Card({ v, b, tags, fresh }: { v: View; b: BuildingView; tags: boolean; fresh: Set<string> }) {
  const key = `building:${b.id}`;
  const art = buildingArt(b.id);
  const atLimit = b.at_limit;
  // From the engine's count now, not this render's: quick clicks must each count.
  const setActive = (by: number) => {
    const now = store.view.buildings.find((x) => x.id === b.id);
    if (now) act({ type: 'set_active', building: b.id, active: Math.max(0, Math.min(now.owned, now.active + by)) });
  };
  // The card is the Buy button (`cardButton`): a click buys one, Shift up to ten. Each buy
  // reads the engine's view now, not this render's, so two quick clicks buy two and a
  // double-click buys what its two clicks would, never more.
  const [hint, showHint] = useHint();
  // The Launch Pad card turns yellow while any pad is full but short of propellant (140).
  const noFuel = b.id === LAUNCH_PAD ? padsShortOfFuel(v.pads) : 0;
  const buy = (times: number) => {
    // Just after a sell-out the click was meant for a Sell button that went (`sell1`).
    if (performance.now() - soldOutAt < SOLD_OUT_MS) return;
    for (let i = 0; i < times; i++) {
      const now = store.view.buildings.find((x) => x.id === b.id);
      if (!now?.affordable) {
        if (i === 0 && now) showHint(whyNot(store.view, now));
        return;
      }
      if (!act(now.buy)) return;
    }
  };
  return (
    <div
      class={`card building ${b.affordable ? 'can-buy' : 'cannot-buy'}${noFuel > 0 ? ' pads-no-fuel' : ''}${freshClass(fresh, key)}`}
      data-pads-no-fuel={noFuel > 0 ? noFuel : undefined}
      data-id={b.id}
      data-owned={b.owned}
      data-short={b.short.join(' ')}
      data-testid={`buy-${b.id}`}
      aria-disabled={!b.affordable}
      {...tip(b.affordable ? 'Click to build one (Shift-click: up to 10)' : undefined)}
      onMouseEnter={() => seen(key)}
      {...cardButton(buy, 10)}
    >
      <div class="card-head">
        <h3>{b.name}</h3>
        {tags && b.ideology && (
          <span class="ideology-badge" data-ideology={b.ideology}>
            <Chip id={b.ideology} title={capitalize(b.ideology)} size={18} />
          </span>
        )}
        {/* Running: the active copies less those ATLAS's Lunar fracking holds off (−/+ still
            set the active count). */}
        <span class="owned" {...tip(b.fracked > 0 ? `running / owned (${b.active} switched on, ${b.fracked} held off by ATLAS)` : 'running / owned')}>
          ({b.active - b.fracked}/{b.owned})
        </span>
        {/* A building with no upkeep always runs (269): no run-fewer/run-more buttons. */}
        {b.pausable && (
          <>
            <button type="button" class="tiny" {...buttonTip('Run one fewer')} disabled={b.active === 0} onClick={() => setActive(-1)}>
              −
            </button>
            <button type="button" class="tiny" {...buttonTip('Run one more')} disabled={b.active >= b.owned} onClick={() => setActive(1)}>
              +
            </button>
          </>
        )}
      </div>
      {/* The picture sits under the title, beside the flows and the status (and a line, for
          a mechanic they don't show); the cost and the sell buttons share one row below (124). */}
      <div class="card-body">
        {art && <img class="card-art" src={art} alt="" width={96} height={96} draggable={false} />}
        <div class="card-text">
          {b.description && <p class="desc">{b.description}</p>}
          <div class="effects">
            <EffectLines v={v} b={b} />
          </div>
          <EffectGroups v={v} groups={b.effects} />
          {/* The status row's space is always kept, so a card never jumps as a stall comes and goes. */}
          <div class="card-status" data-card-status {...tip(b.starved ? shortText(v, b.starved) : noFuel > 0 ? shortOfFuelText(noFuel) : undefined)}>
            {b.fracked > 0 && (
              <span class="stall stall-fracked" data-testid="building-fracked">
                {b.fracked} held off by ATLAS (Lunar fracking)
              </span>
            )}
            {b.fracked > 0 && (noFuel > 0 || b.starved || b.stall) ? ' · ' : null}
            {noFuel > 0 && !b.starved ? (
              <span class="stall stall-no-fuel" data-testid="pads-no-fuel-status">
                {shortOfFuelText(noFuel)}
              </span>
            ) : b.starved ? (
              <span class="stall stall-input_starved">
                {Number(b.starved.ran) > 0 ? `running at ${ranPercent(b.starved.ran)}` : 'not running'} · <ResChip v={v} id={b.starved.resource} /> short
                {/* Effects (a processor, a pad, decay) come only from the copies paid for; a
                    producer's output is already scaled by the share paid, so only an
                    effect-only building says how many work. */}
                {b.working < b.active && Object.keys(b.produces).length === 0 && ` · ${b.working} of ${b.active} working`}
              </span>
            ) : b.stall === 'input_starved' ? (
              <span class="stall stall-input_starved">Short of inputs</span>
            ) : b.stall === 'output_capped' ? (
              <span class="stall stall-output_capped">Output at cap</span>
            ) : null}
          </div>
        </div>
      </div>
      <div class="card-actions card-cost">
        {atLimit ? (
          <span class="muted">At its limit ({b.max_count}).</span>
        ) : (
          <CostLine v={v} cost={b.cost} short={[...b.short, ...b.over_cap]} land={b.land} math={b.cost_math} />
        )}
        <span class={hint ? 'buy-hint short' : 'buy-hint muted'}>{hint ?? (!b.unlocked ? (b.lock_reason ?? 'Locked') :b.over_cap.length > 0 ? needsStorage(v, b.over_cap) : '')}</span>
        {b.owned > 0 && (
          <span class="sell-pair">
            {/* At its floor (the last Solar Panel or Data Center) both are disabled, the
                engine's reason the hover (`sell_blocked`); Sell All sells only those above it.
                The pair wraps as one, to the row's right end. */}
            <button
              type="button"
              class="tiny sell"
              disabled={b.sell_blocked !== null}
              {...tip(b.sell_blocked ?? 'Sell one (refunds its land and half its average price paid; a free copy, nothing)')}
              onClick={() => sell1(b.id)}
            >
              Sell 1
            </button>
            <button
              type="button"
              class="tiny sell"
              disabled={b.sell_blocked !== null}
              {...tip(b.sell_blocked ?? (b.sellable < b.owned
                ? `Sell all but your last ${b.name} (refunds their land and half their average price paid; free copies, nothing)`
                : 'Sell every one (refunds their land and half their average price paid; free copies, nothing)'))}
              onClick={() => {
                const n = b.sellable;
                const all = n >= b.owned;
                // "Copies of": the content names are singular (165: "Sell all 4 Regolith Excavator?").
                const what = all ? (b.owned === 1 ? `your one ${b.name}` : `all ${b.owned} copies of ${b.name}`) : `${n} of your ${b.owned} copies of ${b.name} (your last one stays)`;
                if (confirm(`Sell ${what}? Bought copies refund their land and half their average price paid; free copies (starting or granted), nothing.`)) {
                  actAll(Array.from({ length: n }, () => ({ type: 'sell', building: b.id })));
                  if (all) soldOutAt = performance.now();
                }
              }}
            >
              Sell All
            </button>
          </span>
        )}
      </div>
    </div>
  );
}
