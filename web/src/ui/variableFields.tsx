// A program variable's type, start value and (527) lifetime as fields (328, 487): the Variables
// panel's rows and (524) a `var` line's row in Blocks draw the same ones.

import type { InputHTMLAttributes } from 'preact';
import { useState } from 'preact/hooks';
import { engine } from '../engine';
import type { VariableKind, VariableLife, VariableTypeView, VariableValue } from '../engine';
import { capitalize, decimalOf } from '../format';

/** A value's id, for a variable that holds a name, or its text ('' for a number). */
export function idOf(x: VariableValue): string {
  return typeof x === 'string' ? '' : Object.values(x)[0];
}

/** A value's type. */
export function kindOf(x: VariableValue): VariableKind {
  return typeof x === 'string' ? 'number' : (Object.keys(x)[0] as VariableKind);
}

/** `id` (a text itself) as a value of type `kind`. */
export function named(kind: VariableKind, id: string): VariableValue {
  return { [kind]: id } as VariableValue;
}

/** (663) A typed number as the engine's decimal, a short one (`1.5k`) too, and `.5` or `+5`; null for other text. */
export const typedNumber = (text: string): string | null => engine.readNumber(text) ?? (/^[-+]?[\d.]+$/.test(text.trim()) ? decimalOf(text) : null);

/** A number typed for a start value. `change`: on Enter, leaving it or Ctrl+S (Library.tsx). */
export function NumberStart({ value, label, cls, input, enter, change }: { value: string; label: string; cls: string; input: (text: string) => void; enter?: () => void; change?: (text: string) => void }) {
  return (
    <input
      type="text"
      inputMode="decimal"
      class={cls}
      aria-label={label}
      value={value}
      onInput={(ev) => input(ev.currentTarget.value)}
      onKeyDown={(ev) => ev.key === 'Enter' && enter?.()}
      onChange={(ev) => change?.(ev.currentTarget.value)}
    />
  );
}

/** (616) A text box for a text, its quotes left out: `set` gets a changed one, on Enter or leaving it. */
export function TextValue({ value, label, cls, set, field }: { value: string; label: string; cls: string; set: (text: string) => void; field?: InputHTMLAttributes<HTMLInputElement> }) {
  const [draft, setDraft] = useState<string | null>(null);
  // Redraws after every change, so a refused text goes back to the value at once.
  const [, redraw] = useState(0);
  return (
    <input
      type="text"
      class={cls}
      aria-label={label}
      value={draft ?? value}
      onInput={(ev) => setDraft(ev.currentTarget.value)}
      onChange={(ev) => {
        const text = ev.currentTarget.value;
        setDraft(null);
        redraw((n) => n + 1);
        if (text !== value) set(text);
      }}
      {...field}
    />
  );
}

/** The names a variable of type `type` may start at; `now` (with its name) is kept in the list
 * when it isn't one the player has seen this career. */
export function NameStart({ type, now, nowName, label, cls, pick }: { type: VariableTypeView | undefined; now: string; nowName?: string | null; label: string; cls: string; pick: (id: string) => void }) {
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

export function TypePick({ types, now, label, cls, pick }: { types: VariableTypeView[]; now: VariableKind; label: string; cls: string; pick: (kind: VariableKind) => void }) {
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
        <option key={t.kind} value={t.kind} disabled={t.kind !== 'number' && t.kind !== 'text' && t.choices.length === 0}>
          {t.label}
        </option>
      ))}
    </select>
  );
}

/** (527) How long the value lasts: (563) one of `lives`, or the one it has. */
export function LifePick({ now, lives, label, cls, pick }: { now: VariableLife; lives: VariableLife[]; label: string; cls: string; pick: (life: VariableLife) => void }) {
  return (
    <select
      class={cls}
      aria-label={label}
      value={now}
      onChange={(ev) => {
        const to = ev.currentTarget.value as VariableLife;
        // A change refused leaves the one it had.
        ev.currentTarget.value = now;
        if (to !== now) pick(to);
      }}
    >
      {(lives.includes(now) ? lives : [...lives, now]).map((life) => (
        <option key={life} value={life}>
          {capitalize(life)}
        </option>
      ))}
    </select>
  );
}

/** A start value's field, by its type: `set` gets a changed one. `startName`: a held name as the
 * game writes it. `field`: what a text box takes from the row it is in. */
export function StartField({ start, startName, types, label, set, field }: { start: VariableValue; startName?: string | null; types: VariableTypeView[]; label: string; set: (value: VariableValue) => void; field?: InputHTMLAttributes<HTMLInputElement> }) {
  const [draft, setDraft] = useState<string | null>(null);
  // Redraws after every change, so refused text goes back to the value at once.
  const [, redraw] = useState(0);
  if (typeof start !== 'string') {
    const kind = kindOf(start);
    if (kind === 'text') return <TextValue value={idOf(start)} label={label} cls="variable-start" set={(text) => set(named(kind, text))} field={field} />;
    return <NameStart type={types.find((t) => t.kind === kind)} now={idOf(start)} nowName={startName} label={label} cls="variable-start" pick={(id) => set(named(kind, id))} />;
  }
  const commit = (text: string) => {
    setDraft(null);
    redraw((n) => n + 1);
    const t = typedNumber(text);
    if (t !== null && Number(t) !== Number(start)) set(t);
  };
  return <NumberStart value={draft ?? engine.writtenNumber(String(Number(start)))} label={label} cls="variable-start" input={setDraft} change={commit} />;
}
