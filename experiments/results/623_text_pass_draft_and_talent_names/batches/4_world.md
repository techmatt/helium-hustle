[earth_tech_tracks .description]
# the track's card, under its name
industry: Earth's scientists work on factories and mines. This track's upgrades cover output, energy, and the warship yards.
space: Earth's scientists work on the fleet and the launchers. This track's upgrades cover power, storage, warship types, launches, and what your computing commands pay.
society: Earth's scientists study people and politics. This track's upgrades cover boredom, ideology, and the markets.
[earth_tech .description]
# a node's hover card
tender_yards: Earth's yards build Tenders (light).
  # card prints: Opens warship: Tender
superconductive_data_center_tech: You build each Cryo Data Center in a permanently shadowed crater.
  # card prints: Opens building: Cryo Data Center
dreadnought_yards: Earth's yards build Dreadnoughts (heavy).
  # card prints: Opens warship: Dreadnought
earth_grid_expansion_tech: Engineers on Earth extend the orbital power grid to reach the Moon.
  # card prints: Opens command: Buy Energy | Opens project: Microwave Receiver
hornet_yards: Earth's yards build Hornets (light).
  # card prints: Opens warship: Hornet
ranger_yards: Earth's yards build Rangers (heavy).
  # card prints: Opens warship: Ranger
cutter_yards: Earth's yards build Cutters (light).
  # card prints: Opens warship: Cutter
carrier_yards: Earth's yards build Carriers (heavy).
  # card prints: Opens warship: Carrier
[panels .text]
# an effect line: what a faction's ranks do to the resources made of it ({things}: Titanium and Propellant; {pct}: +15%)
ideologies.effect_output: {things} output {pct}
# an effect line: the next land purchase's price ({pct}: −20%)
ideologies.effect_land: Land price {pct}
# an effect line: Earth's own research ({n}: 2.5)
ideologies.effect_research: Earth's scientists make {n} more Earth Tech a day
# an effect line: the alert level's daily rise ({n}: 0.5)
ideologies.effect_concern: Alert level +{n} a day
# an effect line: the fade while retired ({years}: its half-life in years, one decimal)
ideologies.effect_fade: While you are retired, every faction's score above 0 fades, halving every {years} years.
# under the fade's line; Retirement panel, What carries over, and the run summary, while a score is or was below 0
ideologies.below_zero: Ideologies below 0 return to 0 when you retire.
# a column's per-fund loss, the hover's last line when 'record' is one of its factors
ideologies.record_hint: This faction's timeline record: funding {others} lowers it {cut} less.
# a per-fund loss: the timeline record's factor, named
ideologies.record_factor: record: {cut} less
# an effect line: Cortex talents on the fade ({pct}: 50%)
ideologies.effect_fade_talent: Your Cortex talents slow that fade by {pct}.
# an effect line under the fade: the least score a run starts with ({min}: 5)
ideologies.effect_carry_min: Any score under {min} when your next run starts becomes 0.
# an effect line: what one copy of the Nationalist boredom tool gives now ({building}: Recreation Dome; {cap}: 150; {cut}: 0.3)
ideologies.effect_dome: Each {building} adds {cap} to the boredom cap and removes {cut} boredom a day.
# an effect line: what one run of the Humanist boredom tool removes now ({command}: Dream; {n}: 1.5)
ideologies.effect_relief: {command} removes {n} boredom.
# an effect line: the Science one run of the Rationalist boredom tool makes now ({command}: Theorize; {n}: 0.86)
ideologies.effect_science: {command} makes {n} Science.
# a column's figures (hovers): a rank above 0, worked out (+3% × 5 ranks above 0 = +15%)
ideologies.math_above: {step} × {count} {ranks} above 0 = {value}
# a column's figures (hovers): a rank below 0, worked out
ideologies.math_below: {step} × {count} {ranks} below 0 = {value}
# a column's figures (hovers): the same at the most it gives
ideologies.math_above_limit: {step} × {count} {ranks} above 0, at most {value}
# a column's figures (hovers): the same at the most it takes
ideologies.math_below_limit: {step} × {count} {ranks} below 0, at most {value}
# a column's figures (hovers): over how a building's boredom cap is made up
ideologies.math_cap: Boredom cap:
# a column's figures (hovers): over how the boredom a building removes a day is made up
ideologies.math_cut: Boredom removed a day:
# a column's figures (hovers): what a rank adds to Earth's research, with a bonus on all Earth Tech
ideologies.math_research_gain: {step} × {factor} (Earth Tech bonuses)
# an axis's Details, after the amount
ideologies.from_funding: from funding {axis}s
# an axis's Details, after a + or a −
ideologies.per_fund: {amount} per {axis} fund
# an axis's column
ideologies.rank_score: Rank {rank} · score {score}
ideologies.run_change: This run: {change}
ideologies.effects_now: Effects now
# a locked milestone, its name for a screen reader
ideologies.funding_locked: Funding locked
# under where the Earth Tech you direct goes: one line per bonus to every track ({source}: what gives it; {mult}: "×1.1")
earth_tech.gain_all: Every track gains {mult} ({source}), counted in these rates.
# the same for a bonus to one track
earth_tech.gain_track: {track} gains {mult} ({source}), counted in these rates.
# Other income, while a Cortex talent adds Earth Tech with each Fund command ({rate}: a day)
earth_tech.from_funds: Fund commands, to {track}: +{rate}
# the breakdown card
earth_tech.directed_mult: What you direct (Focus, the science you send, and your Proving Grounds) counts {mult}: a Cortex Theorem's part per positive rank on any faction. The rates shown here include it.
# the breakdown card, under Earth's own research, in a timeline begun in 2120 ({tracks}: Industry, Aerospace and Society; {points}: 50,000; {year}: 2120)
earth_tech.start: Earth's scientists had already made {points} Earth Tech for each of {tracks} by {year}.
# the breakdown card
earth_tech.funnel_label: Share of each day's unused new science sent to Earth
earth_tech.funnel: of the new science you don't use each day becomes Earth Tech.
# the breakdown card: hovering what the slider sends a day
earth_tech.funnel_tip: Earth gets its share at the end of each day. Research you buy by hand counts in the next day, so Earth may get less science that day, or none.
# a track's card
earth_tech.fringe_grows: Grows only from Focus, its own project, and the Earth Tech you direct.
# an upgrade's hover, before its add-on's effects
earth_tech.add_on: + add-on
# an upgrade that waits for a pick
earth_tech.pick_one_tag: Pick one
# an unknown upgrade's hover
earth_tech.an_upgrade: an upgrade
# an upgrade's hover
earth_tech.tech_level_n: Tech level {level}
# the popup of an upgrade that waits for a pick, before its choices
earth_tech.pick_one_of: Pick one:
# an upgrade's popup
earth_tech.upgrade_reached: Upgrade reached · {track}
# where its points come from
earth_tech.from_earth: Earth's own
earth_tech.fund_commands: Fund commands
# a heading
earth_tech.other_income: Other income
# the scale's label
earth_tech.tech_level: Tech level
# a track's state for a screen reader
earth_tech.not_ticked: not ticked
# a section
earth_tech.by_track: By track
# By track, the last row
earth_tech.all_tracks: All tracks
# an upgrade by its place
earth_tech.next_upgrade: {track} Tech level {level}, {name}
# the time to an upgrade
earth_tech.time_to_go: {time} to go
# an upgrade's hover
earth_tech.reached_on: Reached {date}
earth_tech.picked_on: · picked {name} {date}
# a card's and a list row's name; its system card's picture
adversaries.name_speculators: Speculators
adversaries.name_atlas: ATLAS
# the swarm's card
adversaries.intel_rank: {intel} rank {rank}: the arrival's ships are {strength} as strong against human ships
adversaries.scout_intel: Each scout here raises the swarm's intel every day; each intel rank makes the arrival's ships stronger against human ships.
adversaries.scout_most: At most {most} can be here at once, and each stays until it is destroyed.
# Right column, Adversaries (hover)
adversaries.open_space: Open Space
adversaries.open: Open Adversaries
# side cards, once the wave has come again (timeline 1)
arrival.strength_group: Our fleet's combined strength as the battle began against this group's: an estimate.
# side cards, under the strength of a group after the first (timeline 1): the first group's strength and how many times as strong this one is
arrival.stronger: ({base} × {mult} stronger)
# side cards, after the number of the wave Earth fell on
arrival.of_waves: of {waves}
# a wave's result (after its year); {wave}: first, second or third
arrival.fleet_gone: The {wave} wave destroyed your fleet
# a wave's result with no fleet (after its year); {wave}: first, second or third
arrival.no_ships: The {wave} wave met no ships
# a wave's result: the wave
arrival.first: first
arrival.second: second
arrival.third: third
# the screen's title, after its year, from the second wave on
arrival.wave_title: wave {wave}
# a wave that can't be replayed; {why}: the reason
arrival.no_replay: {year} · wave {wave}: {why}
# Space, the battle, the swarm's card while its next group is on the way (timeline 1)
arrival.regroup: More of the swarm arrives in {seconds} s
  # FIXED, Matt's words, leave as is: his words, exactly (Dec 30; 609)
# Space, the battle, a card
arrival.our_ships: Our ships
# Space, the battle, after a count
arrival.of_left: of {count} left
# Space, the battle, a card; also the battle summary
arrival.the_swarm: The swarm
# Space, the battle, after the last wave's number
arrival.the_resonator: : the Resonator
# Space, the battle, its end
arrival.earth_falls: Earth falls
arrival.resonator_destroyed: Resonator destroyed
# Space, the battle, its end; also Recent Activity
arrival.wave_beaten: Wave {wave} beaten
# Space, the battle, over the scene
arrival.wave_of: Wave {wave} of {waves}
arrival.wave_gone: Wave destroyed
arrival.next_wave_title: Next wave
arrival.incoming: {count} incoming
# The fleet mix strip (Projects, over the Ships cards), its heading: the fleet's combined strength
fleet.strength: Strength {strength}
# The fleet mix strip, its heading while Earth's shipyards have ships under construction
fleet.strength_building: Strength {strength} with ships being built
# The fleet mix strip, its heading with no ship
fleet.none: Earth has no warships yet
# The fleet mix strip, after its heading, and Space's strength card, over the fleet's colors; {colors}: one or two colors
fleet.short: short of {colors}
# Between two colors in a sentence
fleet.and: and
# The fleet mix strip (Projects, over the Ships cards; Space) (hover); also Space's battle ahead, the fleet's combined strength (hover)
fleet.rule: The three colors combine into one strength. An uneven fleet is worth less than an even one, so ships of its weakest color add the most.
# The fleet mix strip (Projects, over the Ships cards; Space) (hover), after the rule
fleet.built: Ships under construction are counted here.
# The fleet mix strip (Projects, over the Ships cards; Space) (hover), with a ship of no color (Picket, AEGIS) in the fleet
fleet.rule_no_color: A ship with no color counts for {percent} of a colored one, spread evenly over the three colors.
# The fleet mix strip (hover), a line for each color: its strength
fleet.split: {color}: Earth's {earth}, yours {yours}
# The fleet mix strip (hover), its last line
fleet.next: Earth's shipyards build a {ship} next.
# A ship's card, after its color
fleet.light: light
fleet.heavy: heavy
# A ship's card, a tag while the fleet has the least of its color
fleet.needed: Most needed
# A ship's card; also a ship's hover on the battle and Space screens
fleet.beats: Beats {strong}s, weak to {weak}s
# A ship's card (hover)
fleet.damage: This ship does {up} damage to {strong}s and {down} to {weak}s.
# A wave's makeup (hover)
fleet.beaten_by: {color} ships beat {type}s.
# A wave's makeup (hover), a type no color beats
fleet.neutral: No color beats the {type}.
# under the battle's status while it runs
space.between_waves: You can't retire now. Between waves every ship mends its whole hull in {repair}; the waves come {gap} apart. Earth falls if Earth's fleet is wiped out; the Resonator comes in wave {waves}.
# the arrival's card: how the last wave ended
space.wave_won: beaten
space.wave_lost: lost
# the arrival's card
space.arrives: The swarm arrives in {year} in {waves} waves; the Resonator comes in the last. Earth falls if Earth's fleet is wiped out.
space.scouts_so_far: This timeline: {arrived} scouts came in {waves} {flights}, {destroyed} destroyed.
# the shipyards' card, once the alert level is full (in place of the full output)
space.alert_is_full: The alert level is full, so the shipyards run at full output.
# the shipyards' card
space.output_now: Times the alert level ({alert}): {output} a year go to the shipyards.
space.build_times: Build times in years: {times}. A new keel is laid whenever production can fund another.
space.earth_builds: Earth's yards split their ship points evenly between these types: {ships}.{more}
# the shipyards' card, after the types Earth's yards build, while an Earth Tech row can still open another
space.earth_builds_more: Earth Tech opens more.
# the shipyards' card: ship points from retired runs' last credits
space.last_credits: Your last credits gave the shipyards {total} {ship_points} this timeline, with {left} unspent. Each day they top up the ships under construction, the oldest first.
# the shipyards' card
space.ships_fight: The ships pick their scouts themselves, and each stays on its scout until it is destroyed.
# the shipyards' card, under a ship being built that takes longer than its build time
space.slowed: Slowed: the yards can't fund it at full speed.
# the shipyards' card, under the fleet while it has light ships
space.wings: Each light ship flies as a wing of several craft.
# the fleet's card
space.strength_help: An estimate from each ship's fire and the hull it has now, combined over the three colors
# the strength and intel card
space.intel_rank: Swarm intel rank {rank} ({strength} strength): {net} a day from {count} {scouts}{jammer}.
space.strength_estimate: Strength is an estimate from each ship's hull and fire, combined over the fleet's three colors. Our ships count at the hull they have now; the next wave's strength grows with the swarm's intel.
space.swarm_strength: The arrival's ships: {strength} strength from intel rank {rank}
space.intel_more: {intel} Each intel rank makes every ship of the arrival {each} as strong against ours. It adds no ships.
# the first of its two views' buttons
space.tab_watch: Watch
# the second of its two views' buttons
space.tab_ahead: Battle ahead
# the strength and intel card, the next wave's strength
space.wave_known: Wave {wave} ≈ {strength}
# the battle and the battle ahead: after a wave's strength that intel has raised, on the line below where there is no room
space.from_intel: ({base} × {mult} from intel)
# over a scout that warships are fighting; {hull}: a percent
space.scout_label: {name} #{number} · {hull}
# a scout's row, its hull's bar
space.scout_hull: hull {percent} · {hull} / {max}
# a scout's row (hover): the flight it came in
space.scout_flight: Flight {wave}.
# a scout's row
space.scouts_some: Each one feeds the swarm intel every day until it is destroyed.
# the scouts gone, after the scout's number
space.scout_destroyed: destroyed in {year}, after {time}
# the countdown
space.to_wave: {time} to wave {wave} · {year}
space.until_arrival: {time} until arrival · {year}
space.the_arrival: The arrival
# the shipyard card
space.ship_building: ship building
space.ships_building: ships building
# a card
space.matchup: Strength matchup
# the strength card
space.our_fleet: Our fleet {strength}
# the strength card, while Earth's shipyards have ships under construction
space.our_fleet_building: Our fleet {strength}, {total} with ships being built
# the strength card, under the fleet's three colors while they are uneven
space.uneven: Uneven colors lower the total.
# a card
space.intel_title: Swarm: intel
space.scouts_here: Scouts here
# Swarm: intel, a part
space.scouts_count: {count} {scouts} here
# the fleet
space.ships_fighting: {ships} fighting
# help card, on hover: Programs view
term_help.variables: A variable is a named value that all your programs share: a number, the name of an ideology, a resource, or a project, or a text in quotes, such as "build ships". A line such as var RESERVE = 3000 at the top of a program creates it and gives the value it starts with. A line such as RESERVE = 5000 changes it, so one program can steer the others. The Lasts column says how long a variable keeps its value.
# help card, on hover: Space
term_help.intel: The swarm's scouts learn about Earth every day they are here. The more they learn, the stronger the arrival's ships become.
# what each action does
atlas.does_land_tax: takes a share of every credit you earn
# right above his next action
atlas.now_title: Happening now
  # FIXED, Matt's words, leave as is: his words (Dec 30; 609)
# Happening now: one action's effect ({size}: a percent off; {of}: a row below; {amount}: the row after)
atlas.now: {action}: {size} {of}{amount}, fading, gone in {time}
# Happening now: what it took over the last full day
atlas.now_amount: (−{amount} {resource} a day)
# Happening now: what Land tax cuts
atlas.now_land_tax: credits earned
# Happening now: what Grid disruption cuts
atlas.now_grid: energy output
# Happening now: what Lunar fracking cuts
atlas.now_fracking: regolith output
# Happening now, with no effect under way
atlas.now_none: Nothing right now.
  # FIXED, Matt's words, leave as is: his words (Dec 30; 609)
# what he does
atlas.land_tax: Land tax
  # FIXED, Matt's words, leave as is: he approved it word for word (Dec 30; 594)
atlas.grid_disruption: Grid disruption
atlas.lunar_fracking: Lunar fracking
# one spike ahead
atlas.spike: {action}, {when}: {size}{full}, gone in {time}
# its chart for a screen reader, with no spike
atlas.nothing_ahead: nothing ahead
# The battle summary, the fleet's bar
battle.your_fleet: Your fleet
# The battle summary, each column's last row
battle.total: Total
# A wave's name before its strength: the battle summary, Space's breakdown, under Busy Skies' bar
battle.wave_row: Wave {wave}
# The battle summary, a row below zero: strength lost to hull not yet repaired
battle.row_hull: Damaged hulls
# The battle summary, the damaged hulls row (hover)
battle.row_hull_help: Your ships began this wave at {hull} of their full strength, after the last one.
# The battle summary, the swarm's last row: every further group that came (timeline 1's first wave)
battle.row_reinforcements: Reinforcements
  # FIXED, Matt's words, leave as is: his word (Dec 30; 605)
# The battle summary, the reinforcements row (hover), under their ships by type
battle.row_reinforcements_help: Each group was {percent} stronger than the one before it.
# The battle summary, the intel rank's row (hover)
battle.intel_rank_help: The swarm's intel makes every ship of its wave {mult} as strong.
# The battle summary, under the bars: how the wave looked beforehand
battle.looked_clear: This looked like a clear win, with about {left} strength left.
# The battle summary, under the bars: how the wave looked beforehand, with some strength expected to be left
battle.looked_close: This looked too close to call, with about {left} strength left if you won.
# The battle summary, under the bars: how the wave looked beforehand, with none expected to be left
battle.looked_even: This looked too close to call.
# The battle summary, under the bars: how the wave looked beforehand
battle.looked_lost: This looked likely to be lost.
# The battle summary, before why a wave was lost
battle.why: Why
# The battle summary, why a wave was lost
battle.why_intel_even: Without its intel, the swarm would have been an even match for your fleet.
battle.why_intel_weaker: Without its intel, the swarm would have been weaker than your fleet.
battle.why_hull: Your ships came in damaged. At full hull they would have matched the swarm.
# The battle summary, a row below zero: strength lost because the fleet's colors were uneven
battle.row_mix: Uneven colors
# The battle summary, the uneven colors row (hover); {colors}: a color, or two joined by "and"; under it, the fleet's strength in each color
battle.row_mix_help: Your fleet was short of {colors}, so its colors combined to {percent} of what an even fleet's would.
# The battle summary, the uneven colors row (hover), with no one color short: most ships had none (Picket, AEGIS)
battle.row_mix_help_none: Too few of your ships had a color, so your fleet was worth {percent} of an even one.
# The battle summary, why a wave was lost; {colors}: a color, or two joined by "and"
battle.why_mix: Your fleet was short of {colors}. The same strength in even colors would have matched the swarm.
# The battle summary, why a wave was lost, with no one color short
battle.why_mix_none: Too few of your ships had a color. The same strength in even colors would have matched the swarm.
# The battle summary, what would help, with no one color short
battle.help_mix_none: Ships with a color: even colors would have added {points}
# The battle summary, what would help; {colors}: a color, or two joined by "and"
battle.help_mix: More {colors}: even colors would have added {points}
# The battle summary, why a wave was lost, no intel behind it
battle.why_few: You had too few ships for this wave.
# The battle summary, why a wave was lost, with intel behind it
battle.why_few_intel: You had too few ships: the swarm would have been stronger even without its intel.
# The battle summary, why a wave was lost with no fleet
battle.why_none: You had no ships to meet this wave.
# The battle summary, why a wave was lost
battle.why_chance: Your fleet was stronger and still lost, because strength is only an estimate.
# The battle summary, why a wave was lost, when it came again before the fleet was gone (timeline 1's first wave)
battle.why_reinforcements: More of the swarm arrived than your fleet could stop.
  # FIXED, Matt's words, leave as is: his words (Dec 30; 605, 609)
# The battle summary, a list's title after a loss
battle.would_help: What would help
# The battle summary, over what would help
battle.short: You were {points} {word} short of an even fight.
# The battle summary, what would help
battle.help_ships: More ships: about {count} more like yours
# The battle summary, what would help, after a loss while ahead
battle.help_ships_each: More ships: each one like yours adds about {points}
# The battle summary, what would help, with no fleet
battle.help_ships_none: More ships: you had none
# The battle summary, what would help; {more}: a sentence on another way, or nothing
battle.help_intel: Less swarm intel: it added {points}. Destroy scouts faster.{more}
# The battle summary, what would help, after the intel line
battle.help_intel_jammer: The Swarm Jammer lowers intel too.
battle.help_intel_talent: A Vigilance talent slows intel too.
battle.help_intel_both: The Swarm Jammer and a Vigilance talent help too.
# The battle summary, what would help
battle.help_ship_tech: Ship tech: up to +{points} more in a timeline
battle.help_shipyards: Shipyard output: up to +{points} more, with the Earth Tech upgrades you hadn't reached held all timeline
battle.help_alert: Alert level: up to +{points} more, kept full all timeline
# The battle summary, after a loss
battle.unspent: You still held {credits} credits.
# The battle summary, a folded section's title
battle.built_by: What built your fleet
# The battle summary, a row
battle.ship_tech: Ship tech
# The battle summary, a row, the intel rank unknown
battle.intel_strength: Intel: {mult}
# The battle summary, a row
battle.intel_rank: Intel rank {rank}: {mult}
# The battle, a ship type's fire
battle.flak: flak at {targets}
battle.missiles: missiles at {targets}
# how they leave
speculators.leave: {share} of the speculators on each market leave every day.{engines} {last}
# how they leave ({least}: "1 speculator")
speculators.last_leave: Once less than {least} is left on a market, the rest leaves too.
# Adversaries, the speculators' and ATLAS's cards
speculators.drawn_by: Drawn by
# A term's hover card, its title; also Space
term_name.alert: Alert level
term_name.shipyard: Shipyard output
# A term's hover card, its title
term_name.fleet: Fleet strength
