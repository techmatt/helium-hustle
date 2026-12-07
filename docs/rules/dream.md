# Dream (module `dream`, variant `flat`)

What the Dream command does to boredom. Dream is a command, so it runs when a processor
reaches it in a program, in the programs step of [the day](README.md#the-day) (programs.md).
It is a module of its own so another Dream (such as Dream Echo, not built) can be added as a
variant.

## Rules

- Each Dream execution lowers boredom by `(relief + gardens) × m × dream_relief_mult`, not
  below zero, `gardens` the working Meditation Gardens' `dream_relief` (0.4 each; 271,
  buildings.md), `m` the Humanist modifier (ideology.md): Dream is Humanist's boredom tool. A negative Humanist rank makes
  the relief smaller than `relief`. Dreaming moves no Humanist score (only Fund does, 242).
- Relief is flat: it doesn't fade with use, phase or run length.
- Dream is an effect command: it runs only when its full cost is on hand, otherwise it fails
  and does nothing (commands.md, *Running a command*). It is never skipped for caps (it
  produces nothing). It adds no boredom of its own.
- Its cost and unlock are content: 8 energy and 0.5 helium-3 (× `dream_he3_mult`, the
  Dream +50% research's ×2; 271) per execution, unlocked by the
  Daydreaming research (id `dream_protocols`).
- While Humanist's rank is at least 10, its milestone passive halves Dream's Helium-3
  (`dream_he3_mult` ×0.5, ideology.md, *Milestones*; 283 replaced the rank-5 Dream without
  Helium-3).

## Actions

None of its own: Dream is queued in a program (`set_program`, programs.md).

## Params

<!-- params:dream -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `relief` | 2 | 0 to 1000000 | Boredom removed per Dream, before the Humanist modifier. |
<!-- /params -->

## Content

`content/commands.json`: the `dream` command (its costs, `requires`, effect `dream`, and
`ideology`).

## Port notes

- Conflict: Dream. Handoffs: flat, -2 boredom x 1.05^humanist rank. Data: effect
  `dream_echo`, and phase events say Dream effectiveness falls to 20/15/10%. Ruling: flat
  Dream (module `dream`, variant `flat`); the phase-event text is left as the Godot
  placeholder and changes nothing. The rank factor is now the Humanist modifier, 1.1^rank
  (Matt, 129).
