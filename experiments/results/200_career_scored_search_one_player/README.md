# 200: career-scored strategy search, and one sim player at three skill levels

Rules revision 63 (unchanged). Search seeds 1-6 (the stored starts' own); held-out reads on
seeds 3543-3558 (careers) and 3543-3550 (checkpoints). Next free seed: 3559.

## What changed

- **Career stage** (`strategize.rs`, `career`, `career_stage`): after the run-alone search,
  a shortlist is scored by the career the run leaves (the later runs on their stored
  strategies, one run more while the goal is open). Open goal: shares paid summed by the
  career's end, then least-paid.
- **`learn`** (`Strategy::learn`, `planner/under.rs` `propose`): a free research slot buys
  research an event of the run showed that no run has bought (content-blind).
- **The learn branch** (`search.sh branch`): the Nationalist's career stage kept `learn`
  off (its stored runs 2-3 lost days with Propellant Synthesis); run 1 + `learn` with runs
  2-3 searched again on it scored better on the search seeds (career: run 3 Telescope day
  1,079 mean against 1,104; the same goals). Kept.
- **One player**: casual and medium are the skilled player at `min_gap` 110 and 15 on its
  stored strategies; the plain author, its plans and `hh-sim search` are gone.

## Reads (held-out; `reads/`)

| Start | Arc (16 seeds) | Run 3 | Propellant Synthesis / sim line |
|---|---|---|---|
| Nationalist career (new) | 16/16 run 1 goals, 16/16 rank 5 run 2, 16/16 Telescope run 3 | Telescope day 1,077 (main: 1,376) | run 1 / never |
| Humanist career (new search) | 16/16, 16/16, 16/16 | day 1,702 (main: 1,635): **worse, not stored**; main's entry kept | never / never |
| Rationalist career (new) | 16/16, **16/16 rank 5 in run 2** (main 0/16), **16/16 Telescope** (main 0/16) | day 1,082 | run 1 / run 2 (Liquid Cooling, Ice Extractors) |
| `run3_telescope` (remade by the new Nationalist career) | | **20,076 credits** median (bar 16,000; 199: 5,300), 78.5% summed, 5.3% least-paid | researched and built in run 3 |

`arc.py` gives the arc columns from a read; `read_career_axis*_main.txt` are main's stored
strategies on the same seeds with this build. Careers on a loaded box: 0.72 s each (16 in
11.5 s on one thread, two searches beside it); 199's quiet-box 0.54 s.

## Not done

- The Humanist and Rationalist were not searched on the `learn` branch (time).
- The searches ran before the diff review's fix to the career score's "goal still open"
  check (a run that finished its goal could get one more run scored); regenerating moves
  them.
