# Research and project cards that repeat an Earth Tech card
@ research:dream_amplifier.description | Dream relief +50%, research card
+
= Rule 13: the card prints both effects
@ projects:swarm_jammer.description | Swarm Jammer, project card
- builds a device that feeds the swarm's scouts noise
+ builds the jammer and turns it on the swarm's scouts
= Rule 22: its Earth Tech card says what the device does
# Earth Tech
[earth_tech .description]
@ dream_research | Dream relief +50%, upgrade card
+
! The upgrade only opens the research; the effect is the research's
@ industry_axiom space_axiom society_axiom fringe_axiom_1 fringe_axiom_2 | The Axiom upgrades, cards
+
= Rule 18: every upgrade lasts until the timeline ends
@ aegis_program | AEGIS, upgrade card
- As this track's capstone, Earth's yards
+ Earth's yards
= Rule 18
[earth_tech_tracks]
@ space.description | Aerospace, track card
- warship types and ship tech (the combat track), cargo
+ warship types, ship tech, cargo
= Rule 18: a design note
@ fringe.description | Fringe, track card
- The Fringe track grows only from Focus, the Earth Tech you direct to it and the Fringe Institute project.
+
= Rule 22: the same card's next line says it
[panels .text]
@ earth_tech.breakdown | By track, the line above the table
- , as things stand for the next day
+
= Wordy
@ earth_tech.each_node | A track's card, its effect
- Each node reached
+ Each upgrade reached
= Rule 18: "node" is jargon
@ earth_tech.directed_mult | Directed by you, the multiplier's hover
- Focus, the funnel and
+ Focus, the science you send and
- ; the rest of Earth's own research and a track's own project are not multiplied
+
= Rules 18 and 19: "the funnel" is jargon, and exceptions
@ earth_tech.focus_card | A Focus line with one track, hover
+ This line ticks {name} and unticks every other track, so all the Earth Tech you direct goes to it.
= Rule 15
@ earth_tech.focus_share | Directed by you, the Focus line
- Earth’s
+ Earth's
= The one curly apostrophe in the panels
# Ideologies
@ ideologies.modifier | A faction's ×m, hover
+ This is the faction's modifier now. It divides the prices of the buildings and research tagged with the faction, and multiplies what its boredom tool does.
! It divides research prices too; and "÷ this" was hard to read
# Adversaries
@ speculators.promote | Speculators, how they leave
- Each time you promote a good, {amount} speculators leave its market.
? Correct: it shows only while you hold the Rhetoric talent. Should it name the talent, as the line about Speculator Analysis does?
@ adversaries.scout_flights | The swarm's card, when its scouts come
+ They come in flights from {year} until the arrival.
= Rule 15: a fragment
@ adversaries.scout_hunt | The swarm's card, what you can do
- hunt them on their own
+ hunt the scouts on their own
= Rule 9: "them" could be the warships
@ term_help.alert | Alert level, help card
- , but only while you are playing a run
+
= Rule 19: an exception; the alert bar's own hover says it
@ atlas.who | ATLAS's card, first line
- A rival mining AI driven
+ ATLAS is a rival mining AI, driven
= Rule 15: a fragment
@ atlas.strength | ATLAS's strength
- Land past {to} makes him no stronger.
? Rule 19: a cap. Kept because it tells you when more land stops costing you.
# Space and the battle
@ space.alert_none | The alert level's card, at 0
- Earth isn't worried yet: its alert level hasn't started.
+ No one on Earth is worried yet: the alert level hasn't started.
= Rules 8 and 9
@ space.alert_bar_none | The alert bar, at 0
- Earth isn't worried yet
+ no one on Earth is worried yet
= Rule 8
@ space.arrives | The arrival's card
- Earth falls if its fleet is wiped out
+ Earth falls if Earth's fleet is wiped out
= Rule 9
@ space.earth_builds | The shipyards' card, what they build
- Earth builds: {ships} (Earth Tech opens more types); each new ship is drawn from them, cheap ones more often.
+ Earth's yards build these types, the cheap ones more often: {ships}. Earth Tech opens more.
= Rule 8; plainer
@ space.next_keel | The shipyards' card, the next keel
- , after the ships already building take theirs
+
= Rule 18
@ space.strength_estimate | Strength, hover
+ Strength is an estimate from each ship's hull, fire and type. Our ships count at the hull they have now; the next wave's strength grows with the swarm's intel.
= Rule 18: a formula
@ space.strength_help | The fleet's strength, hover
+ An estimate from each ship's type, its fire and the hull it has now
= Rule 18: a formula
@ battle.wave_strength | A lost battle's table, a row's label
- (threat)
+
= Rule 18: jargon
@ battle.lost_intel | Why a wave was lost: intel
- {count} extra {units} the scouts' intel brought
+ the scouts' intel brought {count} extra {units}
= Awkward
@ battle.lost_odds | Why a wave was lost: against the estimate
+ You were ahead on the estimate and still lost: it is an average, and some mixes of ships do better or worse than it says.
= Unclear
