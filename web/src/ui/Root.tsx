// What the page shows (632): the splash screen on a visit, the game once the player is in it, and
// the boot line where the page goes straight into a game that is still loading. The game's
// screen (App.tsx) is drawn only with a game in hand, so nothing under it meets a missing view.

import { useStore } from '../store';
import { App } from './App';
import { Splash } from './Splash';

export function Root() {
  const s = useStore();
  if (s.screen === 'game') return <App />;
  if (s.screen === 'splash') return <Splash s={s} />;
  return <p id="boot">Loading…</p>;
}
