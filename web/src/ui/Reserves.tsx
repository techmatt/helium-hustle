// The Projects page's Reserve panel (663): one line with the switch and what is set; opened, a slider
// and its number for each resource. Every row, stop and amount is the view's (`reserves`).

import { useEffect, useRef, useState } from 'preact/hooks';
import { engine, type ReserveAmount, type ReserveRow, type View } from '../engine';
import { num, uncomma } from '../format';
import { act } from '../store';
import { PanelLine, ResChip } from './common';
import { buttonTip, tip } from './helpText';
import { panelText } from '../panelText';
import { RESERVES_OPEN_KEY } from '../storageKeys';
import { storageGet, storageSet } from '../save';

/** A reserve as the page shows it, exact: `20%`, or an amount (`12,345`). */
const shown = (x: ReserveAmount): string => ('percent' in x ? `${x.percent}%` : x.n.toLocaleString('en-US'));
const isNone = (x: ReserveAmount): boolean => ('percent' in x ? x.percent === 0 : x.n === 0);
/** The same as it is typed: `20%`, `1500`. */
const typed = (x: ReserveAmount): string => ('percent' in x ? `${x.percent}%` : String(x.n));

/** The reserve `text` types (`1500`, `1,500` as the box shows it, `1.5k`, `20%`), or null when it is none; the
 * engine has the last word. */
function readReserve(text: string): ReserveAmount | null {
  const percent = /^(\d{1,3})\s*%$/.exec(text.trim());
  if (percent) return { percent: Number(percent[1]) };
  const n = engine.readCount(uncomma(text));
  return n === null ? null : { n };
}

export function Reserves({ v }: { v: View }) {
  const { on, rows } = v.reserves;
  const [open, setOpen] = useState(() => storageGet(RESERVES_OPEN_KEY) === '1');
  const set = rows.filter((x) => !isNone(x.set));
  const toggle = () => {
    storageSet(RESERVES_OPEN_KEY, open ? '0' : '1');
    setOpen(!open);
  };
  return (
    <section class={`reserves${on ? '' : ' is-off'}`} data-testid="reserves" data-on={on}>
      <div class="reserves-head">
        <button type="button" class="tiny" data-testid="reserves-open" aria-expanded={open} {...buttonTip(panelText(open ? 'projects.reserve_close' : 'projects.reserve_open'))} onClick={toggle}>
          {open ? '▾' : '▸'}
        </button>
        <b {...tip(panelText('projects.reserve_hint'))}>
          <PanelLine id="projects.reserve" />
        </b>
        <label class="reserves-switch" {...tip(panelText('projects.reserve_switch'))}>
          <input type="checkbox" role="switch" data-testid="reserves-switch" checked={on} aria-label={panelText('projects.reserve')} onChange={() => act({ type: 'set_reserves_on', on: !on })} /> {on ? 'On' : 'Off'}
        </label>
        <span class="reserves-set" data-testid="reserves-set">
          {set.length === 0 ? (
            <span class="muted">
              <PanelLine id="projects.reserve_none" />
            </span>
          ) : (
            set.map((x) => (
              <span class="reserves-item" key={x.id}>
                <ResChip v={v} id={x.id} /> {x.name} {shown(x.set)}
              </span>
            ))
          )}
        </span>
      </div>
      {open && (
        <div class="reserves-rows">
          {rows.map((x) => (
            <Row key={x.id} v={v} x={x} />
          ))}
        </div>
      )}
    </section>
  );
}

/** One resource's slider and number. A value between stops shows as it is, the handle between them;
 * a drag snaps to the stops, and is sent when it ends. */
function Row({ v, x }: { v: View; x: ReserveRow }) {
  const [drag, setDrag] = useState<number | null>(null);
  const [text, setText] = useState<string | null>(null);
  const slider = useRef<HTMLInputElement>(null);
  const found = useRef('');
  const last = x.stops.length - 1;
  const percents = 'percent' in x.stops[last];
  const at = drag ?? Number(x.at);
  const now = drag === null ? x.set : x.stops[drag];
  const send = (reserve: ReserveAmount) => typed(reserve) !== typed(x.set) && !(isNone(reserve) && isNone(x.set)) && act({ type: 'set_reserve', resource: x.id, reserve });
  const commit = (raw: string) => {
    setText(null);
    // Left as it was found: a program may have set another meanwhile.
    if (raw === found.current) return;
    const reserve = raw.trim() === '' ? { n: 0 } : readReserve(raw);
    if (reserve) send(reserve);
  };
  // A native `change`: once the drag ends, or on each key (Preact's own onChange is the same event,
  // but the handle must go back to a value the engine kept).
  useEffect(() => {
    if (drag === null && slider.current) slider.current.value = String(at);
  });
  const snap = (el: HTMLInputElement) => Math.max(0, Math.min(last, Math.round(Number(el.value))));
  return (
    <div class="reserve-row" data-reserve={x.id}>
      <span class="reserve-name">
        <ResChip v={v} id={x.id} /> {x.name}
      </span>
      <input
        ref={slider}
        type="range"
        min={0}
        max={last}
        step="any"
        value={at}
        aria-label={panelText('projects.reserve_slider', { resource: x.name })}
        aria-valuetext={shown(now)}
        onInput={(ev) => setDrag(snap(ev.currentTarget))}
        onChange={(ev) => {
          const stop = x.stops[snap(ev.currentTarget)];
          setDrag(null);
          send(stop);
        }}
        // A drag back to where it began may end with no `change`.
        onPointerUp={() => setTimeout(() => setDrag(null))}
        onPointerCancel={() => setDrag(null)}
        onBlur={() => setDrag(null)}
        onKeyDown={(ev) => {
          // One stop a key: the handle's own step is as fine as a value between stops.
          const by = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[ev.key];
          if (by === undefined) return;
          ev.preventDefault();
          // A number past the last stop stays.
          if (by > 0 && Number(x.at) >= last) return;
          const next = by > 0 ? Math.floor(Number(x.at)) + 1 : Math.ceil(Number(x.at)) - 1;
          send(x.stops[Math.max(0, Math.min(last, next))]);
        }}
      />
      <input
        type="text"
        class="reserve-number"
        size={7}
        autoComplete="off"
        aria-label={panelText('projects.reserve_slider', { resource: x.name })}
        {...tip(panelText(percents ? 'projects.reserve_number_percent' : 'projects.reserve_number'))}
        value={text ?? shown(now)}
        // A press puts the caret down after the focus: all is selected again, so typing replaces it.
        onClick={(ev) => {
          const el = ev.currentTarget;
          if (el.value === found.current && el.selectionStart === el.selectionEnd) el.select();
        }}
        onFocus={(ev) => {
          found.current = typed(x.set);
          setText(found.current);
          const el = ev.currentTarget;
          requestAnimationFrame(() => el.select());
        }}
        onInput={(ev) => setText(ev.currentTarget.value)}
        onBlur={(ev) => commit(ev.currentTarget.value)}
        onKeyDown={(ev) => {
          if (ev.key === 'Enter') ev.currentTarget.blur();
          if (ev.key === 'Escape') {
            ev.stopPropagation();
            setText(found.current);
            ev.currentTarget.value = found.current;
            ev.currentTarget.blur();
          }
        }}
      />
      <span class="muted small reserve-amount">{'percent' in now && drag === null && !isNone(now) && <PanelLine id="projects.reserve_amount" vars={{ amount: num(x.amount) }} />}</span>
    </div>
  );
}
