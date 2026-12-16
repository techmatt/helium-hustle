// (328) The Programs view's Variables panel (352: the top of the right column, a compact
// table that folds): the program variables every tab shares, one row each with its name,
// its initial value (editable: every run starts from it), its current value, live as
// programs' `SET` lines change it, and ×; an add row at the bottom. The engine keeps the
// table and refuses a bad name (`set_variable`, `remove_variable`); this panel holds no rules.

import { useState } from 'preact/hooks';
import type { VariableView, View } from '../engine';
import { decimalOf, num } from '../format';
import { act } from '../store';
import { Term } from './HelpCard';
import { buttonTip, tip } from './helpText';
import { FoldHead, useFold } from './SidePanel';

/** Shown once variables are open (the Fringe Institute, or Cheats), or while any exist. */
export function VariablesPanel({ v }: { v: View }) {
  const [open, toggle] = useFold('variables');
  if (!v.variables_open && v.variables.length === 0) return null;
  return (
    <section class="pv-panel variables-panel" data-testid="variables-panel" data-open={open}>
      <FoldHead open={open} toggle={toggle} title={<Term id="variables" />} count={String(v.variables.length)} testid="variables-fold" />
      {open && (
        <>
          {v.variables.length === 0 ? (
            <p class="muted hint">None yet: add one, or write a header line in Text (RESERVE = 3000).</p>
          ) : (
            <div class="variables-scroll">
              <table class="variables-table">
                <thead>
                  <tr>
                    <th>Name</th>
                    <th>Start</th>
                    <th>Now</th>
                    <th />
                  </tr>
                </thead>
                <tbody>
                  {v.variables.map((x) => (
                    <VariableRow key={x.name} x={x} />
                  ))}
                </tbody>
              </table>
            </div>
          )}
          {v.variables.length < v.variable_max && <AddVariable max={v.variable_name_max} />}
        </>
      )}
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
    <tr class="variable" data-variable={x.name}>
      <td>
        {/* 387: in the Text mode's variable color, the legend's sixth kind. */}
        <code class="variable-name syn-variable">{x.name}</code>
      </td>
      <td {...tip(`Changing ${x.name}'s initial value sets its current value too.`)}>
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
      </td>
      <td class={`variable-current${changed ? ' changed' : ''}`} data-current={x.current} {...tip(`${x.name} now, as this run's programs have set it.`)}>
        {num(x.current, 2)}
      </td>
      <td>
        <button type="button" class="tiny" {...buttonTip(`Remove ${x.name} (only while no program line uses it)`)} onClick={() => act({ type: 'remove_variable', name: x.name })}>
          ×
        </button>
      </td>
    </tr>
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
      <input type="text" inputMode="decimal" class="variable-new-value" aria-label="New variable's initial value" value={value} onInput={(ev) => setValue(ev.currentTarget.value)} onKeyDown={(ev) => ev.key === 'Enter' && add()} />
      <button type="button" class="tiny" data-testid="variable-add" {...buttonTip('Add the variable (capital letters, digits and underscores, starting with a letter, at least two characters)')} onClick={add}>
        Add
      </button>
    </div>
  );
}
