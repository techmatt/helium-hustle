// One row of a saved-things list (429): the Programs view's Library (Library.tsx), the
// Cortex's Talents library (TalentsLibrary.tsx) and the Menu's Saves and Autosaves
// (Saves.tsx). The row is `li > div.loadout-row` (the entry's name, what the caller puts
// beside it, then a "…" button) and, while open, the "…" menu (`div.loadout-menu`), then
// whatever the caller puts under it (Saves' Delete confirm). One behavior for all three:
// - the "…" button opens and closes the menu; a press outside the row, focus leaving the
//   row, or Esc closes it; picking an item acts, then closes it;
// - Rename swaps the name for a box holding it, focused: Enter renames (not to a blank
//   name), Esc or focus leaving cancels, and Esc there reaches nothing behind it (a view's
//   or the Menu's close).
// The callers draw the name, the row's buttons and the menu's items themselves (their tips,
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
}

export function useRowMenus<K extends string | number>(attr: string): RowMenus<K> {
  const [menu, setMenu] = useState<K | null>(null);
  const [renaming, setRenaming] = useState<K | null>(null);
  // A press outside the open menu's row closes it (some browsers never focus a clicked button).
  useEffect(() => {
    if (menu === null) return;
    const close = (e: PointerEvent) => {
      const row = (e.target as Element | null)?.closest?.(`[${attr}]`);
      if (row?.getAttribute(attr) !== String(menu)) setMenu(null);
    };
    document.addEventListener('pointerdown', close);
    return () => document.removeEventListener('pointerdown', close);
  }, [menu]);
  return { attr, menu, setMenu, renaming, setRenaming };
}

/** The box a Rename opens: Preact ignores autoFocus, so it takes focus itself. */
function RenameBox({ name, max, onRename, onDone }: { name: string; max: number; onRename: (name: string) => void; onDone: () => void }) {
  const [text, setText] = useState(name);
  const box = useRef<HTMLInputElement>(null);
  useEffect(() => box.current?.focus(), []);
  return (
    <input
      type="text"
      class="loadout-rename"
      value={text}
      aria-label={panelText('lists.new_name')}
      maxLength={max}
      ref={box}
      onInput={(e) => setText((e.target as HTMLInputElement).value)}
      onKeyDown={(e) => {
        if (e.key === 'Enter' && text.trim()) {
          onRename(text);
          onDone();
        } else if (e.key === 'Escape') {
          // Cancels the rename only, not the whole view or the Menu.
          e.stopPropagation();
          onDone();
        }
      }}
      onBlur={onDone}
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
  label,
  menuTestid,
  items,
  below,
  children,
}: {
  /** The row's key, written to `rows.attr`. */
  id: K;
  rows: RowMenus<K>;
  /** More attributes for the `li` (`data-save-name`). */
  attrs?: Record<string, string | number | undefined>;
  class?: string;
  /** The "…" button's class (`tiny`, the Cortex's `cx-btn`). */
  btn: string;
  /** The entry's name: the "…" button's label and the rename box's start. */
  name: string;
  nameMax: number;
  onRename: (name: string) => void;
  /** The name as the row shows it, while not renaming. */
  label: ComponentChildren;
  menuTestid: string;
  /** The menu's items (`role="menuitem"` buttons). */
  items: ComponentChildren;
  below?: ComponentChildren;
  /** What stands between the name and the "…" button: tags, a count, Load, Overwrite. */
  children: ComponentChildren;
}) {
  const open = rows.menu === id;
  const close = () => rows.setMenu(null);
  return (
    <li
      {...{ [rows.attr]: id }}
      {...attrs}
      class={cls}
      onFocusOut={(e) => {
        // Focus leaving the row closes its menu.
        if (open && !e.currentTarget.contains(e.relatedTarget as Node | null)) close();
      }}
      onKeyDown={(e) => e.key === 'Escape' && open && (e.stopPropagation(), close())}
    >
      <div class="loadout-row">
        {rows.renaming === id ? <RenameBox name={name} max={nameMax} onRename={onRename} onDone={() => rows.setRenaming(null)} /> : label}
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
      </div>
      {open && (
        // An item's click acts, then bubbles here and the menu closes (a disabled item
        // takes no click, and the menu stays).
        <div class="loadout-menu" role="menu" onClick={close}>
          {items}
        </div>
      )}
      {below}
    </li>
  );
}
