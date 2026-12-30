# Dream (module `dream`, variant `flat`)

What the Dream command does to boredom. Dream is a command, so it runs when a program's
pointer reaches it, once per processor running there, in the programs step of [the day](day.md) (programs.md).
It is a module of its own so another Dream (such as Dream Echo, not built) can be added as a
variant.

Dream is Humanist's boredom tool, the strongest flat relief of the three (361): Recreation
Domes (Nationalist) add cap and a small daily cut ([boredom.md](boredom.md)), and Theorize
(Rationalist) makes science, more with rank, with a small flat cut. The Abstract Theorems, which slow boredom's
growth and tame the yearly escalation (boredom.md), are open to every ideology alike: no rank
touches them. Dream's price is its energy, a little Helium-3 and a processor's day (cut in
367 so that leaning on it pays: 366 found it a trap at a late economy).

## Rules

- Each Dream execution lowers boredom by `(relief + gardens) × t × dream_relief_mult`, not
  below zero, `gardens` = `dream_relief` (half of `relief`) × the Meditation Gardens owned × their
  effectiveness (587: how much of their energy they have been paid lately;
  [buildings.md](buildings.md), *The Gardens' effectiveness*). `t` is the Humanist boredom-tool factor ([ideology.md](ideology.md), *What a rank does*). A negative Humanist rank makes
  the relief smaller than `relief`. Dreaming moves no Humanist score (only Fund does, 242).
- Relief is flat: it doesn't fade with use, phase or run length. Since 371 one processor
  dreaming without gardens holds only the earlier phases' growth; the last phase's takes
  gardens or more Dreams, and the escalation outgrows any fixed number.
- Dream is an effect command: it runs only when its full cost is on hand, otherwise it fails
  and does nothing (commands.md, *Running a command*). It is never skipped for caps (it
  produces nothing). It adds no boredom of its own.
- Its cost and unlock are content: energy and Helium-3 per execution (low, 367, so a player dreaming hard still launches;
  Helium-3 × `dream_he3_mult`, the Dream relief +50% research's ×2, 271; energy × the talents'
  `dream_energy_mult`), unlocked by the Daydreaming research (id `dream_protocols`).
- Efficient Dreaming (research, shown once Daydreaming is bought) lowers Dream's energy cost
  (`command_cost_override`). Priced in science to pay back with a processor or two
  dreaming over a run (the relation is in [scaffold.md](../scaffold.md), *Boredom*).
- While Humanist's rank is at least 10, its milestone passive halves Dream's Helium-3
  (`dream_he3_mult` ×0.5, ideology.md, *Milestones*; 283 replaced the rank-5 Dream without
  Helium-3).

## Actions

None of its own: Dream is queued in a program (`set_program`, programs-actions.md).

## Params

<!-- params:dream -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `relief` | 1 | 0 to 1000000 | Boredom removed per Dream, before the Humanist rank's factor. |
| `garden_step` | 0.1 | 0 to 1 | Share of the way the Gardens' effectiveness moves each day toward the share of their energy paid. |
| `garden_snap` | 0.02 | 0 to 1 | An effectiveness this close to 100% becomes 100%, on a day that paid as large a share. |
<!-- /params -->

## Content

`content/commands.json`: the `dream` command (its costs, `requires`, effect `dream`, and
`ideology`); `content/buildings.json`: the Meditation Garden's `dream_relief`;
`content/research.json`: Efficient Dreaming.

## Port notes

- Conflict: Dream. Handoffs: flat, -2 boredom x 1.05^humanist rank. Data: effect
  `dream_echo`, and phase events say Dream effectiveness falls to 20/15/10%. Ruling: flat
  Dream (module `dream`, variant `flat`); the phase events are gone (309). The rank factor is linear (Matt, 515:
  [ideology.md](ideology.md)).
