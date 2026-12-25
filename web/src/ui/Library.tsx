// The Programs view's Library panel (344, Matt, Dec 12; was the right column's Save and Load
// row; 352: a list in the view's right column, under Variables, folding to "Library 3";
// 360: no cap, the list scrolls):
// the "Save Program X as [name] Save" box at the top (the tab open in the view, as a new
// slot), then every saved program as a row with its line count, Load (into that tab),
// Save (that tab's lines over it; 395: beside Load) and a "…" menu: Startup, Rename and
// Delete. 402: the tab's source program (the engine's `source`: the one it was loaded from or
// saved to) is tinted, green clean, yellow with unsaved edits; its Save saves at once, any
// other row's Save asks "Overwrite?" first (a second press saves; ~3 s or a press elsewhere
// disarms). Ctrl+S saves over the source, or with none focuses the Save-as name (429: the
// letter S, wherever the layout puts it: `saveKey.ts`). The library is career state in the engine
// (it outlives retirement, and loading is how a program comes back in a later run); the web
// client also keeps it in browser storage, so it carries across new games and loaded saves
// (store.ts, `LIBRARY_KEY`). Once Metaprogramming is researched (452), one saved program may be marked
// the startup program: it loads into Program A at every run's start, and its row says so.
// 435: the mark is the library's too, kept across every load (store.ts `keepStartupMark`);
// in a game with no Metaprogramming it waits, its row still tagged and able to unmark it.
// Every change is an engine action; the engine checks names and slots. Saving under a name
// the library holds replaces that program in place (389). A save shows no notice: the row
// it wrote flashes (392, `savedFlash.ts`); a refused one says why. A saved program's
// preview card shows on its name only (`loadoutHelp`), titled with that name. The rows'
// menu and rename: ListRow.tsx, shared with the Talents library and the Menu's saves.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { View } from '../engine';
import { slotLetter } from '../format';
import { act, held as clockHeld, setNotice, store, unmarkWaitingStartup } from '../store';
import { PanelLine } from './common';
import { loadoutHelp, tip } from './helpText';
import { ListRow, useRowMenus } from './ListRow';
import { isSaveKey } from './saveKey';
import { savedIndex, useSavedFlash } from './savedFlash';
import { FoldHead, useFold } from './SidePanel';
import { draftLines, flushDraft, followProgram } from './TextEditor';

/** (402) How long a row's "Overwrite?" stays armed. */
const ARM_MS = 3000;

export function Library({ v, program }: { v: View; program: number }) {
  const [open, toggle] = useFold('library');
  const [name, setName] = useState(`Program ${slotLetter(program)}, run ${v.run}`);
  const rows = useRowMenus<number>('data-loadout');
  // 402: the row whose Save asks "Overwrite?" now.
  const [armed, setArmed] = useState<number | null>(null);
  const nameBox = useRef<HTMLInputElement>(null);
  const focusName = useRef(false);
  const list = useRef<HTMLUListElement>(null);
  const [flashClass, flash] = useSavedFlash(list, 'data-loadout');
  // 402: an armed Save disarms after ~3 s or a press anywhere but on it.
  useEffect(() => {
    if (armed === null) return;
    const t = window.setTimeout(() => setArmed(null), ARM_MS);
    const away = (e: PointerEvent) => {
      const b = list.current?.querySelector(`[data-testid="loadout-overwrite-${armed}"]`);
      if (!b?.contains(e.target as Node)) setArmed(null);
    };
    document.addEventListener('pointerdown', away);
    return () => {
      window.clearTimeout(t);
      document.removeEventListener('pointerdown', away);
    };
  }, [armed]);
  // 402: Ctrl+S was pressed with no source while folded: the name box takes focus once open.
  useEffect(() => {
    if (open && focusName.current) {
      focusName.current = false;
      nameBox.current?.focus();
      nameBox.current?.select();
    }
  }, [open]);
  const lib = v.library;
  // 435: the mark is the library's. A game with no Metaprogramming holds none: the page's own
  // (`store.startupMark`) shows, waiting, and its row can still unmark it.
  const startup = v.startup_open ? v.startup : store.startupMark;
  const waiting = !v.startup_open;
  const source = v.programs[program]?.source ?? null;
  const unsaved = v.programs[program]?.unsaved ?? false;
  // 399: a Text draft typed and not applied yet counts: Save applies it first.
  const empty = (draftLines(program) ?? v.programs[program]?.entries.length ?? 0) === 0;
  const okName = name.trim().length > 0;
  const letter = slotLetter(program);
  const save = (slot: number | null) => {
    const as = slot === null ? name.trim() : (lib[slot]?.name ?? name);
    // 399: the lines on screen: an open Text draft is applied first (it may be refused).
    const why = flushDraft(program);
    if (why) return setNotice(`Program ${letter} not saved to the Library (${why}).`);
    if (!act({ type: 'save_loadout', program, slot, name: as })) return;
    // 392: no notice; the row it wrote flashes. 389: a new save under a name already held
    // replaced that program in place (the engine's call; the list not growing shows it).
    const after = store.view.library;
    flash(savedIndex(after, after.length > lib.length, slot, as));
  };
  // 402: Ctrl+S (Cmd+S) anywhere in the view saves the tab over its source, the browser's
  // save-page dialog held off; with no source, the Save-as name box takes focus.
  const latest = useRef({ source, empty, save, open, toggle });
  latest.current = { source, empty, save, open, toggle };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!isSaveKey(e)) return;
      e.preventDefault();
      if (e.repeat) return;
      // 425: a story page, run summary or fall over the view takes the key (the browser's
      // dialog still held off): nothing behind it is saved unseen.
      if (clockHeld()) return;
      const l = latest.current;
      const at = document.activeElement;
      // 425: typed in the Save-as box, it saves under that name, as Enter there does.
      if (at === nameBox.current && nameBox.current && nameBox.current.value.trim().length > 0) {
        if (!l.empty) l.save(null);
        return;
      }
      // 425: a Blocks number or note box being typed in sends its value only on Enter or
      // blur (its `change`): it is sent first, so the save holds what is on screen. No blur:
      // the box keeps its focus and caret.
      if (at instanceof HTMLInputElement && !at.closest('[data-testid="library"]')) {
        at.dispatchEvent(new Event('change', { bubbles: true }));
      }
      if (l.source !== null && store.view.library[l.source]) {
        if (!l.empty) l.save(l.source);
        else setNotice(`Program ${slotLetter(program)} has no lines to save`);
      } else if (l.open) {
        nameBox.current?.focus();
        nameBox.current?.select();
      } else {
        focusName.current = true;
        l.toggle();
      }
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);
  // A row's Save (402): on the source row at once; elsewhere a first press arms it.
  const rowSave = (i: number) => {
    if (i === source || armed === i) {
      setArmed(null);
      save(i);
    } else setArmed(i);
  };
  return (
    <section class="pv-panel library" data-testid="library" data-open={open}>
      <FoldHead
        open={open}
        toggle={() => {
          rows.setMenu(null);
          toggle();
        }}
        title="Library" count={`${lib.length}`} testid="library-fold" />
      {open && (
        <>
          <div class="library-save">
            <label for="loadout-name">Save Program {letter} as</label>
            <input
              id="loadout-name"
              ref={nameBox}
              type="text"
              data-testid="loadout-name"
              value={name}
              maxLength={v.loadout_name_max}
              onInput={(e) => setName((e.target as HTMLInputElement).value)}
              onKeyDown={(e) => e.key === 'Enter' && okName && !empty && save(null)}
            />
            <button
              type="button"
              class="tiny"
              data-testid="loadout-save-new"
              disabled={!okName || empty}
              {...tip(empty ? `Program ${letter} has no lines to save` : `Save Program ${letter} to the library (kept across retirements)`)}
              onClick={() => save(null)}
            >
              Save
            </button>
          </div>
          {lib.length === 0 ? (
            <p class="muted hint">
              <PanelLine id="programs.library_empty" />
            </p>
          ) : (
            <ul class="library-list" ref={list}>
              {lib.map((l, i) => (
                <ListRow
                  key={i}
                  id={i}
                  rows={rows}
                  class={[startup === i && 'startup', source === i && (unsaved ? 'source-unsaved' : 'source-clean'), flashClass(i)].filter(Boolean).join(' ') || undefined}
                  btn="tiny"
                  name={l.name}
                  nameMax={v.loadout_name_max}
                  onRename={(name) => act({ type: 'rename_loadout', loadout: i, name })}
                  label={
                    <span class="loadout-name" tabIndex={0} {...loadoutHelp(i)}>
                      {l.name}
                    </span>
                  }
                  menuTestid={`loadout-menu-${i}`}
                  items={
                    <>
                      {(v.startup_open || startup === i) && (
                        <button
                          type="button"
                          role="menuitem"
                          class="tiny"
                          data-testid={`loadout-startup-${i}`}
                          {...tip(
                            startup === i
                              ? 'The startup program: click to unmark it'
                              : 'Make it the startup program: it loads into Program A at the start of every run'
                          )}
                          onClick={() => (waiting ? unmarkWaitingStartup() : act({ type: 'set_startup', loadout: startup === i ? null : i }))}
                        >
                          {startup === i ? 'Unmark startup' : 'Startup'}
                        </button>
                      )}
                      <button type="button" role="menuitem" class="tiny" data-testid={`loadout-rename-${i}`} onClick={() => rows.setRenaming(i)}>
                        Rename
                      </button>
                      <button type="button" role="menuitem" class="tiny" data-testid={`loadout-delete-${i}`} onClick={() => act({ type: 'delete_loadout', loadout: i })}>
                        Delete
                      </button>
                    </>
                  }
                >
                  {startup === i && (
                    <span
                      class="startup-tag"
                      data-testid={`loadout-startup-tag-${i}`}
                      data-waiting={waiting ? '1' : undefined}
                      {...tip(
                        waiting
                          ? 'The startup program: it loads into Program A at the start of every run once you research Metaprogramming'
                          : 'The startup program: it loads into Program A at the start of every run'
                      )}
                    >
                      startup
                    </span>
                  )}
                  <span class="loadout-lines muted small">
                    {l.entries.length} line{l.entries.length === 1 ? '' : 's'}
                  </span>
                  <button
                    type="button"
                    class="tiny"
                    data-testid={`loadout-load-${i}`}
                    {...tip(`Replace Program ${letter}'s lines with these`)}
                    onClick={() => {
                      if (act({ type: 'load_loadout', loadout: i, program })) followProgram(program);
                    }}
                  >
                    Load
                  </button>
                  <button
                    type="button"
                    data-testid={`loadout-overwrite-${i}`}
                    disabled={empty}
                    class={armed === i ? 'tiny armed' : 'tiny'}
                    {...tip(
                      i === source
                        ? `Save Program ${letter}'s lines over this one, its source (Ctrl+S)`
                        : armed === i
                          ? `Press again to save Program ${letter}'s lines over this one`
                          : `Save Program ${letter}'s lines over this one, keeping its name (asks first)`
                    )}
                    onClick={() => rowSave(i)}
                  >
                    {armed === i ? 'Overwrite?' : 'Save'}
                  </button>
                </ListRow>
              ))}
            </ul>
          )}
        </>
      )}
    </section>
  );
}
