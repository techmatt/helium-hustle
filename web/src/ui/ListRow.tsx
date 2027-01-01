// One row of a saved-things list (429): the Programs view's Library (Library.tsx), the
// Cortex's Talents library (TalentsLibrary.tsx) and the Menu's checkpoints
// (Saves.tsx). The row is `li > div.loadout-row` (the entry's name, the caller's tags and count,
// Rename, the caller's Load and Overwrite, then a "…" button) and, while open, the "…" menu
// (`div.loadout-menu`), then whatever the caller puts under it (Saves' Delete confirm). It keeps
// to one line: only the name gives way, cut with an ellipsis. One behavior for all three:
// - the "…" button opens and closes the menu; a press outside the row, focus leaving the
//   row, or Esc closes it; picking an item acts, then closes it;
// - Rename, a button just left of Load (624, Matt: it was under "…"), swaps the whole row for a
//   box holding the name, selected, so no other button of the row can be taken for its own (620, Matt: the old Save beside it was). Enter or a press
//   elsewhere keeps the new name, a blank or unchanged one changing nothing; Esc cancels, and
//   reaches nothing behind it (a view's or the Menu's close). The caller refuses a held name, or numbers it (Saves.tsx).
//   A row with no name of the player's yet has Keep there (632, `renameText`): the same box, holding
//   what the row is called, and the name it starts with may be kept as it is.
// The callers draw the name, the row's other buttons and the menu's items themselves (their tips,
// classes and `data-testid`s stay in their files, where scripts/testids.mjs reads them).

import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { panelText } from '../panelText';

/** A list's open menu and rename: `attr` is its rows' key attribute (`data-loadout`). */
export interface RowMenus<K extends string | number> {
  attr: string;
  menu: K | null;
  setMenu: (k: K | null) => void;
  renaming: K | null;
  setRenaming: (k: K | null) => void;
  /** A mouse button (or touch) is down: focus it moves closes no menu, its click does. */
  pressing: { current: boolean };
}

export function useRowMenus<K extends string | number>(attr: string): RowMenus<K> {
  const [menu, setMenu] = useState<K | null>(null);
  const [renaming, setRenaming] = useState<K | null>(null);
  const pressing = useRef(false);
  // A press outside the open menu's row closes it, on its click (624): closed as the button goes
  // down, the rows below move up from under it, and the press on one of their buttons is lost.
  // Captured, so a press on another row's "…" closes this menu before it opens its own.
  useEffect(() => {
    if (menu === null) return;
    const close = (e: MouseEvent) => {
      const row = (e.target as Element | null)?.closest?.(`[${attr}]`);
      if (row?.getAttribute(attr) !== String(menu)) setMenu(null);
    };
    const down = () => (pressing.current = true);
    const up = () => (pressing.current = false);
    document.addEventListener('click', close, true);
    document.addEventListener('pointerdown', down, true);
    document.addEventListener('pointerup', up, true);
    document.addEventListener('pointercancel', up, true);
    return () => {
      up();
      document.removeEventListener('click', close, true);
      document.removeEventListener('pointerdown', down, true);
      document.removeEventListener('pointerup', up, true);
      document.removeEventListener('pointercancel', up, true);
    };
  }, [menu]);
  return { attr, menu, setMenu, renaming, setRenaming, pressing };
}

/** The box a Rename opens: Preact ignores autoFocus, so it takes focus itself. */
function RenameBox({ name, max, any, onRename, onDone }: { name: string; max: number; any: boolean; onRename: (name: string) => void; onDone: () => void }) {
  const [text, setText] = useState(name);
  const box = useRef<HTMLInputElement>(null);
  // Closed: a box going away while it is typed in may still blur.
  const left = useRef(false);
  // 638: a press elsewhere keeps the name on its click, as it closes a menu (useRowMenus): kept as the
  // button goes down, the list sorts again under it, and the press on another row's button is lost.
  const pressing = useRef(false);
  const pressedOut = useRef<(() => void) | null>(null);
  useEffect(() => {
    box.current?.focus();
    box.current?.select();
    const settle = () => pressedOut.current?.();
    const down = () => (pressing.current = true);
    const up = () => {
      pressing.current = false;
      // A press that gives no click (let go elsewhere) keeps it too.
      setTimeout(settle);
    };
    document.addEventListener('mousedown', down, true);
    document.addEventListener('mouseup', up, true);
    document.addEventListener('click', settle, true);
    return () => {
      document.removeEventListener('mousedown', down, true);
      document.removeEventListener('mouseup', up, true);
      document.removeEventListener('click', settle, true);
    };
  }, []);
  const leave = (to: string | null) => {
    if (left.current) return;
    left.current = true;
    onDone();
    if (to !== null && to.trim() !== '' && (any || to.trim() !== name)) onRename(to.trim());
  };
  return (
    <input
      type="text"
      class="loadout-rename"
      value={text}
      aria-label={panelText('lists.new_name')}
      maxLength={max}
      ref={box}
      onInput={(e) => setText(e.currentTarget.value)}
      onKeyDown={(e) => {
        if (e.key === 'Enter') leave(e.currentTarget.value);
        else if (e.key === 'Escape') {
          // Cancels the rename only, not the whole view or the Menu.
          e.stopPropagation();
          leave(null);
        }
      }}
      // The window losing the focus is no press elsewhere: the box stays.
      onBlur={(e) => {
        if (document.activeElement === e.currentTarget) return;
        const to = e.currentTarget.value;
        if (pressing.current) pressedOut.current = () => leave(to);
        else leave(to);
      }}
    />
  );
}

export function ListRow<K extends string | number>({
  id,
  rows,
  attrs,
  class: cls,
  btn,
  name,
  nameMax,
  onRename,
  renameText,
  renameTestid,
  label,
  menuTestid,
  items,
  below,
  info,
  children,
}: {
  /** The row's key, written to `rows.attr`. */
  id: K;
  rows: RowMenus<K>;
  /** More attributes for the `li` (`data-save-name`). */
  attrs?: Record<string, string | number | undefined>;
  class?: string;
  /** The Rename and "…" buttons' class (`tiny`, the Cortex's `cx-btn`). */
  btn: string;
  /** The entry's name: the "…" button's label and the rename box's start. */
  name: string;
  nameMax: number;
  /** Left out: the row has no Rename. */
  onRename?: (name: string) => void;
  /** The button's word where it is not Rename (Keep): the box then gives any name, the one it opens
   * with too. */
  renameText?: string;
  renameTestid?: string;
  /** The name as the row shows it, while not renaming. */
  label: ComponentChildren;
  menuTestid: string;
  /** The menu's items (`role="menuitem"` buttons). */
  items: ComponentChildren;
  below?: ComponentChildren;
  /** What stands between the name and Rename: tags, a count. Like `children`, not shown while renaming. */
  info: ComponentChildren;
  /** What stands between Rename and the "…" button: Load, Overwrite. */
  children: ComponentChildren;
}) {
  const open = rows.menu === id;
  const renaming = onRename !== undefined && rows.renaming === id;
  const close = () => rows.setMenu(null);
  return (
    <li
      {...{ [rows.attr]: id }}
      {...attrs}
      class={cls}
      onFocusOut={(e) => {
        // Focus leaving the row closes its menu (a press that takes it, on its click: useRowMenus).
        if (open && !rows.pressing.current && !e.currentTarget.contains(e.relatedTarget as Node | null)) close();
      }}
      onKeyDown={(e) => e.key === 'Escape' && open && (e.stopPropagation(), close())}
    >
      <div class="loadout-row">
        {renaming ? (
          <RenameBox name={name} max={nameMax} any={renameText !== undefined} onRename={onRename} onDone={() => rows.setRenaming(null)} />
        ) : (
          <>
            {label}
            {info}
            {onRename && (
              <button
                type="button"
                class={btn}
                data-testid={renameTestid}
                onClick={() => {
                  close();
                  rows.setRenaming(id);
                }}
              >
                {renameText ?? 'Rename'}
              </button>
            )}
            {children}
            <button
              type="button"
              class={`${btn} loadout-more`}
              data-testid={menuTestid}
              aria-haspopup="menu"
              aria-expanded={open}
              aria-label={panelText('lists.more_for', { name })}
              onClick={() => rows.setMenu(open ? null : id)}
            >
              …
            </button>
          </>
        )}
      </div>
      {open && (
        // An item's click acts, then bubbles here and the menu closes (a disabled item
        // takes no click, and the menu stays).
        <div class="loadout-menu" role="menu" onClick={close}>
          {items}
        </div>
      )}
      {!renaming && below}
    </li>
  );
}
