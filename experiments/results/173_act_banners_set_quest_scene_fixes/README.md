# 173: act banners replay scenes, Set current quest, scene fixes and panels

Rulings: [docs/rulings/story-ui.md](../../../docs/rulings/story-ui.md) (*Act scenes*, *Act 1's
void*) and [docs/rulings/sim.md](../../../docs/rulings/sim.md) (*Set current quest*).

## What was built

- **Act bands play their scene.** In Story, an act's painted band plays the scene that opens
  the act: Act 1's is the new game's, Act 2's is the end of Act 1, then the Act 2 card, then
  2.1's objective modal (`Story.tsx` `ActBand`, `store.ts` `sceneForAct`). Bands show only for
  acts reached this career. With Cheats on, every act with a scene shows a band, named from
  acts.json. The Scenes row is gone.
- **Fades through black.** `App.tsx` draws one opaque `.scene-back` under the slides for the
  whole scene. Each slide still fades in, but over black. The check samples every animation
  frame through both scenes and finds no frame with a slide off the backdrop, and none
  between slides without one.
- **Set current quest** (Options, Cheats on): a dropdown of the 18 main quests in chain order.
  A pick starts a new career and runs the autopilot at the new target `current:<quest>`. The
  player is the skilled one (`live::spec("skilled", "none")`, `author:plan=skilled`), with no
  boost. The autopilot gives up after `STALL` (8,000) days with no main quest done. A scout
  run on a throwaway copy finds where that happens. The real run then stops on the day the
  player last finished a main quest, so the career isn't left with a stall's worth of extra
  retirements (a first version left it at run 26). Each quest still left is then finished by
  a new cheat, **complete quest** (`Cheat::CompleteQuest`:
  the active main quest's unlocks and rewards as in play, its condition unmet; the Epilogue
  is refused). Stop hands the game back where it stands, with nothing forced. All of this
  sits behind `gameAtQuest` (`web/src/autoplay.ts`), which a checkpoint loader can replace.
  Nothing it plays past pops up. Every scene up to the quest's act counts as seen, and the
  game is left paused.
- **Panels:** Matt's picks are in `../172_act_scenes_prototype/art/picks.json`, and that
  folder's `process.py` now ships them. a1_2, a1_3, a1_end1 and a2_card moved to candidate 2;
  the other five were already candidate 1.
- **P1:** the four end-of-Act-1 slides are toned down. The patch is "the dark patch", noted and
  watched, not dramatic. No bunker sites, and no "it will get here within your lifetime".
  HELIOS-1 files it as worth keeping track of.

## What the skilled player reaches

On seed 0 natively, and on every random seed the browser check drew, `author:plan=skilled` completes
1.1 to 1.4 in about 700 days. After that it never reaches ideology rank 5 (1.5). So:

- **Played honestly:** current 1.1 to 1.5.
- **Forced:** 1.6 and later. That is 1.6 Deep Space Telescope, all of Act 2 (2.1 to 2.6),
  Act 3 (3.1 to 3.3), Act 4 (4.1, 4.2) and the Epilogue. Each is reached from the day the
  player finished 1.4, by completing 1.5 onward.

Forced completions apply each quest's unlocks and rewards, nothing more. The Telescope is not
built, so the swarm's calendar never starts. Acts 2-4 have no ended timelines, no swarm
repelled, no Earth techs and no vault, because no cheat fakes the saga state. The skilled
*rationalist* axis plan (`author:commit=3,plan=axis_rationalist_skilled`) reaches 1.5 on
seed 0 at day 2,426, but it stalls before 1.6 too.

## Check

`check.mjs` drives a `vite preview` (from `web/`: `HH_URL=http://localhost:<port>/ node
../experiments/results/173_act_banners_set_quest_scene_fixes/check.mjs`). It covers:

- The new game's scene on the backdrop.
- The Act 1 band.
- Set current quest to 2.1: a progress line, then 2.1 current, no popup, and the clock runs.
  This takes about 1.2 s.
- The Act 2 band: the end slides, the card and 2.1's objective modal, with no game UI
  between slides.
- 3.1 and the Epilogue.

Six shots are kept in `shots/`. Every shot is in the Drive screenshots folder as `173_*.png`.
