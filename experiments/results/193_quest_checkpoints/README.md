# 193: saved debug checkpoints

What was built, and the reads behind the report. How the tool works and how to regenerate:
[docs/checkpoints.md](../../../docs/checkpoints.md).

## The career (seed 193001, rules revision 62)

`hh-sim checkpoints make`, about a minute. The first seed tried fit: run 2's first rank 5 is
the Nationalist's on day 1131, and the arc completes on career day 4141.

| Checkpoint | Moment | Actions so far | File |
|---|---|---|---|
| 1.1 First Light | run 1 day 0 | 0 | 9 KB |
| 1.2 First Shipment | run 1 day 61 | 7 | 12 KB |
| 1.3 Full Load | run 1 day 221 | 25 | 17 KB |
| 1.4 Supply Line | run 1 day 435 | 58 | 23 KB |
| 1.5 Friends in High Places | run 1 day 615 | 85 | 28 KB |
| 1.6 Deep Space Telescope | run 2 day 1131 | 279 | 56 KB |
| Run 3: Telescope (`run3_telescope`) | run 3 day 0 (career day 2595) | 281 | 51 KB |

The Telescope is open with nothing paid at run 3's first moment, so `run3_telescope` is the
start of run 3. Its last action is the override (`project_costs`), the one before it the
skilled player's retirement.

## The browser check

`check.mjs` (header: what it does and how to run it), against `vite preview`:

- Every Act 1 quest in Set current quest reads `· checkpoint`; the later acts' do not.
- Pick to the quest current, the page reloaded: 120 to 160 ms each on a quiet box, two
  passes (0.3 to 1.7 s with a cargo build running beside it).
- "Run 3: Telescope": run 3, the Telescope's four rows at `0 / 20K`
  (`shots/193_run3_telescope.png`).
- A stale file (one quest's revision hand-set to 61 in the built `dist/`): the option reads
  `· checkpoint (stale: rules 61)`, it loads, and the notice says it is stale and how to
  regenerate.

## The comparison

- `vs_skilled_600_days.txt`: the skilled player alone, 600 days on from `run3_telescope`.
  It fills 1 to 3% of each 20,000 cost and earns 2,665 credits.
- `vs_bot_log.txt`: the check's short game (the Telescope funded at the most on all four
  costs, 120 days at 10x, nothing else done) beside the skilled player over the same days.
  The bot's side pays its 234 starting credits and earns nothing: a run starts with empty
  programs, and it wrote none. `hh-sim playlog` on the same log replays its 289 actions from
  the seed (281 of them the checkpoint's).
