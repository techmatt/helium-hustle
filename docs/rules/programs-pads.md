# Programs: pad lines

Split from [programs-verbs.md](programs-verbs.md) (the other verbs): the lines that load, launch and
assign launch pads. What a Load and a launch do: [shipments.md](shipments.md).

## Load and launch

`load pads [good] [above N | N%]` and `launch pads [good]` (393) are the commands Load Pads and Launch
Pads as program lines (`{"op": "command", "command": "load_pads", "target": "he3",
"count": 2}`), one form each: with a good, among that good's pads alone (`target` a traded good,
else refused); with none, among every pad. Each `load pads` run places one Load in all
([shipments.md](shipments.md), *Loading*). A repeat count goes first as on any command (`2x load
pads`, `BATCH x load pads`). Each run is the command's row, its costs and boredom
([commands.md](commands.md)); with no pad that would take cargo, or none that would launch,
the line is **done**: its day, no costs, no boredom (for the tab's light a skip, "no pad
ready"). Short of energy for the Load, or with a full pad short of a launch's propellant or energy, it
is done the same way, the skip naming what was short ("needed 20 Energy, had 12"; Matt, 561; 581). So a pad line never
fails but for a variable's value it can't take, nor holds an `until done:`. The plain line is open as its command is, before program logic; a line naming a
good, or with `above`, needs program logic.

**`load pads [good] above <N | N%>`** (Matt, Dec 29; 561; JSON `"above": {"n": 100}` or `{"percent": 25}`)
keeps a reserve: a run never takes a good below N, or below N% of the good's own storage as it is when the
line runs, even partway through a Load ([shipments.md](shipments.md), *Loading*). N is a whole number, 0 allowed
and past 100% too (a stock can pass its cap). What a good can't give goes on to the next in the loading
priority, but never from a named good to another. With a pad waiting and no good over its reserve the line is
done as `build ... up to N` at N is: its day, no costs or boredom, in full for the tab's light. With no pad
ready it is "no pad ready", as without `above`. `launch pads` takes no `above`.

**No pad ready, for unpaid upkeep** (Matt, Dec 31; 651). When a `load pads` or `launch pads` line finds no pad
ready, and one it asks for idles only because its Launch Pad's upkeep went unpaid (`shipments::held_by_upkeep`),
the line says "a Launch Pad's upkeep was unpaid" instead. For `load pads` that pad would take cargo now; for
`launch pads` it is full, in use and not returning. The light, its color and `until done:` are those of "no pad
ready". A pad switched off or paused doesn't count, and after a reload it reads "no pad ready"
([programs-results.md](programs-results.md)).

## Set pads

`act` lines, as the other verbs are ([programs-verbs.md](programs-verbs.md), *Verbs*).

| Verb | What it does |
|---|---|
| `set pads <good> N` (569; 0 allowed) | Exactly N pads carry it. Too few: others switch to it, No cargo first, then empty, then returning, then loaded, least cargo first, ties in pad order. Too many: the extras go to No cargo, in the same order. Each switches as by hand ([shipments.md](shipments.md)): cargo back to its good's stockpile, return timer and pause kept. Never fails: with too few pads, or a good the active quest doesn't allow, it does what it can. Done when it would switch no pad; skipped by an `if`, it never holds an `until done:` (592). Two lines asking for too many pads take them from each other. |
| `set pads all N` (no `target`; 0 allowed) | Splits the pads over every good a pad may take now, in stock or not: in rounds, one pad a good in the loading priority's order, until each has N or the pads run out; the rest go to No cargo (`shipments::pad_split`). Only the pads that must change switch, the least loaded of each good with too many, so a rerun changes nothing. |
