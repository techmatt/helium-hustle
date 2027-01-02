// The Launch Pads panel: one card a pad, the Mass Driver, markets and the loading priority.
// Shows what the view has.

import type { Fx, LineMath, View } from '../engine';
import { num, numBelow, small, times2 } from '../format';
import { act, store, type Store } from '../store';
import { Bar, PanelHeader, PanelLine, ResChip, Section, mathText, name } from './common';
import { padState } from './padState';
import { Term } from './HelpCard';
import { demandClass } from './demandColor';
import { DemandSpark, chartTop } from './DemandSpark';
import { tip } from './helpText';
import { bonusTip, demandCell, demandTip, keptTip } from './speculatorText';
import { panelText } from '../panelText';

/** What is on hand of a resource short of its need, rounded down: 19.96 must not read as 20 / 20. */
const shortOf = (x: Fx) => num(Math.floor(Number(x) * 10 + 1e-6) / 10);

/** The cargo chip and picker of a pad or the Mass Driver: the goods the engine allows now; a
 * current good outside them stays shown. */
function CargoPick({ v, good, pick }: { v: View; good: string | null; pick: (good: string | null) => void }) {
  return (
    <>
      Cargo {good !== null && <ResChip v={v} id={good} />}{' '}
      <select
        value={good ?? ''}
        onChange={(e) => {
          const g = (e.target as HTMLSelectElement).value;
          pick(g === '' ? null : g);
        }}
      >
        <option value=""><PanelLine id="launch_pads.no_cargo_pick" /></option>
        {(good !== null && !v.pad_goods.includes(good) ? [...v.pad_goods, good] : v.pad_goods).map((g) => (
          <option key={g} value={g}>
            {name(v, g)}
          </option>
        ))}
      </select>
    </>
  );
}

export function LaunchPads({ s }: { s: Store }) {
  const v = s.view;
  const goods = v.loading_priority;
  // Nothing upcoming is telegraphed: the column waits for this run's first wave of speculators,
  // and the demand hover names Promote once it is unlocked.
  const specs = v.markets.some((m) => m.speculators !== null);
  const chart = v.markets.find((m) => m.chart)?.chart;
  const top = chartTop(v.markets);
  const promotes = v.commands.some((c) => c.id.startsWith('promote_') && c.unlocked);
  const propellant = v.resources.find((r) => r.id === 'propellant')?.amount ?? '0';
  const swap = (i: number, j: number) => {
    const next = [...store.view.loading_priority];
    [next[i], next[j]] = [next[j], next[i]];
    act({ type: 'set_loading_priority', goods: next });
  };
  return (
    <div class="panel" data-panel="launch_pads">
      <PanelHeader title="Launch Pads" help="launch_pads.intro" />
      <Section title={`Pads (${v.pads.length})`}>
        {v.pads.length === 0 && (
          <p class="muted">
            <PanelLine id="launch_pads.no_pads" />
          </p>
        )}
        <div class="cards">
          {v.pads.map((p, i) => {
            // The head's tint: green Ready, yellow paused (a paused full pad reads Paused),
            // red full but short of fuel, yellow No cargo (Load skips it), neutral loading, idle or
            // returning (403: after a launch it neither loads nor launches for its cooldown days).
            const state = padState(p);
            const ready = state === 'ready';
            const full = Number(p.cargo) >= Number(p.capacity);
            const label = { idle: p.unpaid ? panelText('launch_pads.idle') : 'Inactive', paused: 'Paused', nocargo: panelText('launch_pads.no_cargo'), ready: 'Ready', blocked: !p.fueled ? (Number(propellant) > 0 ? panelText('launch_pads.no_fuel_or_energy') : panelText('launch_pads.no_fuel')) : panelText('launch_pads.needs_energy', { energy: num(p.energy) }), returning: panelText('launch_pads.returning', { days: p.cooldown, s: p.cooldown === 1 ? '' : 's' }), at_reserve: panelText('launch_pads.at_reserve'), loading: 'Loading' }[state];
            return (
            <div
              class={`card pad pad-${state}${p.active ? '' : ' idle'}${ready ? ' ready' : ''}`}
              key={i}
              data-pad={i}
              data-cargo={p.cargo}
              data-ready={ready}
              data-pad-state={state}
            >
              <div class="card-head">
                <h3>Pad {i + 1}</h3>
                <span class={`pad-status${ready ? ' pad-ready' : p.unpaid || state === 'nocargo' ? ' neg' : state === 'idle' || state === 'loading' || state === 'returning' ? ' muted' : ''}`} {...tip(state === 'at_reserve' && reserveTip(v, p.good))}>{label}</span>
              </div>
              <label
                {...tip(
                  Number(p.cargo) > 0 && p.good !== null
                    ? panelText('launch_pads.switch', { back: num(p.switch_returns), cargo: num(p.cargo), good: name(v, p.good), rest: Number(p.switch_returns) < Number(p.cargo) ? ` ${panelText('launch_pads.switch_lost')}` : '' })
                    : undefined
                )}
              >
                <CargoPick v={v} good={p.good} pick={(good) => act({ type: 'set_pad_good', pad: i, good })} />
              </label>
              {/* Short of full, the cargo is rounded down: 79.96 must not read 80 / 80. The hover
                  says what one Load places in all (513), and breaks it and a capacity something
                  adds to down by source (501). */}
              <div
                class="pad-cargo"
                data-testid={`capacity-${i}`}
                {...tip(
                  [
                    p.good !== null && panelText('launch_pads.load_run', { load: num(p.load) }),
                    p.good !== null && mathText(v.pad_math.load, (x) => `${num(x)} cargo`),
                    mathText(p.capacity_math, (x) => `${num(x)} cargo`),
                  ]
                    .filter(Boolean)
                    .join('\n'),
                )}
              >
                <Bar
                  frac={Number(p.cargo) / Number(p.capacity)}
                  label={`${numBelow(p.cargo, p.capacity)} / ${num(p.capacity)}`}
                />
              </div>
              {/* What a launch uses: gray, but on a full pad what is short is red, on hand / needed. */}
              <div class="pad-uses muted small" data-testid={`uses-${i}`}>
                <PanelLine
                  id="launch_pads.launch_uses"
                  vars={{
                    propellant: (
                      <span class={full && !p.fueled ? 'neg' : undefined} data-testid={`fuel-${i}`} data-fueled={p.fueled} {...tip(mathText(v.pad_math.fuel, (x) => num(x, 2)))}>
                        <ResChip v={v} id="propellant" /> {full && !p.fueled && `${shortOf(propellant)} / `}
                        {num(p.fuel)} {name(v, 'propellant')}
                      </span>
                    ),
                    energy: (
                      <span class={full && !p.powered ? 'neg' : undefined} data-testid={`energy-${i}`} data-powered={p.powered} {...tip(mathText(v.pad_math.energy, (x) => num(x, 2)))}>
                        <ResChip v={v} id="energy" /> {full && !p.powered && `${shortOf(p.energy_on_hand)} / `}
                        {num(p.energy)} {name(v, 'energy')}
                      </span>
                    ),
                    returns: (
                      <span data-testid={`returns-${i}`} {...tip(mathText(v.pad_math.returns, (x) => panelText('launch_pads.days', { days: num(x) })))}>
                        {panelText('launch_pads.days', { days: num(v.pad_math.returns.value) })}
                      </span>
                    ),
                  }}
                />
                {/* 497: the Serenity talent. */}
                {Number(p.boredom_cut) > 0 && ` ${panelText('launch_pads.full_launch_boredom', { boredom: num(p.boredom_cut) })}`}
              </div>
              <div data-testid={`pays-${i}`} {...tip(payTip(v, p.good))}>
                <PanelLine id="launch_pads.would_pay" vars={{ icon: <ResChip v={v} id="credits" />, credits: <span class={demandClass(p.tier)} data-tier={p.tier}>{num(p.pays)}</span> }} />
                {Number(p.cargo) > 0 && !full && (
                  <>
                    {' '}
                    <PanelLine id="launch_pads.full_pays" vars={{ credits: <span class={demandClass(p.tier_full)} data-tier-full={p.tier_full}>{num(p.pays_full)}</span> }} />
                  </>
                )}
                <TopPrice math={p.top_price} />
              </div>
              <div class="card-actions">
                <button
                  type="button"
                  class={ready ? 'go' : undefined}
                  data-testid={`launch-${i}`}
                  disabled={!p.can_launch}
                  onClick={() => act({ type: 'launch', pad: i })}>
                  Launch
                </button>
                <button
                  type="button"
                  class="tiny"
                  {...tip(p.paused ? undefined : panelText('launch_pads.paused'))}
                  onClick={() => act({ type: 'set_pad_paused', pad: i, paused: !p.paused })}
                >
                  {p.paused ? panelText('launch_pads.resume') : panelText('launch_pads.pause')}
                </button>
              </div>
            </div>
            );
          })}
        </div>
      </Section>
      {v.mass_driver && <MassDriver v={v} />}
      <Section title="Markets">
        {/* 489: what one unit pays, multiplied out: each column but the first and last is a factor. */}
        <div class="pay-wrap">
        <table class="grid-table pay-table">
          <thead>
            <tr>
              <th>Good</th>
              <th><PanelLine id="launch_pads.base_price" /></th>
              <th>
                <div class={chart ? 'demand-cell' : undefined}>
                  <Term id="demand" />
                  {chart && <span class="muted demand-days"><PanelLine id="demand.chart_column" vars={{ days: `${chart.days}` }} /></span>}
                </div>
              </th>
              {specs && <th>Speculators</th>}
              <th>Bonuses</th>
              <th><PanelLine id="launch_pads.one_unit" /></th>
            </tr>
          </thead>
          <tbody>
            {v.markets.map((m) => (
              <tr key={m.good} data-good={m.good}>
                <td>
                  <ResChip v={v} id={m.good} /> {m.name}
                </td>
                <td data-pay="base">{num(m.pay.base, 2)}</td>
                {/* 483: with Market Awareness, the parts that make it on hover or focus. */}
                <td data-pay="demand" class={demandClass(m.pay.tier)} data-tier={m.pay.tier}>
                  <div class={m.chart ? 'demand-cell' : undefined}>
                  {m.pay.demand !== null ? (
                    <span class="help-term" tabIndex={0} data-demand={m.good} {...tip(demandTip(m, promotes, v.if_open))}>
                      {demandCell(m.pay.demand)} ({m.pay.tier})
                    </span>
                  ) : (
                    m.pay.tier
                  )}
                  {m.chart && <DemandSpark good={m.good} c={m.chart} top={top} promotes={promotes} />}
                  </div>
                </td>
                {specs && (
                  <td data-pay="kept">
                    {m.speculators !== null && Number(m.speculators) > 0 ? (
                      <span class="help-term" tabIndex={0} data-speculators={small(m.speculators)} {...tip(keptTip(m))}>
                        {times2(m.pay.kept)}
                      </span>
                    ) : (
                      <span data-speculators={small(m.speculators ?? 0)}>×1</span>
                    )}
                  </td>
                )}
                <td data-pay="bonus">
                  {m.pay.bonuses.length > 0 ? (
                    <span class="help-term" tabIndex={0} {...tip(bonusTip(m))}>
                      {times2(m.pay.bonus)}
                    </span>
                  ) : (
                    '×1'
                  )}
                </td>
                <td data-pay="unit" data-exact={m.pay.unit}>
                  <ResChip v={v} id="credits" /> <span class={demandClass(m.tier)} data-tier={m.tier}>{num(m.pay.unit, 1)}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        </div>
        {[...v.pads, ...(v.mass_driver ? [v.mass_driver] : [])].some((x) => x.top_price) && (
          <p class="muted" data-testid="top-price-table">
            <PanelLine id="launch_pads.top_price_table" />
          </p>
        )}
        {v.markets.some((m) => m.demand === null) && (
          <p class="muted">
            <PanelLine id="launch_pads.demand_hidden" />
          </p>
        )}
      </Section>
      <Section title={panelText('launch_pads.priority')}>
        {/* One row, first to last; it wraps when narrow. */}
        <ol class="priority">
          {goods.map((g, i) => (
            <li key={g} data-good={g}>
              <ResChip v={v} id={g} /> {name(v, g)}
              <button type="button" class="tiny" aria-label={panelText('launch_pads.load_earlier', { good: name(v, g) })} disabled={i === 0} onClick={() => swap(i, i - 1)}>
                ◀
              </button>
              <button type="button" class="tiny" aria-label={panelText('launch_pads.load_later', { good: name(v, g) })} disabled={i === goods.length - 1} onClick={() => swap(i, i + 1)}>
                ▶
              </button>
            </li>
          ))}
        </ol>
      </Section>
    </div>
  );
}

/** What multiplies a launch's pay now, each named (594: ATLAS's Land tax among them). */
function payTip(v: View, good: string | null): string | undefined {
  const m = v.markets.find((x) => x.good === good);
  return m && m.pay.bonuses.length > 0 ? bonusTip(m) : undefined;
}

/** (513, Big Launch) What the run's first full launch sells for and why, until it is used; its math on hover. */
function TopPrice({ math }: { math: LineMath | null }) {
  if (!math) return null;
  return (
    <div class="small" data-testid="top-price" {...tip(mathText(math, (x) => panelText('launch_pads.credits', { credits: num(x) })))}>
      {panelText('launch_pads.top_price')}
    </div>
  );
}

/** (663) The hover of "At your reserve": what is kept of the good. */
function reserveTip(v: View, good: string | null): string | null {
  const r = v.resources.find((x) => x.id === good);
  return r ? panelText('launch_pads.at_reserve_help', { amount: num(r.reserve), good: r.name }) : null;
}

/** The Mass Driver (271): one launcher however many segments; it loads by itself each day and
 * launches when full and the energy on hand covers its pulse. No pads, no propellant. On No cargo
 * (513) it does neither, and says what it keeps aboard. */
function MassDriver({ v }: { v: View }) {
  const d = v.mass_driver!;
  // Full: the engine's `ready` (398), never the page's own comparison.
  const full = d.ready;
  const waits = d.storage_short ? panelText('launch_pads.needs_storage_driver', { energy: num(d.energy) }) : panelText('launch_pads.needs_energy_driver');
  const label = d.idle ? panelText('launch_pads.driver_idle') : d.good === null ? panelText('launch_pads.no_cargo') : full ? (d.powered ? panelText('launch_pads.launches_today') : waits) : d.at_reserve ? panelText('launch_pads.at_reserve') : 'Loading';
  return (
    <Section title={panelText('launch_pads.driver', { segments: d.segments, s: d.segments === 1 ? '' : 's' })}>
      <div class="cards">
        <div class="card pad" data-driver data-cargo={d.cargo}>
          <div class="card-head">
            <h3>Mass Driver</h3>
            <span class={`pad-status${d.idle || d.good === null || (full && !d.powered) ? ' neg' : d.at_reserve ? '' : ' muted'}`} {...tip(d.at_reserve && reserveTip(v, d.good))}>{label}</span>
          </div>
          <label>
            <CargoPick v={v} good={d.good} pick={(good) => act({ type: 'set_mass_driver_good', good })} />
          </label>
          <Bar frac={Number(d.cargo) / Number(d.capacity)} label={`${numBelow(d.cargo, d.capacity)} / ${num(d.capacity)}`} />
          {d.good === null && d.aboard !== null && (
            <div class="muted small" data-testid="driver-aboard">
              <PanelLine id="launch_pads.driver_keeps" vars={{ cargo: num(d.cargo), good: name(v, d.aboard) }} />
            </div>
          )}
          <div class={`pad-fuel ${d.powered ? 'pos' : 'neg'}`} data-testid="driver-energy" {...tip(mathText(d.energy_math, (x) => num(x, 2)))}>
            <PanelLine id="launch_pads.driver_draws" vars={{ icon: <ResChip v={v} id="energy" />, energy: num(d.energy) }} /></div>
          {d.good !== null && (
            <div class="muted small" data-testid="driver-loads" {...tip(mathText(d.load_math, (x) => `${num(x)} cargo`))}><PanelLine id="launch_pads.driver_loads" vars={{ per_day: num(d.per_day) }} /></div>
          )}
          {d.good !== null && (
            <div data-testid="driver-pays" {...tip(payTip(v, d.good))}><PanelLine id="launch_pads.driver_pays" vars={{ icon: <ResChip v={v} id="credits" />, credits: <span class={demandClass(d.tier)} data-tier={d.tier}>{num(d.pays)}</span> }} /><TopPrice math={d.top_price} /></div>
          )}
        </div>
      </div>
    </Section>
  );
}
