# Scenarios

Split from [architecture.md](architecture.md). The checkpoints the Menu loads are
another thing: [checkpoints.md](checkpoints.md).

Named starting states (`scenarios/*.json`, listed in `scenario.rs` `FILES`), laid over a
new game: `{"name", "description", "start": {"tick", "resources", "buildings", "panels",
"programs"}}`, every key required, and optional `flags` (career flags set), `projects`
(counted completed once in their scope, rewards live) and `events`
(taken as fired: unlocks applied, seen, a quest among them completed, which pays nothing a
quest gives at a run's start, but Big Launch's price for each run's first full launch does count, 513) and `speculators` (how
many are on each good's market, as if a wave had landed this run); a listed resource or
building (owned and active) replaces
the new game's value, panels add to the run's enabled panels, programs replace queues from the
first (command lines only), the tick sets the run's day too (the speculators' countdown is
full, as at any run's start), and processors gained go to the first program (a scenario lays a
state over a new game, so 436's run-start rule, one on Program A and the rest free, is not
applied to them: its programs run at once; a default, 436). Unknown ids are
errors naming them. `hh-sim run --scenario NAME` (or `--scenario-file F`) and the web
Developer section (`?dev`) use them. A record carries its scenario in full, so a later edit to the file
can't change an old record. `everything` (first, the menu's default) is Matt's test-all
start: Act 1's quests before the Telescope's done, Act 2's side quests 2.a, 2.b and 2.h too, every Act 1 view open, a rich working base;
the rest serve tests and e2e (`golden_start` the golden; `story_acts`, every main quest
done, shows Story's two act bands and the closing line; `cortex`, Act 2 with the `introspect` flag and
1,500 Insight, the Cortex view; these two and `fumes_jump` copy `everything`'s resources and
buildings, each with its own changes and no link between the files: edit the four together). Their contents are asserted on: hh-core's
`tests/economy.rs` reads `late_unlocks`' one-energy shortage and its programs,
`tests/replay.rs` `everything`'s nav tiles, flags, active quest and processors, and replays
`rich` (as hh-sim's `tests/cli.rs` does); other tests start from them too (`git grep` the name);
e2e plays `late_unlocks` (sections 2, 6), `everything` (3, 7-10, 12),
`rich` (3, 6, 9), `at_cap` (3, 5) and `pad_loading` (5); `speculators_due` is for hand checks (the first
speculator wave's popup: 116's `check.mjs`), `speculator_crowd` (speculators already on every market, most on
He-3's, and the next wave a full countdown away) for `tests/speculators.rs` and the qa bot's
wave check (`qa.mjs`, `text`); `fumes_jump` (four Domes, boredom short of
Running on Fumes: sell the Domes and play a day) for Running on Fumes in the run summary (363),
played by `tests/boredom.rs`. An edit to a scenario, or to the content it leans on, reruns both.
