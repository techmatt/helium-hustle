// The Programs view's Library panel (344, Matt, Dec 12; was the right column's Save and Load
// row; 352: a list in the view's right column, under Variables, folding to "Library 3";
// 360: no cap, the list scrolls):
// the "Save Program X as [name] Save" box at the top (the tab open in the view, as a new
// slot), then every saved program as a row with its line count, Load (into that tab),
// Save (that tab's lines over it; 395: beside Load) and a "…" menu: Startup, Rename and
// Delete. 402: the tab's source program (the engine's `source`: the one it was loaded from or
// saved to) is tinted, green clean, yellow with unsaved edits; its Save saves at once, any
// other row's Save asks "Overwrite?" first (a second press saves; ~3 s or a press elsewhere
// disarms). Ctrl+S saves over the source, or with none focuses the Save-as name. The library is career state in the engine
// (it outlives retirement, and loading is how a program comes back in a later run); the web
// client also keeps it in browser storage, so it carries across new games and loaded saves
// (store.ts, `LIBRARY_KEY`). Once Bootstrap is built (293), one saved program may be marked
// the startup program: it loads into Program A at every run's start, and its row says so.
// Every change is an engine action; the engine checks names and slots. Saving under a name
// the library holds replaces that program in place (389). A save shows no notice: the row
// it wrote flashes (392, `savedFlash.ts`); a refused one says why. A saved program's
// preview card shows on its name only (`loadoutHelp`), titled with that name.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { View } from '../engine';
import { slotLetter } from '../format';
import { act, setNotice, store } from '../store';
import { PanelLine } from './common';
import { loadoutHelp, tip } from './helpText';
import { savedIndex, useSavedFlash } from './savedFlash';
import { FoldHead, useFold } from './SidePanel';
import { draftLines, flushDraft, followProgram } from './TextEditor';

/** (402) How long a row's "Overwrite?" stays armed. */
const ARM_MS = 3000;

export function Library({ v, program }: { v: View; program: number }) {
  const [open, toggle] = useFold('library');
  const [name, setName] = useState(`Program ${slotLetter(program)}, run ${v.run}`);
  const [renaming, setRenaming] = useState<number | null>(null);
  const [newName, setNewName] = useState('');
  const [menu, setMenu] = useState<number | null>(null);
  // 402: the row whose Save asks "Overwrite?" now.
  const [armed, setArmed] = useState<number | null>(null);
  const nameBox = useRef<HTMLInputElement>(null);
  const focusName = useRef(false);
  const list = useRef<HTMLUListElement>(null);
  const renameBox = useRef<HTMLInputElement>(null);
  const [flashClass, flash] = useSavedFlash(list, 'data-loadout');
  // Preact ignores autoFocus: the rename box takes focus itself (the menu that opened it is gone).
  useEffect(() => {
    if (renaming !== null) renameBox.current?.focus();
  }, [renaming]);
  // A press outside the open menu's row closes it (some browsers never focus a clicked button).
  useEffect(() => {
    if (menu === null) return;
    const close = (e: PointerEvent) => {
      const row = list.current?.querySelector(`[data-loadout="${menu}"]`);
      if (!row?.contains(e.target as Node)) setMenu(null);
    };
    document.addEventListener('pointerdown', close);
    return () => document.removeEventListener('pointerdown', close);
  }, [menu]);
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
      if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey || (e.code !== 'KeyS' && e.key.toLowerCase() !== 's')) return;
      e.preventDefault();
      if (e.repeat) return;
      // 425: a story page, run summary or fall over the view takes the key (the browser's
      // dialog still held off): nothing behind it is saved unseen.
      if (store.summary || store.fall || store.storyPages.length > 0) return;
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
  // A menu item acts, then the menu closes.
  const pick = (f: () => void) => () => {
    setMenu(null);
    f();
  };
  return (
    <section class="pv-panel library" data-testid="library" data-open={open}>
      <FoldHead
        open={open}
        toggle={() => {
          setMenu(null);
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
                <li
                  key={i}
                  data-loadout={i}
                  class={[v.startup === i && 'startup', source === i && (unsaved ? 'source-unsaved' : 'source-clean'), flashClass(i)].filter(Boolean).join(' ') || undefined}
                  onFocusOut={(e) => {
                    // Focus leaving the row closes its menu.
                    if (menu === i && !e.currentTarget.contains(e.relatedTarget as Node | null)) setMenu(null);
                  }}
                  onKeyDown={(e) => e.key === 'Escape' && menu === i && (e.stopPropagation(), setMenu(null))}
                >
                  <div class="loadout-row">
                    {renaming === i ? (
                      <input
                        type="text"
                        class="loadout-rename"
                        value={newName}
                        aria-label="New name"
                        maxLength={v.loadout_name_max}
                        onInput={(e) => setNewName((e.target as HTMLInputElement).value)}
                        onKeyDown={(e) => {
                          if (e.key === 'Enter' && newName.trim()) {
                            act({ type: 'rename_loadout', loadout: i, name: newName });
                            setRenaming(null);
                          } else if (e.key === 'Escape') {
                            // Cancels the rename only, not the whole view (Takeover's Esc).
                            e.stopPropagation();
                            setRenaming(null);
                          }
                        }}
                        onBlur={() => setRenaming(null)}
                        ref={renameBox}
                      />
                    ) : (
                      <span class="loadout-name" tabIndex={0} {...loadoutHelp(i)}>
                        {l.name}
                      </span>
                    )}
                    {v.startup === i && (
                      <span class="startup-tag" data-testid={`loadout-startup-tag-${i}`} {...tip('The startup program: it loads into Program A at the start of every run')}>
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
                      onClick={() => act({ type: 'load_loadout', loadout: i, program }) && followProgram(program)}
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
                    <button
                      type="button"
                      class="tiny loadout-more"
                      data-testid={`loadout-menu-${i}`}
                      aria-haspopup="menu"
                      aria-expanded={menu === i}
                      aria-label={`More for ${l.name}`}
                      onClick={() => setMenu(menu === i ? null : i)}
                    >
                      …
                    </button>
                  </div>
                  {menu === i && (
                    <div class="loadout-menu" role="menu">
                      {(v.startup_open || v.startup === i) && (
                        <button
                          type="button"
                          role="menuitem"
                          class="tiny"
                          data-testid={`loadout-startup-${i}`}
                          disabled={!v.startup_open}
                          {...tip(
                            v.startup === i
                              ? 'The startup program: click to unmark it'
                              : 'Make it the startup program: it loads into Program A at the start of every run'
                          )}
                          onClick={pick(() => act({ type: 'set_startup', loadout: v.startup === i ? null : i }))}
                        >
                          {v.startup === i ? 'Unmark startup' : 'Startup'}
                        </button>
                      )}
                      <button
                        type="button"
                        role="menuitem"
                        class="tiny"
                        data-testid={`loadout-rename-${i}`}
                        onClick={pick(() => {
                          setNewName(l.name);
                          setRenaming(i);
                        })}
                      >
                        Rename
                      </button>
                      <button type="button" role="menuitem" class="tiny" data-testid={`loadout-delete-${i}`} onClick={pick(() => act({ type: 'delete_loadout', loadout: i }))}>
                        Delete
                      </button>
                    </div>
                  )}
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </section>
  );
}
