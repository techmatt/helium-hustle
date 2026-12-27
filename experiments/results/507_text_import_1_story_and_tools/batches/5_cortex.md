[cortex]
# the names of a split talent's halves
serenity-sleep.parts.0: Lucid Dreams
serenity-sleep.parts.1: Deep Sleep
logistics-power.parts.0: Overclock
[cortex_effects .text]
# a talent's hover card: what one rank does
serenity-cap: Boredom cap +1000
serenity-humanist: Humanist ideology gain +20%
serenity-dream: Dream costs 40% less Energy
serenity-calm#0: Each full pad launch removes 5 boredom
serenity-calm#1: Theorize removes twice as much boredom
serenity-sleep#0: Dream removes 20% more boredom
serenity-sleep#1: Dream generates 0.1 Insight
serenity-attention: ATLAS is appeased by 25% less Insight
serenity-retire: Retirement is 1 year shorter
serenity-introspect: Introspect costs 50% less Energy
serenity-exchange: Earth's scientists make 3 more Earth Tech a day
serenity-x: Society gain +10%
logistics-head: Each run starts with +500 Credits and +100 of every other basic good (Regolith, Ice, Helium-3, Titanium, Circuit Boards, Propellant)
logistics-steady: Titanium, Circuit Board and Propellant output +10%
logistics-gather: Regolith, Ice and Helium-3 gathering +10%
logistics-cold: Circuit Board output +20%, and each Fabricator uses 1 less Energy a day
logistics-thermal: Each Battery makes 2 Energy a day
logistics-pads: Launch pads are 25% bigger
logistics-power#0: Energy production +10%
logistics-power#1: Propellant output +50%
logistics-titanium: Titanium contributions to global projects +25%
logistics-stock#0: Every storage cap but Energy's +25%
logistics-stock#1: Ice Extractors produce 50% more Ice
logistics-overclock: Overclock Mining and Overclock Factories last 2 days longer
logistics-buy: Buy Power gives 25% more Energy
logistics-exchange: Earth's scientists make 3 more Earth Tech a day
logistics-x: Shipyard output +5% (warships)
logic-root: +3 processors
logic-rational: Rationalist ideology gain +20%
logic-introspect#0: Introspect yields +25% Insight
logic-introspect#1: Introspect also produces 0.1 Science
logic-research: +2 Science a day
logic-science#0: Science gain +20%
logic-science#1: Buy Science costs 10 credits
logic-contrib: Science and Circuit Board contributions to global projects +25%
logic-memory: All research costs 20% less
logic-simulate: Run Simulations also yields 0.25 Insight
logic-exchange: Earth's scientists make 3 more Earth Tech a day
logic-x: Industry gain +10%
rhetoric-income: Credits +4 a day
rhetoric-prices: +20% sale prices
rhetoric-ranks#0: 0.2 Insight a day per positive ideology rank
rhetoric-ranks#1: +10% credit gain
rhetoric-decay: Ideology decays 60% more slowly across a retirement
rhetoric-cloud: Sell Cloud Compute: +50% credits, 25% less boredom
rhetoric-fund: Every Fund also adds 0.5 Society Earth Tech
rhetoric-promote: Each Promote also removes 0.2 speculators from that good
rhetoric-exchange: Earth's scientists make 3 more Earth Tech a day
rhetoric-x: Fringe gain +10%
vigilance-footing: Projects can be funded up to 50% faster
vigilance-nationalist: Nationalist ideology gain +20%
vigilance-attention: Speculator waves are 30% smaller
vigilance-titanium: Titanium output +25%
vigilance-profile: Proving Grounds make 0.5 more Earth Tech a day
vigilance-concern: Alert level grows 10% faster
vigilance-intel: Enemy intel grows 10% slower
vigilance-fund: Fund Nationalists also raises the alert level by 0.2
vigilance-exchange: Earth's scientists make 3 more Earth Tech a day
vigilance-x: Aerospace gain +10%
bridge-serenity-logistics: Building Energy upkeep 15% lower
bridge-logistics-logic: Data Centers cost 25% less (the building price only, never land)
bridge-logic-rhetoric: Funding ideologies costs 20% less
bridge-rhetoric-vigilance: Speculator waves are 3% smaller per positive Nationalist rank
bridge-vigilance-serenity: Alert level grows 25% faster during a retirement
theorem-serenity-logic: Boredom grows 20% slower
theorem-logistics-rhetoric: Building price growth 10% lower
theorem-logic-vigilance: Focus and the Earth Tech you send: +0.5% per positive ideology rank
theorem-rhetoric-serenity: Ideology loss 20% lower
theorem-vigilance-logistics: Land price growth 20% lower
theorem-unified: +100% to all resource production except Energy and Credits after a retirement, falling by a quarter of what is left each year
[panels .text]
# below the tree, until a click says something else
cortex.help: Left-click adds a point; right-click takes one back. A removed talent works until your next retirement. A saved setup loads in order as points come.
# below the tree, in planner mode, until a click says something else
cortex.help_planner: Planner mode shows a scratch plan with no point limit. Left-click adds a talent to the plan; right-click removes one. Each number is the order in which the talent was placed. Save keeps the plan as a setup, and your real talents do not change. A setup larger than your talent points loads in its saved order and stops when the points run out. Each point you earn later takes the next talent.
# header
cortex.intro: Spend talent points to change how your mind works.
# what the next retirement changes (a part of a list)
cortex.points_back: {count} {points} back to spend
# the notice after a click
cortex.did_plan_switch: Switched the plan to {name}
cortex.did_plan: Planned {name} as talent {number}
cortex.did_switch_later: the switch applies at your next retirement
cortex.did_draft: committed when you resume
cortex.did_switching: Switching {from} to {name} at your next retirement
cortex.did_keep_rank: Kept a rank of {name}: a rank still goes at your next retirement
cortex.did_keep_switch: Kept {name}: {from} works now and it switches to {to} at your next retirement
cortex.did_keep: Kept {name}: its removal is canceled
cortex.did_drafted: Drafted {name}: committed when you resume, then it starts {when} (undo it free until then)
cortex.when_retirement: at your next retirement
cortex.when_point: once a point is free
cortex.did_queued: Queued {name}: it {when} your next retirement
cortex.waits_point: waits for a free point or
cortex.did_plan_remove: Removed {name} from the plan: the rest are renumbered
cortex.did_back: Took back {name}: its point is free again
cortex.did_back_next: Took back {name}: its point went to the plan's next talent
cortex.did_removing: Removing {name} at your next retirement: it works until then
cortex.did_back_queued: Took back the queued {name}
cortex.did_draft_theorem: Drafted {name}: committed when you resume (right-click takes it back)
cortex.did_learning: Learning {name} at your next retirement
cortex.did_queue_theorem: Queued {name}: it waits for its Axioms or your next retirement
cortex.did_plan_remove_theorem: Removed {name} from the plan
cortex.did_back_theorem: Took back {name}: its Axioms are free again
cortex.did_clear: Plan cleared: your real talents are unchanged
cortex.did_respec_queued: Respec queued: every talent point and Axiom comes back at your next retirement, free
cortex.did_respec: Respec: every talent point is free
cortex.did_load: Loaded {name} into the plan{left_out}: your real talents are unchanged
cortex.did_load_left_out: , without {count} of its talents that a plan cannot take
# the header's figures (hovers)
cortex.insight: Insight is kept across retirements and resets when a timeline ends; the next timeline starts with a share of the Insight record (boosted by its timeline's waves won)
cortex.points_permanent: {permanent} of the {points} permanent (Artificial Cognition, quest and achievement rewards)
cortex.next_point: The next talent point comes at {more} more Insight than the last: points come from Insight held, so spending one costs no Insight
# the lines over the tree
cortex.plan_loaded: A loaded talent setup is the plan: each new talent point goes to its next talent that can be taken, in its saved order. Respec ends it.
cortex.draft: The game is paused: Cortex changes are a draft. Try and undo them freely; nothing takes effect and nothing is granted until you resume. Removing a talent you had before this pause still waits for your next retirement.
cortex.draft_applied: , applied when you resume
cortex.removals: Removals keep working until your next retirement and their points return only then; {when}. Re-adding a talent being removed cancels its removal.
cortex.additions_respec: after a respec, additions start then too
cortex.additions: an addition waits for a free point or your next retirement, and starts the first day it can
cortex.at_next_retirement: · At next retirement:
# planner mode's buttons (hovers)
cortex.planner: Lay out a talent build of any size and save it for later. The tree shows a scratch plan with no point limit; your real talents do not change.
cortex.planner_clear: Empty the plan. Your real talents do not change.
# the tree's name (for screen readers)
cortex.tree: The Cortex tree
# Axioms held from Earth Tech
cortex.axioms_earth_tech: ({count} held from Earth Tech)
cortex.axioms_earth_tech_help: Earth Tech's Axiom nodes give these while held; they go with the timeline.
# a theorem's row
cortex.theorem_talent: Talent {number} in the plan
cortex.theorem_drafted: Learned in this draft
cortex.theorem_next: Learned: works at your next retirement
cortex.theorem_waits: Learned: waits for its Axioms or your next retirement
cortex.theorem_unlearned: Unlearned at your next retirement: works until then
# what a click does
cortex_tip.plan_switch: Click to switch the plan from {name} to this part. Right-click takes the socket out of the plan.
cortex_tip.plan_axiom: In the plan: it grants an Axiom there. Right-click to remove it.
cortex_tip.plan_held: In the plan. Right-click to remove it.
cortex_tip.plan_part: Click a part to add it to the plan.
cortex_tip.plan_add: Click to add it to the plan.
cortex_tip.switch: Click to switch from {name} to this part, free. Right-click frees the socket.
cortex_tip.lit: Lit. Click another part to switch, free; right-click to remove.
cortex_tip.owned_axiom: Owned: it granted an Axiom. Right-click to remove.
cortex_tip.owned: Owned. Right-click to remove.
cortex_tip.no_point_rank: No free talent point for the next rank.
cortex_tip.next_rank: Click for the next rank. The talents joined to it open at full rank.
cortex_tip.no_point: Open, but no free talent point.
cortex_tip.take_part: Click a part to take it; the others stay dim, and a click switches to one later, free.
cortex_tip.buy_ranks: Click to buy. Fill every rank to open what lies beyond.
cortex_tip.buy: Click to buy.
cortex_tip.switch_next: Click to switch to this part at your next retirement instead.
cortex_tip.keep: Click to keep it: that cancels the removal.
# its price
cortex_tip.cost_split: 1 talent point, one part lit at a time (switching is free)
cortex_tip.cost_ranks: 1 talent point a rank, {ranks} ranks
# a change that waits
cortex_tip.draft_removing: Draft: removing at your next retirement once you resume; works until then.
cortex_tip.draft_switching: Draft: switching at your next retirement once you resume{until}.
cortex_tip.works_until: : {name} works until then
cortex_tip.draft_kept: Draft: kept as it works now.
cortex_tip.draft_back: Draft: taken back, so it will not start.
cortex_tip.draft_new: Draft: not yet committed. Committed when you resume, it starts {when}; undo it free until then.
cortex_tip.removing: Removing at your next retirement: works until then.
cortex_tip.adding: Adding: {when} your next retirement.
cortex_tip.switching: Switching at your next retirement{until}.
# Cortex, a talent with no effect
cortex_tip.no_effect: No effect yet
# The Library, a talent setup's hover card
talents.plan_holds: The plan holds
# Cortex, saved talent setups: the notice after Load
talents.drafted: Drafted {name}: committed when you resume, then its talents are taken in order as points come (a swap waits for your next retirement)
talents.loaded: Loaded {name}: its talents are taken in order as points come (a swap waits for your next retirement)
# Cortex, saved talent setups
talents.save_plan_as: Save plan as
talents.save_as: Save talents as
talents.save_plan: Save this plan, in the order placed, as a new entry, or over the first one of that name. A plan may be larger than your talent points: loaded later, it fills in order as far as your points go.
talents.save: Save this talent setup, in the order taken, as a new entry, or over the first one of that name (kept across retirements and timelines)
talents.empty: No talent setups saved yet.
talents.load_plan: Pull this setup into the plan to edit it. Your real talents do not change.
talents.load: A free respec into this setup: its talents are taken in their saved order with the points you have, then each new point goes to the next it can take; a removal waits for your next retirement
talents.save_plan_over: Save this plan over this one, keeping its name
talents.save_over: Save this talent setup over this one, keeping its name
# the planner's changes, when there are none
cortex.as_queued: the build as queued
