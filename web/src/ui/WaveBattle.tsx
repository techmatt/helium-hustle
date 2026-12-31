// A wave's battle replayed, over the page (`App.tsx`) or on the Space screen: the arrival wave just
// beaten (232), and the one that ended a timeline.

import { yearOf } from '../format';
import { arrivalBattleDone, clickingThrough, waveBattleDone, type Store } from '../store';
import { ArrivalBattle } from './ArrivalBattle';
import { summaryFor } from './BattleSummary';

/** The last wave of a timeline that has just ended (216, 232: a fall, or the Resonator destroyed). */
export function FallBattle({ s, embedded = false }: { s: Store; embedded?: boolean }) {
  const end = s.fall?.summary.end;
  const fight = end?.battles[end.battles.length - 1];
  if (!end || !fight) return null;
  return (
    <ArrivalBattle
      year={end.year}
      fight={fight}
      onDone={arrivalBattleDone}
      auto={clickingThrough()}
      ending
      embedded={embedded}
      {...summaryFor(s, fight)}
    />
  );
}

/** The arrival wave just beaten. */
export function WaveBattle({ s, embedded = false }: { s: Store; embedded?: boolean }) {
  const fight = s.wave;
  if (!fight) return null;
  return (
    <ArrivalBattle
      key={`wave-${fight.wave}-${fight.day}`}
      year={yearOf(fight.day, s.view.saga.start_year, s.view.saga.days_per_year)}
      fight={fight}
      onDone={waveBattleDone}
      auto={clickingThrough()}
      held={s.storyPages.length > 0}
      embedded={embedded}
      {...summaryFor(s, fight)}
    />
  );
}
