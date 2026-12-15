# 370: breaking the boredom tools (rules 138, nothing applied)

Matt's goal: build the strongest players we can and use them to break the deliberately
overpowered boredom tools 367 shipped (Dream with Meditation Gardens, the Abstract Theorems,
plus Theorize and the Recreation Dome). How far they break tells us how far to back them off.
No rules or content number moved. The player gained three knobs (all off by default, play
unchanged); hands-free set variants are candidates under `farm/`.

Tables: [pass1.md](pass1.md) (37 late checkpoints × 3 ideologies × 13 arms, 2 timelines each),
[pass2.md](pass2.md) (full careers, 48 seeds × 8 timelines; the hands-free variants),
[backoff.md](backoff.md) (back-off reads and the fresh read). Scripts: `tab.py` (every table),
`arms_p1.py`, `jobs.py`, `mk_sets.py`. Seeds: 5687-5806 (ledger).

## The finding: cheap Dream is the break, through run length

From a new game, Nationalist (the only axis that wins: its rank raises Earth's Alert, 327),
paired on seeds 5711-5758, timelines 2-8:

| player | timelines won (of 336) | careers felling it | mean run (days) | runs a timeline | Earth Tech a timeline |
|---|---|---|---|---|---|
| shipped (Dream when it pays, Theorems D-A, Domes from 20%) | 57 | 42 | 3,655 | 5.9 | 143k |
| no Domes | 62 | 45 | 3,454 | 6.0 | 145k |
| **Dream alone** (no Theorems, no Domes) | **60** | 43 | 3,301 | 6.1 | 137k |
| no Theorems (Dream + Domes) | 54 | 40 | 3,424 | 6.2 | 136k |
| no Dream (Theorems + Domes) | 41 | 35 | 3,224 | 6.4 | 135k |
| Theorems alone | 23 | 21 | 2,767 | 7.3 | 133k |
| no tool at all | 5 | 5 | 2,556 | 7.9 | 125k |
| *366's strong on rules 136 (other seeds)* | *11* | *10* | *2,577* | *7.9* | *114k* |

- **The off-axis Dream alone carries all of 367's lift.** The Nationalist takes a Dream seat
  whenever a Dream's relief at the boredom price beats an earner's step (277). At 5 energy and
  0.25 Helium-3 for 4 relief, that holds nearly all the time. Dream alone matches the full kit
  (60 against 57, inside the noise: SE about 7 timelines). The next strategy, the Theorems
  alone, wins 23. Margin: **+37 timelines in 336 (+0.77 a career)**.
- **Wins follow mean run length**, because each retirement costs an 8-year gap of the ~100-year
  timeline. They rise steeply from 2,550 to 3,300 days (5 → 60 timelines won), then flatten.
  Leaning harder lengthens runs further but costs the economy:
  - Dream on up to 4 seats: 3,889 days, 51 won.
  - The Humanist on up to 8 Dream seats with Gardens first: 5,310 days, Earth Tech −41k, waves
    −0.57 a timeline.
- **No strategy makes runs endless.** The longest run seen anywhere is 15,459 days (42 years).
  That was Humanist Dream on 8 seats, from checkpoint and new game alike, and no timeline had
  two runs or fewer. The yearly escalation governs: one Dream seat (relief 4) holds growth flat
  until about 17 years past the last phase with the Theorems (rate 0.72 × 1.10^y), or about
  1.3 years without them (3 × 1.25^y).
- **From late checkpoints (pass 1) no leaning arm beats the shipped player.**
  - Dream hard (8 seats, Gardens first): runs +1,300 to +2,700 days, but waves −0.2 to −0.5 and
    Earth Tech −35k to −47k a timeline.
  - Dream on up to 4 seats: neutral.
  - No tool at all: waves −0.2 to −0.3 and runs −1,100 to −1,300 days.

## Per tool

**Dream (off-axis, and the Humanist's tool).** It breaks as described above: cheap enough that
any axis Dreams. Its best use is as the Nationalist's off-axis seat. As the Humanist's own tool
with Gardens first (`dream_tool`, on for it since 367) it buys nothing over the plain one-seat
Dream: 2 against 8 timelines won, same run length (SE 0.07 a career). The Humanist buys about
26 Gardens a timeline.

**Meditation Garden.** Gardens lengthen the *longest* run (12,239 days; 9,961 at +0.5 a
Dream) but barely the mean (−169 days at +0.5), and win nothing: the Humanist wins about as
often without them. Not broken. It is a credit sink.

**The Abstract Theorems.** Alone they are real but well short of Dream:
- Nationalist: 23 timelines won against 5; runs +211 days.
- With Dream already there, removing them costs 3 timelines (noise).
- For the Rationalist they are the main lever. Removing them costs waves −0.38 a timeline,
  Earth Tech −13k and runs −442 days.

Theorems at ×0.85 growth a tier: 47 won (−10, SE 7), runs −345 days.

**Theorize.** Not broken. Running it hard (8 seats from 0%) gives the Rationalist +22k Earth
Tech a timeline but waves −0.70, from a new game and late checkpoints alike. The Rationalist's
best arm is Dream beside Theorize (`both`): 2 timelines won against 0, Earth Tech +10k, runs
+516 days, waves even.

**Recreation Dome.** No longer pays. Removing it gains about 5 timelines (62 against 57, inside
the noise), and Domes bought whenever possible cost waves −0.22 and Earth Tech −44k a timeline
from checkpoints. Its job (run length) is now Dream's. Not broken, if anything a weak trap.

## Back-off reads (the shipped player under candidate numbers, same 48 seeds)

| numbers | timelines won | careers | mean run | Earth Tech |
|---|---|---|---|---|
| as shipped (relief 4, Theorems ×0.7) | 57 | 42 | 3,655 | 143k |
| Dream relief 2 | 49 | 36 | 3,421 | 139k |
| Theorems ×0.85 a tier | 47 | 34 | 3,311 | 131k |
| **relief 2 and Theorems ×0.85** | **30** | 28 | 2,910 | 123k |
| no tool at all | 5 | 5 | 2,556 | 125k |

Humanist, Garden +0.5 a Dream: 1 timeline won against 2, mean run −169 days, longest run
12,239 → 9,961 days.

**Fresh read** (seeds 5759-5806, 48 Nationalist careers):

| player | timelines won | careers | first fall | mean run |
|---|---|---|---|---|
| shipped | 56 | 43 | t4 | 3,687 |
| Dream alone | 68 (+0.25 a career, SE 0.12) | 44 | t4 | 3,270 |
| relief 2 and Theorems ×0.85 | 26 (−0.62, SE 0.11) | 21 | t6 | 2,907 |

Both findings hold on fresh seeds. The shipped kit is at its tuning level (56 against 57).
The combined back-off lands about halfway between the shipped kit and no tools (26 against
30 on the tuning seeds).

## Suggested back-off (Matt's call; nothing applied)

1. **Dream's relief 4 → 2, and its price partway back** toward 136's (e.g. 10 energy, 0.5
   Helium-3: *unmeasured*). Dream breaks because it is both strong and cheap enough that every
   axis takes it off-axis. Relief 2 alone is mild: 49 against 57, runs −235 days.
2. **The Abstract Theorems' growth cut ×0.7 → ×0.85 a tier** (×0.52 at Class A instead of
   ×0.24). Alone: 47 against 57, runs −345 days.

   1 and 2 together are measured: **26-30 timelines won of 336 (5-6× no tools), mean run about
   2,900 days, first fall t5-t6**. That leaves the tools strong (runs 14% longer than without
   them) but not dominant.
3. **Optional: Meditation Garden +1 → +0.5.** It only trims the longest run (−19%). Gardens win
   nothing as it is.
4. **Theorize and the Recreation Dome: no back-off.** Neither dominates. The Dome is now the
   weak one: its run length is Dream's job.

**Pacing tension.** The shipped kit meets ruling 331's target (the strongest player's median
first fall about timeline 4): t4 on both seed sets. Backing off as above moves it to t5-t6, so
`swarm_scale` would come down with it, or the target moves.

## The hands-free set

Every tool variant made the set worse, in careers felling the mothership (24 seeds, 8
timelines):

| set | careers felling it |
|---|---|
| shipped | 10 |
| + Theorize | 8 |
| + Theorems | 4 |
| + Dream | 3 |
| Theorems + Dream | 0 |

Runs grew by up to +930 days. The set's lean ship rush loses the research and seat time the
tools take. Two variants changed nothing:
- Gardens never unlock for the set: it never ticks Society.
- Raising its Dome count to 12 changed nothing, so it never reaches the Dome line's cap.

Nothing here replaces `configs/sim/handsfree/`.

## Player changes (committed; defaults unchanged)

- `dream_any` (1): off, a Nationalist or Rationalist never Dreams without `dream_tool`. This
  makes the no-tool base possible; the Humanist also needs `tool_at=100`.
- `dream_extra` (0): extra Dream seats past the day's growth.
- `both` (0): with `dream_tool`, the axis's own tool (Theorize) runs beside Dream once it is open.

**Nothing folded into the generalist's defaults.** No arm beat the shipped player clearly. The
best candidate was Dream alone for the Nationalist (`theorems=0,cap_at=100`):

| seeds | timelines won a career vs shipped (SE) |
|---|---|
| tuning, 5711-5758 | +0.06 (0.12) |
| fresh, 5759-5806 | +0.25 (0.12) |
| confirming, 5807-5854 (57 against 56) | +0.02 (0.15) |

Pooled over 144 careers that is about +0.11, roughly 1.5 SE, with Earth Tech 3-7k lower. The
other candidates read:
- no Domes: +0.10 (SE 0.12);
- the Humanist without `dream_tool`: +0.12 (SE 0.07);
- the Rationalist with `both`: +0.04 (SE 0.03).

The shipped player stays the strongest found.

## Caveats

- **The Humanist rows labelled "no Dream" (`dream_tool=0,dream_any=0`) still Dream** on the
  plain tool seat (Dream is its own tool). They measure Gardens-first Dream against the one-seat
  rule, not Dream against none. The `none` rows are truly tool-free (`tool_at=100`).
- **The `both` arms before the diff review's fix** (`both8` in pass 1, `both4` in pass 2) doubled
  Dream's seats while Theorize was still locked. The Theorems research buys Thought Experiments
  early, so this covered little of a run.
- **Domes and Gardens columns in the hands-free tables read 0.** They count only the player's own
  buy actions, so program buys don't show.
- Pass 1's Humanist and Rationalist play from Nationalist-built checkpoints (ranks low on their
  own axis), as 366 and 367 did.
