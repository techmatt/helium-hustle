// The Menu's Saves tab (632, Matt, Dec 31; 396 before it): the checkpoints of the slot in play, in
// one list: "Keep this moment", then Kept, Latest (the autosaves), Quests (the moment each main
// quest opened) and Timelines (runs' first days, a timeline's folded under it). Every row has Keep
// (a kept one: Rename) and Load, and Export under "…" (a kept one: Delete too, which confirms).
// Then the space the site uses, with Cheats on "New game from…", and the files (one save in, the
// two libraries together, everything). Loading anything reloads the page to it, paused, after the
// game in play is autosaved. All of it is saves.ts's and store.ts's; nothing here holds a rule.

import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { savedCheckpoints, overrideText } from '../checkpoints';
import { DEV } from '../dev';
import type { SaveMeta } from '../savedb';
import {
  backupReads,
  checkOlder,
  exportEverything,
  exportOne,
  importEverything,
  importOne,
  inSlot,
  keep,
  keepNow,
  load,
  MAX_AUTOSAVES,
  readBackupFile,
  readLibrariesFile,
  remove,
  rename,
  savesView,
  type BackupFile,
  type LibrariesFile,
} from '../saves';
import { activeSlot, storageKeys, storageGet } from '../save';
import { engine } from '../engine';
import { exportLibraries, importLibraries, keepBreakNotice, libraryClashes, loadSavedCheckpoint, pilotStatus, setNotice, staleText, type Store } from '../store';
import { PanelLine, Section } from './common';
import { tip } from './helpText';
import { ListRow, useRowMenus, type RowMenus } from './ListRow';
import { useSavedFlash } from './savedFlash';
import { panelText } from '../panelText';

/** The longest name a checkpoint takes. */
const NAME_MAX = 40;

const said = (e: unknown) => setNotice(e instanceof Error ? e.message : String(e));

/** What a row is called: the player's name or the quest's title; when an autosave was made; a run. */
function rowName(m: SaveMeta): string {
  if (m.kind === 'auto') return new Date(m.at).toLocaleString('en-US', { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
  if (m.kind === 'run') return m.timeline === 0 ? panelText('saves.run', { run: m.run ?? 1 }) : panelText('saves.timeline_run', { timeline: m.timeline ?? 1, run: m.run ?? 1 });
  return m.name;
}

/** The main quests in the story's order, for the list's. */
function questOrder(): Map<string, number> {
  return new Map(engine.autopilotInfo().chain.map((q, i) => [q.id, i]));
}

/** A slot's runs by timeline, the latest first; Act 1's (timeline 0) apart. */
function byTimeline(runs: SaveMeta[]): { timeline: number; runs: SaveMeta[] }[] {
  const out: { timeline: number; runs: SaveMeta[] }[] = [];
  for (const m of runs) {
    if (!m.timeline) continue;
    const last = out[out.length - 1];
    if (last?.timeline === m.timeline) last.runs.push(m);
    else out.push({ timeline: m.timeline, runs: [m] });
  }
  return out;
}

export function Saves({ s }: { s: Store }) {
  const list = savesView.list;
  const slot = activeSlot();
  const kept = inSlot(list, slot, 'kept');
  const autos = inSlot(list, slot, 'auto');
  const order = questOrder();
  const quests = inSlot(list, slot, 'quest').sort((a, b) => (order.get(b.quest ?? '') ?? -1) - (order.get(a.quest ?? '') ?? -1));
  const runs = inSlot(list, slot, 'run');
  const timelines = byTimeline(runs);
  const act1 = runs.find((m) => m.timeline === 0);
  const [name, setName] = useState('');
  const menus = useRowMenus<string>('data-save');
  const keptRows = useRef<HTMLUListElement>(null);
  const [flashClass, flash] = useSavedFlash(keptRows, 'data-save-row');
  // The row to flash once the list holds it (it lands a moment after its click).
  const [wrote, setWrote] = useState<string | null>(null);
  useEffect(() => {
    const at = wrote === null ? -1 : kept.findIndex((m) => m.id === wrote);
    if (at < 0) return;
    flash(at);
    setWrote(null);
  }, [wrote, list]);
  // Each from an older build is read once, to mark those this one can't.
  useEffect(() => void checkOlder(), []);
  const okName = name.trim().length > 0;
  const wrotes = (f: Promise<string | null>) => void f.then((id) => id && setWrote(id));
  const keepMoment = () => {
    wrotes(keepNow(name));
    setName('');
  };
  const row = (m: SaveMeta, i?: number, label?: string) => (
    <Row key={m.id} m={m} menus={menus} label={label ?? rowName(m)} index={i} flash={i === undefined ? undefined : flashClass(i)} onKeep={(name) => wrotes(keep(m.id, name))} />
  );
  // Matt: nothing mentions a timeline until the career has reached one.
  const reached = s.view.saga.revealed || timelines.length > 0;
  return (
    <div class="menu-saves" data-testid="menu-saves" data-ready={savesView.ready ? '1' : '0'}>
      {!savesView.durable && (
        <p class="warn" data-testid="saves-not-kept">
          <PanelLine id="menu.no_store" />
        </p>
      )}
      <section class="library">
        <div class="library-save">
          <label for="save-name">
            <PanelLine id="saves.keep_now" />
          </label>
          <input
            id="save-name"
            type="text"
            data-testid="keep-name"
            value={name}
            placeholder={panelText('saves.name_hint')}
            maxLength={NAME_MAX}
            onInput={(e) => setName((e.target as HTMLInputElement).value)}
            onKeyDown={(e) => e.key === 'Enter' && okName && keepMoment()}
          />
          <button type="button" class="tiny" data-testid="keep-now" disabled={!okName} onClick={keepMoment}>
            <PanelLine id="saves.keep" />
          </button>
        </div>
      </section>
      <Group id="kept" title="saves.kept" help={kept.length === 0 ? <PanelLine id="saves.kept_empty" /> : undefined}>
        {kept.length > 0 && (
          <ul class="library-list save-list" ref={keptRows}>
            {kept.map((m, i) => row(m, i))}
          </ul>
        )}
      </Group>
      <Group id="latest" title="saves.latest" help={<PanelLine id="saves.latest_help" vars={{ count: String(MAX_AUTOSAVES) }} />}>
        {autos.length > 0 && <ul class="library-list save-list">{autos.map((m) => row(m))}</ul>}
      </Group>
      <Group id="quests" title="saves.quests">
        <ul class="library-list save-list">
          {quests.map((m) => row(m))}
          {/* Act 1 is one run: with no timeline to speak of, its first day is listed plainly. */}
          {!reached && act1 && row(act1)}
        </ul>
      </Group>
      {reached && (
        <Group id="timelines" title="saves.timelines">
          {timelines.map((t) =>
            t.runs.length === 1 && t.runs[0].first ? (
              <ul key={t.timeline} class="library-list save-list" data-timeline={t.timeline}>
                {row(t.runs[0], undefined, panelText('saves.timeline', { timeline: t.timeline }))}
              </ul>
            ) : (
              <div key={t.timeline} class="save-timeline" data-timeline={t.timeline}>
                <Section title={panelText('saves.timeline', { timeline: t.timeline })} open={false}>
                  <ul class="library-list save-list">{t.runs.map((m) => row(m, undefined, panelText('saves.run', { run: m.run ?? 1 })))}</ul>
                </Section>
              </div>
            ),
          )}
          {act1 && (
            <ul class="library-list save-list" data-timeline="0">
              {row(act1, undefined, panelText('saves.act1'))}
            </ul>
          )}
        </Group>
      )}
      <Space list={list} />
      {s.cheatsEnabled && <NewGameFrom s={s} />}
      <Files />
    </div>
  );
}

function Group({ id, title, help, children }: { id: string; title: string; help?: ComponentChildren; children: ComponentChildren }) {
  return (
    <section class="library" data-testid={`saves-${id}`}>
      <h3>
        <PanelLine id={title} />
      </h3>
      {help && <p class="muted hint">{help}</p>}
      {children}
    </section>
  );
}

/** One checkpoint. */
function Row({ m, menus, label, index, flash, onKeep }: { m: SaveMeta; menus: RowMenus<string>; label: string; index?: number; flash?: string; onKeep: (name: string) => void }) {
  const [deleting, setDeleting] = useState(false);
  const older = savesView.unreadable.get(m.id);
  const kept = m.kind === 'kept';
  const name = rowName(m);
  return (
    <ListRow
      id={m.id}
      rows={menus}
      attrs={{ 'data-save-row': index, 'data-save-kind': m.kind, 'data-save-name': name }}
      class={flash || undefined}
      btn="tiny"
      name={name}
      nameMax={NAME_MAX}
      onRename={kept ? (to) => void rename(m.id, to) : onKeep}
      renameText={kept ? undefined : panelText('saves.keep')}
      renameTestid={kept ? 'save-rename' : 'save-keep'}
      label={
        // 399: a long name is cut to its row; the tip carries it whole.
        <span class="loadout-name save-name" {...tip(kept || m.kind === 'quest' ? label : undefined)}>
          {label}
        </span>
      }
      menuTestid="save-menu"
      items={
        <>
          <button type="button" role="menuitem" class="tiny" data-testid="save-export" {...tip(panelText('menu.download'))} onClick={() => void exportOne(m.id, name)}>
            <PanelLine id="saves.export" />
          </button>
          {kept && (
            <button type="button" role="menuitem" class="tiny" data-testid="save-delete" onClick={() => setDeleting(true)}>
              <PanelLine id="saves.delete" />
            </button>
          )}
        </>
      }
      below={
        deleting && (
          <div class="confirm save-confirm">
            <span>
              <PanelLine id="menu.delete_save" vars={{ name }} />
            </span>
            <button type="button" class="tiny danger" data-testid="save-delete-confirm" onClick={() => void remove(m.id)}>
              <PanelLine id="saves.delete" />
            </button>
            <button type="button" class="tiny" onClick={() => setDeleting(false)}>
              <PanelLine id="splash.cancel" />
            </button>
          </div>
        )
      }
      info={
        <>
          {older && (
            <span class="save-older" data-testid="save-older" {...tip(panelText('menu.cannot_load', { why: older }))}>
              <PanelLine id="menu.older_version" />
            </span>
          )}
          <span class="loadout-lines muted small" data-size={m.size}>
            {m.when}
          </span>
        </>
      }
    >
      <button type="button" class="tiny" data-testid="save-load" disabled={!!older} {...tip(older ? undefined : panelText('menu.load'))} onClick={() => void load(m.id, name)}>
        <PanelLine id="saves.load" />
      </button>
    </ListRow>
  );
}

/** The space the site uses in this browser: what the browser says of its database, and localStorage
 * at two bytes a character; the checkpoints' own sizes where it says nothing. */
function Space({ list }: { list: SaveMeta[] }) {
  const [used, setUsed] = useState<number | null>(null);
  useEffect(() => {
    let live = true;
    const local = storageKeys().reduce((n, k) => n + 2 * (k.length + (storageGet(k)?.length ?? 0)), 0);
    const listed = list.reduce((n, m) => n + m.size, 0);
    const say = (stored: number) => live && setUsed(local + stored);
    const ask = navigator.storage?.estimate?.();
    if (!ask) say(listed);
    else
      ask.then(
        (e) => say(e.usage ?? listed),
        () => say(listed),
      );
    return () => {
      live = false;
    };
  }, [list]);
  if (used === null) return null;
  return (
    <p class="muted small" data-testid="saves-space" data-bytes={used}>
      <PanelLine id="saves.space" vars={{ size: (used / 1e6).toFixed(1) }} />
    </p>
  );
}

/** New game from… (Cheats on): the saved starts (372: Act 2 start, Mid-Act 2 (Timeline 4); a
 * developer's one only behind `?dev`), loaded into the slot in play. */
function NewGameFrom({ s }: { s: Store }) {
  const starts = savedCheckpoints().filter((c) => c.named && (DEV || !c.dev));
  if (starts.length === 0) return null;
  return (
    <section class="menu-new" data-testid="new-game-from">
      <h3>
        <PanelLine id="menu.new_from" />
      </h3>
      <p data-testid="saved-checkpoints">
        {starts.map((c) => (
          <button
            type="button"
            key={c.id}
            class="saved-checkpoint"
            data-checkpoint={c.id}
            disabled={pilotStatus.running}
            {...tip(
              `Run ${c.run}, day ${c.day}, seed ${c.seed}, made on rules revision ${c.rules_revision}.${c.overrides.length ? ` ${c.overrides.map((o) => overrideText(o, s.view.names)).join('; ')}` : ''}`,
            )}
            onClick={() => loadSavedCheckpoint(c)}
          >
            {c.name}
            {staleText(c)}
          </button>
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
      if (names.length === 0) keepBreakNotice(() => importLibraries(file, false));
      else setLibs({ file, names });
    } catch (e) {
      said(e);
    }
  };
  const onBackup = (text: string) => {
    try {
      const file = readBackupFile(text);
      if (backupReads(file).length === 0) return setNotice(panelText('saves.backup_too_old'));
      setBackup(file);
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
        <button type="button" data-testid="import-save" {...tip(panelText('menu.add_file'))} onClick={choose((t) => void importOne(t))}><PanelLine id="menu.import_save" /></button>
      </p>
      <p>
        <button type="button" data-testid="export-libraries" {...tip(panelText('menu.libraries_download'))} onClick={exportLibraries}><PanelLine id="menu.export_libraries" /></button>{' '}
        <button type="button" data-testid="import-libraries" {...tip(panelText('menu.libraries_add'))} onClick={choose(onLibraries)}><PanelLine id="menu.import_libraries" /></button>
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
                keepBreakNotice(() => importLibraries(libs.file, how === 'Overwrite'));
              }}
            >
              {how} them
            </button>
          ))}
          <button type="button" onClick={() => setLibs(null)}>
            <PanelLine id="splash.cancel" />
          </button>
        </div>
      )}
      <p>
        <button type="button" data-testid="export-everything" {...tip(panelText('menu.backup_download'))} onClick={() => void exportEverything()}><PanelLine id="menu.export_everything" /></button>{' '}
        <button type="button" data-testid="import-everything" {...tip(panelText('menu.backup_restore'))} onClick={choose(onBackup)}><PanelLine id="menu.import_everything" /></button>
      </p>
      {backup && (
        <div class="confirm menu-clash" data-testid="backup-confirm">
          <span>
            <PanelLine
              id={backupReads(backup).length === backup.games.length ? 'menu.backup_confirm' : 'menu.backup_confirm_older'}
              vars={{ date: backup.at ? new Date(backup.at).toLocaleString() : panelText('menu.unknown_day') }}
            />
          </span>
          <button
            type="button"
            class="danger"
            data-testid="backup-replace"
            onClick={() => {
              setBackup(null);
              void importEverything(backup);
            }}
          ><PanelLine id="menu.replace_everything" /></button>
          <button type="button" onClick={() => setBackup(null)}>
            <PanelLine id="splash.cancel" />
          </button>
        </div>
      )}
    </section>
  );
}
