"""240: writes prompts.json (gen.mjs's recipe) and labels.json (compose.py's row and option
labels) from the subject and treatment tables below, so every row shares its treatments word
for word.

    python experiments/results/240_space_art_round/make_prompts.py
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent

STYLE = {
    "preamble": "Art for a sci-fi idle game about HELIOS, an artificial intelligence that runs helium-3 mining on the Moon and later defends Earth against an alien swarm that falls on it.",
    "painterly": "Style: match the attached panel icons exactly: soft painterly game-icon rendering with gentle brush texture, clean readable shapes, smooth soft-focus shading, warm rim light, crisp silhouettes. A hand-painted illustration, never a photograph, never a photoreal 3D render, never a clean flat vector, never pixel art.",
    "black": "The background is pure flat black (#000000) everywhere outside the subject: no stars, no nebula, no glow halo spilling far beyond the subject, no ground, no shadow, no frame or border.",
    "no_text": "No readable text, letters, numbers, insignia or logos anywhere in the picture.",
    "planet": "One celestial body alone, a complete sphere centered in the frame, filling about nine tenths of the picture's width, nothing cut off at the edges. The sun is to the upper left, so the lower right falls into night. It will be shown large in a space battle screen, so it must read clearly as a big painted world, not a tiny dot.",
    "topdown": "Seen exactly from straight above (top-down, plan view, no perspective tilt), the ship pointing to the right: its nose at the right, its engines at the left. One ship alone, centered, its whole length spanning about four fifths of the picture's width, nothing cut off. It will be shown at a modest size on a dark battle map beside others, so its outline must be bold and instantly recognizable by shape alone: a clear, distinctive silhouette, a few large forms rather than fine clutter.",
    "human": "This is one of Earth's eight warship types, a family that shares one look: sleek, engineered, human-built, plausible near-future spacecraft with armor plates, panel seams, glowing engine nozzles at the back.",
    "alien": "This is one of the alien swarm's five unit types: organic and alien, grown not built, with no straight edges, no plating, no human machinery, no cockpit windows. Smooth curved chitin, membranes, tendrils and glowing internal light, like a deep-sea creature or an insect. It must look nothing like Earth's sleek engineered warships, in shape or in color.",
}

# Earth's ship treatments: one per option key, word for word in every ship row.
HUMAN_T = {
    "a": ("white hull, orange trim", "Palette: clean white and light-grey ceramic armor with orange safety trim stripes and amber running lights, blue-white engine glow, matching the attached icons' white-and-orange machinery."),
    "b": ("gunmetal with a type-color stripe", "Palette: dark naval gunmetal armor with lighter steel panel edges, and one bold accent stripe in {color} running along the hull (that color marks this ship type), blue-white engine glow."),
    "c": ("warm titanium, amber lights", "Palette: warm brushed titanium and pale bronze-grey armor, amber glass canopies and amber running lights, golden-white engine glow."),
}
# The swarm's treatments.
ALIEN_T = {
    "a": ("crimson glow, orange rim", "Palette: dark red-black glossy chitin lit from inside by glowing crimson and orange veins and cores."),
    "b": ("cyan glow (the swarm's adversary color), orange rim", "Palette: deep black-teal translucent shell lit from inside by glowing electric cyan veins and cores."),
    "c": ("violet-magenta glow, orange rim", "Palette: dark plum translucent membranes lit from inside by glowing violet and hot magenta veins and cores."),
}

# Labels for draws that didn't follow their treatment, saying what came back (read after the draw).
MISSED = {
    "hornet": {"b": "B: gunmetal, orange stripe (asked golden yellow)"},
    "dreadnought": {"b": "B: gunmetal, orange trim, no silver stripe"},
}

SHIPS = [
    # id, name, label, color word (treatment b), subject
    ("picket", "Picket", "Picket (small): flak escort", "pale cyan",
     "the Picket, a small, quick, light escort: a compact swept delta, short and nimble, with two stubby flak turret pods on its wingtips."),
    ("cutter", "Cutter", "Cutter (small): laser", "sky blue",
     "the Cutter, a small, fast laser boat: a long, very slim blade-like needle hull, narrow as a knife, a single glowing crystal laser lens at its sharp nose."),
    ("hornet", "Hornet", "Hornet (small): missile boat", "golden yellow",
     "the Hornet, a small missile boat: a short stubby wasp-like body with two fat missile racks along its flanks, rows of missile tips showing, quick and aggressive."),
    ("tender", "Tender", "Tender (small): repair support, light flak", "green",
     "the Tender, a small support and repair ship: a rounded, chunky utility hull with two folded robotic repair arms at the front, side fuel and spare-part pods, clearly a helper, not a fighter."),
    ("ranger", "Ranger", "Ranger (small): long-range railgun", "lavender purple",
     "the Ranger, a small long-range sniper: a slender body built around one very long railgun barrel running the full length of the ship and well past its nose, with magnetic coil rings along the barrel."),
    ("carrier", "Carrier", "Carrier (big): missile carrier, flak", "royal blue",
     "the Carrier, a big, broad, flat carrier: a wide rectangular flight-deck hull with long open hangar bays along both sides, glowing hangar mouths, small craft parked on the deck, a small command island on one side. Massive and heavy."),
    ("dreadnought", "Dreadnought", "Dreadnought (big): laser, railgun, flak", "silver white",
     "the Dreadnought, the biggest battleship: a massive, thick armored wedge, heavy layered armor, several big gun turrets along its spine, a huge spinal laser at the prow, a bank of large engines. It must look enormous and heavy."),
    ("ark", "Ark", "Ark (big): fleet repair yard, flak", "emerald green",
     "the Ark, a massive mothership-sized support vessel: a long heavy spine carrying a big habitat ring and an open repair drydock frame with gantries and cranes, large glowing engines. Clearly a fleet's home and repair yard, enormous and heavy."),
]
SWARM = [
    ("drone", "Drone", "Drone: the swarm's small fighter",
     "the Drone, the swarm's smallest fighter: a small dart-shaped beetle-like body with two short mandible stingers pointing forward (to the right), one glowing eye-core."),
    ("lancer", "Lancer", "Lancer: the swarm's beam attacker",
     "the Lancer, a medium attacker: a long eel-like body ending in a single glowing spear-shaped beam organ at its head (at the right), fins rippling along its sides."),
    ("mothership", "Mothership", "Mothership: the swarm's huge boss",
     "the Mothership, the swarm's colossal boss and hive: a huge, round-bodied hive-creature like a giant jellyfish or brood-queen seen from above, layered carapace lobes, many glowing pods and spawning vents across its back, trailing tendrils toward the left. Overwhelmingly huge and heavy compared to everything else."),
    ("scout", "Scout", "Scout: unarmed, fast, watches",
     "the Scout, an unarmed fast prober: a small, very streamlined teardrop body with long swept-back feelers trailing behind it and one big glowing sensor eye at the front (right). No weapons, no stingers: it only watches."),
    ("surveyor", "Surveyor", "Surveyor: unarmed, fast, maps",
     "the Surveyor, an unarmed fast prober, larger than the Scout: a slender manta-like body with wide thin sensory fins and long probing antennae reaching forward (to the right), rows of small glowing sensor spots. No weapons, no stingers: it only maps and probes."),
]
EARTH = {
    "1": ("blue marble, Africa and Europe", "Earth seen from space, a gibbous blue marble: bright blue oceans, Africa and Europe in warm ochre and green under swirling white clouds, a thin glowing blue atmosphere rim, the night side on the lower right deep navy."),
    "2": ("the Americas, amber city lights", "Earth seen from space, a large gibbous phase: the lit side shows the Pacific and the Americas' west coast in rich blues and soft white cloud bands, the night side on the lower right dark with scattered warm amber city lights, a glowing blue atmosphere rim."),
    "3": ("storm-swept, bold brushwork", "Earth seen from space, nearly full: oceans in deep teal and cobalt, Asia and Australia in warm ochre, big painterly spiral storm systems and cloud swirls painted with bold visible brush strokes, a soft blue atmosphere halo."),
    "4": ("Atlantic, warm sun glint", "Earth seen from space, half-lit like the classic earthrise: warm golden sunlight on the lit oceans and clouds, a soft amber glint on the sea, a long gentle terminator, the night side cool dark blue, a thin cyan atmosphere rim."),
}
MOON = {
    "1": ("gibbous gray, crisp craters", "the Moon seen from space, a bright gibbous phase: cool neutral grey surface, dark maria and crisp bright-rayed craters, a clear terminator."),
    "2": ("warm regolith, game palette", "the Moon seen from space, nearly full: warm grey-tan regolith like the game's lunar ground, soft brown-grey maria, painterly craters, warm sunlight."),
    "3": ("with HELIOS's base lights", "the Moon seen from space, a gibbous phase: grey surface and maria, and near the terminator on the night edge a small cluster of warm amber lights from a lunar mining base, tiny but visible."),
    "4": ("deep shadow, warm lit limb", "the Moon seen from space, a thick crescent: the lit limb bright and detailed with craters, most of the disc in deep shadow faintly lit cool blue by earthshine."),
}

REF = {"icons": ["panel_icons.png", "sheet of four of the game's painted panel icons (a habitat dome, a flask, a crane, a rocket on its pad): match their painting style, rendering and finish, not their subjects"]}


def main():
    p = dict(STYLE)
    p["_note"] = "240: written by make_prompts.py; edit that, not this file."
    p["shape"] = "Image shape: square, 1:1."
    p["refs"] = REF
    p["body"] = ["preamble", "<refs>", "painterly", "<parts>", "<subject>", "black", "no_text"]
    draws = {}
    rows = []
    for key, (label, subj) in EARTH.items():
        draws[f"earth-{key}"] = {"refs": ["icons"], "parts": ["planet"], "subject": subj}
    rows.append({"id": "earth", "label": "Earth (fills a big part of the fixed frame)", "options": {k: v[0] for k, v in EARTH.items()}})
    for key, (label, subj) in MOON.items():
        draws[f"moon-{key}"] = {"refs": ["icons"], "parts": ["planet"], "subject": subj}
    rows.append({"id": "moon", "label": "The Moon (off to one side of Earth)", "options": {k: v[0] for k, v in MOON.items()}})
    for sid, name, label, color, subj in SHIPS:
        for key, (tlabel, tpart) in HUMAN_T.items():
            part = f"human_{key}_{sid}"
            p[part] = tpart.format(color=color)
            draws[f"{sid}-{key}"] = {"refs": ["icons"], "parts": ["topdown", "human", part], "subject": subj}
        opts = {k: f"{k.upper()}: {v[0]}" + (f" ({color})" if k == "b" else "") for k, v in HUMAN_T.items()}
        opts.update(MISSED.get(sid, {}))
        rows.append({"id": sid, "label": label, "options": opts})
    for key, (tlabel, tpart) in ALIEN_T.items():
        p[f"alien_{key}"] = tpart
    for sid, name, label, subj in SWARM:
        for key in ALIEN_T:
            draws[f"{sid}-{key}"] = {"refs": ["icons"], "parts": ["topdown", "alien", f"alien_{key}"], "subject": subj}
        rows.append({"id": sid, "label": label, "options": {k: f"{k.upper()}: {v[0]}" for k, v in ALIEN_T.items()}})
    p["draws"] = draws
    (HERE / "prompts.json").write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8", newline="\n")
    (HERE / "labels.json").write_text(json.dumps({"rows": rows}, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(len(draws), "draws,", len(rows), "rows")


if __name__ == "__main__":
    main()
