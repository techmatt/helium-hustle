# The generalist's growth in Act 2

How the generalist ([generalist.md](generalist.md)) grows an Act 2 run (`grow`, 60 by default;
0 plays Act 2 as Act 1). Before 484 its Act 2 runs kept one Helium-3 pad and earned 20-30
thousand credits; with these rules and [498's research](generalist-research.md) a skilled run earns about a million. The code:
`agents/generalist/growth.rs` (what to buy), `energy.rs` (what runs), `markets.rs` (prices and rates) and `steer.rs` (the pads). Numbers are strategy, not rules; the knobs:
[rulings/sim-knobs.md](rulings/sim-knobs.md) and [rulings/sim-knobs-act2.md](rulings/sim-knobs-act2.md).

**What a launch sells for** (`Markets`): read off the rules at each look, each pad good's
credits a unit at full demand with the speculators' cut now, and what moves its demand: the
drift to rest, a launch's dip, a Promote's push. `sale` is the credits a day that many units a
day of a good settle at, so a second maker of the same good is worth less than the first and a
second good is worth a pad.

**What to buy** (`growth`): every purchase is priced with what it needs beside it (its missing
inputs' makers, energy from the cheapest power maker or from what earns least now, land, the
share of a pad it fills) and compared on the days its sales take to pay that back.
What a building makes and eats is read as its card shows it, this run's research, talents and ranks
counted (519; the rows' plain numbers before, and still where the cheapest maker of an input is picked). A maker of what the programs keep buying (propellant, a
ship's titanium) is also worth what it saves (`save`). The processor steps a good's Loads take are not
priced (one Load fills one pad since 513): skilled gives them seats of their own instead (`quay`,
[generalist-programs.md](generalist-programs.md)).

- A purchase within `grow` days comes before everything but the quest's building when it can
  be paid for, a bottleneck's maker when it can be paid for, and the first lab (most research
  is hidden before one).
- A slower one, within `payback` days (400 with credits piled up) or a quarter of the run's days left if
  that is more (`returns`, 498), comes after the rank's and
  the tool's processors, the boredom cap and the engines. It also grows beside a project, which
  takes at most its funding cap a day.
- A run opens on its export line alone: before the first launch every program step earns, and
  no project is paid (unless credits are piled up).
- The quest's building (its credits) and a bottleneck's maker (all it costs) wait until they can be
  paid for, or nothing pays back soon. Saved for from a run's first days, either held up the first launch.
- Late in a run, boredom at 85% of its cap (`LATE_AT`), it buys nothing more for itself.
- A Recreation Dome or a Meditation Garden is bought only while the days it adds to the run,
  at the run's credits a day, are worth its price. The Humanist's Gardens without this took
  two credits in five.
- While it grows, past the first three processors (`rank_procs`), none is bought that the run
  has no energy for: one run stood at 0 energy for two thousand days with a Data Center to every
  Solar Panel. A grown run buys on, as a rank's Fund research is paid for in processors.
- With `pads=N` (the simple player) it stops at N Launch Pads and buys no maker of more than
  they carry, and no Mass Driver.

**What the pads carry** (`steer`, on; off for casual and the simple player, who sell the loading
order's first good alone): each empty pad takes the good that pays most for the days it waits
on it, its return and the filling, each pad already on a good counted as one more dip in its
demand. A good a program buys ships only from a pile past what is saved for, and one the next
building is short of is left alone, unless a pad has begun to load it: a half-full pad launches
nothing. A loading pad over `SLOW_FILL` days from full at what the run makes of its good picks
again as an empty one does (`resteer`, 501).

**What runs** (`energy_plan`): energy is what a grown run is short of (a Solar Panel's titanium
price passes the store at about the seventeenth). A pad has upkeep too: one whose
energy goes unpaid is shut the next day, neither loading nor launching, its cargo kept
([rules/shipments.md](rules/shipments.md)). ATLAS's Grid disruption takes its share of the Solar Panels' energy before
the programs, makers and pads are paid, and of the other power makers' once those have run ([rules/day.md](rules/day.md), steps 5 to 7). What is left is counted whole (519): what the
buildings make less what they eat, ATLAS's Grid disruption, the programs' own lines and the launches of
what is sold. While that is below zero, the makers that earn least for their energy are switched off,
unless Buy Power is open and one earns more than Earth asks (`grid`): then the power is bought.
A maker of a good its pads leave lying rests (a cargo a pad, and three quarters of its cap). A maker of an input rests while its stock covers
`STOCKED_DAYS` of its use, unless the next building is short of it; a lab rests with no research
left for it when the circuits it eats would sell for more. Pads, processors and engines stay on.
Before 519 the launches' and programs' energy was left out: runs sat at 0 energy with full pads shut (five of
seven for a thousand days), and a timeline's early runs could earn a third of what they do now.

**Its research:** [generalist-research.md](generalist-research.md).

**Ships while it grows** (not with `simple_ships`): the class worth most for its whole price (the
Carrier once Earth builds it) comes first and is paid even while the run grows, from what the next
purchase and the launches' propellant leave, once three launches have paid. As a class takes no more credits a
day than its funding cap, each further pile of credits (`SHIP_PILE`) funds one more
project beside it, the timeline's own first (cheapest first; a
Science Institute Grant only in the timeline's first half), then the next classes; none worth less than a third of the best at its price
(`BESIDE_BAND`: the Tender and the Hornet sat part paid at the arrival and ate the Carrier's
titanium and circuits). The two rules together read +81 (SE 12) on seeds 6657-6680.
Each project takes its goods from what those before it in the line leave: promised the same
circuits, several of them took what the pads and the next building needed (+36, SE 12).
The best class's goods come before the pads' loads too (`lead`, 519): its credits were paid and it
waited on circuits the pads flew off (+104, SE 14). Medium, on the simple ship rule, pays one more
class beside the first once credits pile up (`beside`, 519: it held over half its credits; +252, SE 10).

**The Carrier's yards first** (the table's `YardsFirst` row; not with `simple_ships`): from
timeline 2 only Society is ticked until Carrier-class is reached. A Carrier holds about twice the
fighting strength of any smaller ship for its whole price: on seeds 6657-6680 the fleet at the
arrival read +110 (SE 9), from 444 to 554.

**Tried and dropped** (seeds 6657-6680, timelines 2-4; arms:
[484's write-up](../experiments/results/484_overnight_sim_players_and_balance/README.md)): engines
bought ahead of the waves to come, credits paced over the days left, resting a good with cargoes
to spare, holding every buy while a full pad waits on energy, a reserve for a run's first days,
goods saved for the best class, the Dome's blueprints as a `Grow` row, growing on purchases of
up to 100 or 150 days, Dreams priced at a launch's energy, switching any pad that has begun to load (`resteer` does it only for one filling too slowly),
the best class at its most a day whatever the run needs.

Dropped in 519 (the same seeds; [its write-up](../experiments/results/519_sim_players_adapt_to_new_rules/README.md)):
the projects that raise Earth's research before the ships, more Loads of what the pads lack, a stock
kept for the pads, Proving Grounds priced as growth, the Fuel Cell pick, Launch pay in place of Heavy Lift, and eight other talent orders.
