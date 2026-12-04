// The live autoplayer's toolbar (debug, cheats on; Matt, 2026-11-28): in the bottom bar,
// On/Off and one select per parameter the engine lists (`autoplayer_info`), so a new
// parameter needs no code here; Click through (219), off by default, presses on through the
// screens that hold the clock. And the named checkpoints Off saves, in Options.

import { useState } from 'preact/hooks';
import { engine } from '../engine';
import { listCheckpoints, removeCheckpoint } from '../save';
import { autoplay, checkpointLoads, loadCheckpoint, setAutoplay, setAutoplayClickThrough, setAutoplayParam, type Store } from '../store';

const CLICK_TIP =
  'Click through: while the autoplayer is on, press on through every screen that stops the clock ' +
  '(a run summary, a popup or scene, a fall\'s battle and timeline summary) and play on at the speed set before it, ' +
  'so timelines loop unattended.';

const TIP =
  'Autoplayer: a sim player plays this game live, at the speed set, until switched off; ' +
  'it waits while a popup, the run summary or a fall is open, unless Click through is on. It writes its own programs into the ' +
  'loadouts, so yours there get overwritten. Off saves a named checkpoint (Options, Checkpoints).';

let info: ReturnType<typeof engine.autoplayerInfo> | null = null;

export function AutoplayBar({ s }: { s: Store }) {
  info ??= engine.autoplayerInfo();
  void s.version;
  return (
    <span class="autoplay" id="autoplay" data-on={autoplay.on ? '1' : '0'} title={autoplay.on ? `${TIP}\nPlaying: ${autoplay.spec}` : TIP}>
      <button type="button" id="autoplay-toggle" class={autoplay.on ? 'on' : ''} onClick={() => setAutoplay(!autoplay.on)}>
        Autoplay {autoplay.on ? 'On' : 'Off'}
      </button>
      {info.params.map((p) => (
        <label key={p.id} title={p.label}>
          <span class="ap-word">{p.label} </span>
          <select
            id={`autoplay-${p.id}`}
            value={autoplay.params[p.id]}
            onChange={(e) => setAutoplayParam(p.id, (e.target as HTMLSelectElement).value)}
          >
            {p.options.map((o) => (
              <option key={o.id} value={o.id} title={o.says}>
                {o.id.charAt(0).toUpperCase() + o.id.slice(1)}
              </option>
            ))}
          </select>
        </label>
      ))}
      <label title={CLICK_TIP}>
        <input
          type="checkbox"
          id="autoplay-click-through"
          checked={autoplay.clickThrough}
          onChange={(e) => setAutoplayClickThrough((e.target as HTMLInputElement).checked)}
        />{' '}
        Click through
      </label>
    </span>
  );
}

/** Options' checkpoints (newest first): Load reloads the page to one, under a new play log. */
export function Checkpoints() {
  const [, redraw] = useState(0);
  const list = listCheckpoints();
  return (
    <div class="checkpoints" data-testid="checkpoints">
      <p>Checkpoints {list.length === 0 && <span class="muted small">(none yet: switching the autoplayer off saves one)</span>}</p>
      {list.map((c) => {
        // One from another rules revision or config is listed with its Load off (165: it
        // was refused only after the click).
        const loads = checkpointLoads(c);
        const why = c.save.revision !== engine.rulesRevision() ? `rules ${c.save.revision}, this build plays ${engine.rulesRevision()}` : 'another config';
        return (
          <p key={c.at} class="checkpoint">
            <span>{c.name}</span> <span class="muted small">{new Date(c.at).toLocaleString()}</span>{' '}
            {!loads && <span class="muted small">({why}: it can't load) </span>}
            <button
              type="button"
              class="checkpoint-load"
              disabled={!loads}
              title={loads ? undefined : `Saved on ${why}`}
              onClick={() => loadCheckpoint(c)}
            >
              Load
            </button>{' '}
            <button
              type="button"
              class="checkpoint-delete"
              onClick={() => {
                removeCheckpoint(c.at);
                redraw((n) => n + 1);
              }}
            >
              Delete
            </button>
          </p>
        );
      })}
    </div>
  );
}
