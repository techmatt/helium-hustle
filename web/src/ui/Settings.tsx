// The Menu's Settings tab (396; Options before it, 372, Matt: only what he asked for or needs
// for play): the settings (theme, seen popups, 416's break on load failure, 435's Speed after
// retirement, Skip intro), Cheats (the switch; with it on,
// Set current quest, All speeds, Play scene and the autoplayer's Player and Ideology), the
// saves set aside when there are any (401: for every player) and Wipe everything, behind a
// confirmation. A new career and the saved starts (Start from,
// before 396) are the Saves tab's "New game from…" (Saves.tsx). Cheats
// are engine actions, so replay stays exact; switched on, the Earth Tech and Ideologies
// views also show what a player sees as "??" (display only, nothing marked cheated). The
// executors' tools (scenarios, seed, replay check, debug cheats, saved checkpoints) sit in
// the Developer section, drawn only behind the developer switch (`?dev`, src/dev.ts).

import { Fragment } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { engine } from '../engine';
import { onTheme, setTheme, theme, type Theme } from '../theme';
import * as playlog from '../playlog';
import {
  allScenes,
  playBeat,
  checkReplay,
  fingerprint,
  newGame,
  pilotStatus,
  setCheatsEnabled,
  setFastCheat,
  setHideSeenPopups,
  setBreakOnLoad,
  setAfterRetirement,
  fastSpeeds,
  setDevSkip,
  DEV_SKIPS,
  act,
  setCurrentQuest,
  checkpointStale,
  setNotice,
  stopAutopilot,
  type Store,
} from '../store';
import { PanelLine, Section } from './common';
import { wipeEverything } from '../saves';
import { AutoplaySettings, Checkpoints } from './Autoplay';
import { asideFile, downloadText, listAside, MAX_ASIDE } from '../save';
import { savedCheckpoints, type SavedCheckpoint } from '../checkpoints';
import { tip } from './helpText';
import { DEV } from '../dev';
import { speedsOffered } from '../speeds';

const CHEATS_TIP =
  'Cheats: a cheat marks the game as cheated permanently. While on, Earth Tech and Ideologies show what is hidden (that marks nothing).';
const BREAK_TIP =
  "When a program's load line fails, or a tab's unsaved edits hold it back, pause the game and open Programs on that line.";
const AFTER_RETIREMENT_TIP =
  'Choose the speed every new run starts at. Pause stops the game on the first day, before your programs run a line. Keep previous keeps the speed the last run ended at.';
const FAST_TIP = '50x and 200x without Accelerated Scheduling (a display switch, nothing in the replay).';

export function Settings({ s }: { s: Store }) {
  const [confirm, setConfirm] = useState(false);
  return (
    <>
      <div class="options-main" data-testid="options-main">
        <ThemePick />
        <p>
          <label>
            <input
              type="checkbox"
              data-testid="hide-seen-popups"
              checked={s.hideSeenPopups}
              onChange={(ev) => setHideSeenPopups((ev.target as HTMLInputElement).checked)}
            />{' '}
            Hide popups for events you've already seen
          </label>
        </p>
        <p>
          <label {...tip(BREAK_TIP)}>
            <input
              type="checkbox"
              data-testid="break-on-load"
              checked={s.breakOnLoad}
              onChange={(ev) => setBreakOnLoad((ev.target as HTMLInputElement).checked)}
            />{' '}
            Break on load failure
          </label>
        </p>
        <AfterRetirementPick s={s} />
        {DEV_SKIPS.map((k) => (
          <p key={k.id}>
            <label {...tip(k.says)}>
              <input
                type="checkbox"
                data-testid={`skip-${k.id}`}
                checked={s.skips[k.id]}
                onChange={(ev) => setDevSkip(k.id, (ev.target as HTMLInputElement).checked)}
              />{' '}
              {k.label}
            </label>
          </p>
        ))}
      </div>
      <Section title="Cheats" testid="cheats-section">
        <label class="opt-row" {...tip(CHEATS_TIP)}>
          <input
            type="checkbox"
            id="cheats-toggle"
            checked={s.cheatsEnabled}
            onChange={(e) => setCheatsEnabled((e.target as HTMLInputElement).checked)}
          />{' '}
          Cheats
        </label>
        {s.cheatsEnabled && (
          <div class="cheats" data-testid="cheats">
            <SetQuest />
            <label class="opt-row" {...tip(FAST_TIP)}>
              <input type="checkbox" id="fast-cheat" checked={s.fastCheat} onChange={(e) => setFastCheat((e.target as HTMLInputElement).checked)} /> All
              speeds
            </label>
            <PlayScene />
            {/* The autoplayer's Player and Ideology (249); On/Off and Click through are on the bottom bar. */}
            <div data-testid="autoplayer">
              <AutoplaySettings s={s} />
            </div>
          </div>
        )}
      </Section>
      {/* 401 (Matt, Dec 18): for every player, where the set-aside notice sends them. */}
      <AsideSaves />
      {DEV && <Developer s={s} />}
      {/* 396 (Matt, Dec 18): everything the game keeps in this browser, gone, once confirmed. */}
      <div class="menu-wipe" data-testid="wipe">
        {!confirm ? (
          <button type="button" class="danger" data-testid="wipe-everything" onClick={() => setConfirm(true)}>
            Wipe everything…
          </button>
        ) : (
          <div class="confirm">
            <span>
              <PanelLine id="menu.wipe_confirm" />
            </span>
            <button
              type="button"
              class="danger"
              data-testid="wipe-confirm"
              onClick={() => {
                setConfirm(false);
                void wipeEverything();
              }}
            >
              Wipe everything
            </button>
            <button type="button" onClick={() => setConfirm(false)}>
              Cancel
            </button>
          </div>
        )}
      </div>
    </>
  );
}

/** (435) Speed after retirement: Pause (the default), Keep previous, or one of the speeds
 * the speed bar offers now. A stored speed not offered now stays listed, since it is the
 * choice; a new run then starts at the fastest speed offered (store.ts `newRunSpeed`). */
function AfterRetirementPick({ s }: { s: Store }) {
  const offered = speedsOffered(s.view, fastSpeeds(s.view)).filter((x) => x > 0);
  const now = s.afterRetirement;
  const speeds = typeof now === 'number' && !offered.includes(now) ? [...offered, now] : offered;
  return (
    <p>
      <label {...tip(AFTER_RETIREMENT_TIP)}>
        Speed after retirement{' '}
        <select
          data-testid="speed-after-retirement"
          value={String(now)}
          onChange={(ev) => {
            const x = (ev.target as HTMLSelectElement).value;
            setAfterRetirement(x === 'pause' || x === 'keep' ? x : Number(x));
          }}
        >
          <option value="pause">Pause</option>
          <option value="keep">Keep previous</option>
          {speeds.map((x) => (
            <option key={x} value={String(x)}>
              {x}x
            </option>
          ))}
        </select>
      </label>
    </p>
  );
}

/** Light or dark, remembered in this browser. */
function ThemePick() {
  const [t, setT] = useState<Theme>(theme());
  useEffect(() => onTheme(() => setT(theme())), []);
  return (
    <p class="theme-pick" role="group" aria-label="Theme" id="theme">
      <span>Theme</span>
      {(['light', 'dark'] as const).map((x) => (
        <button type="button" key={x} data-theme-pick={x} aria-pressed={t === x} onClick={() => setTheme(x)}>
          {x === 'light' ? 'Light' : 'Dark'}
        </button>
      ))}
    </p>
  );
}

/** The executors' tools (372: behind `?dev`, never in Matt's sight): scenarios, a seed's new
 * game, the replay check, the engine line, the play log's line, and with
 * Cheats on the debug cheats and the autoplayer's saved checkpoints. */
function Developer({ s }: { s: Store }) {
  const v = s.view;
  const scenarios = engine.scenarios();
  const [scenario, setScenario] = useState(scenarios[0]?.name ?? '');
  const [seed, setSeed] = useState('0');
  const start = (name: string | null) => {
    try {
      const sc = scenarios.find((x) => x.name === name) ?? null;
      newGame(seed.trim() || '0', sc, sc ? `debug: scenario ${sc.name}` : 'debug: new game');
      setNotice(sc ? `Started scenario ${sc.name}: ${sc.description}` : null);
    } catch (e) {
      setNotice(String(e));
    }
  };
  return (
    <Section title="Developer" open={false} testid="debug">
      <p>
        <label>
          Scenario{' '}
          <select id="scenario" value={scenario} onChange={(e) => setScenario((e.target as HTMLSelectElement).value)}>
            {scenarios.map((x) => (
              <option key={x.name} value={x.name} title={x.description}>
                {x.name}
              </option>
            ))}
          </select>
        </label>{' '}
        <button type="button" id="start-scenario" onClick={() => start(scenario)}>
          Start scenario
        </button>
      </p>
      <p>
        <label>
          Seed <input id="seed" type="text" inputMode="numeric" size={22} value={seed} onInput={(e) => setSeed((e.target as HTMLInputElement).value)} />
        </label>{' '}
        <button type="button" id="new-game" onClick={() => start(null)}>
          New game
        </button>{' '}
        <button type="button" id="check-replay" onClick={checkReplay}>
          Check replay
        </button>
      </p>
      <p class="muted small" id="debug-info">
        engine {engine.version()} · rules revision {engine.rulesRevision()} · config {s.configHash} · seed {s.seed}
        {s.scenario ? ` · scenario ${s.scenario.name}` : ''} · {s.actionCount} actions · fingerprint {fingerprint()}
        {v.cheated ? ' · CHEATED' : ''}
        {v.accelerated ? ' · ACCELERATED' : ''}
      </p>
      <p class="small" data-testid="playlog-status" data-career={playlog.currentCareer() ?? ''}>
        {playlog.status === 'off'
          ? 'Play log: not recording (no log server; play through npm run dev).'
          : playlog.status === 'failed'
          ? `Play log: NOT recording: the log server refused it (${playlog.lastError}).`
          : `Play log: recording this career to ${playlog.logDir || 'the dev server'}${playlog.currentCareer() ? ` as ${playlog.currentCareer()}.jsonl` : ''}.`}
      </p>
      {s.cheatsEnabled && (
        <div class="cheats" data-testid="dev-cheats">
          <p data-testid="debug-timeline">
            Debug timeline:{' '}
            <button type="button" id="cheat-warships" onClick={() => act({ type: 'cheat', cheat: { kind: 'warships', count: 40 } })}>
              +40 warships
            </button>{' '}
            <button type="button" id="cheat-to-arrival" onClick={() => act({ type: 'cheat', cheat: { kind: 'to_arrival' } })}>
              To the arrival
            </button>{' '}
            <span class="muted small">
              Warships of every type at full hull; the calendar to the arrival's eve (232). Needs a timeline.
            </span>
          </p>
          {s.view.cortex && (
            <p data-testid="cheat-insight">
              Insight:{' '}
              {[100, 1_000, 10_000].map((n) => (
                <Fragment key={n}>
                  <button type="button" id={`cheat-insight-${n}`} onClick={() => act({ type: 'cheat', cheat: { kind: 'grant', resource: 'insight', amount: `${n}` } })}>
                    +{n.toLocaleString('en-US')}
                  </button>{' '}
                </Fragment>
              ))}
              <span class="muted small">Grants Insight (the Cortex open).</span>
            </p>
          )}
          <Checkpoints />
        </div>
      )}
    </Section>
  );
}

/** Saves set aside (290): autosaves this build couldn't load, kept to study (Matt's programs
 * above all); each exports as its JSON file, a paged one's stored actions read back inline
 * (429: save.ts `asideFile`), any it lacks named beside the row. */
function AsideSaves() {
  const list = listAside();
  // What each row's last Export left out, by its `at`.
  const [notes, setNotes] = useState<Record<number, string>>({});
  if (list.length === 0) return null;
  const exportAside = (a: (typeof list)[number]) =>
    void asideFile(a).then((f) => {
      downloadText(f.text, f.name);
      setNotes((n) => {
        const { [a.at]: _was, ...rest } = n;
        return f.note ? { ...rest, [a.at]: f.note } : rest;
      });
    });
  return (
    <div class="muted small" data-testid="aside-saves">
      Saves set aside (the newest {MAX_ASIDE}):
      <ul>
        {list.map((a) => (
          <li key={a.at}>
            {new Date(a.at).toLocaleString()}: {a.why}{' '}
            <button type="button" class="tiny" data-testid="aside-export" onClick={() => exportAside(a)}>
              Export
            </button>
            {notes[a.at] && (
              <span class="warn" data-testid="aside-export-note">
                {' '}
                {notes[a.at]}
              </span>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Play scene (Matt, 215): every big beat (Dr. Quinn's scenes, the later falls' modal),
 * played now whatever its trigger; once played it shows in Story's Scenes. */
function PlayScene() {
  const beats = allScenes().filter((x) => x.trigger);
  if (beats.length === 0) return null;
  return (
    <p>
      <label {...tip("Story's big beats, whatever their trigger. A played one shows in Story's Scenes.")}>
        Play scene{' '}
        <select
          id="play-scene"
          value=""
          onChange={(e) => {
            const el = e.target as HTMLSelectElement;
            const id = el.value;
            el.value = '';
            if (id) playBeat(id);
          }}
        >
          <option value="">Pick a scene…</option>
          {beats.map((x) => (
            <option key={x.id} value={x.id}>
              {x.name}
            </option>
          ))}
        </select>
      </label>
    </p>
  );
}

const QUEST_TIP =
  "A quest marked checkpoint loads the skilled player's saved game at its start. Any other: a new career the skilled player plays to it in the page, then any quest it can't reach is forced complete.";

/** Set current quest (Matt, 173): every main quest in chain order; picking one starts a new
 * career played on to it (store.ts `setCurrentQuest`), its progress in the autopilot's line. */
function SetQuest() {
  const chain = engine.autopilotInfo().chain;
  const saved = savedCheckpoints();
  // Stale by its revision, or (same revision) by its config (204: "stale: rules 63" on 63).
  const stale = (c: SavedCheckpoint) =>
    !checkpointStale(c) ? '' : c.rules_revision !== engine.rulesRevision() ? ` (stale: rules ${c.rules_revision})` : ' (stale: another config)';
  const mark = (quest: string) => {
    const c = saved.find((x) => !x.named && x.quest === quest);
    return c ? ` · checkpoint${stale(c)}` : '';
  };
  return (
    <>
      <p>
        <label {...tip(QUEST_TIP)}>
          Set current quest{' '}
          <select
            id="set-quest"
            value=""
            disabled={pilotStatus.running}
            onChange={(e) => {
              const el = e.target as HTMLSelectElement;
              const quest = el.value;
              el.value = '';
              if (quest) setCurrentQuest(quest);
            }}
          >
            <option value="">Pick a quest…</option>
            {chain.map((q) => (
              <option key={q.id} value={q.id}>
                {q.name}
                {mark(q.id)}
              </option>
            ))}
          </select>
        </label>
      </p>
      {/* Its progress line, and Stop while it plays (the scout or the real run). */}
      <p class="muted small" id="pilot-status" data-running={pilotStatus.running ? '1' : '0'} hidden={!pilotStatus.running && !pilotStatus.text}>
        {pilotStatus.text}{' '}
        {pilotStatus.running && (
          <button type="button" id="pilot-stop" onClick={stopAutopilot}>
            Stop
          </button>
        )}
      </p>
    </>
  );
}
