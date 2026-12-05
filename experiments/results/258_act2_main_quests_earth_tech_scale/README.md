# 258: Act 2's main quests and Earth Tech's scale: the investor read

One read, as the prompt asked: 255's investor at 258's rules (revision 88). The skilled
player (`--player skilled`, the generalist) runs `--earth-tech 20,2,industry+space`: funnel 20%,
two Proving Grounds, Industry and Space ticked. Timelines 1 and 2 on fresh seeds 4025-4030
(docs/seeds.md). This is a report, not tuning: nothing was changed after it.

- Recipe: `read.sh EXE OUTDIR "SEEDS"` (release `hh-sim`, three at a time, about 10 minutes
  for 6 seeds on this box), then `python tally.py OUTDIR`.
- Raw output is in `runs/`; the table is in [read.md](read.md).
- The `done:` line is new in 258 (`hh-sim timelines`): the year each Act 2 quest and the
  Artificial Cognition project completed in the timeline.

## Against "about half of one track"

| timeline | a ticked track's points at the arrival (Industry = Space) | of the 100,000 track |
|---|---|---|
| 1 | 32,808 to 37,963 | 33% to 38% |
| 2 | 52,614 to 64,233 | 53% to 64% |

Timeline 2 lands at about half a track, as the doubled scale meant it to. 255's investor
capped its tracks there (51,000 to 83,000 of 50,000). Timeline 1 reaches about a third.

## The quest chain

- **2.1 The Lunar Frontier:** done in 2120 on every seed, as soon as the player's Proving
  Grounds stands.
- **2.2 Artificial Cognition:** done in 2157 to 2164, 37 to 44 years into timeline 1's 80.
  The generalist pursues the project only while 2.2 is active, so it never rebuilds it in
  timeline 2 for the +25% Insight.
- **2.3 Earth's Armada:** never met, on any of the 12 timelines. Fleet strength at the
  arrival was 383 to 614 in timeline 1 (6 to 9 ships) and 693 to 996 in timeline 2 (8 to 11
  ships).
  - Wave 1's estimate, computed by hand from the formula (lancer about 90, drone about 20.8,
    scout 0, intel's extra lancers, ×1.1 a rank), is about 2,400 at rank 3, 2,760 at rank 4
    and 3,340 at rank 6. The engine shows this on the Space card; it isn't in the sim's
    output.
  - The investor's best timeline-2 share is therefore about 0.30 to 0.35 of wave 1. 2.3 asks
    for 0.5, so the chain stalls at 2.3 for this player.
- **Wave 1 was lost on all 12 timelines.** 255's investor beat timeline 2's wave 1 on 9 of 12.
  Likely causes, not chased:
  - At the doubled scale the investor's tracks stop at about half. Industry's growth rows
    (35,000 and 48,000) come later in the timeline, and Total Mobilization and the
    capstones are out of reach.
  - The Proving Grounds now make 2 a day instead of 4.
  - Both are 258's own changes, made to Matt's numbers.

The open question is Matt's: whether the investor bar ("beats timeline 2's wave 1 on roughly
half of seeds", rulings/battle.md) and 2.3's 0.5 share still stand at this scale.
