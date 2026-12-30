# Numbers

How quantities are held and rounded (split from [README.md](README.md), *Numbers*, in 316).

## Rounding

Every quantity is `Fx` (10^-6, floor rounding: [architecture](../architecture.md#numbers-fx));
counts (buildings, days, ticks, ranks, pads) are integers. Seven rules ask for a deliberate
rounding beside that floor: `Fx::round_to`/`round_sig`, nearest, halves away from zero (a
building's price to whole units, 136; the days ATLAS's action lasts, 477; a speculator wave's size and the days between waves, 483; rank thresholds to `rank_figures`, 131;
the arrival's wave gap to whole days and the units intel adds to its waves, arrival). A count that must cover a value rounds up
(`Fx::ceil_int`).

**Whole powers are exact.** `Fx::pow_int` builds `x^n` by repeated multiplication at 10^-18
in `i128` and floors once to 10^-6, so 1.15^2 is 1.3225, not the float floor 1.322499. It
serves every whole power in play (cost curves, land, ideology ranks, boredom's
escalation, talent points, intel rank strength, a repeatable project's cost
growth). A negative power is `1 / x^|n|`, floored once. Only float factors use floats,
through `libm` (`crate::math`): the retirement
gap's daily ideology decay, Epiphany's fade, Earth Tech's row thresholds, the credit record's multiplier (550); the
arrival's combined strength and strength left; the battle's points round a circle and how many
ships fit on one.
