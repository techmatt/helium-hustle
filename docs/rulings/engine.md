# Rulings: engine, numbers and saves

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The engine rules that bind every item are in [CLAUDE.md](../../CLAUDE.md), *Engine rules*.

## Engine and numbers

- **Architecture (locked).** `hh-core` holds every rule: no I/O, clock or global RNG, serde
  state, exact replay, native = wasm, a rules revision and a pinned golden game. `hh-sim`,
  `hh-wasm` and `web/` sit on top. `web/` is Vite + TypeScript; libraries and frameworks are
  chosen by fit, with no constraint (Preact since 006). Configs hold every number, with no
  defaults in code.
- **Numbers (locked).** State is fixed point, `Fx(i64)` at 10^-6, with `i128` intermediates and
  one rounding rule (floor; overflow panics). Floats only for factors, through `libm`; platform
  `f64`/`f32` transcendentals are banned in `hh-core`. `Fx` stays opaque so its width can
  change. Counts (buildings owned, ticks) are integers, not `Fx`. Whole powers use exact
  `Fx::pow_int`; `libm` only for fractional powers.
- **The world doesn't depend on play (Matt, Dec 31; 634).** What the world does is fixed by the
  game's seed and when it happens, never by what the player did before. Why: a player who loads
  and plays a stretch again should never win or lose because the dice moved. So every draw opens
  its own stream, named by what it is for (a scout's dart by timeline, table row, position and dart; a good's
  swing by timeline and run; a battle by timeline and wave), and the state holds no stream (Matt).
  A battle that plays out differently because the fleet differs is not a break. New games get a
  random seed.
- **Fingerprints pin play, not the config (2026-11-22, 064).** `GameState::fingerprint`
  hashes the state less its config; the config is pinned beside it (`Config::hash`, the
  golden's `GOLDEN_CONFIG_HASH`, as `GOLDEN_CONTENT_HASH` pins content), so a config key that
  changes no play moves no pinned fingerprint.
- **Rules history rows (Matt, 2026-12-23; 469, replacing 2026-11-22's trim after ten
  revisions).** A `docs/rules-history.md` row is written short once, under about 400 bytes, and
  never trimmed; a full page moves its older rows, as they are, to a part.
- **Numbers-only changes are light (Matt, 2026-12-23; 469).** An item that changes only values in
  `content/` or `configs/` rows takes the short steps, skips and report in
  [rules-changes.md](../rules-changes.md), *Numbers only*. Project costs are stated only in the
  generated tables; a ruling repeats a number only when the number is itself a bar or target.
- **Content files one row per line (2026-11-27, 136).** Every `content/*.json` is an array
  with each row on one line; `python scripts/format_content.py` lays them out, and hh-core's
  `content_files_are_one_row_per_line` test holds them to it.
- **One reload per landing (Matt, Dec 23; 465).** On the dev server Matt plays on, a change to the
  engine reloads the page once, when the new engine is ready: new page code never runs on the old
  engine, so a landing's `web/` part waits for it too. A failed engine build keeps the last good
  one and reloads nothing. A change to `web/` alone reloads at once; a file rewritten unchanged
  never does. Every reload is logged with its reason (web/README.md, *Why did the page reload?*).

## Testing

- **Light testing per item (2026-11-25, 092).** An ordinary item is a fast edit with minimal
  testing: the fast lane and the checks covering what it touched, the full run before a commit
  that touches Rust, content or configs. A content edit that changes only story, help or UI
  text (fingerprint and rules revision unmoved) runs `set_golden.py` (its content-hash pin edit
  doesn't count as Rust), then the fast lane, not the full run (Matt, Dec 9; 318 took ~40 min
  for four texts). Serious passes (a full `npm run qa`, e2e, balance
  reads, other sweeps) happen in bug hunts, when real problems arise, or when a prompt asks.
  Default (440, from 430's audit): e2e also runs after a rules change to how programs run or
  light, as no test lane reads the page's program rows, and to what Act 1's first run is played by
  (501: [rules-changes.md](../rules-changes.md)).

## Saves

- **Saves (locked; Matt, Dec 7, 290 rewrites it).** The game in play is a localStorage save
  tagged with the rules revision and config hash; since 398 its action list lives in IndexedDB
  (the state and the small fields stay in localStorage, with the actions not yet stored there),
  and a save whose stored actions are missing is set aside, never loaded short (its stored
  chunks kept with it); one whose IndexedDB does not open on a visit is left as it is, the
  page playing nothing and saying to reload. One from older rules is tried as it is, on
  the current config, and kept if the engine loads it; one that doesn't load is set aside (the
  last 3, exportable from Settings), never deleted, and the splash screen shows its slot empty
  with a one-line notice (632). The checkpoints (632:
  [ui-options.md](ui-options.md)) follow the same rule: tried as they are, and one that does
  not read is marked "older version" and cannot be loaded. Today nothing from before revision 285
  loads (634's random streams left the state): code, tests and comments that serve an older save are
  dead. Move this number when a change to the state ends the saves before it. Named scenario starts in the Developer section (`?dev`) double as sim starting states.
- **No compatibility code (Matt, Dec 23; 464).** A rename, removal or change of meaning adds no
  alias, old-name reading, version branch or conversion, anywhere in the repo: such code never goes
  away on its own, and retyping a renamed keyword costs him seconds. The repo's own uses (sim
  programs, scenarios, tests, checkpoints) are edited or regenerated once. A player's old line
  shows as invalid and is retyped; it never crashes and never loses its program or library. The
  only exception allowed, never required, is a trivial fallback (a line, such as a default for a
  missing field) that keeps the most recent saves loading. Dropping support for old saves is always
  fine, with no need to ask, until Matt says otherwise, which will be when the game has real players
  (Matt, Dec 27). A prompt that asks for more than this is questioned in the
  report, not followed silently. Not such code: what the game does on purpose today (a save tried
  as it is, the rules-revision notice, a line that doesn't read kept as text). *Defaults (464,
  confirmed by Matt):* typing shortcuts the game never wrote stay (an id for a name, `≥`, `3 x`,
  `tab b`, `launch`), the forms it once wrote do not read; the sim's tolerant reading of old play
  logs stays, as a study tool ([simulator-humans.md](../simulator-humans.md), *Old logs*).
