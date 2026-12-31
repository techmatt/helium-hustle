// (352, Matt) The Programs view's right column folds: Variables and Library each have a
// header that collapses its panel, showing a count ("Variables 7", "Library 3"). Whether
// one is open is a UI preference kept in browser storage, not game state.

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import { storageGet, storageSet } from '../save';
import { foldKey } from '../storageKeys';

/** Open unless the player folded it; kept per panel. */
export function useFold(key: string): [boolean, () => void] {
  const storeKey = foldKey(key);
  const [open, setOpen] = useState(() => storageGet(storeKey) !== 'closed');
  const toggle = () => {
    setOpen(!open);
    // A private window may refuse storage: the panel still folds.
    storageSet(storeKey, open ? 'closed' : 'open');
  };
  return [open, toggle];
}

/** A fold's header: the arrow, its title and its count; a click anywhere on it folds, but on
 * `children` (a button at its end). */
export function FoldHead({ open, toggle, title, count, testid, children }: { open: boolean; toggle: () => void; title: ComponentChildren; count: string; testid: string; children?: ComponentChildren }) {
  return (
    <div class="pv-head" onClick={toggle}>
      <button type="button" class="pv-fold" data-testid={testid} aria-expanded={open} aria-label={open ? 'Collapse' : 'Expand'}>
        {open ? '▾' : '▸'}
      </button>
      <span class="pv-title">{title}</span>
      <span class="pv-count muted" data-count={count}>
        {count}
      </span>
      {children && (
        <span class="pv-head-end" onClick={(e) => e.stopPropagation()}>
          {children}
        </span>
      )}
    </div>
  );
}
