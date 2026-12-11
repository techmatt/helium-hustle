// (328) The Programs view's Variables panel, above both modes: the program variables every
// tab shares, each with its name, its initial value (editable: every run starts from it)
// and its current value, live as programs' `SET` lines change it. The engine keeps the table
// and refuses a bad name (`set_variable`, `remove_variable`); this panel holds no rules.

import { useState } from 'preact/hooks';
import type { VariableView, View } from '../engine';
import { decimalOf, num } from '../format';
import { act } from '../store';
import { Term } from './HelpCard';
import { buttonTip, tip } from './helpText';

/** Shown once variables are open (the Fringe Institute, or Cheats), or while any exist. */
export function VariablesPanel({ v }: { v: View }) {
  if (!v.variables_open && v.variables.length === 0) return null;
  return (
    <section class="variables-panel" data-testid="variables-panel">
      <span class="variables-title">
        <Term id="variables" />
      </span>
      {v.variables.length === 0 && <span class="muted">none yet: add one, or write a header line in Text (RESERVE = 3000)</span>}
      <ul class="variables-list">
        {v.variables.map((x) => (
          <VariableRow key={x.name} x={x} />
        ))}
      </ul>
      {v.variables.length < v.variable_max && <AddVariable max={v.variable_name_max} />}
    </section>
  );
}

function VariableRow({ x }: { x: VariableView }) {
  const [draft, setDraft] = useState<string | null>(null);
  const commit = (text: string) => {
    setDraft(null);
    const t = decimalOf(text);
    if (t === null || Number(t) === Number(x.initial)) return;
    act({ type: 'set_variable', name: x.name, value: t });
  };
  const changed = Number(x.current) !== Number(x.initial);
  return (
    <li class="variable" data-variable={x.name}>
      <code class="variable-name">{x.name}</code>
      <label {...tip(`${x.name}'s initial value: every run starts with it. Changing it sets the current value too.`)}>
        <span class="muted">start</span>
        <input
          type="text"
          inputMode="decimal"
          class="variable-initial"
          aria-label={`${x.name} initial value`}
          value={draft ?? String(Number(x.initial))}
          onInput={(ev) => setDraft(ev.currentTarget.value)}
          onChange={(ev) => commit(ev.currentTarget.value)}
          onKeyDown={(ev) => ev.key === 'Enter' && commit(ev.currentTarget.value)}
        />
      </label>
      <span class={`variable-current${changed ? ' changed' : ''}`} data-current={x.current} {...tip(`${x.name} now, as this run's programs have set it.`)}>
        <span class="muted">now</span> {num(x.current, 2)}
      </span>
      <button type="button" class="tiny" {...buttonTip(`Remove ${x.name} (only while no program line uses it)`)} onClick={() => act({ type: 'remove_variable', name: x.name })}>
        ×
      </button>
    </li>
  );
}

function AddVariable({ max }: { max: number }) {
  const [name, setName] = useState('');
  const [value, setValue] = useState('0');
  const add = () => {
    const n = name.trim().toUpperCase();
    const val = decimalOf(value);
    if (n === '' || val === null) return;
    if (act({ type: 'set_variable', name: n, value: val })) {
      setName('');
      setValue('0');
    }
  };
  return (
    <span class="variable-add">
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
      <input type="text" inputMode="decimal" class="variable-new-value" aria-label="New variable's initial value" value={value} onInput={(ev) => setValue(ev.currentTarget.value)} onKeyDown={(ev) => ev.key === 'Enter' && add()} />
      <button type="button" class="tiny" data-testid="variable-add" {...buttonTip('Add the variable (capital letters, digits and underscores, starting with a letter, at least two characters)')} onClick={add}>
        Add
      </button>
    </span>
  );
}
