// The arrival's replay against its record (252): the page steps the wave's battle tick by
// tick from the record's start, and the engine's own fight stopped at the battle's
// `max_ticks` with no winner (`unfinished`, a loss: rules/arrival.md). The page's session has
// no such limit, so a replay of an unfinished wave would run on past the record (an Earth
// fleet and a wave that can't finish each other: no Continue, the Space screen locked). From
// the record's last tick the frame ends as the record did. No rule here: the record's own
// outcome and tick count, read back.

import type { BattleFrame, WaveFight } from '../engine';

/** The frame as the record ends it: an `unfinished` wave's frame from its last tick on is lost. */
export function asRecorded<F extends Pick<BattleFrame, 'tick' | 'outcome' | 'ended_at'>>(f: F, fight: Pick<WaveFight, 'outcome' | 'ticks'>): F {
  if (f.outcome || fight.outcome !== 'unfinished' || f.tick < fight.ticks) return f;
  return { ...f, outcome: 'lost', ended_at: f.ended_at ?? fight.ticks };
}
