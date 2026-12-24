# Numbers

How quantities are held and rounded, and the factors that read differently by act (split from
[README.md](README.md), *Numbers*, in 316).

## Rounding

Every quantity is `Fx` (10^-6, floor rounding: [architecture](../architecture.md#numbers-fx));
counts (buildings, days, ticks, ranks, pads) are integers. Five rules ask for a deliberate
rounding beside that floor: `Fx::round_to`/`round_sig`, nearest, halves away from zero (a
building's price to whole units, tagged or not, 136; an ideology-tagged research's price, 361;
the days ATLAS's action lasts, 477; rank thresholds to `rank_figures`, 131;
the arrival's wave gap to whole days, arrival). A count that must cover a value rounds up
(`Fx::ceil_int`).

**Whole powers are exact.** `Fx::pow_int` builds `x^n` by repeated multiplication at 10^-18
in `i128` and floors once to 10^-6, so 1.15^2 is 1.3225, not the float floor 1.322499. It
serves every whole power in play (cost curves, land, ideology ranks and modifier, boredom's
escalation, speculator bursts, talent points, intel rank strength, a repeatable project's cost
growth). A negative power is `1 / x^|n|`, floored once. Only float factors use floats,
through `libm` (`crate::math`): the retirement
gap's daily ideology decay and speculator Attention decay, Epiphany's fade and the
speculators' marks (n^`speculator_mark_power`; attention), Earth Tech's row thresholds; the
arrival's win odds; the battle's points round a circle.

## Act 2 factors

(310) Two levers read 1 in Act 1, each gated on `career::act1` where it is used (no shared
helper): launch pay's `act2_pay_mult` (`shipments::pay`) and command credits' fade
(`programs::interpreter::sales_factor`).
