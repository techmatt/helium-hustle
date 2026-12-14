# 357: First Fall slide s2_2 shipped (`first_fall_swarm_r1:wedge`), and ten parked edits

## The pick

Matt picked `wedge` (one wedge of about thirty drones sweeping toward the base) from picker
`first_fall_swarm_r1` (356), saved 2026-12-13 11:28pm. `process.py` cut the 16:9 center crop
of `art/first_fall_swarm_r1/raw/s2_2-wedge.png` (1536x1024) to 1920x1080 WebP quality 82
over `web/src/assets/scenes/s2_2.webp` (263 KB), 314's recipe; `picks.json` records it.
`content/scenes.json` already named image `s2_2`, so the pick itself moved no content.

Checked in a `vite preview` build: Options' Play scene, First Fall, the second slide shows the
wedge (`assets/s2_2-<hash>.webp`), no page errors.

## Parked edits, as built

- **P1:** the run summary's "Run N starts with" opens on "Time away: N years (back in YYYY)",
  the years the calendar moved from the ended run's last day to the new run's start (the
  view's `retire_years` when no backdrop is kept); none without a calendar. The "What
  persists" line is gone; Retirement gets a "What carries over" list (`retirement.carries_over`,
  items split at "; "), and its intro no longer repeats the list.
- **P2:** a project card before its first completion shows one "When completed:" heading over
  its effects as bullets; the completion popup shows "Now:" over bullets, no Cost line.
- **P5:** content gains `reward_permanent` on a quest (display only), carried by the quest,
  side-quest and story views; the UI labels it "Reward (permanent):". Six rewards lost "for
  good" (side quests 1.a, 2.a, 2.b, 2.c, and 2.2 Artificial Cognition and 2.3 Feed the Yards);
  so did the Forever group's note, Program Variables' text, and four UI lines. A side quest's
  completion popup shows "Goal: … ✓" under its title. **Rules:** 1.a Big Launch's reward is
  `pad_capacity_mult` ×1.2 ("Launch pads hold 20% more cargo."), replacing
  `shipment_credit_mult` ×1.1: `RULES_REVISION` 131 → 132. The golden game never reaches 1.a
  (fingerprint unchanged, content hash moved); the hands-off player's games moved (ladder pins
  and `HANDSOFF_PIN`), its loadout still ships and builds. No balance read (the prompt's).
- **P7:** (a) `playerPaused()` (speed 0, nothing holding the clock, no freeze) stops the
  arrival battle's replay and the Space field's flocks, darts, rings and scout sprites; drawing
  goes on. (b) `World.bounds`: units' places eased inside the Earth view's box (`softIn`, free
  in the inner 80%), craft near an edge steer back in, and the arrival battle's camera never
  frames past the box (900 by at least 560 field units, matched to the canvas's shape); the
  Space field uses its own frame as the box. (c) A scouts trigger may carry `once`; More
  Scouts is waves 2-2, once a career; the activity line reads "Flight N has arrived: K scouts".
- **P9:** present-tense intro; Credits earned, Earth Tech made and Fleet at the arrival, an
  ideology's and Insight's rows only when this timeline's figure is not zero, the second column
  only with a timeline before; "Next timeline starts with" lists only changed bonuses, each
  "(was …)"; one closing line on waves won and the bonus. "What passes back" moved under the
  Timeline view's What passes down, whose Insight line now names its carry share.
- **P3, P4, P6, P8, P10:** prose as given, by `scripts/prose.py import` (P3's payoff added by
  hand: the field didn't exist), then re-exported.
