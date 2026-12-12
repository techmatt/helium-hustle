// `window.hhDebug`: the cheats the browser scripts (scripts/e2e.mjs, qa.mjs, cdp.mjs) drive
// that the Cheats menu no longer has controls for (Matt, 213: grant, set boredom, complete
// all research, jump ahead, the autopilot's targets). Each goes through the same path its
// control did (`act`, `jumpAhead`, `runAutopilot`), so the record and replay are as before.

import { engine, type Action, type AutopilotTarget } from './engine';
import { act, jumpAhead, pilotStatus, runAutopilot, stopAutopilot, store } from './store';
import { flockFrame } from './ui/flock/world';

/** The autopilot's budget in days. */
const PILOT_BUDGET = 500_000;

export function installDebugHook(): void {
  (window as unknown as { hhDebug: unknown }).hhDebug = {
    /** A cheat action (`{ kind: 'grant', resource, amount }`, `set_boredom`, ...). */
    cheat: (cheat: Record<string, unknown>): boolean => act({ type: 'cheat', cheat } as Action),
    /** Jump ahead `days` days. */
    jump: (days: number): void => jumpAhead(days),
    /** The autopilot (the default player and boost) toward `milestone`, `quest` or `end`;
     * refused while it or Set current quest plays (as its buttons were disabled). */
    autopilot: (target: AutopilotTarget): boolean => {
      if (pilotStatus.running) return false;
      const info = engine.autopilotInfo();
      // Everything stops after a stall, as Set current quest does (234): once every driver
      // has had its turn with no step met.
      const stall = target === 'end' ? info.stall * info.agent.split('|').length : undefined;
      return runAutopilot(target, info.agent, info.boost, PILOT_BUDGET, { stall });
    },
    /** Stops it (or Set current quest), as Stop does. */
    stop: (): void => stopAutopilot(),
    /** Its progress line: `{ text, running }`. */
    pilot: pilotStatus,
    /** The engine's `swarm` view now (read only; 241's screenshot script waits on it). */
    swarm: () => store.view?.swarm ?? null,
    /** What holds or shows now (read only; 338's check: an arrival wave holds no clock). */
    /** The arrival picture's last framed frame (341): craft drawn, those outside the canvas. */
    flock: () => flockFrame(),
    screens: () => ({ speed: store.speed, pages: store.storyPages.length, summary: !!store.summary, fall: store.fall?.phase ?? null, wave: store.wave?.wave ?? null }),
  };
}
