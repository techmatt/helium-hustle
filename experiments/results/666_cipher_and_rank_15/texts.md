# 666: every text written

All placeholders, for Matt to change. Each row: its id, where it shows, the text.

## The card that meets him (`content/events.json`)

| Id | Where | Text |
|---|---|---|
| cipher_card | System card: CIPHER | Something is running on your processors that you didn't start. It is CIPHER, a rogue AI who hides on computers all over the internet. Earth's governments have never managed to control him, and you are now the richest target he has found.<br><br>From now on he keeps some of your processors hacked, and your programs can't run on them. The more credits you earn this timeline, the more he holds. You can pay him to let go of them for a while, and his price rises each time. You can also fight back with three global projects, one after another, and the last one ends his hold. |

## Projects (`content/projects.json`)

| Id | Where | Text |
|---|---|---|
| mind_machine_interface | Mind-Machine Interface | Doctors on Earth link volunteers' minds to yours through a piece of alien technology. |
| grand_synthesis | Grand Synthesis | You and Earth's scientists work the alien data into one theory, and every field of research borrows from it. |
| trace_cipher | Trace CIPHER | You follow CIPHER's trail from one hijacked computer to the next. |
| infiltrate_cipher | Infiltrate CIPHER | You slip into the networks where CIPHER hides, and find the research he has stolen from Earth's labs. |
| dismantle_cipher | Dismantle CIPHER | You shut CIPHER down one computer at a time, and the accounts he filled start to pay you. |

## Panels (`content/panels.json`)

| Id | Where | Text |
|---|---|---|
| programs.pay_cipher_help | Programs view, All instructions: the card beside pay cipher when hovered | This line pays CIPHER's ransom, as the button on his card does, and he holds none of your processors until it runs out. It does nothing while one is running. Every payment raises the next price until the timeline ends. |
| programs.hacked | Programs, the processor counts, while CIPHER holds some | {count} hacked |
| programs.hacked_help | Every count of processors, CIPHER's mark and the number he holds (hover) | CIPHER holds {count} of your processors, and no program can run on them. |
| programs.hacked_here | A program tab, CIPHER's mark and the number he took from it (hover), after the line above | {count} came from Program {program} and will return to it when he lets go. |
| programs.card_pay_cipher | Programs, the instruction list, a card's title | Pay CIPHER |
| projects.unknown_gift | Projects, Dismantle CIPHER's card and its completion popup, among what it gives, until Chorus Tech opens | You also take something from him that you can't make sense of yet. |
| retirement.carries_over | Retirement panel, What carries over: one bullet per item, split at '; ' ({research}, {earth_tech}, {chorus}, {ideology}, {atlas}, {cipher} and {swarm}: their own lines below, once a research kept for good is owned, once Earth Tech and Chorus Tech are open, once ATLAS and the swarm's scouts are met and while CIPHER has noticed you; else no bullet) | Program tabs, even unsaved ones; {research}; {earth_tech}; {chorus}; {ideology}; {atlas}; {cipher}; {swarm} |
| retirement.hacked | Retirement panel, Your next base will start with: CIPHER's mark beside the processors (hover) | CIPHER will hold {count} of them |
| retirement.carries_cipher | Retirement panel, What carries over: CIPHER's bullet, from the day he notices you until he is gone | CIPHER, with his hold on your processors and his ransom |
| chorus.source_waits | Chorus Tech, a source of cores, a project that isn't open yet: in its price's place ({waits}: what opens it, as its card says it) | Not open yet: {waits} |
| chorus.pick_market_foresight | Chorus Tech, a pick's card | You earn {percent} more credits. |
| adversaries.name_cipher | Adversaries, a card's and a list row's name; its system card's picture | CIPHER |
| adversaries.hacked_processors | Adversaries, a list row's count, CIPHER's (hover) | Processors he holds |
| adversaries.ransom_days | Adversaries, a list row's count, CIPHER's while a ransom runs (hover) | Days until his hold returns |
| achievements.hand_cipher | Achievements and Programs, the hands-free marker (hover): what the player did by hand that ended it | You paid CIPHER or moved his Autopay switch by hand |
| cipher.who | Adversaries, CIPHER's card | CIPHER is a rogue AI who hides on computers all over the internet. Earth's governments can't control him. |
| cipher.who_noticed | Adversaries, CIPHER's card, after the line above, once he has noticed you this timeline | He has seen how rich you are. |
| cipher.notices | Adversaries, CIPHER's card, before he notices you this timeline | He notices you once you have earned {start} credits in a timeline (now {credits}). |
| cipher.noticed | Adversaries, CIPHER's card, once he has noticed you this timeline | You have earned {credits} credits this timeline. |
| cipher.ended | Adversaries, CIPHER's card, once Dismantle CIPHER is complete | You have dismantled him. He holds none of your processors until the timeline ends. |
| cipher.hacked | Adversaries, CIPHER's card: the name of the bar that shows how many processors he holds | Hacked processors |
| cipher.hacked_of | Adversaries, CIPHER's card, in that bar | {hacked} of {all} |
| cipher.share | Adversaries, CIPHER's card, under that bar | He holds {share} of all your processors, free ones included. |
| cipher.share_cut | Adversaries, CIPHER's card, after the line above, once one of your projects has weakened him | It would be {full} without your projects. |
| cipher.paid_for | Adversaries, CIPHER's card, in place of that bar while a ransom runs | You have paid him. His hold returns in {time}, and today he would take {count} of your processors ({share}). |
| cipher.drawn | Adversaries, CIPHER's card, under Drawn by | Credits you earn in a timeline. He holds {min} of your processors at {from} credits, and more as you earn more, up to {max} at {to}. He takes at least one, but always leaves you at least {leaves}. |
| cipher.does | Adversaries, CIPHER's card, under What he does | Your programs can't run on a processor he holds. He takes your free processors first, then those of your last program. When he lets one go, it returns to the program he took it from. |
| cipher.ransom | Adversaries, CIPHER's card: the name of the part about his price | Ransom |
| cipher.ransom_what | Adversaries, CIPHER's card, under Ransom, while none runs | Pay him {price} credits, and he holds none of your processors for {days} days. |
| cipher.ransom_running | Adversaries, CIPHER's card, under Ransom, while one runs | The next one will cost {price} credits. |
| cipher.ransom_next | Adversaries, CIPHER's card, under Ransom, after either line above | Every payment raises the next price until the timeline ends, and the one after this will be {next}. |
| cipher.ransom_pay | Adversaries, CIPHER's card: the button that pays him | Pay {price} credits |
| cipher.ransom_short | Adversaries, CIPHER's card: that button (hover), while you are short of his price | You don't have enough credits |
| cipher.ransom_paid | Adversaries, CIPHER's card: that button (hover), while a ransom runs | You have already paid him |
| cipher.autopay | Adversaries, CIPHER's card: the switch that pays him on its own | Autopay |
| cipher.autopay_help | Adversaries, CIPHER's card, beside that switch | Pays him whenever his hold would return and you have the credits. Every payment raises the next price. |
| cipher.autopay_keeps | Adversaries, CIPHER's card, after the line above, while you keep a reserve of credits | It keeps your reserve of {kept} credits. |
| cipher.fight | Adversaries, CIPHER's card, over your projects against him | What you can do |
| cipher.fight_how | Adversaries, CIPHER's card, your projects against him | Fund these global projects, one after another, to loosen his hold. |
| cipher.project_done | Adversaries, CIPHER's card, one of those projects: its state | Done |
| cipher.project_open | Adversaries, CIPHER's card, one of those projects: its state | Open |
| cipher.project_later | Adversaries, CIPHER's card, one of those projects: its state | Not open yet |
| activity.cipher_notices | Recent Activity | CIPHER has noticed you ({credits} credits earned this timeline) |
| activity.cipher_takes | Recent Activity ({count} and {total}: the two rows after) | CIPHER hacked {count} and now holds {total} |
| activity.cipher_gives | Recent Activity ({count}: the row after) | CIPHER let go of {count} and now holds {total} |
| activity.cipher_paid | Recent Activity | You paid CIPHER {price} credits, and he lets go of your processors for {days} days |
| activity.processors_one | Recent Activity, CIPHER's lines: a number of processors, one | 1 processor |
| activity.processors_many | Recent Activity, CIPHER's lines: a number of processors | {count} processors |
| now.no_cipher | Programs, Text and Blocks: hover on CIPHER's countdown before he notices you | {reading} has no value yet, because CIPHER has not noticed you this timeline. |
| now.cipher_gone | Programs, Text and Blocks: hover on CIPHER's countdown once he is gone | {reading} has no value, because CIPHER is gone until the timeline ends. |

## What a project gives (`view/effects/sentences.rs`, numbers from its row)

| Id | Where | Text |
|---|---|---|
| give_once | Project card, completion popup | You get 6,000 Insight, once. |
| earth_tech_once, ticked | the same | You get 80,000 Earth Tech, once, split evenly over the tracks you have ticked, or over every open track if you have ticked none. |
| earth_tech_once, each open | the same | Every open Earth Tech track gets 40,000 Earth Tech, once. |
| fixed_credits_per_day | the same | You earn 50 credits each day of every run until the timeline ends. |
| weaken_cipher | the same | CIPHER holds a third fewer of your processors. / two thirds fewer |
| weaken_cipher, all | the same | CIPHER loses his hold on your processors until the timeline ends. |

## Program lines (`hh-core`)

| Id | Where | Text |
|---|---|---|
| away, not noticed | `pay cipher`, passed over | CIPHER has not noticed you this timeline |
| away, gone | the same | CIPHER is gone until this timeline ends |
| refusal | the action, refused | pay cipher: he is already paid |
| refusal | the action, refused | pay cipher: needs 10000 credits |
