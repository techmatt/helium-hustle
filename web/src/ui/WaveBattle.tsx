// The arrival wave just beaten (232), replayed: over the page (`App.tsx`), or on the Space screen.

import { yearOf } from '../format';
import { clickingThrough, waveBattleDone, type Store } from '../store';
import { ArrivalBattle } from './ArrivalBattle';
import { summaryFor } from './BattleSummary';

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
