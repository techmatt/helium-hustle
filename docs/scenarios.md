# Scenarios

Split from [architecture.md](architecture.md). The checkpoints the Menu loads are
another thing: [checkpoints.md](checkpoints.md).

Named starting states (`scenarios/*.json`, listed in `scenario.rs` `FILES`), laid over a
new game: `{"name", "description", "start": {"tick", "resources", "buildings", "panels",
"programs"}}`, every key required, and optional `flags` (career flags set), `projects`
(counted completed once in their scope, rewards live: `conditional_logic` opens `if`) and `events`
(taken as fired: unlocks applied, seen, a quest among them completed) and `adversaries` (each
one's Attention and count, `speculators` or `atlas`, kept in the career; ATLAS's is set from the land owned at the next day, 307); a listed resource or
building (owned and active) replaces
the new game's value, panels add to the run's enabled panels, programs replace queues from the
first (command lines only), the tick sets the run's day too (the burst countdown runs from
the start as in any run), and processors gained go to the first program (a scenario lays a
state over a new game, so 436's run-start rule, one on Program A and the rest free, is not
applied to them: its programs run at once; a default, 436). Unknown ids are
errors naming them. `hh-sim run --scenario NAME` (or `--scenario-file F`) and the web
Developer section (`?dev`) use them. A record carries its scenario in full, so a later edit to the file
can't change an old record. `everything` (first, the menu's default) is Matt's test-all
start: Act 1's beats 1.1-1.6 and 1.a done, Act 2's side quests 2.a and 2.b too, every Act 1 view open, a rich working base;
the rest serve tests and e2e (`golden_start` the golden; `story_acts`, every chain quest
before Act 5's done, shows Story's five act bands; `cortex`, Act 2 with the `introspect` flag and
1,500 Insight, the Cortex view; these two copy `everything`'s resources (`cortex` adds Insight)
and buildings, with no link between the files: edit the three together). Their contents are asserted on: hh-core's
`tests/economy.rs` reads `late_unlocks`' one-energy shortage and its programs,
`tests/replay.rs` `everything`'s nav tiles, flags, active quest and processors, and replays
`rich` (as hh-sim's `tests/cli.rs` does); e2e plays `late_unlocks` (sections 2, 6, 11), `everything` (7-10), `rich` and `at_cap`
(3, 5) and `pad_loading` (5); `speculators_due` is for hand checks (speculators' first
arrival popup: 116's `check.mjs`), `speculator_crowd` (five speculators, a burst's splash) for
hand checks and `tests/attention.rs`'s play-through; `fumes_jump` (four Domes, boredom short of
Running on Fumes: sell the Domes and play a day) for Running on Fumes in the run summary (363),
played by `tests/boredom.rs`. An edit to a scenario, or to the content it leans on, reruns both.
