// The Programs view's Library panel (344, Matt, Dec 12; 352: a list in the view's right column,
// under Variables, folding to "Library 3"; 360: no cap, the list scrolls). On top, the one place to
// save (620): the "Save Program X as [name]" box, which starts with the name of the open tab's source
// program (the engine's `source`: the one it was loaded from or saved to) and follows it. Its
// button saves over the source at once, or adds a new program; under another saved program's
// name it reads Replace, and one press replaces that program in place (389). Ctrl+S saves over the
// source, or with none focuses the name (429: the letter S, wherever the layout puts it:
// `saveKey.ts`). Then every saved program as a row, in the engine's order (`library_order`), with its
// line count, Rename (624), Load (into the open tab; 620: over unsaved edits a first press asks) and
// a "…" menu: Startup and Delete. The source's row is tinted, green clean, yellow with unsaved
// edits (402). The library is career state in the engine
// (it outlives retirement, as the tabs themselves do: 549); the web
// client also keeps it in browser storage, so it carries across new games and loaded saves
// (store.ts, `LIBRARY_KEY`). Once Metaprogramming is researched (452), one saved program may be marked
// the startup program: it loads into Program A at every run's start (549: not over unsaved
// edits), and its row says so.
// 435: the mark is the library's too, kept across every load (store.ts `keepStartupMark`);
// in a game with no Metaprogramming it waits, its row still tagged and able to unmark it.
// 621: the header ends with Open folder, where the local server keeps the programs as files.
// Every change is an engine action; the engine checks names and slots. A save shows no notice:
// the row it wrote flashes (392, `savedFlash.ts`); a refused one says why. A saved program's
// preview card shows on its name only (`loadoutHelp`), titled with that name. The rows'
// menu and rename: ListRow.tsx, shared with the Talents library and the Menu's saves.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { View } from '../engine';
import { slotLetter } from '../format';
import { act, held as clockHeld, setNotice, store, unmarkWaitingStartup } from '../store';
import { PanelLine } from './common';
import { loadoutHelp, tip } from './helpText';
import { ListRow, useRowMenus } from './ListRow';
import { OpenFolder } from './OpenFolder';
import { isSaveKey } from './saveKey';
import { savedIndex, useSavedFlash } from './savedFlash';
import { FoldHead, useFold } from './SidePanel';
import { draftLines, flushDraft, followProgram, renameSaved } from './textDraft';
import { panelText } from '../panelText';

/** (620) How long a row's "Discard edits?" stays armed. */
const ARM_MS = 3000;

export function Library({ v, program }: { v: View; program: number }) {
  const [open, toggle] = useFold('library');
  // 620: what is typed in the Save box, for the tab and source it was typed under.
  const [typed, setTyped] = useState<{ of: string; text: string } | null>(null);
  const rows = useRowMenus<number>('data-loadout');
  // 620: the row whose Load asks "Discard edits?" now.
  const [armed, setArmed] = useState<number | null>(null);
  const nameBox = useRef<HTMLInputElement>(null);
  const focusName = useRef(false);
  const list = useRef<HTMLUListElement>(null);
  const [flashClass, flash] = useSavedFlash(list, 'data-loadout');
  // An armed Load disarms after ~3 s, a press anywhere but on it, or another tab opened.
  useEffect(() => {
    if (armed === null) return;
    const t = window.setTimeout(() => setArmed(null), ARM_MS);
    const away = (e: PointerEvent) => {
      const b = list.current?.querySelector(`[data-testid="loadout-load-${armed}"]`);
      if (!b?.contains(e.target as Node)) setArmed(null);
    };
    document.addEventListener('pointerdown', away);
    return () => {
      window.clearTimeout(t);
      document.removeEventListener('pointerdown', away);
    };
  }, [armed]);
  useEffect(() => setArmed(null), [program]);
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
  const startup = v.meta_open ? v.startup : store.startupMark;
  const waiting = !v.meta_open;
  const order = startup !== null && waiting ? [startup, ...v.library_order.filter((i) => i !== startup)] : v.library_order;
  const source = v.programs[program]?.source ?? null;
  const own = source === null ? undefined : lib[source]?.name;
  const unsaved = v.programs[program]?.unsaved ?? false;
  // 399: a Text draft typed and not applied yet counts: Save applies it first.
  const drafted = draftLines(program);
  const empty = (drafted ?? v.programs[program]?.entries.length ?? 0) === 0;
  const letter = slotLetter(program);
  const follows = JSON.stringify([program, source, own]);
  const name = typed?.of === follows ? typed.text : (own ?? panelText('programs.save_name', { letter, run: v.run }));
  const okName = name.trim().length > 0;
  // Where Save writes: over the source by its own name, over the program that has the name, else a new one.
  const held = lib.findIndex((l) => l.name === name.trim());
  const to = own !== undefined && name.trim() === own ? source : held < 0 ? null : held;
  const replaces = to !== null && to !== source;
  const save = (slot: number | null) => {
    const as = slot === null ? name.trim() : (lib[slot]?.name ?? name);
    // 399: the lines on screen: an open Text draft is applied first (it may be refused).
    const why = flushDraft(program);
    if (why) return setNotice(panelText('library.not_saved', { letter, why }));
    if (!act({ type: 'save_loadout', program, slot, name: as })) return;
    setTyped(null);
    // 392: no notice; the row it wrote flashes.
    const after = store.view.library;
    flash(savedIndex(after, after.length > lib.length, slot, as));
  };
  // 402: Ctrl+S (Cmd+S) anywhere in the view saves the tab over its source, the browser's
  // save-page dialog held off; with no source, the Save-as name box takes focus.
  const latest = useRef({ source, to, empty, save, open, toggle });
  latest.current = { source, to, empty, save, open, toggle };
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
        if (!l.empty) l.save(l.to);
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
        else setNotice(panelText('library.no_lines', { program: slotLetter(program) }));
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
  // 620: a Load over unsaved edits, a draft's too, asks once: the second press loads.
  const dirty = unsaved || drafted !== null;
  const loadRow = (i: number) => {
    const risk = (store.view.programs[program]?.unsaved ?? false) || draftLines(program) !== null;
    if (risk && armed !== i) return setArmed(i);
    setArmed(null);
    if (act({ type: 'load_loadout', loadout: i, program })) followProgram(program);
  };
  return (
    <section class="pv-panel library" data-testid="library" data-open={open}>
      <FoldHead
        open={open}
        toggle={() => {
          rows.setMenu(null);
          toggle();
        }}
        title="Library" count={`${lib.length}`} testid="library-fold">
        <OpenFolder kind="programs" btn="tiny" />
      </FoldHead>
      {open && (
        <>
          <div class="library-save">
            <label for="loadout-name"><PanelLine id="library.save_as" vars={{ letter }} /></label>
            <input
              id="loadout-name"
              ref={nameBox}
              type="text"
              data-testid="loadout-name"
              value={name}
              maxLength={v.loadout_name_max}
              onInput={(e) => setTyped({ of: follows, text: e.currentTarget.value })}
              onKeyDown={(e) => e.key === 'Enter' && okName && !empty && save(to)}
            />
            <button
              type="button"
              class="tiny"
              data-testid="loadout-save-new"
              disabled={!okName || empty}
              {...tip(
                empty
                  ? panelText('library.no_lines', { program: letter })
                  : replaces
                    ? panelText('library.save_over', { program: letter, name: name.trim() })
                    : to !== null
                      ? panelText('library.save_source', { program: letter, name: name.trim() })
                      : panelText('library.save', { program: letter }),
              )}
              onClick={() => save(to)}
            >
              {replaces ? 'Replace' : 'Save'}
            </button>
          </div>
          {lib.length === 0 ? (
            <p class="muted hint">
              <PanelLine id="programs.library_empty" />
            </p>
          ) : (
            <ul class="library-list" ref={list}>
              {order.map((i) => ({ i, l: lib[i] })).map(({ i, l }) => (
                <ListRow
                  key={i}
                  id={i}
                  rows={rows}
                  class={[startup === i && 'startup', source === i && (unsaved ? 'source-unsaved' : 'source-clean'), flashClass(i)].filter(Boolean).join(' ') || undefined}
                  btn="tiny"
                  name={l.name}
                  nameMax={v.loadout_name_max}
                  onRename={(name) => renameSaved({ type: 'rename_loadout', loadout: i, name })}
                  renameTestid={`loadout-rename-${i}`}
                  label={
                    <span class="loadout-name" tabIndex={0} {...loadoutHelp(i)}>
                      {l.name}
                    </span>
                  }
                  menuTestid={`loadout-menu-${i}`}
                  items={
                    <>
                      {(v.meta_open || startup === i) && (
                        <button
                          type="button"
                          role="menuitem"
                          class="tiny"
                          data-testid={`loadout-startup-${i}`}
                          {...tip(
                            startup === i
                              ? panelText('library.startup_unmark')
                              : panelText('library.startup_mark')
                          )}
                          onClick={() => (waiting ? unmarkWaitingStartup() : act({ type: 'set_startup', loadout: startup === i ? null : i }))}
                        >
                          {startup === i ? panelText('programs.unmark_startup') : 'Startup'}
                        </button>
                      )}
                      <button type="button" role="menuitem" class="tiny" data-testid={`loadout-delete-${i}`} onClick={() => act({ type: 'delete_loadout', loadout: i })}>
                        Delete
                      </button>
                    </>
                  }
                  info={
                    <>
                      {startup === i && (
                        <span
                          class="startup-tag"
                          data-testid={`loadout-startup-tag-${i}`}
                          data-waiting={waiting ? '1' : undefined}
                          {...tip(
                            waiting
                              ? panelText('library.startup_later')
                              : panelText('library.startup')
                          )}
                        >
                          startup
                        </span>
                      )}
                      <span class="loadout-lines muted small">
                        {l.entries.length} line{l.entries.length === 1 ? '' : 's'}
                      </span>
                    </>
                  }
                >
                  <button
                    type="button"
                    class={armed === i && dirty ? 'tiny armed' : 'tiny'}
                    data-testid={`loadout-load-${i}`}
                    {...tip(panelText(armed === i && dirty ? 'library.replace_again' : 'library.replace', { program: letter }))}
                    onClick={() => loadRow(i)}
                  >
                    {armed === i && dirty ? panelText('library.discard') : 'Load'}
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
