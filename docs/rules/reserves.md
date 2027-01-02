# Reserves

(Matt, Jan 1; 663.) One **reserve** for each resource: what the player keeps back from everything that
drains a stock on its own. In code: `modules/reserves.rs`, whose `kept` is the one place that says what is
held back now.

## The rule

- **Every resource but land, processors and boredom** (Matt), Insight and Earth Tech points (Matt, #23550:
  nothing that respects a reserve takes them).
- **An amount N**, a whole number (past the storage too), **or a percent** of that resource's own storage as it is
  when read, 0 to 100. Credits and Science have no storage limit, so a percent on them is refused, the reason
  giving the amount form. 0 and 0% are both none.
- **One switch for all.** Off, no reserve applies and the numbers stay. Setting a number never moves the switch.
- A new game starts with the switch on and every reserve at 0.
- **Set by hand or by a program's line; the last to set wins.** A hand-set one or the switch ends a hands-free
  run ([achievements.md](achievements.md), *Ends it*), a line doesn't.
- **Kept** in the career until changed: through retirements, falls and wins. A resource needn't be unlocked
  this run.

| Respects it | Ignores it |
|---|---|
| The project drain, ships included, by set rates ([projects.md](projects.md), *Drain*): the stock it shares is what is on hand over the reserve | Building, land, research, commands' costs, upkeep |
| Load Pads, by any line ([shipments.md](shipments.md), *Loading*), in whole units | A launch's energy and propellant (propellant loaded as cargo respects it) |
| CIPHER's Autopay (666, [cipher.md](cipher.md)); a ransom paid by hand or by a line ignores it | |
| The Mass Driver's loading | Science sent to Earth; excess production, which still funds projects with what is over a cap |

So a build or a research item can take a stock below its reserve; then nothing in the first column
touches it until it is over again.

## Program lines

`act` lines of the verb `reserve`: `reserve <resource> <N | N%>`, `reserve on`, `reserve off`
(`{"op": "act", "verb": "reserve", "target": "titanium", "amount": {"percent": 20}}`; `on` and `off` stand in
`target`, with no amount). They need program logic. A variable works for the number (`reserve credits RESERVE`,
`reserve titanium LOW%`) and for the resource (`reserve GOOD 20%`); the line sets what the variable comes to
then, and doesn't follow it after.

Modeled on `send science N%`: a setting, so each costs its day, and it never holds an `until done:`, even skipped by
an `if`.

| The line | Outcome | Tab's light |
|---|---|---|
| sets a new number, or moves the switch | ran | green, in full |
| finds it already so | done | green, in full |
| sets a number with reserves off | ran: the number is kept, its hover says reserves are off | green, in full |
| names a resource locked this run | ran | green, in full |
| is locked (no program logic yet; Metaprogramming, for a variable) | passed over, free | yellow; red if nothing else ran |
| has a percent variable over 100 | sets 100%; below 0, sets 0 | green, in full |
| has a variable it can't take (a percent on a resource with no storage limit, a resource with no reserve) | failed, saying why | yellow, or red if nothing else ran |
| has a repeat count, `50x reserve credits 1k` | doesn't read: only commands take one. The line is red, and passed over free | red, as with any line that doesn't read |
| is run by several processors | the first sets it, the next finds it so, which ends the line's day | green, in full |

`load pads ... above N` (561) is gone: a line that still has it is red, its reason giving the `reserve` line to write.

## Actions

- **`set_reserve`** `{"resource", "reserve"}`, a whole number or `{"percent": N}`: refused for a resource with no reserve, a
  percent over 100, or a percent of a resource with no storage limit (`reserves::check`). The switch stays as it is.
- **`set_reserves_on`** `{"on"}`: never refused.

## What the player sees

- **The Reserve panel**, atop the Projects page ([../ui/reserves.md](../ui/reserves.md)).
- **A project** a reserve holds back says so ("Stalled: at your reserve of Credits"; a rate cut short says it in its
  hover), never that the player is short: the view's `held`, beside `short_percents`. The part of a rate a reserve holds
  back isn't unmet demand, so it isn't in the resource's rate a day.
- **A pad** and the **Mass Driver** say "At your reserve" when it alone keeps cargo from them (not with none of the good on
  hand), and a **Load Pads line** with nothing over the reserves says "nothing over your reserve to load".
- **The resource's hover** says what is kept, while the switch is on.

The sliders' stops are params of `projects` (`reserve_stops`, `reserve_step`).
