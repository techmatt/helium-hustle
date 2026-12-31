// `window.hhDebug`: what the browser scripts (scripts/e2e.mjs, qa.mjs, cdp.mjs) drive and read
// without the page's controls: any engine action; the cheats the Cheats menu no longer has controls
// for (Matt, 213: grant, set boredom, complete all research, jump ahead, the autopilot's
// targets); and what the page holds now, read only. Each action goes through the path its control
// does or did (`act`, `jumpAhead`, `runAutopilot`), so the record and replay are as before.

import { engine, type Action, type AutopilotTarget, type Entry } from './engine';
import { newAct } from './ui/ProgramLogic';
import { editProgram } from './ui/programStore';
import { act, jumpAhead, pilotStatus, runAutopilot, stopAutopilot, store } from './store';
import { earthTurn } from './ui/earthGlobe';
import { fieldFrame } from './ui/flock/space';
import { flockFrame } from './ui/flock/world';

/** The autopilot's budget in days. */
const PILOT_BUDGET = 500_000;

export function installDebugHook(): void {
  (window as unknown as { hhDebug: unknown }).hhDebug = {
    /** A cheat action (`{ kind: 'grant', resource, amount }`, `set_boredom`, ...). */
    cheat: (cheat: Record<string, unknown>): boolean => act({ type: 'cheat', cheat } as Action),
    /** Any engine action, as the page's own buttons send it; false when refused. */
    act: (action: Action): boolean => act(action),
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
    /** (398) The game's action count (read only): the action list itself is in IndexedDB,
     * so e2e and qa count it here rather than in `hh.save`. */
    actionCount: (): number => store.actionCount,
    /** (398) Program tab `i` as the engine's view holds it now (read only): its lines, light
     * and `draft` (398's browser check of the load block). */
    program: (i: number) => store.view?.programs[i] ?? null,
    /** The engine's `swarm` view now (read only; 241's screenshot script waits on it). */
    swarm: () => store.view?.swarm ?? null,
    /** Whether program instructions are open (348: e2e's wait, the panel's Add row gone). */
    logic: () => store.view?.program_logic ?? false,
    /** Appends a line to program `program` at the top level (e2e's section 6 writes its
     * program so): `if` on the first reading > 0,
     * `buy_land`, or the first verb's line. False when it isn't open. */
    addLine: (program: number, kind: 'if' | 'buy_land' | 'verb'): boolean => {
      const v = store.view;
      if (!v?.program_logic) return false;
      const first = v.readings[0]?.reading;
      let e: Entry | null = null;
      if (kind === 'if') e = first && v.if_open ? { op: 'if', when: { first: { reading: first, cmp: 'gt', value: '0' }, rest: null } } : null;
      else if (kind === 'buy_land') e = { op: 'buy_land' };
      else e = v.verbs[0] ? newAct(v, v.verbs[0].verb) : null;
      if (!e) return false;
      const line = e;
      editProgram(program, (now) => [...now, line]);
      return true;
    },
    /** The arrival picture's last framed frame (341): craft drawn, those outside the canvas. */
    flock: () => flockFrame(),
    field: () => fieldFrame(),
    /** Turns the Earth has made since the page opened (596). */
    earth: () => earthTurn(),
    /** The engine's view as the page holds it (read only; 381's driver reads `known`, the Cortex draft). */
    view: () => store.view ?? null,
    /** (435) The startup mark as the page keeps it (read only; `store.startupMark`). */
    startupMark: (): number | null => store.startupMark,
    /** What holds or shows now (read only; 338's check: an arrival wave holds no clock). */
    screens: () => ({ speed: store.speed, pages: store.storyPages.length, summary: !!store.summary, fall: store.fall?.phase ?? null, wave: store.wave?.wave ?? null }),
  };
}
