// The Programs view's Library panel (344, Matt, Dec 12; was the right column's Save and Load
// row): every saved program, with Save (the tab open in the view, as new or over a slot)
// and, on each, Load (into that tab), Startup, Rename and Delete. The library is career
// state in the engine (it outlives retirement, and loading is how a program comes back in
// a later run); the web client also keeps it in browser storage, so it carries across new
// games and loaded saves (store.ts, `LIBRARY_KEY`). Once Bootstrap is built (293), one saved
// program may be marked the startup program: it loads into Program A at every run's start.
// Every change is an engine action; the engine checks names and slots. A saved program's
// preview card shows on its name only (`loadoutHelp`), titled with that name.

import { useState } from 'preact/hooks';
import type { View } from '../engine';
import { slotLetter } from '../format';
import { act } from '../store';
import { PanelLine } from './common';
import { loadoutHelp, tip } from './helpText';

export function Library({ v, program }: { v: View; program: number }) {
  const [name, setName] = useState(`Program ${slotLetter(program)}, run ${v.run}`);
  const [renaming, setRenaming] = useState<number | null>(null);
  const [newName, setNewName] = useState('');
  const lib = v.library;
  const full = lib.length >= v.library_slots;
  const empty = (v.programs[program]?.entries.length ?? 0) === 0;
  const okName = name.trim().length > 0;
  const letter = slotLetter(program);
  const save = (slot: number | null) => act({ type: 'save_loadout', program, slot, name: slot === null ? name : (lib[slot]?.name ?? name) });
  return (
    <section class="library" data-testid="library">
      <div class="library-head">
        <span class="library-title">Library</span>
        <span class="muted small">
          {' '}
          {lib.length}/{v.library_slots} saved
        </span>
        <span class="library-save">
          <input
            type="text"
            data-testid="loadout-name"
            aria-label="Name to save as"
            value={name}
            maxLength={v.loadout_name_max}
            onInput={(e) => setName((e.target as HTMLInputElement).value)}
            onKeyDown={(e) => e.key === 'Enter' && okName && !full && !empty && save(null)}
          />
          <button
            type="button"
            class="tiny"
            data-testid="loadout-save-new"
            disabled={!okName || full || empty}
            {...tip(empty ? `Program ${letter} has no lines to save` : `Save Program ${letter} to the library (kept across retirements)`)}
            onClick={() => save(null)}
          >
            Save Program {letter}
          </button>
          {full && <span class="muted small"> Library full: overwrite one below.</span>}
        </span>
      </div>
      {lib.length === 0 ? (
        <p class="muted hint">
          <PanelLine id="programs.library_empty" />
        </p>
      ) : (
        <ul class="library-list">
          {lib.map((l, i) => (
            <li key={i} data-loadout={i}>
              {renaming === i ? (
                <input
                  type="text"
                  value={newName}
                  aria-label="New name"
                  maxLength={v.loadout_name_max}
                  onInput={(e) => setNewName((e.target as HTMLInputElement).value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' && newName.trim()) {
                      act({ type: 'rename_loadout', loadout: i, name: newName });
                      setRenaming(null);
                    } else if (e.key === 'Escape') setRenaming(null);
                  }}
                  onBlur={() => setRenaming(null)}
                  autoFocus
                />
              ) : (
                <span class="loadout-name" tabIndex={0} {...loadoutHelp(i)}>
                  {l.name}
                </span>
              )}
              <span class="muted small">
                {' '}
                {l.entries.length} line{l.entries.length === 1 ? '' : 's'}
              </span>
              {v.startup === i && (
                <span class="startup-tag" data-testid={`loadout-startup-tag-${i}`}>
                  {' '}
                  startup
                </span>
              )}
              <span class="loadout-actions">
                <button
                  type="button"
                  class="tiny"
                  data-testid={`loadout-load-${i}`}
                  {...tip(`Replace Program ${letter}'s lines with these`)}
                  onClick={() => act({ type: 'load_loadout', loadout: i, program })}
                >
                  Load
                </button>
                <button
                  type="button"
                  class="tiny"
                  data-testid={`loadout-overwrite-${i}`}
                  disabled={empty}
                  {...tip(`Save Program ${letter}'s lines over this one, keeping its name`)}
                  onClick={() => save(i)}
                >
                  Overwrite
                </button>
                {(v.startup_open || v.startup === i) && (
                  <button
                    type="button"
                    class="tiny"
                    data-testid={`loadout-startup-${i}`}
                    disabled={!v.startup_open}
                    {...tip(
                      v.startup === i
                        ? 'The startup program: click to unmark it'
                        : 'Make it the startup program: it loads into Program A at the start of every run'
                    )}
                    onClick={() => act({ type: 'set_startup', loadout: v.startup === i ? null : i })}
                  >
                    {v.startup === i ? 'Unmark startup' : 'Startup'}
                  </button>
                )}
                <button
                  type="button"
                  class="tiny"
                  data-testid={`loadout-rename-${i}`}
                  onClick={() => {
                    setNewName(l.name);
                    setRenaming(i);
                  }}
                >
                  Rename
                </button>
                <button type="button" class="tiny" data-testid={`loadout-delete-${i}`} onClick={() => act({ type: 'delete_loadout', loadout: i })}>
                  Delete
                </button>
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
