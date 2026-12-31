# Play logs

Split from [README.md](README.md) (the client: build, the screen, theme, using it).

Every career is recorded as played, one JSON-lines file per career, so a human's play can
be replayed exactly and set against the sim players (`hh-sim playlog`, `hh-sim vs-human`,
[../docs/simulator-humans.md](../docs/simulator-humans.md)).

- **Where:** the dev server (and `vite preview`) takes the page's lines at `POST
  /__playlog` (`vite.config.ts`) and appends them to `<dir>/<career>.jsonl`: `dir` is
  `HH_PLAYLOG_DIR`, else `C:\Code\gdrive-sync\helium-hustle\playlogs\` when that folder's
  parent exists, else `out/playlogs/`. A browser under automation (`webdriver`) gets a
  `bot_` career, kept out of the synced folder. The page sends every 2 s, when
  hidden, and in a beacon when closed. With no server nothing is recorded (the Menu's Developer
  section says so); a server that can't write answers 500 and the page keeps the lines and retries.
- **One file per career:** `<local start time>_<random tag>_seed-<seed>.jsonl`. A new game
  or a discarded save closes the old file with a `career_end` line and starts a new one. An
  older save that loads on newer rules or config (290) keeps its file and writes a `rebased`
  line (`from`, the new `revision` and `config_hash`): actions past it don't replay on the
  header's rules. A game loaded from a checkpoint without the actions before it (632: docs/ui/saves.md) says so in
  its header (`actions_from_tick`): that log does not replay from the seed.
- **Lines:** a header, then one line per happening, each with a unique `id` (a resent line
  is read once) and a `kind`; `src/playlog.ts`'s header has the format, `grep "log('"` the
  kinds. A `checkpoint` (the fingerprint) comes every 10 s of play, at retirements
  and on hiding or closing. **Pacing** (the human model): every
  line's `t` and `speed`; `speed` lines (a pause is speed 0), `hidden`/`visible`, `panel`;
  and on the player's `action` lines `gap_min` and `look_min`, real minutes since their
  last action and panel opened (147).

- **The play record** (Matt, 2026-11-27; `hh_sim::playrecord`, the wasm `Recorder`): lines
  written as the game plays, so a log stays readable after the rules change (nothing is
  recomputed later): `record_start`, a `snapshot` about every 10 run days, a `landmark` the first time each milestone,
  project completion and this-run rank 5 is met, an `event` per happening (kinds: `Seen`
  in `playrecord.rs`), and a `run_end` (credits a day; `reason` forced or chosen, with a `summary`, or the outcome of the
  timeline whose end cut the run short: before 618 that line carried the run before's figures, or was missing).
  The store feeds the recorder every state it reaches. A recorder that throws is turned off, never
  the game. It is saved with the game; a save without one starts one `resumed`.

**A log's state at a tick:** `hh-sim playlog` only measures. To see a day's stock, flows,
shortfalls and rates in a replayed log, use 392's trace,
[`trace392.rs`](../experiments/results/392_science_zero_bug_and_quiet_saves/trace392.rs) (its
header has the recipe).

An autopilot's actions are logged as any others, its days closed by `jump_end` as a jump's. The autoplayer's
`action` lines carry `by: "autoplayer"` (no pacing fields), and `autoplay` lines mark it
on (player, ideology, spec) and off; `vs-human --skilled` reads the human from its last move.
