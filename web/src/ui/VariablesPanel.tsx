// (328) The Programs view's Variables panel (352: the top of the right column, a compact
// table that folds): (524) a view of the programs' `var` lines, one row a variable with its name,
// (487) its type, its start value, its current value, live as programs' `X = value` lines change it,
// and ×; an add row at the bottom. Each edit rewrites the `var` line that gives the variable
// (`set_variable`, `set_variable_type`, `remove_variable`), or adds one at the top of the program
// open in the editor (`add_variable`): the engine writes them and refuses a bad name or a change to
// one in use; this panel holds no rules.

import { useState } from 'preact/hooks';
import type { VariableKind, VariableTypeView, VariableView, View } from '../engine';
import { capitalize, decimalOf, num } from '../format';
import { act, setNotice } from '../store';
import { Term } from './HelpCard';
import { buttonTip, tip } from './helpText';
import { FoldHead, useFold } from './SidePanel';
import { flushDrafts } from './TextEditor';
import { panelText } from '../panelText';
import { PanelLine } from './common';
import { NameStart, NumberStart, StartField, TypePick, idOf, named } from './variableFields';

/** Sends a variable's edit, any open Text draft applied first: the edit is of the lines on screen. */
function edit(action: Parameters<typeof act>[0]): boolean {
  const why = flushDrafts();
  if (why !== null) {
    setNotice(panelText('variables.not_changed', { why }));
    return false;
  }
  return act(action);
}

/** Shown once variables are open (Metaprogramming, or Cheats), or while any exist. `program`: the
 * tab open in the editor, which Add writes to. */
export function VariablesPanel({ v, program }: { v: View; program: number }) {
  const [open, toggle] = useFold('variables');
  if (!v.meta_open && v.variables.length === 0) return null;
  return (
    <section class="pv-panel variables-panel" data-testid="variables-panel" data-open={open}>
      <FoldHead open={open} toggle={toggle} title={<Term id="variables" />} count={String(v.variables.length)} testid="variables-fold" />
      {open && (
        <>
          {v.variables.length === 0 ? (
            <p class="muted hint"><PanelLine id="variables.empty" /></p>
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
          {v.meta_open && v.programs.length > 0 && <AddVariable max={v.variable_name_max} types={v.variable_types} program={program} />}
        </>
      )}
    </section>
  );
}

/** (524) Which programs declare and use a variable, and any that declare it with another value. */
export function variablePrograms(x: VariableView): string {
  const { declares, uses, others } = x.programs;
  const list = uses.length > 1 ? `${uses.slice(0, -1).join(', ')} and ${uses[uses.length - 1]}` : (uses[0] ?? '');
  return [
    panelText('variables.declares', { program: declares, name: x.name }),
    uses.length === 0 ? panelText('variables.uses_none') : panelText(uses.length === 1 ? 'variables.uses_one' : 'variables.uses_many', { programs: list }),
    ...others.map((o) => panelText('variables.also_declares', { program: o.program, value: o.value })),
  ].join(' ');
}

function VariableRow({ x, types }: { x: VariableView; types: VariableTypeView[] }) {
  const number = x.kind === 'number';
  const changed = number ? Number(x.current) !== Number(x.start) : idOf(x.current) !== idOf(x.start);
  const where = variablePrograms(x);
  return (
    <tr class="variable" data-variable={x.name} data-kind={x.kind} {...tip(where)}>
      <td>
        {/* 387: in the Text mode's variable color, the legend's sixth kind. */}
        <code class="variable-name syn-variable">{x.name}</code>
      </td>
      <td {...tip(panelText('variables.type', { name: x.name, name_again: x.name }))}>
        {types.length === 0 ? (
          capitalize(x.kind)
        ) : (
          <TypePick types={types} now={x.kind} label={`${x.name} type`} cls="variable-type" pick={(kind) => kind !== x.kind && edit({ type: 'set_variable_type', name: x.name, kind })} />
        )}
      </td>
      <td {...tip(`${panelText('variables.start', { name: x.name })} ${where}`)}>
        <StartField start={x.start} startName={x.start_name} types={types} label={panelText('variables.start_value', { name: x.name })} set={(value) => edit({ type: 'set_variable', name: x.name, value })} />
      </td>
      <td class={`variable-current${changed ? ' changed' : ''}`} data-current={number ? String(x.current) : idOf(x.current)} {...tip(`${panelText('variables.now', { name: x.name, type: number ? '' : `: ${x.current_name}` })} ${where}`)}>
        {number ? num(x.current as string, 2) : x.current_name}
      </td>
      <td>
        <button type="button" class="tiny" {...buttonTip(panelText('variables.remove', { name: x.name }))} onClick={() => edit({ type: 'remove_variable', name: x.name })}>
          ×
        </button>
      </td>
    </tr>
  );
}

function AddVariable({ max, types, program }: { max: number; types: VariableTypeView[]; program: number }) {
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
    if (edit({ type: 'add_variable', program, name: n, value })) {
      setName('');
      setNumber('0');
    }
  };
  return (
    <div class="variable-add">
      <input
        type="text"
        class="variable-new-name"
        aria-label={panelText('variables.new_name')}
        placeholder="NAME"
        maxLength={max}
        value={name}
        // Capitals by CSS, and as it is added: rewriting the box would move the caret.
        onInput={(ev) => setName(ev.currentTarget.value)}
        onKeyDown={(ev) => ev.key === 'Enter' && add()}
      />
      <TypePick types={types} now={kind} label={panelText('variables.new_type')} cls="variable-new-type" pick={setKind} />
      {kind === 'number' ? (
        <NumberStart value={number} label={panelText('variables.new_start')} cls="variable-new-value" input={setNumber} enter={add} />
      ) : (
        <NameStart type={type} now={id} label={panelText('variables.new_start')} cls="variable-new-value" pick={setPicked} />
      )}
      <button type="button" class="tiny" data-testid="variable-add" {...buttonTip(panelText('variables.add'))} onClick={add}>
        Add
      </button>
    </div>
  );
}
