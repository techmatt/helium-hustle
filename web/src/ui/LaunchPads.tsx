// The Launch Pads panel: markets, the loading priority and one card a pad. Shows what the
// view has.

import type { View } from '../engine';
import { num, small } from '../format';
import { act, store, type Store } from '../store';
import { Bar, PanelLine, ResChip, Section, name, numBelow } from './common';
import { padState } from './padState';

/** Speculators have been in some market this run (the view sends `null` until then). */
function speculatorsSeen(v: View): boolean {
  return v.markets.some((m) => m.speculators !== null);
}

export function LaunchPads({ s }: { s: Store }) {
  const v = s.view;
  const goods = v.loading_priority;
  // Nothing upcoming is telegraphed: the column waits for speculators' first arrival this run.
  const specs = speculatorsSeen(v);
  const propellant = v.resources.find((r) => r.id === 'propellant')?.amount ?? '0';
  const swap = (i: number, j: number) => {
    const next = [...store.view.loading_priority];
    [next[i], next[j]] = [next[j], next[i]];
    act({ type: 'set_loading_priority', goods: next });
  };
  return (
    <div class="panel" data-panel="launch_pads">
      <h2>Launch Pads</h2>
      <Section title="Markets">
        <table class="grid-table">
          <thead>
            <tr>
              <th>Good</th>
              <th>Demand</th>
              {specs && <th>Speculators</th>}
            </tr>
          </thead>
          <tbody>
            {v.markets.map((m) => (
              <tr key={m.good}>
                <td>
                  <ResChip v={v} id={m.good} /> {m.name}
                </td>
                <td>{m.demand !== null ? `${num(Number(m.demand) * 100, 0)}% (${m.tier})` : m.tier}</td>
                {/* Under 10, a decimal (and "<0.1", never 0): a pool of 0.04 still draws Disrupt Speculators first. */}
                {specs && <td>{m.speculators !== null ? small(m.speculators) : '—'}</td>}
              </tr>
            ))}
          </tbody>
        </table>
        {v.markets.some((m) => m.demand === null) && (
          <p class="muted">
            <PanelLine id="launch_pads.demand_hidden" />
          </p>
        )}
      </Section>
      <Section title="Loading priority">
        <ol class="priority">
          {goods.map((g, i) => (
            <li key={g}>
              <ResChip v={v} id={g} /> {name(v, g)}
              <button type="button" class="tiny" disabled={i === 0} onClick={() => swap(i, i - 1)}>
                ▲
              </button>
              <button type="button" class="tiny" disabled={i === goods.length - 1} onClick={() => swap(i, i + 1)}>
                ▼
              </button>
            </li>
          ))}
        </ol>
      </Section>
      <Section title={`Pads (${v.pads.length})`}>
        {v.pads.length === 0 && (
          <p class="muted">
            <PanelLine id="launch_pads.no_pads" />
          </p>
        )}
        <div class="cards">
          {v.pads.map((p, i) => {
            // The head's tint: green Ready, yellow paused (a paused full pad reads Paused),
            // red full but short of fuel, yellow No cargo (Load skips it), neutral loading or idle.
            const state = padState(p);
            const ready = state === 'ready';
            const label = { idle: p.unpaid ? 'idle: upkeep unpaid' : 'inactive', paused: 'Paused', nocargo: 'No cargo: pick one', ready: 'Ready', blocked: Number(propellant) > 0 ? 'Full: insufficient fuel' : 'Full: no fuel', cooling: `Full: ready in ${p.cooldown} day${p.cooldown === 1 ? '' : 's'}`, loading: 'loading' }[state];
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
                <span class={`pad-status${ready ? ' pad-ready' : p.unpaid || state === 'nocargo' ? ' neg' : state === 'idle' || state === 'loading' || state === 'cooling' ? ' muted' : ''}`}>{label}</span>
              </div>
              <label
                title={
                  Number(p.cargo) > 0 && p.good !== null
                    ? `Switching cargo returns ${num(p.switch_returns)} of the ${num(p.cargo)} ${name(v, p.good)} loaded to the stockpile${
                        Number(p.switch_returns) < Number(p.cargo) ? ' (the rest is lost: stockpile full)' : ''
                      }`
                    : undefined
                }
              >
                Cargo {p.good !== null && <ResChip v={v} id={p.good} />}{' '}
                <select
                  value={p.good ?? ''}
                  onChange={(e) => {
                    const good = (e.target as HTMLSelectElement).value;
                    act({ type: 'set_pad_good', pad: i, good: good === '' ? null : good });
                  }}
                >
                  <option value="">No cargo</option>
                  {/* The goods the engine allows now; a pad's current good outside them stays shown. */}
                  {(p.good !== null && !v.pad_goods.includes(p.good) ? [...v.pad_goods, p.good] : v.pad_goods).map((g) => (
                    <option key={g} value={g}>
                      {name(v, g)}
                    </option>
                  ))}
                </select>
              </label>
              {/* Short of full, the cargo is rounded down: 99.96 must not read 100 / 100. */}
              <Bar
                frac={Number(p.cargo) / Number(p.capacity)}
                label={`${numBelow(p.cargo, p.capacity)} / ${num(p.capacity)}`}
              />
              {/* The shared Propellant pool against one launch's burn. */}
              <div class={`pad-fuel ${p.fueled ? 'pos' : 'neg'}`} data-testid={`fuel-${i}`} data-fueled={p.fueled}>
                {/* Short, the pool is rounded down: 19.96 must not read as 20 / 20. */}
                <ResChip v={v} id="propellant" /> Fuel {num(p.fueled ? propellant : Math.floor(Number(propellant) * 10 + 1e-6) / 10)} / {num(p.fuel)} Propellant
              </div>
              <div class="muted small">
                {p.good === null
                  ? 'No cargo: pick a good for Load Launch Pads to load'
                  : `Each Load Launch Pads run loads up to ${num(p.load)} ${name(v, p.good)}`}{' '}
                · a launch burns the fuel from the shared pool
                {p.cooldown > 0 ? ` · cooling down ${p.cooldown} day${p.cooldown === 1 ? '' : 's'}` : ''}
              </div>
              <div>
                Would pay <ResChip v={v} id="credits" /> {num(p.payout)} credits now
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
                  title={p.paused ? undefined : 'A paused pad neither loads nor launches through Launch Full Pads; Launch still works'}
                  onClick={() => act({ type: 'set_pad_paused', pad: i, paused: !p.paused })}
                >
                  {p.paused ? 'Resume loading' : 'Pause loading'}
                </button>
              </div>
            </div>
            );
          })}
        </div>
      </Section>
    </div>
  );
}
