# Simulator: an A/B read (`ab`)

Split from [simulator.md](simulator.md) in 618; `$S` is that page's `cargo run -q --release -p hh-sim --`.

"Should this number be X or Y" in one command (394), on the strongest player unless told:

```sh
$S ab content:buildings.fusion_plant.produces.energy 60,40 --from-timeline 3 --first-seed 6015 --resolve 0.1
$S ab set:boredom.base_cap 100,120 --metric credits           # a config param, from a new game
$S ab knob:min_gap 1,2,3 --farm                               # a player knob, three arms, farmed
$S ab knobs -,min_gap=2,min_gap=2+max_gap=20 --farm           # whole knob lists (- for none)
```

Each value is an arm, compared with the first on the same seeds. A target is a content number
(`content:FILE.ID.PATH`: the row `ID` of `content/FILE.json`, then the keys to the value), a
config param (`set:MODULE.KEY`), a player knob (`knob:NAME`) or whole knob lists (`knobs`); no commit and no build: a content
arm's reads take `--content-set FILE.ID.PATH=VALUE` (any command but `ab` does), which changes that one
value for the process (658: an id `@GROUP` is every row of that `group`, and a value `xN` N times each number there, so
`projects.@ships.costs=x1.3` plays every ship, AEGIS too, at 1.3 times its price), and `timelines` takes `--set` as `compare` does.

- **The fork** (`--from-timeline K`): each seed's career is played once, at the shipped
  numbers, to timeline K's start and saved; every arm plays on from that state for `--timelines`
  more. The states sit under `out/ab/states/<hash>/` (the hash covers the rules revision,
  content, config, the player, its code (`checkpoints::player_code`) and K) and every later question with the same ones finds them. That
  is exact for a number that cannot matter before timeline K (a late Earth Tech row's building
  matters within a timeline, so K is still a choice of how deep in the career to ask). For a
  number that matters from the start it reads the number's effect on a mid-career game,
  without what the earlier timelines would have passed down: say so when reporting it.
- **The measures**, each as the arm's mean, the paired difference from the first arm, its
  standard error and t: `won` (the share of the arm's timelines won), `waves` (arrival waves
  won a timeline), `first_win`, `ratio` (wave 1's strength ratio), `fleet`, `player_fleet`,
  `credits`. For a building's number it
  also counts the copies bought in each arm and the seeds whose play differed at all: an arm
  that changes no seed's play never came into play.
- **Stopping**: seeds go in batches (`--batch`, default 12). From `--min-seeds` (default 24)
  on it stops when `--metric` (default `won`) is decided for every arm: |t| at `--z` (default
  2.5, about 4% two-sided over the three looks from 24 to 48 seeds for a normal measure, 400's simulation); or, with `--resolve D`, once the difference plus Z standard errors is within D ("no
  difference as large as D"); or no seed's play differed; or `--max-seeds` (default 48) are
  spent. Pick the measure the number most plausibly moves: `won` needs the most seeds. Arms
  diverge chaotically after the fork, so pairing removes little noise: a lone |t| on `won`
  with `waves`, `ratio` and `fleet` flat is most often noise (394's pilot read t 2.6 on 12
  seeds for a change the fresh read did not show). Confirm on more seeds.
- **Where it runs**: locally on `--threads` (each arm's batch a child `hh-sim farm --disk`), or
  with `--farm` through `farm-seeds --at HEAD` (from Git Bash; a content arm other than the
  shipped value `--native-only`, since a browser worker has loaded the shipped content; a
  fork's states committed under an `experiments/results/<item>/farm/` folder, `--states`: it
  saves them and asks for the commit). Farmed, the arms run one `farm-seeds` job after another
  (one commit, built once, but N arms cost N jobs in sequence); the report's last line gives
  each arm's wall time.
- **The watch**: an arm's read is `timelines --json --lean`, which plays the same career and
  leaves the ship-funding, achievement, Earth Tech, market, science and projects-paid reads of its record empty (no
  measure here uses them; the record says `"lean": true`, and `--lean` without `--json` is
  refused); a lean record against a full one reads as play that differed. `--full-watch` reads the arms under the whole watch, in a `--dir` of its own.
- A batch already in `--dir` (default `out/ab/<target>-<hash of the options>/`) is not played
  again when its `.key` file (the fork, the arm's read and a farm's commit) matches, and is
  refused when it does not, naming each input that moved (a fork's states likewise, by their
  `key.json`); the report is also written there (`report.txt`). Seeds for a read that must not
  be tuned on come from the ledger ([seeds.md](seeds.md)). What it costs:
  [experiments-costs.md](experiments-costs.md).
- **Farm files already played** (411): `$S ab --read BASE.jsonl ARM.jsonl [...]` prints the
  same table over existing `timelines --json` or `handsfree --json` farm reads, paired on the
  seeds every file holds (a handsfree read adds `score`); it plays nothing. Use it, not a
  per-item pairing script, for any two farm files.
