# Reads against another revision

A before/after read's other side (main, another commit, new rules with old agents), and the
rules for reading one. Grid reads and measures: [experiments.md](experiments.md); what a
read costs: [experiments-costs.md](experiments-costs.md).

Every read of another tree runs from that tree's root ([experiments.md](experiments.md), *Paths*): a base binary run in
the branch's worktree reads the branch's `configs/` and may fail to load them.

**Judge an A/B on the bar's own number**, not a proxy (248's Fuel Cells barely moved
credits but cut the sends 20×). **A bar quoted from an earlier read holds at that read's
revision** (its write-up names it): if `RULES_REVISION` or the player moved since, say so
before reading against it (369).

**A sim-player change is read for every tier, not just its target.** The builder and the
author are shared, and a loss can show only on a fresh seed (154: one plan-run player lost
Lunar Cartography on 3172 alone). The quick read is the three tiers' careers side by side:
`hh-sim experiment experiments/balance.json --agents skilled=SPEC,medium=SPEC,casual=SPEC
--seeds 4 --retirements 3` (the specs: `agents::{skilled, medium, casual}`), about a second
a career in release.

**After a review fix to a tuned agent rule**, or any change that moves play after a search,
rerun one tuning arm on the new code before the fresh read (330, 337).

- **Main, or any commit:** `python scripts/baseline.py <rev>` extracts it (`git archive`, no
  worktree registered) to `out/baseline/<sha>/` (git's short sha, `git rev-parse --short <rev>`), builds its release `hh-sim` in its own
  target dir and prints the copy's root and binary: run the binary from that root. It sees
  committed files only.
- **Farmed, both sides:** no copy needed, the two sides in any order: [farming.md](farming.md),
  *A before/after read*.
- **New rules, old agents:** `python scripts/baseline.py HEAD --agents-from main` lays main's
  `crates/hh-sim/src/agents/` over a copy of `HEAD`. Agents and engine must still compile
  together. The copy can't be farmed, as it is no commit (550: 36 careers took 8 minutes here); for more than a few,
  commit main's `crates/hh-sim/src/agents/` on the branch, farm that sha with `farm-seeds --at <sha>`
  and revert it (370 farmed content arms so).
- **An older play log:** `python scripts/baseline.py <rev> --playlog` lays this tree's `playlog`
  sources over the copy ([simulator-humans.md](simulator-humans.md), *Old logs*; 528).
- **A UI before/after:** `python scripts/baseline.py main --web` builds the copy's page
  (this tree's `web/node_modules` linked in, its own wasm, `vite build`; ~2 min cold) and
  prints its `vite preview` line: serve it on the item's port, beside this tree's preview
  (its play logs stay in the copy, never the synced folder). A comparison of the pages' speed
  sets `HH_WASM_PROFILE=release` for both sides' builds (web/README.md, *The wasm build*).
- **A content or config what-if** (a readonly item included): a copy as above, edit its
  `content/` or `configs/`, rebuild there with an absolute `CARGO_TARGET_DIR`
  ([README](../README.md#build-and-test)), run from it. A `--set` is enough for a param.
  **Two moves are two copies** (562): a row's place and another's price each get a copy with that edit
  alone, played on the same seeds, so a cause is shown and not guessed (550 moved both at once and blamed the wrong one).
- **Another plan file, same binary:** `econ_arc` is built in (`agents/plan.rs`); the
  `author` knob `plan=<path>.json` plays a plan file instead (the path from the working
  directory; a farm read's from its file tree, docs/farming.md), with no rebuild.
- **Golden plays the same** (a refactor, or a state-only change): diff a pre-change binary's
  `run --policy script --scenario golden_start --seed 18446744073709551615 --ticks 2000` printout against the new
  one's; when play is unchanged only the fingerprint lines differ. A config-only change
  (a new key) that plays the same moves no fingerprint at all (the fingerprint leaves the
  config out), so the ladder's pins prove it directly. With no baseline build (605): after `cargo test-all`,
  the `state` in `web/public/checkpoints/mid_act2.json` (one career to timeline 4) against main's, the
  same but for the change's own fields.
