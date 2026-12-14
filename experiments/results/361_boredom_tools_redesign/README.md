# 361: boredom tools redesign

Matt's rulings (2026-12-14) with amendment #13560 (tiers D to S only) and answers #13556
(Theorize makes science) and #13567 (×0.8 a tier): three tools, each with its own main cost
and axis; Distract, Novelty Simulation and Stress Tolerance removed; the Abstract Theorems tame
the yearly escalation. Rules revision 135. The relations: [docs/scaffold.md](../../../docs/scaffold.md),
*Boredom: what sets run length* (*The Abstract Theorems*, *Efficient Dreaming*).

## What changed (placeholders where play will set them)

| Tool | Axis | Main cost | Now |
|---|---|---|---|
| Recreation Dome | Nationalist | credits, circuits, land | cap +100 × m (kept); a daily cut 0.2 × m a dome (new, reverses 191) |
| Dream | Humanist | energy, Helium-3 | 24 energy, 2 He-3 (were 8, 0.5); relief 1 (was 2) × m |
| Meditation Garden | (Dream's) | credits, regolith | +0.1 to every Dream (was 0.4); price ×1.75 a copy (was 1.5) |
| Efficient Dreaming | (Dream's) | science | Dream's energy 24 → 12; 20,000 science (was 300) |
| Theorize | Rationalist | energy, a processor step | 2 energy → 1 science, −0.1 boredom × m (was 1 science for −0.4) |
| Abstract Theorems | Rationalist | science ÷ m(R), whole units | 5 tiers, each × 0.8 on the escalation's excess over 1 |

Tier prices (science, before ÷ m(Rationalist)): D 500, C 2,000, B 8,000, A 25,000, S 1,000,000.
Escalation a year by tiers held: 1.25, 1.20, 1.16, 1.128, 1.1024, 1.0819.

## Sizing, by calculation

`python experiments/results/361_boredom_tools_redesign/sizing.py --md` reads the shipped
config and content and plays the boredom rule day by day (floats; the scaffold, not the
engine). Output: [sizing.md](sizing.md).

| Loadout | ρ a day | cap | μ | tiers | longest run |
|---|---|---|---|---|---|
| (a) Act 2 realistic best | 22.5 | 3,611 | 0.8 | D, C, B, A | **31.8 years** |
| (b) everything | 22.5 | 3,611 | 0.8 | D to S | **37.6 years** |

The loadout (one set of assumptions; move them in `LOADOUTS`): ranks Humanist 7, Nationalist
5, Rationalist 3; 3 processors dreaming with 8 gardens, the Dream +50% research and Lucid
Dreams (×1.2) (6.3 a Dream); 10 domes (cap, and 3.2 a day); 2 processors on Theorize with the
×1.3 talent (0.35 a day); the Serenity cap talent (+1000) and the Serenity + Logic theorem
(×0.8). Resilience reads the timeline's longest earlier run: the long run as the timeline's
first (none); after a 10-year run the lengths are 32.2 and 38.2.

Relations used (scaffold.md):

- `rate(d) = μ × r × e_n^Y(d)` past the last phase `D`, `e_n = 1 + (e − 1) q^n`, `q` = 0.8.
- With daily relief `ρ` the run holds at zero until `μ r e_n^Y > ρ`, then the cap's tail:
  `L ≈ D + 365 [ln(ρ/(μ r)) + ln(1 + cap ln e_n / (365 ρ))] / ln e_n` (the closed-form column
  in sizing.md; within ~3 years of the day-by-day play).
- Years past `D` scale as `1 / ln e_n`, so the gap between (a) and (b) is set by `q` alone
  (one tier apart), not by the tools. At this loadout: `q` 0.71 (the prompt's
  1.25 → 1.18 → 1.125 illustration) gives D-A 46 and D-S 61 years; 0.75 39 / 49; 0.8 32 / 38;
  0.82 30 / 34 (`out/` explorations, `sizing.py`'s `run_length`). Keeping 0.71 would need
  Dream about 3× weaker. Matt took 0.8 (#13567).
- Tier `n` is Act 2's when its price ÷ m(R) fits an Act 2 run's science: D to A a few
  thousand to 25,000; Class S at 1,000,000 is far past what one extra tier (~6 years) pays
  in Act 2.
- Efficient Dreaming pays when `P v < ΔE n L` (`P` 20,000 science, `ΔE` 12 energy, `v` science's
  worth in energy, ≥ 3 at a lab's upkeep, ~6 at Buy Science's price): `n*` ≈ 2-4 dreamers over
  a 4-7 year run, about 1 over a 30-year run.

Tools alone (no tiers, no talents, no Dream research): nothing 4.6 years; one dreamer at rank
0, no gardens, 6.8; 3 dreamers, 8 gardens, H7 13.0; 10 domes at N5 10.1; Theorize alone 5.6;
the tiers alone change nothing (a run without relief ends before `D`). Boredom is never
solved: `e_n > 1` at every tier.

## The strong player's runs, before and after

Paired seeds (a first look on 5395-5418, the final read on fresh 5419-5442), `timelines
--timelines 2 --json --player strong`: [runs.md](runs.md) (`runs.py before=… after=…`). The
strong player is Nationalist-only and its runs end at the cap in 4-7 years, before the
escalation starts: run lengths barely move (timeline 2 +0.25 years). Kept reads:
`out/keep/361_boredom_tools_redesign/`.

## Sim players

The generalist values a dome's daily cut at its boredom price (`daily_relief`); the planner's
days-left projection takes the owned and a chain's new buildings' daily cut off growth, never
below zero; the per-run `boredom_commands` stat nets the cut out of commands. No loadout search
was run: the strong player's runs are unchanged within noise, so it still plays sensibly.
