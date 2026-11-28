# 141: one text per purpose

Matt's ruling: no duplicate prose fields. Each pair of fields that repeat or near-repeat each
other became one source the UI reads in both places.

## Collapses

| Removed | Kept, read in both places | Wording dropped |
|---|---|---|
| `events:boredom_bites.body` | its `story` (both panels; the popup already read it first) | none: the body was panel 1 minus its last clause ("…wear at you." → "…wear at you, and lately it has been getting worse.") |
| `events:boredom_phase_2..5.effect` (four identical "Boredom growth: {rate}.") | `messages:boredom_growth.text`, given by the view to any boredom-phase event without an effect of its own | none |
| `events:boredom_phase_5.summary` "Cognitive collapse is near." | its title "Cognitive Collapse Imminent" (the feed shows the title alone) | "Cognitive collapse is near." |

## Kept pairs (distinct purposes)

| Pair | Why kept |
|---|---|
| A one-off's `summary` vs its `body`/`story` (Burnout's summary opens its story; phases 3 and 4 paraphrase their bodies) | the feed headline vs the popup text (the ruling keeps a feed `summary`) |
| Achievements' `description` vs `reward_description` | the goal vs the reward |
| Quest `goal` vs `reward` | mechanics lines, two different facts |
| Templated lines across rows: Buy and Fund commands' descriptions, "Get the X from the Earth Lab." goals, research's "Bought once for the whole career." | each row's own text |
| `messages:forced_retirement` vs Burnout's story panel 2 | the foreshadowing vs what happened afterward |
| Quest titles equal to another thing's name: Deep Space Telescope and Dyson Sphere (projects), Earth Science (resource), The Vault (act 3) | labels for different things that happen to share a name |
| 17 empty building `description` slots in `prose.md` | empty slots for a prose import to fill, not text |

## `content/prose.md`

356 → 354 entries: six gone (Burnout's body, four phase effects, phase 5's summary) and one
message added (one text in place of four). Amendment #4248 adds three side-quest payoffs
(544 bytes). Without them the file shrinks 37,371 → 36,910 bytes (−461). With them it is
37,454 (+83). No entry repeats another's text, apart from the kept names and empty slots above.

## Checks

`check.mjs` (against `vite preview`, HH_URL): Burnout's popup in `pad_loading` is both story
panels, with the Effect on the last ([page 1](141_burnout_page1.png),
[page 2](141_burnout_page2.png)). 1.a's Story card in `story_acts` shows its story, then its
payoff, with its Reward under it ([shot](141_side_1a_card_payoff.png)). The live completion
modal for 1.a (payoff above Reward) is checked in `web/scripts/unit.mjs` through `tellPages`
and in `tests::story::one_text_per_purpose` on the view. A browser run can't reach 1.a's live
completion without a 1,000-credit launch.
