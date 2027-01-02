// (328) The Programs view's Variables panel (352: the top of the right column, a compact
// table that folds): (524) a view of the programs' `var` lines, one row a variable with its name,
// (487) its type, (527) how long its value lasts, its start value, its current value, live as programs'
// `X = value` lines change it, and ×; an add row at the bottom, in the same columns (653: a grid,
// style.css `.variables-table`). Each edit rewrites the `var` line that
// gives the variable (`set_variable`, `set_variable_type`, `set_variable_life`, `remove_variable`), or
// adds one at the top of the program open in the editor (`add_variable`): the engine writes them and
// refuses a bad name or a change to one in use; this panel holds no rules. (527) A variable whose value
// lasts though no loaded program declares it shows as text, for the lines that name it.

import { useState } from 'preact/hooks';
import type { VariableKind, VariableLife, VariableTypeView, VariableView, View } from '../engine';
import { andList, capitalize, num } from '../format';
import { act, setNotice } from '../store';
import { Term } from './HelpCard';
import { buttonTip, tip } from './helpText';
import { FoldHead, useFold } from './SidePanel';
import { flushDrafts } from './textDraft';
import { panelText } from '../panelText';
import { PanelLine } from './common';
import { LifePick, NameStart, NumberStart, StartField, TypePick, idOf, named, typedNumber } from './variableFields';

/** Sends a variable's edit, any open Text draft applied first: the edit is of the lines on screen. */
function edit(action: Parameters<typeof act>[0]): boolean {
  const why = flushDrafts();
  if (why !== null) {
    setNotice(panelText('variables.not_changed', { why }));
    return false;
  }
  return act(action);
}

/** (653) The fewest characters the Name column has room for: the add row's box is in it too. */
const NAME_ROOM = 8;

/** Shown once variables are open (Metaprogramming), or while it lists any. `program`: the
 * tab open in the editor, which Add writes to. */
export function VariablesPanel({ v, program }: { v: View; program: number }) {
  const [open, toggle] = useFold('variables');
  const rows = v.variables.filter((x) => x.listed);
  if (!v.meta_open && rows.length === 0) return null;
  const adds = v.meta_open && v.programs.length > 0;
  return (
    <section class="pv-panel variables-panel" data-testid="variables-panel" data-open={open}>
      <FoldHead open={open} toggle={toggle} title={<Term id="variables" />} count={String(rows.length)} testid="variables-fold" />
      {open && (
        <>
          {rows.length === 0 && <p class="muted hint"><PanelLine id="variables.empty" /></p>}
          {(rows.length > 0 || adds) && (
            <div class="variables-scroll">
              <table class="variables-table" style={{ '--vt-name': Math.max(NAME_ROOM, ...rows.map((x) => x.name.length)) }}>
                {rows.length > 0 && (
                  <thead>
                    <tr>
                      <th>Name</th>
                      <th>Type</th>
                      <th>Lasts</th>
                      <th>Start</th>
                      <th>Now</th>
                      <th />
                    </tr>
                  </thead>
                )}
                <tbody>
                  {rows.map((x) => (
                    <VariableRow key={x.name} x={x} types={v.variable_types} lives={v.variable_lives} />
                  ))}
                </tbody>
                {adds && (
                  <tfoot>
                    <AddVariable max={v.variable_name_max} types={v.variable_types} lives={v.variable_lives} program={program} />
                  </tfoot>
                )}
              </table>
            </div>
          )}
        </>
      )}
    </section>
  );
}

/** (524) Which programs declare and use a variable, and any that declare it with another value. */
function variablePrograms(x: VariableView): string {
  const { declares, declared, uses, others } = x.programs;
  const list = andList(uses);
  return [
    declares !== null ? panelText('variables.declares', { program: declares, name: x.name }) : panelText('variables.undeclared', { name: x.name }),
    ...(declares === null && declared !== null ? [panelText('variables.declared_before', { program: declared })] : []),
    uses.length === 0 ? panelText('variables.uses_none') : panelText(uses.length === 1 ? 'variables.uses_one' : 'variables.uses_many', { programs: list }),
    ...others.map((o) => panelText('variables.also_declares', { program: o.program, value: o.value })),
  ].join(' ');
}

function VariableRow({ x, types, lives }: { x: VariableView; types: VariableTypeView[]; lives: VariableLife[] }) {
  const number = x.kind === 'number';
  const { start } = x;
  const startText = start === null ? '–' : number ? num(start as string, 2) : (x.start_name ?? '');
  const nowText = number ? num(x.current as string, 2) : (x.current_name ?? '');
  const changed = start !== null && (number ? Number(x.current) !== Number(start) : idOf(x.current) !== idOf(start));
  // 527: only a `var` line is edited, so with none the fields are text.
  const fixed = x.by === null;
  const where = variablePrograms(x);
  // 653: a name or value the panel cuts short is whole in its hover, on the hover's first line.
  const startTip = `${number && start !== null ? String(Number(start)) : startText}\n${fixed ? '' : `${panelText('variables.start', { name: x.name })} `}${where}`;
  const nowTip = `${number ? `${String(Number(x.current))}\n` : ''}${panelText('variables.now', { name: x.name, type: number ? '' : `: ${nowText}` })} ${where}`;
  return (
    <tr class="variable" data-variable={x.name} data-kind={x.kind} data-life={x.life} data-undeclared={fixed || undefined} {...tip(where)}>
      <td {...tip(`${x.name}\n${where}`)}>
        {/* 387: in the Text mode's variable color. */}
        <code class="variable-name syn-variable">{x.name}</code>
      </td>
      <td {...tip(fixed ? where : panelText('variables.type', { name: x.name, name_again: x.name }))}>
        {types.length === 0 || fixed ? (
          <span class="variable-text">{capitalize(x.kind)}</span>
        ) : (
          <TypePick types={types} now={x.kind} label={`${x.name} type`} cls="variable-type" pick={(kind) => kind !== x.kind && edit({ type: 'set_variable_type', name: x.name, kind })} />
        )}
      </td>
      <td {...tip(fixed ? where : panelText(lives.includes('timeline') ? 'variables.life' : 'variables.life_act1', { name: x.name }))}>
        {fixed ? <span class="variable-text">{capitalize(x.life)}</span> : <LifePick now={x.life} lives={lives} label={panelText('variables.life_of', { name: x.name })} cls="variable-life" pick={(life) => edit({ type: 'set_variable_life', name: x.name, life })} />}
      </td>
      <td {...tip(startTip)}>
        {fixed || start === null ? <span class="variable-text">{startText}</span> : <StartField start={start} startName={x.start_name} types={types} label={panelText('variables.start_value', { name: x.name })} set={(value) => edit({ type: 'set_variable', name: x.name, value })} />}
      </td>
      <td class={`variable-current${changed ? ' changed' : start !== null ? ' same' : ''}`} data-current={number ? String(x.current) : idOf(x.current)} data-shown={nowText} {...tip(nowTip)}>
        <span class="variable-text">{nowText}</span>
      </td>
      <td>
        <button type="button" class="tiny" {...buttonTip(fixed ? where : panelText('variables.remove', { name: x.name }))} onClick={() => edit({ type: 'remove_variable', name: x.name })}>
          ×
        </button>
      </td>
    </tr>
  );
}

function AddVariable({ max, types, lives, program }: { max: number; types: VariableTypeView[]; lives: VariableLife[]; program: number }) {
  const [name, setName] = useState('');
  const [kind, setKind] = useState<VariableKind>('number');
  const [life, setLife] = useState<VariableLife>('run');
  const [number, setNumber] = useState('0');
  const [picked, setPicked] = useState('');
  const [text, setText] = useState('');
  const type = types.find((t) => t.kind === kind);
  const choices = type?.choices ?? [];
  const id = choices.some((o) => o.value === picked) ? picked : (choices[0]?.value ?? '');
  // 653: what its boxes may cut short, for their hovers.
  const shown = kind === 'number' ? number : kind === 'text' ? text : choices.find((o) => o.value === id)?.label;
  const add = () => {
    const n = name.trim().toUpperCase();
    const value = kind === 'number' ? typedNumber(number) : kind === 'text' ? named(kind, text) : id === '' ? null : named(kind, id);
    if (n === '' || value === null) return;
    if (edit({ type: 'add_variable', program, name: n, value, life })) {
      setName('');
      setNumber('0');
      setText('');
    }
  };
  return (
    <tr class="variable-add">
      <td {...tip(name.toUpperCase())}>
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
      </td>
      <td>
        <TypePick types={types} now={kind} label={panelText('variables.new_type')} cls="variable-new-type" pick={setKind} />
      </td>
      <td>
        <LifePick now={life} lives={lives} label={panelText('variables.new_life')} cls="variable-new-life" pick={setLife} />
      </td>
      <td {...tip(shown)}>
        {kind === 'number' ? (
          <NumberStart value={number} label={panelText('variables.new_start')} cls="variable-new-value" input={setNumber} enter={add} />
        ) : kind === 'text' ? (
          <input type="text" class="variable-new-value" aria-label={panelText('variables.new_start')} value={text} onInput={(ev) => setText(ev.currentTarget.value)} onKeyDown={(ev) => ev.key === 'Enter' && add()} />
        ) : (
          <NameStart type={type} now={id} label={panelText('variables.new_start')} cls="variable-new-value" pick={setPicked} />
        )}
      </td>
      <td colSpan={2}>
        <button type="button" class="tiny" data-testid="variable-add" {...buttonTip(panelText('variables.add'))} onClick={add}>
          Add
        </button>
      </td>
    </tr>
  );
}
