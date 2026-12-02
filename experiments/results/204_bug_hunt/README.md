# 204: bug hunt (recent changes since 165: 166-203)

Focus (planner): the search-then-play sim player and its one-player rebuild (197-203), then
rules 62-63 (market, boredom, pacing). Findings rows 171-178 and three deferred rows:
[docs/qa-findings.md](../../../docs/qa-findings.md).

## Rounds (2026-12-02, local time)

| Round | Lens / area | Time | User-facing bugs | Wording, polish |
|---|---|---|---|---|
| 1 | Recent changes: hh-sim `strategy`, `checkpoints`, the sim player (a five-area code read with an adversarial verify, and the CLI driven by hand) | 1:40-1:55am | 3 (live autoplayer idle past Act 1; `--axis`/`--seeds`/`--runs` clamps; `checkpoints vs` on a dump) | 6 |
| 2 | Recent changes in the browser: Set current quest per checkpoint, Start from, Skip intro, each autoplayer Player and Ideology (`probe.mjs`), qa sweep | 1:55-2:10am | 2 (the scout unlocked; a hand retirement not waking the autoplayer) and the checker broken since 172/179 | 2 |
| 3 | Rules 62-63 (Promote's cap, Cloud Compute boredom, no Dome relief, Theorize, Panel Efficiency, Propellant Synthesis): code, content and docs against `docs/rules/` | 2:05-2:10am | 0 | 3 stale docs (thin) |
| 4 | Odd input on the new debug tools (`odd_input.mjs`): Start from mashed, a load with the autoplayer on, a reload mid-scout, two picks in a row, Story's band with Skip intro | 2:10-2:15am | 0 (one debug-tool race, fixed) | (thin) |

Stopped on yield after rounds 3 and 4.

## Read

- **Every seed of `run3_telescope` plays one game.** `strategy read run3_telescope --seeds 3`
  gave three identical rows (1,905 days, 20,076 credits); `qa_voice`'s seeds differ. Its run 3
  launches nothing, so no stream is drawn and reseeding changes nothing (deferred row).
- **The live autoplayer past Act 1** (171): from 1.6's checkpoint, medium with `acts=9`
  completes 2.1 and earns 331 Earth Tech within 3,000 days of the reveal; without, it sits at
  2.1 with none. In the page, Set current quest to 2.1 is now reached by the skilled player
  (3,333 days, nothing forced).
- **qa before this item:** each pass reported ~95 findings (the act scene covering the first
  moments) and stopped at the Timeline mock's tile, about a third of the way in. After (seed
  11, 8:45): every phase runs, 3 findings: the autopilot's Everything timing out with no
  ending (deferred, 203's question), one "no affordable card" in the late card probe (not
  seen in the three earlier passes) and the known story_acts start frame.
- **e2e** stopped at the Timeline mock's tile too (since 179); after its three fixes (row
  177) it runs green.
- `cargo test-all`: the one red is 203's `a_fresh_career_on_the_autopilot_reaches_every_step`
  (its open question to Matt), unchanged.

## Scripts

- `probe.mjs`: the checkpoints, Skip intro, the scout and the autoplayer's Players (~2 min).
- `odd_input.mjs`: round 4 (~1 min).

Both: `HH_URL=http://localhost:<port>/ node experiments/results/204_bug_hunt/<script>`
against `vite preview`; output in `out/204_bug_hunt/`. Their lasting checks moved into qa
(*the saved checkpoints*, web/TESTING.md).
