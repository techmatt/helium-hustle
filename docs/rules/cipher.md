# CIPHER (module `cipher`, variant `hold`): DRAFT

**Draft** (666). The third adversary, a rogue AI on Earth's internet who holds some of the player's processors. Matt set
every number of his hold and his ransom; his projects' prices and times are placeholders, in their rows
([../rulings/cipher.md](../rulings/cipher.md)). The other adversaries:
[speculators.md](speculators.md), [atlas.md](atlas.md).

## Rules

**Notice.** At the end of the first day on which the credits earned this timeline (`Saga.timeline.credits_earned`)
reach `cipher_start_credits`, in any act with a calendar, he notices the player
(`career.cipher.noticed`) and takes his share at once. The first time in a career he is also met: the career flag `cipher_met`
is set, and his system card (`cipher_card`, [events-display.md](events-display.md)) opens the Adversaries page if nothing had.
He stays until the timeline ends, which clears all of his state. Before he is met no text of the game names him.

**The hold.** From then on he holds a share of **all** the processors the active buildings and talents grant
(`programs::owned_processors`), free ones included: `cipher_share_min` at `cipher_start_credits`, rising evenly with the
credits earned to `cipher_share_max` at `cipher_full_credits`, and no further. The count is rounded down, but at least one, and he
always leaves the player at least `cipher_leaves` (2), whatever his share: a player with that many or fewer loses none.

- **What he takes:** the processors no program has first, then those of the right-most program, then the next one to its left.
- **What he gives back** when he should hold fewer: a processor he took out of a program goes back to that program, from the
  left, before any becomes free.
- **New processors** (a Data Center bought or switched on, a talent): at once he holds them in place of any he took out of a
  program, which go back to it, and takes his share of the new total from what is left over; the rest is free.
- **When it follows:** his share moves with the credits earned at each day's end. What he holds follows at once when the number of
  processors changes (`cipher::recount`, so switching Data Centers off and on loosens nothing), at a run's start, and as a ransom is
  paid or one of his projects completes. A sold Data Center's processors come off the programs as ever ([programs.md](programs.md), *Processors*).
- On a day some Data Centers go unpaid, what he holds comes off those that work, but the `cipher_leaves` he leaves the player
  still run while that many work (`cipher::usable`).
- A retirement starts a new run with its programs laid out as ever, and he takes his share of the new base, free ones first.

`Run.hacked` keeps what he took from each program, what was free, and his share as of the last day's end.

**The ransom.** The player may pay his price, in credits, at once and in full (`cipher::pay`). He then holds nothing for
`cipher_ransom_days` days of the calendar, the day it is paid during among them, and a retirement's gap counts too. At the end
of the last one his hold returns at what it would be by then. The first ransom of a timeline costs `cipher_ransom_price`, and each
one paid multiplies the next price by `cipher_ransom_growth` (shown and charged in whole credits, rounded up). None can be paid
while one runs. It is spent, not lost income: the credits earned don't fall. The Credits breakdown shows it as "Paid to CIPHER".

**Autopay** (`career.cipher.autopay`, off at first): with no ransom running, it pays at the day's end (in a new run, its first) as soon as
the credits over the Credits reserve ([reserves.md](reserves.md)) cover the price, so his hold doesn't come back at all when they are
there in time. Paying by hand or by a program's line takes no notice of the reserve. The switch lasts through retirements and goes
off as the timeline ends.

**The projects** that weaken him, each once a timeline and open once he has noticed the player and the one before is
complete this timeline (the condition `adversary_here`, [events-conditions.md](events-conditions.md)); costs:
[costs.md](costs.md); rewards: [projects-rewards.md](projects-rewards.md).

| Project | His share | It also gives |
|---|---|---|
| Trace CIPHER | a third less | 6,000 Insight, once |
| Infiltrate CIPHER | two thirds less | 80,000 Earth Tech, once, split evenly over the ticked tracks, or every open one with none ticked |
| Dismantle CIPHER | gone for the timeline, and any ransom with him | 50 credits each day of every run until the timeline ends (a retirement's gap pays none), and a core ([chorus.md](chorus.md)) |

The cut is of the share before it is rounded; the largest cut alone counts (`cipher::cut`). Until Chorus Tech opens,
Dismantle CIPHER says only that the player also takes something from him they can't make sense of yet (`projects.unknown_gift`), on its
card and as it completes; the core it gave is the timeline's, so none carries over.

**What each processor count shows.** Every count of usable processors leaves out what he holds, and his are counted beside it:

| Where | Shows |
|---|---|
| `total processors`, `free processors`, `assign processors`, the − and + buttons (`programs::capacity`, `free`) | the processors he doesn't hold |
| `cipher processors` | those he holds |
| A program tab's count | the processors on it now, then, greyed with his mark, those he took from it |
| The control under the tabs | assigned, free, then the number he holds |
| The Resources panel's row | on programs / usable, and free; those he holds beside the name |
| His card | held of all there are |
| The Retirement page, what the next base starts with | all of them, then those he will hold (`view::next_start`) |

**Activity.** `cipher_met` (each timeline; the credits earned), `cipher_takes` and `cipher_gives` (how many, and what he
holds now), `cipher_paid` (the price, the days).

**Display.** The view's `cipher`, once he is met (`view::CipherView`): what he holds, his share and what it would be without the
projects, the ransom's price and the next one's, the days left, Autopay, and the projects. `processors_hacked` and each
program's `hacked` are beside the processor counts. The page: [../rulings/ui-adversaries.md](../rulings/ui-adversaries.md).

## Programs

`pay cipher` pays the ransom, once, as the button does ([programs-verbs.md](programs-verbs.md)):

| | Result | Light | In `until done:` |
|---|---|---|---|
| no ransom running, the credits there | paid; the line ran | green | done, in the same pass |
| a ransom running | done | green | done |
| short of credits | fails: "needed 10,000 Credits, had 4,000", as a command short of its cost; nothing is taken | red | not done: the block goes round |
| he hasn't noticed the player this timeline, or is gone | locked: passed over free, the next line runs the same day | yellow | counts as done |
| he isn't met | locked: "not open yet", passed over free | yellow | counts as done |

With the line written twice, or several processors on the program, the first execution pays and the rest find it done. `3x`
is for commands alone: `3x pay cipher` is red, as `3x pay atlas` is.

Readings ([programs-readings.md](programs-readings.md)): `cipher ask` (the price now), `cipher countdown` (the days left of a ransom,
0 with none), `cipher processors` (those he holds).

## Actions

- **`pay_cipher`**: refused before he notices the player this timeline, once he is gone, while a ransom runs, or short of its price.
- **`set_cipher_autopay`** `{"on": true}`: refused before he notices the player this timeline and once he is gone.

Both end a hands-free streak when they change something ([achievements.md](achievements.md)).

## Params

<!-- params:cipher -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `cipher_start_credits` | 2000000 | 1 to 1000000000 | Credits earned in a timeline at which CIPHER notices the player, and where his share is smallest (Matt). |
| `cipher_full_credits` | 10000000 | 1 to 1000000000 | Credits earned in a timeline from which his share is largest (Matt). |
| `cipher_share_min` | 0.1 | 0 to 1 | The share of all the processors he holds at `cipher_start_credits` (Matt). |
| `cipher_share_max` | 0.8 | 0 to 1 | The share of all the processors he holds from `cipher_full_credits` on (Matt). |
| `cipher_leaves` | 2 | 1 to 100 | The processors he always leaves the player, whatever his share (Matt). |
| `cipher_ransom_price` | 10000 | 1 to 1000000000 | Credits the first ransom of a timeline costs (Matt). |
| `cipher_ransom_growth` | 1.5 | 1 to 10 | Each ransom paid in a timeline multiplies the next one's price by this (Matt). |
| `cipher_ransom_days` | 183 | 1 to 100000 | Days of the calendar a ransom lifts his hold for, retirement gaps included (Matt). |
<!-- /params -->

## Content

`content/projects.json` (`trace_cipher`, `infiltrate_cipher`, `dismantle_cipher`), `content/events.json` (`cipher_card`), and
`cipher.*` in `content/panels.json`.
