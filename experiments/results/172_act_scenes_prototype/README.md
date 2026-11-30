# 172: Act scenes, prototype at the start and end of Act 1

Matt's ruling is in [docs/rulings/story-ui.md](../../../docs/rulings/story-ui.md), *Act scenes*.

## What was built

- **Content:** `content/scenes.json`, one row per scene: `act` (the act it opens), `name` (its
  Scenes button), `slides` (each an `id`, an `image` stem, a `card`, or its own
  `text`, or `from` a quest story's paragraph; a card shows "Act N: <act name>" from
  acts.json unless it gives its own `title`; an optional `view` crop or a two-crop `pan`;
  `draft` on text awaiting Matt's prose pass) and `objective` (a chain quest and which of its
  story's paragraphs sum up where things stand; the goal is that quest's `goal`). hh-core
  loads and checks it (`content/scenes.rs`), and wasm `scenes()` returns them with every text
  filled in. Act 1's intro slides take 1.1's story paragraphs 1-3, and its objective modal
  takes paragraph 4 and 1.1's goal, so Matt's text stays in one place (events.json).
- **Web:** a slide is a story page of kind `slide`, so it queues, holds the clock and survives
  a reload like any popup. `Scene.tsx` draws it full screen. A click, Enter or Space reads on,
  and Esc skips the slides to the objective modal. `tellPages` plays a scene when the story
  first reaches its act: at a new game, or at a boundary after that tick's other popups and the
  ending quest's completion. The scene replaces the opening quest's intro. The seen set is
  saved as `seenScenes`, and Story's **Scenes** row replays the ones played.
- **Panels:** 9 slides, 3 candidates each. Candidate 1 of each ships in
  `web/src/assets/scenes/`. The recipe and notes on the draws are in [art/README.md](art/README.md),
  and every candidate is in [art/overview.png](art/overview.png). The picker is
  `art/pickers/scene_panels_r1/manifest.json` in the shared `art/` folder.

## Draft text (end of Act 1)

Four slides (`a1_end1` to `a1_end4` in `content/scenes.json`, each `"draft": true`) pick up
where 1.6's payoff ends. They follow *Story voice*: second person, someone wanting something,
and no maxims. They keep the swarm unnamed, because 2.2 names it.

## Check

`check.mjs` drives a `vite preview` (from `web/`: `HH_URL=http://localhost:<port>/ node
../experiments/results/172_act_scenes_prototype/check.mjs`). It covers:

- A new game: the card, the clock paused, Space, a click and Enter reading on, then the
  objective modal and play.
- Scenes replaying Act 1, with Esc skipping to the modal.
- Scenario `everything`: the Telescope funded and days jumped until 1.6 completes, then its
  completion, the four end slides, the Act 2 card and 2.1's objective modal.
- A reload replaying nothing, and Scenes replaying the boundary scene.

A scenario start is a new career, so its Scenes row lists only the scenes played since it
started. The screenshots kept here are in `shots/`. All of them are in the Drive screenshots
folder as `172_*.png`.
