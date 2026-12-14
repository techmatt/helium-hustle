# The pacing scaffold: a stretch (not built)

Part of [the pacing scaffold](scaffold.md) (split out in 361 for room): a lever no rule plays
yet, kept for when a boredom power stretches the schedule. Notation: scaffold.md, *Boredom:
what sets run length* (`B.`, `Bor`, `f`, `L0`, `μ`).

**A stretch `s`** (**not built**) scales the schedule's days: `B.phase_days × s` and the
escalation year × `s`. Two things carry the name:

- *Full stretch*: the schedule stretched and every rate ÷ `s`, so each phase holds the boredom
  it held. `Bor_s(d) = Bor(d / s)`, and `L = s × L0` exactly: multiplicative, at any length.
- *Schedule only* (rates untouched): `Bor_s(d) = s × Bor(d / s)`, `L = s × f(cap / s)`. More
  than `L0`, less than `s × L0`.

**Why a multiplier is weaker than the same-sized stretch.** `μ = 1/s` gives `f(s × cap)`; the
full stretch gives `s × f(cap)`. `f` is concave with `f(0) = 0`, so `f(s × cap) ≤ s × f(cap)`,
equal only if the rate never rose. A multiplier lowers the slope of a curve that still steepens
on the same days; a stretch moves the days. The full stretch is the multiplier `1/s` *and* the
schedule stretch together; the schedule-only stretch and the multiplier are not ordered (which
is larger depends on where the cap falls on the curve).
