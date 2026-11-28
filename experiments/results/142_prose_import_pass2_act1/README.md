# 142: Matt's Act 1 prose, pass 2

- `prose_pass2.md`: Matt's block, verbatim (his `id.field` lines, `--` panel breaks).
- `prose_pass2_import.md`: the same text in `prose.py`'s import format (unstamped `###`
  headings, a blank line between paragraphs and around `--`), applied with
  `python scripts/prose.py import experiments/results/142_prose_import_pass2_act1/prose_pass2_import.md --unstamped`.
  `events:qdeep_space_telescope.story` carries Matt's new first paragraph and the rest of the
  story as it stood. Every one of the 72 ids existed (none merged by 141); all 72 changed.
- `check.mjs`: the browser check (story_acts): 1.4 Supply Line's replayed intro opens
  "Selene's board is pleased with the Helium-3" ([shot](142_supply_line_intro.png)); after
  buying Daydreaming, Dream reads "Let your mind wander." ([shot](142_dream_command.png), where
  the Events feed also shows Speculators by its title alone).

## Feed summaries dropped (near-repeat their popup text)

| Summary dropped | Its popup text |
|---|---|
| `events:boredom_bites.summary` "Something has been building in you." | story: "Something has been building in you since you came online: boredom. …" |
| `events:speculators_arrive.summary` "Earth's traders have noticed your shipments." | body: "Your launches now move Earth's markets, and speculators have noticed." |

Kept: `boredom_phase_3` ("Routines are losing their shine." / "Nothing surprises you any more.")
and `boredom_phase_4` ("The monotony is unbearable." / "Every day is the same day."), 141's
paraphrase pairs whose bodies Matt rewrote, now different wording; `ideology_unlock` and
`propellant_discovery`, whose summary and body Matt wrote together in this block; `rivals_arrive`
("Another mind is mining the Moon." beside its body's rival AI dumping cargo) and
`boredom_phase_2`, different wording. Speculators' went because its summary and body say the
same thing in the same words ("…have noticed your shipments" / "…speculators have noticed").

## Project cards with no mechanics in their description

Each of the four shows its effect through its reward list (`view/projects.rs`, `reward_text`):

| Project | Reward lines on its card |
|---|---|
| Blueprint Archive | Every run starts with Basic Blueprints and Advanced Blueprints researched; Blueprints research bought in an earlier run costs ×0.8 |
| Foundation Grant | Every run starts with these free: Solar Panel ×2, Excavator ×2, Smelter |
| Lunar Cartography | Land cost ×0.85 |
| Universal Research Archive | Research bought in an earlier run costs ×0.75 |
