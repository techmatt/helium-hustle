# 341: bug hunt (recent changes since 329)

Scope: 330-340 since 329's hunt (ef82098), the planner's focus: the flock battle view and its
follow camera (338-339), damage that carries and the 10% repair between waves (339), the ×3
ship rescale (337), the player's ship price ×0.7 (339), the compact instruction list and
project cards (334), and the program rows' status slots (334, 340's right column). Findings:
[docs/qa-findings.md](../../../docs/qa-findings.md) rows 291-300, new rows in
[qa-deferred.md](../../../docs/qa-deferred.md) and [qa-wont-fix.md](../../../docs/qa-wont-fix.md).

## Rounds

| Round | Lens | Found (user-facing bugs / wording or polish) |
|---|---|---|
| 1 | Code read of 330-340 by area (five readers, each finding adversarially verified) | 4 / 4 |
| 2 | hunt.mjs A-D at 1280 light (the flock camera hook, row heights per status), content and store/reload reads | 4 / 3 |
| 3 | qa `HH_NEW` and the full sweep (seed 13, 1280 + 1920, `HH_NEW=1`), hunt.mjs at 1920 and a wave at real speed (E) | 0 shipped (one regression of round 2's own fix, never on main) / 1 ("Regrouping" in the lead-in), plus 2 checker false findings (thin) |
| 4 | The full sweep again on the fixed build (0 findings, 2 known); the Space field's scout fights at 200x and a reload (F) | 0 / 0 (thin) |

Stopped on yield after rounds 3 and 4.

## What the camera finding was

`hhDebug.flock()` (341, display only) reports, for the last drawn frame, the craft drawn and
how many sit outside the canvas. Sampled every 250 ms, timeline 1's wave (20 ships) had 75% of
its craft off the canvas for ~1.5 s while a sub-wave warped in at the edge: the zoom eased out
at 3× a second, slower than the frame's need. The camera now never sits closer than keeps
every craft, its sprite (in screen pixels, so a Resonator at the edge is whole) and a margin
inside the canvas around the eased center; the ease still drives the zoom in. 0% outside in
every sample since, at 1280 and 1920, through a resize and a reload.

## Program rows

340's ruling: a row never changes height for its status, the right column too. Sampled every
250 ms with build lines flipping "have 1" / "needs 9", a right-column Build row went 33 to 55
px: the slot took its text's width, and even with a shrinking slot the editors lost a
sub-pixel and wrapped. Logic rows now keep a 3.5em slot that grows only into what the editors
leave (flex-basis 0). The cost: a row whose editors just fit with an empty slot (Launch pads +
all at 1280) now wraps to two lines always, stable. Command rows keep 340's own slot (their
name ellipsizes, never wraps): the first fix applied to them too, and the full sweep caught
"· needs 15" clipped.

## Scripts

Run from `web/` against a `vite preview` of a static build:

- `HH_URL=… [HH_WIDTH=1280] [HH_THEME=light] [HH_ONLY=ABCD] node ../experiments/results/341_bug_hunt/hunt.mjs`
  A: timeline 1's wave as flocks (the camera's framing, frames, a resize and a reload
  mid-wave, Skip mashed); B: timeline 2's waves 1 and 2 won and the hull carried between them;
  C: Programs' rows through their statuses in both lists, hovers, the instruction filter;
  D: the project cards with the Ships group; E: a wave at real speed (22 s for 40 ships); F:
  the Space field's scout fights. ~2.5 min for ABCD.
- qa's `HH_NEW` phase gained *rows* and the battle's camera and fall-line checks (web/QA.md).
