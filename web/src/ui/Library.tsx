// The loadout library under a program's toolbar: save the program (as new, or over a
// slot) and load, rename or delete saved ones. The library is career state: it outlives
// retirement, and loading is how a program comes back in a later run. Once Bootstrap is
// built (293), one saved program may be marked the startup program: it loads into Program A
// at every run's start. Every change is an engine action; the engine checks names and slots.

import { useState } from 'preact/hooks';
import type { View } from '../engine';
import { slotLetter } from '../format';
import { act } from '../store';
import { PanelLine } from './common';
import { lineText } from './ProgramLogic';
import { tip } from './helpText';

export type LibraryMode = 'save' | 'load';

export function Library({ v, program, mode, close }: { v: View; program: number; mode: LibraryMode; close: () => void }) {
  const [name, setName] = useState(`Program ${slotLetter(program)}, run ${v.run}`);
  const [renaming, setRenaming] = useState<number | null>(null);
  const [newName, setNewName] = useState('');
  const lib = v.library;
  const full = lib.length >= v.library_slots;
  const okName = name.trim().length > 0;
  const save = (slot: number | null) => {
    act({ type: 'save_loadout', program, slot, name: slot === null ? name : (lib[slot]?.name ?? name) });
    close();
  };
  return (
    <div class="library" data-testid="library" data-mode={mode}>
      {mode === 'save' && (
        <div class="library-save">
          <input
            type="text"
            data-testid="loadout-name"
            value={name}
            maxLength={v.loadout_name_max}
            onInput={(e) => setName((e.target as HTMLInputElement).value)}
            onKeyDown={(e) => e.key === 'Enter' && okName && !full && save(null)}
          />
          <button type="button" class="tiny" data-testid="loadout-save-new" disabled={!okName || full} onClick={() => save(null)}>
            Save as new
          </button>
          {full && <span class="muted"> Library full ({v.library_slots}): overwrite one below.</span>}
        </div>
      )}
      {lib.length === 0 ? (
        <p class="muted hint">
          <PanelLine id="programs.library_empty" />
        </p>
      ) : (
        <ul class="library-list">
          {lib.map((l, i) => (
            <li key={i} data-loadout={i} {...tip(l.entries.map((e) => '  '.repeat(e.depth ?? 0) + lineText(v, e)).join('\n'))}>
              {renaming === i ? (
                <input
                  type="text"
                  value={newName}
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
                <span class="loadout-name">{l.name}</span>
              )}
              <span class="muted">
                {' '}
                {l.entries.length} line{l.entries.length === 1 ? '' : 's'}
              </span>
              {v.startup === i && (
                <span class="startup-tag" data-testid={`loadout-startup-tag-${i}`} {...tip('Loads into Program A at the start of every run')}>
                  {' '}
                  startup
                </span>
              )}
              <span class="loadout-actions">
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
                {mode === 'save' ? (
                  <button type="button" class="tiny" data-testid={`loadout-overwrite-${i}`} onClick={() => save(i)}>
                    Overwrite
                  </button>
                ) : (
                  <button
                    type="button"
                    class="tiny"
                    data-testid={`loadout-load-${i}`}
                    {...tip(`Replace Program ${slotLetter(program)}'s lines with these`)}
                    onClick={() => {
                      act({ type: 'load_loadout', loadout: i, program });
                      close();
                    }}
                  >
                    Load
                  </button>
                )}
                <button
                  type="button"
                  class="tiny"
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
    </div>
  );
}
