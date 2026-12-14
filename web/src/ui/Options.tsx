// Options: the career, keyboard help, and the debug menu (scenario starts, replay check,
// and the cheats, on by default for now: Matt, 289). Cheats are engine actions, so replay
// stays exact; switched on, the Earth Tech and Ideologies views also show what a player
// sees as "??" (display only, nothing marked cheated).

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
  newCareer,
  newGame,
  pilotStatus,
  setCheatsEnabled,
  setFastCheat,
  setHideSeenPopups,
  setDevSkip,
  DEV_SKIPS,
  act,
  setCurrentQuest,
  checkpointStale,
  loadSavedCheckpoint,
  setNotice,
  stopAutopilot,
  type Store,
} from '../store';
import { PanelLine, Section } from './common';
import { openBattle } from './views';
import { AutoplaySettings, Checkpoints } from './Autoplay';
import { downloadText, listAside, MAX_ASIDE } from '../save';
import { overrideText, savedCheckpoints, type SavedCheckpoint } from '../checkpoints';
import { tip } from './helpText';

export function Options({ s }: { s: Store }) {
  const [confirm, setConfirm] = useState(false);
  return (
    <div class="panel" data-panel="options">
      <h2>Options</h2>
      <Section title="Game">
        <p>
          <PanelLine id="options.saves" />
        </p>
        <p class="muted small">
          <PanelLine id="options.keys" />
        </p>
        <ThemePick id="theme" />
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
        <p class="small" data-testid="playlog-status" data-career={playlog.currentCareer() ?? ''}>
          {playlog.status === 'off'
            ? 'Play log: not recording (no log server; play through npm run dev).'
            : playlog.status === 'failed'
            ? `Play log: NOT recording: the log server refused it (${playlog.lastError}).`
            : `Play log: recording this career to ${playlog.logDir || 'the dev server'}${playlog.currentCareer() ? ` as ${playlog.currentCareer()}.jsonl` : ''}.`}
        </p>
        {!confirm ? (
          <button type="button" onClick={() => setConfirm(true)}>
            Start a new career…
          </button>
        ) : (
          <div class="confirm">
            <span>Erase this career and start over?</span>
            <button
              type="button"
              class="danger"
              onClick={() => {
                setConfirm(false);
                newCareer();
              }}
            >
              Yes, start over
            </button>
            <button type="button" onClick={() => setConfirm(false)}>
              Cancel
            </button>
          </div>
        )}
      </Section>
      <Section title="Misc" testid="misc">
        <p class="muted small">
          <PanelLine id="options.dev_skips" />
        </p>
        {DEV_SKIPS.map((k) => (
          <p key={k.id}>
            <label>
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
      </Section>
      <Debug s={s} />
      {/* The autoplayer's settings (249), with cheats on as its bottom-bar toggle. */}
      {s.cheatsEnabled && (
        <Section title="Autoplayer" testid="autoplayer">
          <AutoplaySettings s={s} />
        </Section>
      )}
    </div>
  );
}

/** Light or dark, remembered in this browser. In Options and again in the debug menu. */
function ThemePick({ id }: { id: string }) {
  const [t, setT] = useState<Theme>(theme());
  useEffect(() => onTheme(() => setT(theme())), []);
  return (
    <p class="theme-pick" role="group" aria-label="Theme" id={id}>
      <span>Theme</span>
      {(['light', 'dark'] as const).map((x) => (
        <button type="button" key={x} data-theme-pick={x} aria-pressed={t === x} onClick={() => setTheme(x)}>
          {x === 'light' ? 'Light' : 'Dark'}
        </button>
      ))}
    </p>
  );
}

function Debug({ s }: { s: Store }) {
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
    <Section title="Debug" open={false} testid="debug">
      <ThemePick id="debug-theme" />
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
      <AsideSaves />
      <label>
        <input
          type="checkbox"
          id="cheats-toggle"
          checked={s.cheatsEnabled}
          onChange={(e) => setCheatsEnabled((e.target as HTMLInputElement).checked)}
        />{' '}
        Cheats (on by default for now; a cheat marks the game as cheated permanently; Earth Tech and Ideologies show what's hidden, which marks
        nothing)
      </label>
      {s.cheatsEnabled && (
        <div class="cheats" data-testid="cheats">
          <SetQuest names={s.view.names} />
          <label class="opt-row">
            <input type="checkbox" id="fast-cheat" checked={s.fastCheat} onChange={(e) => setFastCheat((e.target as HTMLInputElement).checked)} /> All
            speeds: 50x and 200x without Accelerated Scheduling (on by default; a display switch, nothing in the replay)
          </label>
          <p class="mock-views-option">
            <button type="button" id="open-battle" onClick={openBattle}>
              Space battle
            </button>{' '}
            <span class="draft-tag">MOCK</span>{' '}
            <span class="muted small">The Act 2 battle on a placeholder model, wired into nothing. The game pauses while it is open.</span>
          </p>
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
          {/* 360: moved here from the Cortex's bar, beside the other cheats. */}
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
          <PlayScene />
          <Checkpoints />
        </div>
      )}
    </Section>
  );
}

/** Saves set aside (290): autosaves this build couldn't load, kept to study (Matt's programs
 * above all); each exports as its JSON file. */
function AsideSaves() {
  const list = listAside();
  if (list.length === 0) return null;
  return (
    <div class="muted small" data-testid="aside-saves">
      Saves set aside (the newest {MAX_ASIDE}):
      <ul>
        {list.map((a) => (
          <li key={a.at}>
            {new Date(a.at).toLocaleString()}: {a.why}{' '}
            <button type="button" class="tiny" onClick={() => downloadText(a.raw, `helium-hustle-save-${a.at}.json`)}>
              Export
            </button>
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
      <label>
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
      </label>{' '}
      <span class="muted small">Story's big beats, whatever their trigger. A played one shows in Story's Scenes.</span>
    </p>
  );
}

/** Set current quest (Matt, 173): every main quest in chain order; picking one starts a new
 * career played on to it (store.ts `setCurrentQuest`), its progress in the autopilot's line. */
function SetQuest({ names }: { names: Record<string, string> }) {
  const chain = engine.autopilotInfo().chain;
  const saved = savedCheckpoints();
  // Stale by its revision, or (same revision) by its config (204: "stale: rules 63" on 63).
  const stale = (c: SavedCheckpoint) =>
    !checkpointStale(c) ? '' : c.rules_revision !== engine.rulesRevision() ? ` (stale: rules ${c.rules_revision})` : ' (stale: another config)';
  const mark = (quest: string) => {
    const c = saved.find((x) => !x.named && x.quest === quest);
    return c ? ` · checkpoint${stale(c)}` : '';
  };
  const named = saved.filter((c) => c.named);
  return (
    <>
    {named.length > 0 && (
      <p data-testid="saved-checkpoints">
        Start from{' '}
        {named.map((c) => (
          <button
            key={c.id}
            class="saved-checkpoint"
            data-checkpoint={c.id}
            disabled={pilotStatus.running}
            {...tip(`Run ${c.run}, day ${c.day}, seed ${c.seed}, made on rules revision ${c.rules_revision}. ${c.overrides.map((o) => overrideText(o, names)).join('; ')}`)}
            onClick={() => loadSavedCheckpoint(c)}
          >
            {c.name}
            {stale(c)}
          </button>
        ))}{' '}
        <span class="muted small">Saved checkpoints with debug overrides (hover for what each changes).</span>
      </p>
    )}
    <p>
      <label>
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
      </label>{' '}
      <span class="muted small">
        A quest marked checkpoint loads the skilled player's saved game at its start. Any other: a new career the skilled player plays to
        it in the page, then any quest it can't reach is forced complete.
      </span>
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
