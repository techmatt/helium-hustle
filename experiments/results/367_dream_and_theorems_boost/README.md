# 367: Dream and the Abstract Theorems made worth using (rules 136 → 137)

Matt's goal: make Dream (with Meditation Gardens) and the Abstract Theorems clearly worth
using, erring strong (#13892: ship strong, back off after play). Read: 366's 13 frozen
winning checkpoints (kept in `out/keep/366_winning_generalist/checkpoints/`), one timeline
each per arm, `--player strong`, paired with the same checkpoint's base. Full tables:
[tables.md](tables.md). Scripts: `arms.py` (runs the arms), `tab.py` (366's table, any
arms), `patch_ck.py` (see the trap below).

**Trap: `hh-sim timelines --from` plays the state's saved config and ignores `--config`.**
Rounds 1-3 therefore read Dream's relief at 1 (only the content changes applied); the final
read patches the checkpoints' config to relief 4 (`patch_ck.py`). Now in docs/experiments.md.

## What changed

| | before (136) | after (137) |
|---|---|---|
| Dream's price | 24 energy, 2 Helium-3 | 5 energy, 0.25 Helium-3 |
| Dream's relief (`dream.relief`) | 1 | 4 |
| Meditation Garden | +0.1 a Dream; 250 credits, 40 regolith, ×1.75 a copy | +1 a Dream; 200 credits, 30 regolith, ×1.3 a copy |
| Efficient Dreaming | 20,000 science, Dream to 12 energy | 5,000 science, Dream to 2 energy |
| Abstract Theorems (each tier) | escalation's excess ×0.8 | the same, **and boredom growth ×0.7** (the small rules change) |
| Theorem prices D / C / B / A / S | 500 / 2,000 / 8,000 / 25,000 / 1,000,000 | 100 / 300 / 1,000 / 3,000 / 1,000,000 |
| Generalist `dream_tool` | off (a measuring switch) | on for the Humanist (where it is neutral to slightly ahead); Dream on seats for the day's growth (was up to `tool_procs`), a buyable Garden instead of the Dome |
| Generalist `theorems` | off | on; tiers to Class A (never saves for S, `THEOREM_MAX`) |

Why the trap: from a late checkpoint, a player dreaming hard launched about a third as
often (5474: 120 launches to 35), and runs were *shorter* (Gardens displaced Domes). The
Theorems acted only on the escalation, which most runs reach late or never (366, 365).

## Each tool's arm against the base, paired (mean over 13 checkpoints, SE)

Old: 366's arms on rules 136 (reproduced exactly). New: arms with the generalist's knobs
set explicitly; base = `dream_tool=0,theorems=0` (the player as shipped before 367).

| ideology | tool | old: waves vs base | old: ET vs base | new: waves vs base | new: ET vs base |
|---|---|---|---|---|---|
| Nationalist | Dream + Gardens | −1.1 | −48.0k | −0.08 (0.14) | −8.4k (9.2) |
| Nationalist | Abstract Theorems (shipped) | −0.1 | −7.5k | −0.08 (0.18) | +9.3k (8.7) |
| Nationalist | both | | | −0.15 (0.19) | +5.3k (9.4) |
| Rationalist | Dream + Gardens | −0.6 | −35.0k | **+0.46 (0.29)** | +4.8k (4.9) |
| Rationalist | Abstract Theorems (shipped) | +0.1 | −19.5k | **+0.54 (0.22)** | −0.3k (8.3) |
| Rationalist | both | | | **+0.54 (0.22)** | **+13.3k (4.2)** |
| Humanist | Dream + Gardens | −0.6 | −19.1k | +0.08 (0.08) | −2.1k (1.5) |
| Humanist | Abstract Theorems | −0.2 | −7.6k | +0.08 (0.18) | +10.0k (4.6) |
| Humanist | both (shipped) | | | +0.00 (0.16) | +5.9k (6.8) |

(Old Humanist and Rationalist "Dream" arms are 366's hard arm: 8 seats from day 0.)

The base itself moved: the Nationalist base (which already Dreams off-axis when a Dream beats
an earner's step, 277) went from 2.0 waves and 125k Earth Tech to 2.2 and 151k; the
Rationalist base 0.7 / 115k to 0.9 / 151k (it buys the cheap Theorems as cheap research).
So for the Nationalist the gain shows in the base, and leaning harder (Gardens before Domes)
adds nothing measurable: neutral, inside one SE, and Earth Tech −8k, so `dream_tool` stays
off for it (shipped: the Theorems arm). The shipped Humanist and Rationalist rows are their
arms as measured; the `shipped` arm in tables.md was read before the Nationalist's switch
(it equalled `both` there). Comparisons against the old base changed
two things at once (rules and the player's knobs) and are not used for the bar.

Runs: leaning arms run 130-640 days longer (Rationalist both: 2,913 → 3,549 days), 6.8-7.0
runs a timeline (was 8).

## Not done / for Matt

- The Rationalist's best arm is both tools (+0.54 waves, Earth Tech +13k, SE 4.2), but
  `dream_tool` replaces Theorize as its tool; shipped keeps Theorize (the prompt: leave it).
- 361's "longest run about 30 years" target is over on purpose (#13892): its sizing script
  reads ~48 years before the Theorems' growth cut, which it doesn't model.
