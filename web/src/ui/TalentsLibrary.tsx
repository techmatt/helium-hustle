// The Cortex's Talents library (360, Matt, Dec 14: talent setups apart from programs; was a
// loadout picker in the Cortex bar): the Programs view's Library pattern, in the Cortex's
// left column above the Grand Theorems. A "Save talents as [name] Save" box on top, then
// every saved setup as a row with its talent count, Load and a "…" menu: Rename, Delete and
// Overwrite. Loading is a free respec into the setup (its talents taken in order as points
// come, a swap waiting for the next retirement); loading a program never touches talents.
// No cap: the list scrolls. Every change is an engine action; the engine checks names.
// Saving under a name the list holds replaces that setup in place (389). A save shows no
// notice: the row it wrote flashes (392, `savedFlash.ts`); a refused one says why.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { CortexView } from '../engine';
import { act, store } from '../store';
import { tip } from './helpText';
import { savedIndex, useSavedFlash } from './savedFlash';

export function TalentsLibrary({ cx, nameMax, say }: { cx: CortexView; nameMax: number; say: (text: string) => void }) {
  const lib = cx.talents;
  const [name, setName] = useState(`Talents ${lib.length + 1}`);
  const [renaming, setRenaming] = useState<number | null>(null);
  const [newName, setNewName] = useState('');
  const [menu, setMenu] = useState<number | null>(null);
  const list = useRef<HTMLUListElement>(null);
  const renameBox = useRef<HTMLInputElement>(null);
  const [flashClass, flash] = useSavedFlash(list, 'data-setup');
  // Preact ignores autoFocus: the rename box takes focus itself (the menu that opened it is gone).
  useEffect(() => {
    if (renaming !== null) renameBox.current?.focus();
  }, [renaming]);
  // A press outside the open menu's row closes it.
  useEffect(() => {
    if (menu === null) return;
    const close = (e: PointerEvent) => {
      const row = list.current?.querySelector(`[data-setup="${menu}"]`);
      if (!row?.contains(e.target as Node)) setMenu(null);
    };
    document.addEventListener('pointerdown', close);
    return () => document.removeEventListener('pointerdown', close);
  }, [menu]);
  const okName = name.trim().length > 0;
  const save = (slot: number | null) => {
    const as = slot === null ? name.trim() : (lib[slot]?.name ?? name);
    if (act({ type: 'save_talents', slot, name: as })) {
      // 392: no notice; the row it wrote flashes. 389: a new save under a name already
      // held replaced that setup (the engine's call; the list not growing shows it).
      const after = store.view.cortex?.talents ?? [];
      const grew = after.length > lib.length;
      flash(savedIndex(after, grew, slot, as));
      if (grew) setName(`Talents ${lib.length + 2}`);
    }
  };
  const load = (i: number) => {
    const t = lib[i];
    if (!t) return;
    if (t.blocked) return say(`Can’t load: ${t.blocked}`);
    // 381: while paused a load is a draft edit (376), so nothing is taken until play resumes.
    if (act(t.load))
      say(
        store.view.cortex?.draft
          ? `Drafted ${t.name}: committed when you resume, then its talents are taken in order as points come (a swap waits for your next retirement)`
          : `Loaded ${t.name}: its talents are taken in order as points come (a swap waits for your next retirement)`,
      );
  };
  // A menu item acts, then the menu closes.
  const pick = (f: () => void) => () => {
    setMenu(null);
    f();
  };
  return (
    <section class="cx-talents" data-testid="cortex-talents">
      <h3 class="cx-talents-title">Talents</h3>
      <div class="library-save">
        <label for="talents-name">Save talents as</label>
        <input
          id="talents-name"
          type="text"
          data-testid="talents-name"
          value={name}
          maxLength={nameMax}
          onInput={(e) => setName((e.target as HTMLInputElement).value)}
          onKeyDown={(e) => {
            // Typing here never reaches the view's own keys (Esc closes the view).
            e.stopPropagation();
            if (e.key === 'Enter' && okName) save(null);
          }}
        />
        <button type="button" class="cx-btn" data-testid="talents-save-new" disabled={!okName} {...tip('Save this talent setup, in the order taken, as a new entry, or over the first one of that name (kept across retirements and timelines)')} onClick={() => save(null)}>
          Save
        </button>
      </div>
      {lib.length === 0 ? (
        <p class="cx-dim cx-talents-empty">No talent setups saved yet.</p>
      ) : (
        <ul class="library-list cx-talents-list" ref={list}>
          {lib.map((t, i) => (
            <li
              key={i}
              data-setup={i}
              class={flashClass(i)}
              onFocusOut={(e) => {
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
                    maxLength={nameMax}
                    onInput={(e) => setNewName((e.target as HTMLInputElement).value)}
                    onKeyDown={(e) => {
                      e.stopPropagation();
                      if (e.key === 'Enter' && newName.trim()) {
                        act({ type: 'rename_talents', setup: i, name: newName });
                        setRenaming(null);
                      } else if (e.key === 'Escape') {
                        setRenaming(null);
                      }
                    }}
                    onBlur={() => setRenaming(null)}
                    ref={renameBox}
                  />
                ) : (
                  <span class="loadout-name" data-testid={`talents-name-${i}`}>
                    {t.name}
                  </span>
                )}
                <span class="loadout-lines cx-dim">
                  {t.points} talent{t.points === 1 ? '' : 's'}
                </span>
                <button
                  type="button"
                  class="cx-btn"
                  data-testid={`talents-load-${i}`}
                  aria-disabled={!!t.blocked}
                  {...tip(t.blocked ?? 'A free respec into this setup: its talents are taken in their saved order with the points you have, then each new point goes to the next it can take; a removal waits for your next retirement')}
                  onClick={() => load(i)}
                >
                  Load
                </button>
                <button
                  type="button"
                  class="cx-btn loadout-more"
                  data-testid={`talents-menu-${i}`}
                  aria-haspopup="menu"
                  aria-expanded={menu === i}
                  aria-label={`More for ${t.name}`}
                  onClick={() => setMenu(menu === i ? null : i)}
                >
                  …
                </button>
              </div>
              {menu === i && (
                <div class="loadout-menu" role="menu">
                  <button
                    type="button"
                    role="menuitem"
                    class="cx-btn"
                    data-testid={`talents-rename-${i}`}
                    onClick={pick(() => {
                      setNewName(t.name);
                      setRenaming(i);
                    })}
                  >
                    Rename
                  </button>
                  <button type="button" role="menuitem" class="cx-btn" data-testid={`talents-delete-${i}`} onClick={pick(() => act({ type: 'delete_talents', setup: i }) && say(`Deleted ${t.name}`))}>
                    Delete
                  </button>
                  <button type="button" role="menuitem" class="cx-btn" data-testid={`talents-overwrite-${i}`} {...tip('Save this talent setup over this one, keeping its name')} onClick={pick(() => save(i))}>
                    Overwrite
                  </button>
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
