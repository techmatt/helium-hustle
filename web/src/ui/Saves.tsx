// The Menu's Saves tab (396, Matt, Dec 18). Named saves in the Programs Library's row layout
// and wording (Library.tsx): a "Save game as [name] Save" box, then a row per save with Load
// and Overwrite on it and Rename, Export and Delete under "…" (Overwrite is quiet, the row
// flashes; Delete confirms). Autosaves are a short list of their own, rolled by the game and
// never a named save. Then the two restart points ("Restart this run", "Restart this
// timeline": free, each loads its point paused), "New game from…" (a new career; with Cheats
// on, the saved starts: Act 2 start, Act 2 Timeline 4), and the files (one save, the two
// libraries together, everything). Loading anything reloads the page to it, paused, after the
// game in play is autosaved. All of it is saves.ts's and store.ts's; nothing here holds a rule.

import { Fragment } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { overrideText, savedCheckpoints, type SavedCheckpoint } from '../checkpoints';
import { DEV } from '../dev';
import { engine } from '../engine';
import type { SaveMeta } from '../savedb';
import {
  backupGameReads,
  exportEverything,
  exportOne,
  importEverything,
  importOne,
  load,
  MAX_AUTOSAVES,
  overwrite,
  readBackupFile,
  readLibrariesFile,
  remove,
  rename,
  restart,
  saveAs,
  savesView,
  sorted,
  type BackupFile,
  type LibrariesFile,
} from '../saves';
import {
  checkpointStale,
  exportLibraries,
  importLibraries,
  libraryClashes,
  loadSavedCheckpoint,
  newCareer,
  pilotStatus,
  restartPoints,
  setNotice,
  type Store,
} from '../store';
import { PanelLine } from './common';
import { tip } from './helpText';
import { useSavedFlash } from './savedFlash';

/** The longest name a save takes. */
const NAME_MAX = 40;

const LOAD_TIP = 'Load this game, paused. The game in play is kept as an autosave first.';
const said = (e: unknown) => setNotice(e instanceof Error ? e.message : String(e));

export function Saves({ s }: { s: Store }) {
  const v = s.view;
  const list = savesView.list;
  const named = sorted(list, 'named');
  const autos = sorted(list, 'auto');
  const [name, setName] = useState('');
  const [menu, setMenu] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [newName, setNewName] = useState('');
  const [deleting, setDeleting] = useState<string | null>(null);
  const rows = useRef<HTMLUListElement>(null);
  const renameBox = useRef<HTMLInputElement>(null);
  const [flashClass, flash] = useSavedFlash(rows, 'data-save-row');
  // The row to flash once the list holds it (a save lands a moment after its click).
  const [wrote, setWrote] = useState<string | null>(null);
  useEffect(() => {
    const at = wrote === null ? -1 : named.findIndex((m) => m.id === wrote);
    if (at < 0) return;
    flash(at);
    setWrote(null);
  }, [wrote, list]);
  useEffect(() => {
    if (renaming !== null) renameBox.current?.focus();
  }, [renaming]);
  // A press outside the open menu's row closes it (as the Library's).
  useEffect(() => {
    if (menu === null) return;
    const close = (e: PointerEvent) => {
      const row = (e.target as Element | null)?.closest?.('[data-save]');
      if (row?.getAttribute('data-save') !== menu) setMenu(null);
    };
    document.addEventListener('pointerdown', close);
    return () => document.removeEventListener('pointerdown', close);
  }, [menu]);
  const okName = name.trim().length > 0;
  const save = (f: Promise<string | null>) => void f.then((id) => id && setWrote(id));
  const pick = (f: () => void) => () => {
    setMenu(null);
    f();
  };
  const older = (m: SaveMeta) => savesView.unreadable.get(m.id);
  const row = (m: SaveMeta, i: number) => (
    <li
      key={m.id}
      data-save={m.id}
      data-save-row={m.kind === 'named' ? i : undefined}
      data-save-name={m.name}
      class={(m.kind === 'named' && flashClass(i)) || undefined}
      onKeyDown={(e) => e.key === 'Escape' && menu === m.id && (e.stopPropagation(), setMenu(null))}
    >
      <div class="loadout-row">
        {renaming === m.id ? (
          <input
            type="text"
            class="loadout-rename"
            value={newName}
            aria-label="New name"
            maxLength={NAME_MAX}
            onInput={(e) => setNewName((e.target as HTMLInputElement).value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter' && newName.trim()) {
                void rename(m.id, newName);
                setRenaming(null);
              } else if (e.key === 'Escape') {
                e.stopPropagation();
                setRenaming(null);
              }
            }}
            onBlur={() => setRenaming(null)}
            ref={renameBox}
          />
        ) : (
          // 399: a long name is cut to its row; the tip carries it whole.
          <span class="loadout-name save-name" {...tip(m.kind === 'named' ? m.name : undefined)}>
            {m.kind === 'named' ? m.name : new Date(m.at).toLocaleString()}
          </span>
        )}
        {older(m) && (
          <span class="save-older" data-testid="save-older" {...tip(`This build cannot read it (${older(m)}), so it cannot be loaded.`)}>
            older version
          </span>
        )}
        <span class="loadout-lines muted small" data-size={m.size} {...tip(`${m.kind === 'named' ? `Saved ${new Date(m.at).toLocaleString()}, ` : ''}${(m.size / 1e6).toFixed(1)} MB`)}>
          {m.when}
        </span>
        <button type="button" class="tiny" data-testid="save-load" disabled={!!older(m)} {...tip(older(m) ? undefined : LOAD_TIP)} onClick={() => void load(m.id)}>
          Load
        </button>
        {m.kind === 'named' && (
          <button type="button" class="tiny" data-testid="save-overwrite" {...tip('Save the game in play over this one, keeping its name')} onClick={() => save(overwrite(m.id))}>
            Overwrite
          </button>
        )}
        <button
          type="button"
          class="tiny loadout-more"
          data-testid="save-menu"
          aria-haspopup="menu"
          aria-expanded={menu === m.id}
          aria-label={`More for ${m.name}`}
          onClick={() => setMenu(menu === m.id ? null : m.id)}
        >
          …
        </button>
      </div>
      {menu === m.id && (
        <div class="loadout-menu" role="menu">
          {m.kind === 'named' && (
            <button
              type="button"
              role="menuitem"
              class="tiny"
              data-testid="save-rename"
              onClick={pick(() => {
                setNewName(m.name);
                setRenaming(m.id);
              })}
            >
              Rename
            </button>
          )}
          <button type="button" role="menuitem" class="tiny" data-testid="save-export" {...tip('Download this save as a file')} onClick={pick(() => void exportOne(m.id))}>
            Export
          </button>
          <button type="button" role="menuitem" class="tiny" data-testid="save-delete" onClick={pick(() => setDeleting(m.id))}>
            Delete
          </button>
        </div>
      )}
      {deleting === m.id && (
        <div class="confirm save-confirm">
          <span>Delete "{m.kind === 'named' ? m.name : 'this autosave'}"?</span>
          <button
            type="button"
            class="tiny danger"
            data-testid="save-delete-confirm"
            onClick={() => {
              setDeleting(null);
              void remove(m.id);
            }}
          >
            Delete
          </button>
          <button type="button" class="tiny" onClick={() => setDeleting(null)}>
            Cancel
          </button>
        </div>
      )}
    </li>
  );
  return (
    <div class="menu-saves" data-testid="menu-saves" data-ready={savesView.ready ? '1' : '0'}>
      {!savesView.durable && (
        <p class="warn" data-testid="saves-not-kept">
          <PanelLine id="menu.no_store" />
        </p>
      )}
      <section class="library" data-testid="saves">
        <h3>Saves</h3>
        <div class="library-save">
          <label for="save-name">Save game as</label>
          <input
            id="save-name"
            type="text"
            data-testid="save-name"
            value={name}
            placeholder={`Run ${v.run}`}
            maxLength={NAME_MAX}
            onInput={(e) => setName((e.target as HTMLInputElement).value)}
            onKeyDown={(e) => e.key === 'Enter' && okName && save(saveAs(name))}
          />
          <button type="button" class="tiny" data-testid="save-new" disabled={!okName} {...tip('Save the game in play under this name. A save of that name is replaced.')} onClick={() => save(saveAs(name))}>
            Save
          </button>
        </div>
        {named.length === 0 ? (
          <p class="muted hint">
            <PanelLine id="menu.saves_empty" />
          </p>
        ) : (
          <ul class="library-list save-list" ref={rows}>
            {named.map(row)}
          </ul>
        )}
      </section>
      <section class="library" data-testid="autosaves">
        <h3>Autosaves</h3>
        <p class="muted hint">
          <PanelLine id="menu.autosaves" vars={{ count: String(MAX_AUTOSAVES) }} />
        </p>
        {autos.length > 0 && <ul class="library-list save-list">{autos.map(row)}</ul>}
      </section>
      <Restart timelines={v.saga.revealed} />
      <NewGameFrom s={s} />
      <Files />
    </div>
  );
}

/** The two restart points: each row says the day its point holds. Act 1 never mentions
 * timelines (rulings/act1.md) and is one run: until they are revealed (`timelines`) only
 * the run's row shows. */
function Restart({ timelines }: { timelines: boolean }) {
  const p = restartPoints();
  const rows = [
    { which: 'run', label: 'Restart this run', point: p.run, missing: 'menu.restart_no_run' },
    { which: 'timeline', label: 'Restart this timeline', point: p.timeline, missing: 'menu.restart_no_timeline' },
  ] as const;
  return (
    <section class="menu-restart" data-testid="restart">
      <h3>Restart</h3>
      <p class="muted hint">
        <PanelLine id={timelines ? 'menu.restart' : 'menu.restart_act1'} />
      </p>
      {rows.filter((r) => timelines || r.which === 'run').map((r) => (
        <p key={r.which} class="restart-row">
          <button type="button" data-testid={`restart-${r.which}`} disabled={!r.point} onClick={() => void restart(r.which)}>
            {r.label}
          </button>{' '}
          <span class="muted small" data-testid={`restart-${r.which}-when`}>
            {r.point ? r.point.when : <PanelLine id={r.missing} />}
          </span>
        </p>
      ))}
    </section>
  );
}

/** New game from…: a new career ("Start a new career…"), and with Cheats on the saved starts (372: Act 2 start,
 * Act 2 Timeline 4; a developer's one only behind `?dev`). */
function NewGameFrom({ s }: { s: Store }) {
  const [confirm, setConfirm] = useState(false);
  const stale = (c: SavedCheckpoint) =>
    !checkpointStale(c) ? '' : c.rules_revision !== engine.rulesRevision() ? ` (stale: rules ${c.rules_revision})` : ' (stale: another config)';
  const starts = s.cheatsEnabled ? savedCheckpoints().filter((c) => c.named && (DEV || !c.dev)) : [];
  return (
    <section class="menu-new" data-testid="new-game-from">
      <h3>New game from…</h3>
      <p data-testid="saved-checkpoints">
        {!confirm ? (
          <button type="button" data-testid="new-career" onClick={() => setConfirm(true)}>
            Start a new career…
          </button>
        ) : (
          <span class="confirm">
            <span>
              <PanelLine id="menu.new_career_confirm" />
            </span>
            <button
              type="button"
              class="danger"
              data-testid="new-career-confirm"
              onClick={() => {
                setConfirm(false);
                newCareer();
              }}
            >
              Start a new career
            </button>
            <button type="button" onClick={() => setConfirm(false)}>
              Cancel
            </button>
          </span>
        )}{' '}
        {starts.map((c) => (
          <Fragment key={c.id}>
            <button
              type="button"
              class="saved-checkpoint"
              data-checkpoint={c.id}
              disabled={pilotStatus.running}
              {...tip(
                `Run ${c.run}, day ${c.day}, seed ${c.seed}, made on rules revision ${c.rules_revision}.${c.overrides.length ? ` ${c.overrides.map((o) => overrideText(o, s.view.names)).join('; ')}` : ''}`,
              )}
              onClick={() => loadSavedCheckpoint(c)}
            >
              {c.name}
              {stale(c)}
            </button>{' '}
          </Fragment>
        ))}
      </p>
    </section>
  );
}

/** The files: one save in, the libraries out and in (a merge, clashes asked about once),
 * everything out and in (a restore, confirmed). */
function Files() {
  const input = useRef<HTMLInputElement>(null);
  const reading = useRef<(text: string) => void>(() => {});
  const [libs, setLibs] = useState<{ file: LibrariesFile; names: string[] } | null>(null);
  const [backup, setBackup] = useState<BackupFile | null>(null);
  const choose = (then: (text: string) => void) => () => {
    reading.current = then;
    input.current?.click();
  };
  const onLibraries = (text: string) => {
    try {
      const file = readLibrariesFile(text);
      const c = libraryClashes(file);
      const names = [...c.programs, ...c.talents];
      if (names.length === 0) importLibraries(file, false);
      else setLibs({ file, names });
    } catch (e) {
      said(e);
    }
  };
  const onBackup = (text: string) => {
    try {
      setBackup(readBackupFile(text));
    } catch (e) {
      said(e);
    }
  };
  return (
    <section class="menu-files" data-testid="files">
      <h3>Files</h3>
      <input
        ref={input}
        type="file"
        accept=".json,application/json"
        hidden
        data-testid="file-input"
        onChange={(e) => {
          const el = e.target as HTMLInputElement;
          const f = el.files?.[0];
          el.value = '';
          if (f) void f.text().then((t) => reading.current(t), said);
        }}
      />
      <p>
        <button type="button" data-testid="import-save" {...tip('Add a save file to the saves above')} onClick={choose((t) => void importOne(t))}>
          Import save…
        </button>
      </p>
      <p>
        <button type="button" data-testid="export-libraries" {...tip('Download every saved program and talent setup as one file')} onClick={exportLibraries}>
          Export libraries
        </button>{' '}
        <button type="button" data-testid="import-libraries" {...tip('Add the programs and talent setups of a libraries file to yours')} onClick={choose(onLibraries)}>
          Import libraries…
        </button>
      </p>
      {libs && (
        <div class="confirm menu-clash" data-testid="library-clash">
          <span>
            <PanelLine id="menu.library_clash" vars={{ names: libs.names.join(', ') }} />
          </span>
          {(['Overwrite', 'Skip'] as const).map((how) => (
            <button
              type="button"
              key={how}
              data-testid={`library-clash-${how.toLowerCase()}`}
              onClick={() => {
                setLibs(null);
                importLibraries(libs.file, how === 'Overwrite');
              }}
            >
              {how} them
            </button>
          ))}
          <button type="button" onClick={() => setLibs(null)}>
            Cancel
          </button>
        </div>
      )}
      <p>
        <button type="button" data-testid="export-everything" {...tip('Download every save, both libraries and the settings as one backup file')} onClick={() => void exportEverything()}>
          Export everything
        </button>{' '}
        <button type="button" data-testid="import-everything" {...tip('Bring a backup file back: its saves, libraries and settings replace what this browser holds')} onClick={choose(onBackup)}>
          Import everything…
        </button>
      </p>
      {backup && (
        <div class="confirm menu-clash" data-testid="backup-confirm">
          <span>
            <PanelLine id={backupGameReads(backup) ? 'menu.backup_confirm' : 'menu.backup_confirm_older'} vars={{ saves: String(backup.saves.length), date: backup.at ? new Date(backup.at).toLocaleString() : 'an unknown day' }} />
          </span>
          <button
            type="button"
            class="danger"
            data-testid="backup-replace"
            onClick={() => {
              setBackup(null);
              void importEverything(backup);
            }}
          >
            Replace everything
          </button>
          <button type="button" onClick={() => setBackup(null)}>
            Cancel
          </button>
        </div>
      )}
    </section>
  );
}
