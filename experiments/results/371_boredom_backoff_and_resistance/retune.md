# 371: the strong player under rules 139 (re-tune check; nothing folded)

The prompt allowed re-tuning the sim players to the new numbers. Five knob arms against the
shipped strong player (Nationalist), on 370's tuning seeds 5711-5758 (already spent; not the
fresh read's), `timelines --timelines 8 --json --player strong --ideology nationalist
[--knobs …]`, timelines 2-8, paired by seed. Table by 370's `tab.py`.

| arm | n | timelines won | felling | first fall | waves/tl | ET/tl (k) | runs/tl | run days | longest | Domes | won vs base | waves vs base | ET vs base | run days vs base |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base (shipped) | 48 | 23 of 336 | 20 | t4.5 | 1.72 | 117 | 7.3 | 2752 | 3470 | 23.4 | - | - | - | - |
| `tool_procs=2` | 48 | 23 of 336 | 20 | t4.5 | 1.72 | 117 | 7.3 | 2752 | 3470 | 23.4 | +0.00 (0.00) | +0.00 (0.00) | +0 (0) | +0 (0) |
| `dream_extra=1` | 48 | 22 of 336 | 19 | t5 | 1.76 | 117 | 7.4 | 2749 | 3770 | 23.5 | -0.02 (0.06) | +0.03 (0.02) | -0 (1) | -3 (6) |
| `cap_at=100` (no Domes) | 48 | 1 of 336 | 1 | t6 | 1.77 | 107 | 8.0 | 2355 | 2693 | 0.0 | -0.46 (0.09) | +0.05 (0.05) | -10 (1) | -399 (8) |
| `cap_at=5` (Domes early) | 48 | 21 of 336 | 19 | t5 | 1.80 | 112 | 7.0 | 2916 | 4590 | 26.3 | -0.04 (0.12) | +0.08 (0.05) | -5 (2) | +162 (12) |
| `tool_at=10` (tool early) | 48 | 16 of 336 | 16 | t6 | 1.83 | 114 | 7.6 | 2696 | 3693 | 19.6 | -0.15 (0.10) | +0.11 (0.05) | -2 (2) | -57 (10) |

- **No arm beats the shipped player**, so nothing is folded. `tool_procs` doesn't move the
  strong player at all (its Dream seat comes from the 277 relief-against-earner rule, not the
  tool seats).
- **The Recreation Dome now carries the run length.** 370 found it a weak trap (removing it
  gained ~5 timelines on rules 138); on rules 139, without Domes the player wins 1 timeline in
  336 against 23. Dream at relief 1 is a small extra (one more seat: no change).
- Buying Domes from 5% of the cap lengthens runs (+162 days) but costs Earth Tech; a wash.

Base reads 23 here against 13 on the fresh seeds (different seed sets, not paired; 370's
rules-138 player read 57 and 56 on its two): the fresh read is the one reported.
