// The Launch Pads panel: markets, the loading priority and one card a pad. Shows what the
// view has.

import type { View } from '../engine';
import { num, small } from '../format';
import { act, store, type Store } from '../store';
import { Bar, PanelLine, ResChip, Section, name, numBelow } from './common';
import { padState } from './padState';
import { Term } from './HelpCard';
import { tip } from './helpText';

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
      <p class="muted">
        <PanelLine id="launch_pads.intro" />
      </p>
      <Section title="Markets">
        <table class="grid-table">
          <thead>
            <tr>
              <th>Good</th>
              <th>
                <Term id="demand" />
              </th>
              {specs && <th>Speculators</th>}
            </tr>
          </thead>
          <tbody>
            {v.markets.map((m) => (
              <tr key={m.good}>
                <td>
                  <ResChip v={v} id={m.good} /> {m.name}
                </td>
                {/* Floored: a program's "demand > N%" reads this, so 59.6% never shows 60%. */}
                <td>{m.demand !== null ? `${num(Math.floor(Number(m.demand) * 100 + 1e-9), 0)}% (${m.tier})` : m.tier}</td>
                {/* Under 10, a decimal (and "<0.1", never 0): a pool of 0.04 still takes some demand. */}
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
            // red full but short of fuel, yellow No cargo (Load skips it), neutral loading, idle or
            // returning (403: after a launch it neither loads nor launches for its cooldown days).
            const state = padState(p);
            const ready = state === 'ready';
            const label = { idle: p.unpaid ? 'idle: upkeep unpaid' : 'inactive', paused: 'Paused', nocargo: 'No cargo: pick one', ready: 'Ready', blocked: !p.fueled ? (Number(propellant) > 0 ? 'Full: insufficient fuel' : 'Full: no fuel') : `Full: needs ${num(p.energy)} energy`, returning: `Returning (${p.cooldown} day${p.cooldown === 1 ? '' : 's'})`, loading: 'loading' }[state];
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
                <span class={`pad-status${ready ? ' pad-ready' : p.unpaid || state === 'nocargo' ? ' neg' : state === 'idle' || state === 'loading' || state === 'returning' ? ' muted' : ''}`}>{label}</span>
              </div>
              <label
                {...tip(
                  Number(p.cargo) > 0 && p.good !== null
                    ? `Switching cargo returns ${num(p.switch_returns)} of the ${num(p.cargo)} ${name(v, p.good)} loaded to the stockpile${
                        Number(p.switch_returns) < Number(p.cargo) ? ' (the rest is lost)' : ''
                      }`
                    : undefined
                )}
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
              {/* 405: a launch also draws energy; short of it, said where the fuel is. */}
              {!p.powered && (
                <div class="pad-fuel neg" data-testid={`energy-${i}`}>
                  <ResChip v={v} id="energy" /> needs {num(p.energy)} energy
                </div>
              )}
              <div class="muted small">
                {p.good === null
                  ? 'No cargo: pick a good for Load Pads to load'
                  : `Each Load Pads run loads up to ${num(p.load)} ${name(v, p.good)}`}{' '}
                · a launch burns the fuel from the shared pool and draws {num(p.energy)} energy
                {p.cooldown > 0 ? ` · returning: no loading or launch for ${p.cooldown} day${p.cooldown === 1 ? '' : 's'}` : ''}
              </div>
              <div>
                Would pay <ResChip v={v} id="credits" /> {num(p.pays)} credits now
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
                  {...tip(p.paused ? undefined : 'A paused pad neither loads nor launches through Launch Pads; Launch still works')}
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
      {v.mass_driver && <MassDriver v={v} />}
    </div>
  );
}

/** The Mass Driver (271): one launcher however many segments; it loads by itself each day and
 * launches when full and the energy on hand covers its pulse. No pads, no propellant. */
function MassDriver({ v }: { v: View }) {
  const d = v.mass_driver!;
  // Full: the engine's `ready` (398), never the page's own comparison.
  const full = d.ready;
  const label = d.good === null ? 'No cargo: pick one' : full ? (d.powered ? 'Launches today' : 'Full: needs energy') : 'loading';
  return (
    <Section title={`Mass Driver (${d.segments} segment${d.segments === 1 ? '' : 's'})`}>
      <div class="cards">
        <div class="card pad" data-driver data-cargo={d.cargo}>
          <div class="card-head">
            <h3>Mass Driver</h3>
            <span class={`pad-status${d.good === null || (full && !d.powered) ? ' neg' : ' muted'}`}>{label}</span>
          </div>
          <label>
            Cargo {d.good !== null && <ResChip v={v} id={d.good} />}{' '}
            <select
              value={d.good ?? ''}
              onChange={(e) => {
                const good = (e.target as HTMLSelectElement).value;
                act({ type: 'set_mass_driver_good', good: good === '' ? null : good });
              }}
            >
              <option value="">No cargo</option>
              {(d.good !== null && !v.pad_goods.includes(d.good) ? [...v.pad_goods, d.good] : v.pad_goods).map((g) => (
                <option key={g} value={g}>
                  {name(v, g)}
                </option>
              ))}
            </select>
          </label>
          <Bar frac={Number(d.cargo) / Number(d.capacity)} label={`${numBelow(d.cargo, d.capacity)} / ${num(d.capacity)}`} />
          <div class={`pad-fuel ${d.powered ? 'pos' : 'neg'}`}>
            <ResChip v={v} id="energy" /> Each launch draws {num(d.energy)} energy
          </div>
          <div class="muted small">
            Loads {num(d.per_day)} a day by itself; launches when full and the energy is on hand
          </div>
          {d.good !== null && (
            <div>
              A full launch would pay <ResChip v={v} id="credits" /> {num(d.pays)} credits now
            </div>
          )}
        </div>
      </div>
    </Section>
  );
}
