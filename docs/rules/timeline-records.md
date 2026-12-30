# Timeline records (module `timeline`)

The timeline records (216): automatic, permanent pass-downs from the timelines ended,
named apart from a run's bests. The rest of the `timeline` module, its params among them, is
[timeline.md](timeline.md); the code is `timeline::records_of` and the effect functions
beside it (`timeline.rs`).

## Rules

**What each record measures.** Each comes from an ended timeline's `TimelineEnd`; before the
first end each is 0 and does nothing. **What a timeline starts with never counts toward its own
total** (Matt, 534): carried Insight, the Selene stipend, starting stocks, a project's starting resources and
wave 1's credits are given, not gained, so no record holds them. Each formula is a placeholder, closed-form, its numbers
params:

- *Credits* (550): `C`, one timeline's credits **before this record's own multiplier**
  (`Timeline.credits_base`, `TimelineEnd.credits_base`), so playing the same timeline again never
  raises it. Its term is `(1 + C / record_credit_scale) ^ record_credit_power − 1`, with no
  ceiling, and every credit the rules pay is multiplied by 1 + the term, boosted (below), in
  `income::produce` (buildings, commands, launches; less ATLAS's Land tax, which `C` is after too; the cheat building's credits skip it, and count
  as they are). At 1,000,000 and 0.35: ×1.26 at 950,000 credits, ×2.31 at 10,000,000. Every other count of credits
  earned (quests, achievements, speculator waves, run bests) is of what was paid. A launch's pay as its activity line and the Launch Pads panel show it is after
  the multiplier.
- *Investment, per axis:* positive investment in the axis in one timeline (each Fund's push
  to it, counted in `Timeline.invested`; what funding another axis takes from it is ignored),
  read as a rank on the ideology's own thresholds ([ideology.md](ideology.md)), with no limit
  (295): its factor below levels off by itself. The Fund cross-penalty that axis takes when
  another axis is funded is multiplied by `1 / (1 + record_cross_per_rank × rank)`, the rank
  term boosted (Matt, message 6840: fund an axis in one timeline and its losses hurt less in
  the next).
- *Earth Tech* (246): Earth Tech made in one timeline (`TimelineEnd.earth_tech_made`,
  Active), `E`, gives Earth Tech control a base of `record_focus_max × E / (E +
  record_focus_half)`, boosted, in every later timeline ([earth_tech.md](earth_tech.md),
  *Focus*). Boosted, it may pass `record_focus_max`; Focus's whole share stays at most 1.
- *Insight* (223; 534): the Insight made in one timeline (`TimelineEnd.insight`, from
  `Timeline.insight_made`: less what ATLAS takes, none it started with); each new timeline's first run starts with `cortex.timeline_carry` × `insight_carry_mult` × it
  (`cortex::carry_share`; the modifier is the Hands-free timelines row's reward,
  [achievements.md](achievements.md)), boosted ([cortex.md](cortex.md)). The Timeline page's
  Insight record names the row in its hover; the timeline summary shows the two starts.

**The wave bonus** (324, Matt, Dec 10). A timeline's wave bonus is `1 + record_wave_bonus ×
W`, `W` the arrival waves it won (`timeline::waves_won`: its fights `won`; timeline 1's lost
wave 1 gives 0), additive, not compounding, from waves of any act. It multiplies each record's
**effect**, never its stored value: the credit term (the leading 1 untouched), the rank term
in the cross-penalty divisor, the Earth Tech base and the Insight carried. So a timeline that
beats waves without advancing the story still pays: a "wave run" competes with a "metrics
run".

**Which timeline holds each record.** Each record is the ended timeline with the best
**boosted** effect, chosen per record, so different records may come from different
timelines. On an equal effect the larger raw measure holds it, then the earlier timeline. A
record with no effect (rank 0, say) still shows its best raw measure.

**What the player sees.** Each record's hover, on the Timeline view and the Retirement panel, says
how its bonus grows or levels off (489; `view::saga::RecordHints`, from the params); the credits record's also says its count leaves out its own bonus. The Timeline view carries the records and what each does, each
with its source timeline and bonus, e.g. "×1.2 (2 waves)", under a line on how waves boost
them, and what passes back at a timeline's end. The timeline summary (357: terse) sets the
last end against the one before it (its rows include the fleet's strength estimate as it
met the arrival, 258), lists only the next timeline's bonuses that changed, each "(was …)",
and closes on how many waves it won and their bonus, pointing to the Timeline view. The Earth Tech view's Focus breakdown names the Earth Tech record's
source the same way. The Sandbox cheat keeps its days out of the credits, investment
and Insight records ([cheats.md](cheats.md)).

## Params

`record_credit_scale`, `record_credit_power`, `record_cross_per_rank`, `record_focus_max`,
`record_focus_half` and `record_wave_bonus`: the `timeline` module's *Params* table,
[timeline.md](timeline.md#params).
