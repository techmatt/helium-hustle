// (328) The Programs view's Variables panel (352: the top of the right column, a compact
// table that folds): the program variables every tab shares, one row each with its name,
// (487) its type, its start value (editable: every run starts from it), its current value, live
// as programs' `X = value` lines change it, and ×; an add row at the bottom, the only place a
// variable is made. The engine keeps the table, gives each type's names (`variable_types`) and
// refuses a bad name or a change to one in use (`set_variable`, `set_variable_type`,
// `remove_variable`); this panel holds no rules.

import { useState } from 'preact/hooks';
import type { VariableKind, VariableTypeView, VariableValue, VariableView, View } from '../engine';
import { capitalize, decimalOf, num } from '../format';
import { act } from '../store';
import { Term } from './HelpCard';
import { buttonTip, tip } from './helpText';
import { FoldHead, useFold } from './SidePanel';
import { rereadPrograms } from './TextEditor';

/** Shown once variables are open (Metaprogramming, or Cheats), or while any exist. */
export function VariablesPanel({ v }: { v: View }) {
  const [open, toggle] = useFold('variables');
  if (!v.variables_open && v.variables.length === 0) return null;
  return (
    <section class="pv-panel variables-panel" data-testid="variables-panel" data-open={open}>
      <FoldHead open={open} toggle={toggle} title={<Term id="variables" />} count={String(v.variables.length)} testid="variables-fold" />
      {open && (
        <>
          {v.variables.length === 0 ? (
            <p class="muted hint">None yet. Add one here, then change it in a program: RESERVE = 3000.</p>
          ) : (
            <div class="variables-scroll">
              <table class="variables-table">
                <thead>
                  <tr>
                    <th>Name</th>
                    <th>Type</th>
                    <th>Start</th>
                    <th>Now</th>
                    <th />
                  </tr>
                </thead>
                <tbody>
                  {v.variables.map((x) => (
                    <VariableRow key={x.name} x={x} types={v.variable_types} />
                  ))}
                </tbody>
              </table>
            </div>
          )}
          {v.variables_open && v.variables.length < v.variable_max && <AddVariable max={v.variable_name_max} types={v.variable_types} />}
        </>
      )}
    </section>
  );
}

/** A value's id, for a variable that holds a name ('' for a number). */
function idOf(x: VariableValue): string {
  return typeof x === 'string' ? '' : Object.values(x)[0];
}

/** `id` as a value of type `kind`. */
function named(kind: VariableKind, id: string): VariableValue {
  return { [kind]: id } as VariableValue;
}

/** A number typed for a start value. */
function NumberStart({ value, label, cls, input, enter }: { value: string; label: string; cls: string; input: (text: string) => void; enter: (text: string) => void }) {
  return (
    <input
      type="text"
      inputMode="decimal"
      class={cls}
      aria-label={label}
      value={value}
      onInput={(ev) => input(ev.currentTarget.value)}
      onKeyDown={(ev) => ev.key === 'Enter' && enter(ev.currentTarget.value)}
    />
  );
}

/** The names a variable of type `type` may start at; `now` (with its name) is kept in the list
 * when it isn't one the player has seen this career. */
function NameStart({ type, now, nowName, label, cls, pick }: { type: VariableTypeView | undefined; now: string; nowName?: string | null; label: string; cls: string; pick: (id: string) => void }) {
  const choices = type?.choices ?? [];
  return (
    <select class={cls} aria-label={label} value={now} onChange={(ev) => pick(ev.currentTarget.value)}>
      {!choices.some((o) => o.value === now) && <option value={now}>{nowName ?? now}</option>}
      {choices.map((o) => (
        <option key={o.value} value={o.value}>
          {o.label}
        </option>
      ))}
    </select>
  );
}

function TypePick({ types, now, label, cls, pick }: { types: VariableTypeView[]; now: VariableKind; label: string; cls: string; pick: (kind: VariableKind) => void }) {
  return (
    <select
      class={cls}
      aria-label={label}
      value={now}
      onChange={(ev) => {
        pick(ev.currentTarget.value as VariableKind);
        // A change refused leaves the type it had.
        ev.currentTarget.value = now;
      }}
    >
      {types.map((t) => (
        // A type with nothing to hold yet (no project seen) can't be picked.
        <option key={t.kind} value={t.kind} disabled={t.kind !== 'number' && t.choices.length === 0}>
          {t.label}
        </option>
      ))}
    </select>
  );
}

function VariableRow({ x, types }: { x: VariableView; types: VariableTypeView[] }) {
  const [draft, setDraft] = useState<string | null>(null);
  const number = x.kind === 'number';
  const commit = (text: string) => {
    setDraft(null);
    const t = decimalOf(text);
    if (t === null || Number(t) === Number(x.start)) return;
    act({ type: 'set_variable', name: x.name, value: t });
  };
  const changed = number ? Number(x.current) !== Number(x.start) : idOf(x.current) !== idOf(x.start);
  return (
    <tr class="variable" data-variable={x.name} data-kind={x.kind}>
      <td>
        {/* 387: in the Text mode's variable color, the legend's sixth kind. */}
        <code class="variable-name syn-variable">{x.name}</code>
      </td>
      <td {...tip(`What ${x.name} holds. It can change only while no program line uses ${x.name}, and the start value is then reset.`)}>
        {types.length === 0 ? (
          capitalize(x.kind)
        ) : (
          <TypePick
            types={types}
            now={x.kind}
            label={`${x.name} type`}
            cls="variable-type"
            pick={(kind) => {
              if (kind !== x.kind && act({ type: 'set_variable_type', name: x.name, kind })) rereadPrograms();
            }}
          />
        )}
      </td>
      <td {...tip(`Changing ${x.name}'s start value sets its current value too.`)}>
        {number ? (
          <span onFocusOut={() => draft !== null && commit(draft)}>
            <NumberStart value={draft ?? String(Number(x.start))} label={`${x.name} start value`} cls="variable-start" input={setDraft} enter={commit} />
          </span>
        ) : (
          <NameStart
            type={types.find((t) => t.kind === x.kind)}
            now={idOf(x.start)}
            nowName={x.start_name}
            label={`${x.name} start value`}
            cls="variable-start"
            pick={(id) => act({ type: 'set_variable', name: x.name, value: named(x.kind, id) })}
          />
        )}
      </td>
      <td class={`variable-current${changed ? ' changed' : ''}`} data-current={number ? String(x.current) : idOf(x.current)} {...tip(`${x.name} now, as this run's programs have set it${number ? '' : `: ${x.current_name}`}.`)}>
        {number ? num(x.current as string, 2) : x.current_name}
      </td>
      <td>
        <button type="button" class="tiny" {...buttonTip(`Remove ${x.name} (only while no program line uses it)`)} onClick={() => act({ type: 'remove_variable', name: x.name }) && rereadPrograms()}>
          ×
        </button>
      </td>
    </tr>
  );
}

function AddVariable({ max, types }: { max: number; types: VariableTypeView[] }) {
  const [name, setName] = useState('');
  const [kind, setKind] = useState<VariableKind>('number');
  const [number, setNumber] = useState('0');
  const [picked, setPicked] = useState('');
  const type = types.find((t) => t.kind === kind);
  const choices = type?.choices ?? [];
  const id = choices.some((o) => o.value === picked) ? picked : (choices[0]?.value ?? '');
  const add = () => {
    const n = name.trim().toUpperCase();
    const value = kind === 'number' ? decimalOf(number) : id === '' ? null : named(kind, id);
    if (n === '' || value === null) return;
    if (act({ type: 'set_variable', name: n, value })) {
      setName('');
      setNumber('0');
      rereadPrograms();
    }
  };
  return (
    <div class="variable-add">
      <input
        type="text"
        class="variable-new-name"
        aria-label="New variable's name"
        placeholder="NAME"
        maxLength={max}
        value={name}
        onInput={(ev) => setName(ev.currentTarget.value.toUpperCase())}
        onKeyDown={(ev) => ev.key === 'Enter' && add()}
      />
      <TypePick types={types} now={kind} label="New variable's type" cls="variable-new-type" pick={setKind} />
      {kind === 'number' ? (
        <NumberStart value={number} label="New variable's start value" cls="variable-new-value" input={setNumber} enter={add} />
      ) : (
        <NameStart type={type} now={id} label="New variable's start value" cls="variable-new-value" pick={setPicked} />
      )}
      <button type="button" class="tiny" data-testid="variable-add" {...buttonTip('Add the variable (capital letters, digits and underscores, starting with a letter, at least two characters)')} onClick={add}>
        Add
      </button>
    </div>
  );
}
