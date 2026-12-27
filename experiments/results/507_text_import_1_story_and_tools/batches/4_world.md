[earth_tech_tracks]
# the track's card: what each node reached adds
industry.lever.text: Shipyard output +2%
# the track's card, under its name
industry.description: Earth's scientists work on factories and mines. This track's upgrades cover output, energy and the warship yards.
# the track's card: what each node reached adds
space.lever.text: Warships fight 2% harder
# the track's card, under its name
space.description: Earth's scientists work on the fleet and the launchers. This track's upgrades cover warship types and ship tech (the combat track), cargo and what a launch pays.
# the track's card: what each node reached adds
society.lever.text: Alert level rises 2% faster
# the track's card, under its name
society.description: Earth's scientists study people and politics. This track's upgrades cover boredom, ideology and the markets.
# the track's card: what each node reached adds
fringe.lever.text: The swarm's intel grows 4% slower
# the track's card, under its name
fringe.description: Dr. Quinn's research group works on science humanity can do but shouldn't trust. The Fringe track grows only from Focus, the Earth Tech you direct to it and the Fringe Institute project.
[earth_tech .description]
# a node's hover card
electrochemistry: Pick one.
electrochemistry.parts.fuel_cell_array_tech: Earth's chemists share their fuel cells.
overclocking: Earth's engineers share how to run machines past their ratings.
tender_yards: Earth's yards build Tenders (repair and flak).
industry_cooling: Pick one.
industry_cooling.parts.superconductive_data_center_tech: You build each Cryo Data Center in a permanently shadowed crater.
industry_axiom: The Axiom lasts until the timeline ends.
dreadnought_yards: Earth's yards build Dreadnoughts (big: laser, railgun, flak).
fusion_plant_tech: Igniting one takes a burst of energy, so build Batteries first.
lava_tube_vaults: You seal a lava tube and store your goods inside it.
mass_driver_tech: A long rail launches cargo without pads or propellant.
hornet_yards: Earth's yards build Hornets (missile pods).
space_launch: Pick one.
space_axiom: The Axiom lasts until the timeline ends.
ranger_yards: Earth's yards build Rangers (railguns).
aegis_program: As this track's capstone, Earth's yards plan humanity's one supership, worth several Dreadnoughts in the battle.
artificial_cognition_tech: Scientists around the world start to investigate the connection between AI and consciousness. The Artificial Cognition project unlocks the Cortex.
meditation_garden_tech: Pick one.
meditation_garden_tech.parts.meditation_garden_build: You set aside a quiet place to let your mind wander.
carrier_yards: Earth's yards build Carriers (big: missiles and flak).
society_axiom: The Axiom lasts until the timeline ends.
ark_yards: Earth's yards build Arks (big: repair and flak).
fringe_first: Pick one.
fringe_first.parts.fringe_institute_charter: Dr. Quinn's group asks for a lab of its own.
dream_research: Dream relieves 50% more boredom and costs twice the Helium-3.
fringe_axiom_1: The Axiom lasts until the timeline ends.
fringe_axiom_2: The Axiom lasts until the timeline ends.
swarm_jammer_design: Dr. Quinn's group designs a device that feeds the swarm's scouts noise.
[panels .text]
# header
ideologies.intro: Funding a faction raises its rank but costs standing with the other two.
# a body line under the header while Earth Tech's Unity is held
ideologies.intro_unity: While you hold Unity, that cost in standing is cut to {pct}.
# a faction column's effects at rank 0
ideologies.no_effect: This faction gives you nothing yet.
# the checkbox in the header that adds each column's score change by source, the per-fund rates and every formula
ideologies.breakdown: Show score breakdown
# an effect line: Insight yield ({m}: ×1.20)
ideologies.effect_insight: Introspect makes {m} Insight.
# an effect line: the multiplier on Focus and Active Earth Tech ({m}: ×1.20)
ideologies.effect_active: Focus and the Earth Tech you send yourself count {m}.
# an effect line: Earth Tech Focus ({pct}: 30%)
ideologies.effect_focus: Your ranks add {pct} of the Earth Tech that Earth's scientists make on their own to the tracks you tick.
# an effect line: the alert level's daily rise ({n}: 0.5)
ideologies.effect_concern: The alert level rises {n} a day faster.
# an effect line: the fade while retired ({years}: its half-life in years, one decimal)
ideologies.effect_fade: While you are retired, every faction's score fades, halving every {years} years.
# a column's per-fund loss, the hover's last line when 'record' is one of its factors
ideologies.record_hint: This faction's timeline record softens what funding the others takes from it.
# an effect line: Cortex talents on the fade ({m}: ×0.50)
ideologies.effect_fade_talent: Your Cortex talents make that fade {m}.
# an effect line: a building's boredom cap ({building}: its name, plural)
ideologies.effect_cap: Your {building} raise your boredom cap {m}.
# an effect line: a command's boredom relief ({command}: its name)
ideologies.effect_relief: {command} eases {m} as much boredom.
# an effect line: the Science a command makes ({command}: its name; {m}: ×1.61)
ideologies.effect_output: {command} makes {m} Science.
# with no timeline running
earth_tech.inactive: Earth Tech starts with the calendar: no timeline is running yet.
# Directed by you, its last line, with two or more tracks taking it (the ticked ones; every open one with none ticked)
earth_tech.targets: The Earth Tech you direct is split evenly between {tracks}.
# Directed by you, its last line, with one track taking it
earth_tech.target_one: The Earth Tech you direct all goes to {tracks}.
# a track with no upgrades
earth_tech.no_upgrades: This track has no upgrades yet.
# the folded By track section, above its table
earth_tech.breakdown: Each track gains this much Earth Tech a day from each source, as things stand for the next day.
# the swarm's card, under its name
adversaries.swarm: The swarm's unarmed ships watch Earth and learn how humanity fights.
# The arrival's battle screen, beside its Skip button
arrival.fights_alone: The fleet fights alone; the base works on.
# The arrival's battle screen beside Skip, in a timeline's last wave (a fall or the Resonator destroyed: the calendar waits)
arrival.fights_alone_fall: The fleet fights alone; the base waits.
# before any scout this timeline
space.no_scout: No scout has come this timeline.
# under the swarm's intel bar
space.intel: Each scout here adds {amount} a day to the swarm's intel.
# under the battle's status while it runs
space.between_waves: You can't retire now. Between waves every ship mends its whole hull in {repair}; the waves come {gap} apart. Earth falls if Earth's fleet is wiped out, or if a wave is still undecided at the battle's time limit; the Resonator comes in wave {waves}.
# header
adversaries.intro: See who has noticed you and what you can do about it.
earth_tech.intro: Your science and choices steer what Earth's scientists build next.
space.intro: Watch Earth's fleet and the swarm's ships side by side.
# help card, on hover: Launch Pads, Markets
term_help.demand: Earth's buyers pay more for a good when demand for it is high. Each launch of a good lowers its demand level, which then drifts back to its usual value day by day. The market also swings demand up and down.
# help card, on hover: Adversaries
term_help.strength_atlas: ATLAS's strength comes from how much land you own. Once you own enough for him to notice, he acts every six months. The more land you own when one action lands, the stronger and longer the next one is, and the more Insight he asks for it. Paying him that Insight makes the action weaker.
# help card, on hover: Earth Tech
term_help.focus: You steer this share of the Earth Tech that Earth's scientists make on their own toward the tracks you tick.
# help card, on hover: Programs view
term_help.variables: Every program tab shares this named value: a number, or the name of an ideology, a resource or a project. A line such as RESERVE = 3000 changes it, so one program can steer the others.
# help card, on hover: Space
term_help.alert: Earth's governments build more warships as the alert level rises. The alert level starts each timeline at 0. The Deep Space Telescope raises it every day. Each Nationalist rank raises it too, but only while you are playing a run. Each scout near Earth raises it faster still.
term_help.shipyard: Earth's shipyards build warships at this rate now: their full output times the alert level.
term_help.intel: The swarm's scouts learn about Earth every day they are here. The more they learn, the stronger every swarm ship becomes.
# help card, on hover: Space, battles
term_help.fleet: Earth's fleet is likely to win when it is clearly stronger than the wave it faces.
# the swarm's card
adversaries.scouts_title: The swarm's scouts
adversaries.intel_rank: {intel} rank {rank}: swarm ships {strength} against human ships
adversaries.scout_flights: In flights on the calendar, from {year} until the arrival.
adversaries.what_they_do: What they do
adversaries.scout_intel: Each scout here raises the swarm's intel every day; each intel rank makes swarm ships stronger against human ships, the arrival's included.
adversaries.scout_escape: A scout that isn't destroyed within {years} years teleports away.
adversaries.scout_hunt: Build warships earlier in the timeline. Earth's warships hunt them on their own (see {space}).
# a list row's countdown (hover)
adversaries.wave_days: Days to their next wave
adversaries.action_days: Days to his next action
# Continue (hover)
arrival.skip: Skip to the result and go on
# the screen's name (for screen readers)
arrival.title: The battle at the arrival
# side cards
arrival.strength: Our fleet's combined strength against the wave's, as it began: an estimate.
arrival.waves_to_come: Waves to come
arrival.fell_on: Earth fell on wave {wave}{of}.
arrival.this_wave_of: This is wave {wave} of {waves}{resonator}.
arrival.this_wave: This is wave {wave}.
# a wave's result (after its year)
arrival.undecided: wave {wave} of {waves}: still undecided at the battle's time limit, and Earth falls
arrival.fleet_gone: wave {wave} of {waves}: the fleet is gone
arrival.ships_left: {left} of {ships} ships left{next}
arrival.next_wave: · wave {wave} comes on the calendar
# before it starts
arrival.arrives: the swarm arrives
# what each action does
atlas.does_land_rush: land costs more
atlas.does_grid: takes a share of your energy output every day
atlas.does_fracking: cuts the regolith your buildings make
# Adversaries, ATLAS's card
atlas.who: A rival mining AI driven purely to maximize returns.
atlas.who_noticed: He has judged you a rival big enough to get in the way.
atlas.noticed: He noticed you this timeline. You own {land} land.
atlas.notices: He notices you once you own more than {notice} land in a timeline (now {land}).
atlas.next_action: Next action in {time}
atlas.strength: Land you own past {from}, once he has noticed you. Land past {to} makes him no stronger.
atlas.what_he_does: What he does
atlas.asks_nothing: ATLAS asks nothing for now.
atlas.asks_nothing_land: You owned too little land when he chose his next action, so it will do nothing.
atlas.paid_off: ATLAS is paid off: he has all {price} Insight he wanted, and his next action is {cut} less effective. All new Insight is yours until he names his next price.
atlas.wants: ATLAS wants {price} fresh Insight before his next action. Paid in full, that action is {cut} less effective.
atlas.paid_so_far: Paid so far: {paid} of {price} ({cut} less effective). {pace}
atlas.pace_none: He acts before any more Insight comes in.
atlas.pace: About {per_day} a day would cover it.
atlas.share: Share of new Insight for ATLAS: {share}
atlas.share_label: Share of new Insight for ATLAS
atlas.unpaid: {icon} with nothing paid
# a ship with no weapons
battle.no_weapons: no weapons: it watches
# what would help most
battle.help_alert: Raise the alert level: it stood at {alert} on the battle's day, and a full alert runs the shipyards {times} as fast.
battle.help_alert_none: Raise the alert level: the shipyards stood idle (alert level 0%), so no ship was built for this wave.
battle.help_output: Build up shipyard output (Industry track, Total Mobilization, shipments): its multiplier was {now}, and this timeline could reach {most}.
battle.help_tech: Raise ship tech (the Aerospace track): {now} now, and this timeline could reach {most}.
# why a wave was lost
battle.lost_few: Too few ships: before ship tech and intel the fleet counted {ours} against the wave's {theirs}.
battle.lost_hurt: Ships came in hurt: the fleet began with {hull} of its full strength after the last wave.
battle.lost_strength: Outmatched ship for ship: our combat strength {ours} against the swarm's {theirs} from intel.
battle.lost_intel: Intel's reinforcements: {count} extra {units} the scouts' intel brought.
battle.lost_odds: Ahead on the estimate, yet lost: the odds left that chance, and a mix's counters and reach can swing a fight past the average worth the estimate gives each type.
# a row's label
battle.fleet_ships: {count} {ships}, at full hull
battle.hull_carried: Hull carried in
battle.built_by: What built the fleet
battle.full_output: Full shipyard output a year
battle.wave_strength: Wave strength (threat)
battle.swarm_strength: The swarm's own strength
# Programs, a Focus line's hover card
earth_tech.focus_card: Ticks {name} and unticks every other track: all the Earth Tech you direct goes to it.
earth_tech.focus_line: This line ticks {name} and unticks every other track.
# Programs, a Pick line's hover card
earth_tech.pick_done: Picked already this timeline: the line is done.
earth_tech.pick_waits: Reached: waits for a pick.
earth_tech.pick_not_reached: Not reached yet: the line does nothing until it is.
# when a node is reached
earth_tech.eta_never: never at this rate
earth_tech.eta_not_growing: not growing now
# the day's total (hover)
earth_tech.total: {own} Earth's own + {directed} directed by you
# the breakdown card
earth_tech.nothing_reaches: Nothing reaches it now.
earth_tech.directed_mult: What you direct (Focus, the funnel and your Proving Grounds) counts {mult}: +{per_rank} per positive Rationalist rank, and a Cortex Theorem's part per positive rank on any faction. The rates shown here include it; the rest of Earth's own research and a track's own project are not multiplied.
earth_tech.own_title: Earth's own research
earth_tech.own: Earth's scientists make {amount}{between}.
earth_tech.own_between: , distributing their research between {tracks}
earth_tech.directed_title: Directed by you
earth_tech.focus_share: of Earth’s own research goes to the tracks you tick.
earth_tech.focus_none: You tick no track, so it goes nowhere.
earth_tech.focus_record: Your Earth Tech record: {share}
earth_tech.focus_no_record: No record yet.
earth_tech.focus_per_rank: +{per_rank} per positive ideology rank
earth_tech.funnel_label: Share of your science sent to Earth
earth_tech.funnel: of your science becomes Earth Tech, one for one.
earth_tech.no_proving_grounds: Proving Grounds: none built
earth_tech.sent: Sent this timeline: {made}
earth_tech.no_open_track: no open track
# a track's card
earth_tech.each_node: Each node reached: {effect}
earth_tech.fringe_grows: Grows only from Focus, its own project and the Earth Tech you direct.
# the level column
earth_tech.levels: Each Tech level and the points a track reaches it at, the same on every track
earth_tech.level: Tech level {level}: {points} points
earth_tech.points_to_reach: Points to reach
earth_tech.level_empty: Tech level {level}: empty
# a track's checkbox (hover)
earth_tech.ticked: Ticked: it gets the Earth Tech you direct and Focus. Click to untick.
earth_tech.unticked: Click to tick: the Earth Tech you direct and Focus go to the ticked tracks.
# a node's hover card
earth_tech.seen_in_note: seen in timeline {timeline}
earth_tech.a_pick: a pick of two
earth_tech.track_locked: {why}: its points start when it opens.
earth_tech.pick_one: Reached: pick one. The choice holds for this timeline; until you pick, this row gives nothing ({track}'s later upgrades go on).
earth_tech.pick_click: Click to pick {name}. It holds for this timeline.
earth_tech.pick_not_taken: Not picked: the choice holds for this timeline.
earth_tech.reached: Reached: on for the rest of this timeline.
earth_tech.to_go: {track} · {level} · {time} · {points} points to go
earth_tech.seen_in: Seen in timeline {timeline}
# a column's figures (hovers)
ideologies.score_change: This faction's score started this run at {start} and stands at {score}
ideologies.math_price: Price ÷ m (a building's next copy, a research's science), m = {m} = {factor}: × {value}, rounded to whole units
ideologies.math_passive: Milestone passive: on while this faction's rank is {rank} or more
ideologies.math_focus: {step} × {rank} positive {ranks} over all three factions = {value} (at most 100%)
ideologies.math_alert: {step} a day × rank {rank}{growth} = {value}: a higher alert level runs the shipyards nearer their full output
ideologies.math_alert_growth: × {factor} (alert level growth: Cortex talents, Society's track passive)
ideologies.math_half_life: Half-life {step} days × {factor} = {days} days: each day away, every score × 0.5^(1 ÷ {days_again})
ideologies.math_loss: Each day away, the score lost (1 − 0.5^(1 ÷ half-life)) × {value}
ideologies.modifier: This is the faction's modifier now: its tagged buildings cost ÷ this, and its boredom tool works × this.
# a faction's card
ideologies.next_rank: score {score} · next rank at {sign}{next}
ideologies.career_best: Career best rank: {rank}
# the arrival's card
space.wave_result: Wave {wave} of {waves} {outcome} in {time}.
space.swarm_here: The swarm is here.
space.arrives: The swarm arrives in {year} in {waves} waves; the Resonator comes in the last. Earth falls if its fleet is wiped out, or if a wave is still undecided at the battle's time limit.
space.scouts_so_far: This timeline: {arrived} scouts came in {waves} {flights}, {destroyed} destroyed, {escaped} teleported away.
space.swarm_here_now: The swarm is here · {days}
# the alert level's card
space.alert_none: Earth isn't worried yet: its alert level hasn't started.
space.alert_runs: The shipyards run at {share} of their output.
space.alert_built_by: What built it so far:
space.alert_total: {alert} of {max}. It never falls, and it starts over when a timeline ends.
space.alert_full: Full: it rises no further.
space.alert_rises: It rises +{per_day} a day:
space.alert_built_total: What built the {alert} so far:
space.alert_bar: Alert {alert} · shipyards at {output} output
space.alert_bar_none: Alert not started: Earth isn't worried yet
# the shipyards' card
space.points_a_year: ship points a year
space.full_output: Full output of {points} a year, times the alert level.
space.full_output_total: Full output a year
space.output_grows: It grows {production_growth_per_year} a year by the calendar.
space.output_now: Times the alert level ({alert}): {output} a year go to the shipyards. Industry's track passive, Total Mobilization, the launches and a Cortex talent multiply it at once.
space.build_times: Each type has its own build time ({times} years); a new keel is laid whenever production can fund another.
space.earth_builds: Earth builds: {ships} (Earth Tech opens more types); each new ship is drawn from them, cheap ones more often.
space.next_keel: Next keel: {ship}, laid once the unspent points (now {points}) cover its first day's draw of {per_day}, after the ships already building take theirs.
space.mending: {ships} {are} mending after the last wave.
space.ships_fight: The ships pick their targets themselves and fight only where they are.
# the fleet's card
space.none_launched: None launched yet.
space.strength_help: An estimate: each ship's hull and fire, at the hull it has now, times its type's measured worth
# the strength and intel card
space.intel_rank: Swarm intel rank {rank}: {sign}{net} a day from {count} {scouts}{jammer}.
space.intel_jammer: and the Swarm Jammer
space.strength_estimate: Strength is an estimate: each ship's √(hull × fire) times its type's measured worth (which folds in counters, reach and pairs), summed at its side's multiplier; a wave's is times its threat. Our ships count at the hull they have now (damage carries between waves); the next wave's grows with intel.
space.our_strength: Our ships: combat strength {strength}, Earth's base times ship tech (Aerospace track) {tech}
space.swarm_strength: Swarm ships: {arrival} at the arrival, its own strength times intel rank {rank}'s {strength}
space.ship_tech: Ship tech, on hull and fire
space.no_ship_tech: No ship tech yet: each row the Aerospace track reaches raises it.
space.intel_more: {intel} Each intel rank multiplies the swarm's hull and fire against our ships; ship tech multiplies ours.
space.intel_bar: intel {intel} / {next_rank_at} to rank {rank}
# a scout's row
space.on_the_way: {count} on the way
space.fighting: {count} {warships} fighting it: {damage} hull a day.
space.nobody_fighting: No warship fighting it now.
space.teleports: teleports away in {time}
space.scouts_none: None now. Each scout here feeds the swarm intel every day.
space.scouts_some: Each one feeds the swarm intel every day until destroyed or gone.
# Adversaries, the speculators' card
speculators.engines: Each working Arbitrage Engine removes speculators from every market each day.
speculators.analysis: Speculator Analysis makes each Arbitrage Engine remove more speculators.
speculators.who: Earth's speculators have learned that your money moves markets, and they want a piece of all of it.
speculators.next_wave: Next wave in {time}
speculators.from_credits: The credits you earn.
speculators.per_credits: One speculator comes for every {credits} of them{talents}.
speculators.before_talents: , before your talents make the wave smaller
speculators.more_you_earn: The more you earn, the bigger the next wave.
speculators.what_they_do: What they do
speculators.wave_every: A wave comes every {time}. Some of it goes to every market, and more goes to the goods whose launches have paid you most since the last wave.
speculators.crowd_effect: The more speculators are on a market, the less its good pays.
speculators.how_they_leave: How they leave
# A market's speculators (Adversaries, Launch Pads)
speculators.none_on: No speculators are on {good}.
speculators.no_cut: {speculators} {are} on {good}, without lowering its price today.
speculators.cut: {speculators} {cut} the price of {good} by {share}.
# the next wave with Threat Forecasting
speculators.so_far: so far this run
speculators.past_years: in the past {years}
speculators.wave_from: from the {credits} credits you earned {since}
speculators.wave_talents: Your talents make it {share} smaller.
speculators.wave_today: Today it would bring {size}, {from}.{talents}
speculators.wave_small: Today it would be too small to land: {size}, {from}. A wave needs at least {min}.{talents}
# how they leave
speculators.engines_remove: Your working Arbitrage Engines remove {amount} more from each market a day.
speculators.leave: {share} of the speculators on each market leave every day.{engines}
speculators.promote: Each time you promote a good, {amount} speculators leave its market.
# Recent Activity, a wave of speculators (the name of a good follows)
speculators.arrived: A wave of {size} speculators arrived, {most} of them on
# ATLAS's card, an action's effect while it lasts (after the effect)
atlas.effect_now: (now {size}, gone in {days})
# ATLAS's timeline, an action's hover: its effect had you paid nothing
atlas.nothing_paid: ({full} with nothing paid)
# the ending when Earth falls
arrival.no_fleet: No fleet: nothing met the first wave
arrival.wave_destroyed: Wave {wave} of {waves} · {percent}% of it destroyed · {seconds} s
# the ending when a wave is beaten
arrival.holds: Earth holds · {seconds} s · {left} of {ships} ships left
# side readouts, Next wave (after its countdown)
arrival.sooner: sooner if this wave is cleared
# side readouts, Next wave
arrival.next_on_calendar: wave {wave}, on the calendar once this one is beaten
arrival.last_wave: none: this is the last
# side readouts, the enemy's heading
arrival.enemy_field: Enemy on the field
# side readouts, the foot line once it ends
arrival.over_at: Battle over at {seconds} s
# side readouts, the foot line
arrival.fire: Humanity dealing {dealt}/s, repairing {repaired}/s · taking {taken}/s · {seconds} s
