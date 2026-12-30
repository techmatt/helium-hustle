"""579: writes cards/prompts.json and copies its reference pictures into art/placeholders_r1/refs/.

Run from the repo root: python experiments/results/579_art_placeholder_pictures_and_icons/make_prompts.py
The style parts are 274's card recipe (read from its prompts.json), with new parts for a yard in
orbit and for a building on Earth. Reference sources are the shared art/ originals of cards
already in the game. Draw ids are <row>-<key>.
"""
import json
import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
ART = REPO / "art"
CARDS = HERE / "cards"

REFS = {
    "building_a.png": ART / "buildings" / "set" / "refinery_cut.png",
    "building_b.png": ART / "buildings" / "set" / "data_center_cut.png",
    "project_float.png": ART / "projects_r1" / "microwave_power-satellite_cut.png",
    "accord.png": ART / "new_buildings_art_r1" / "fusion_accord-3_cut.png",
}

src = json.loads((HERE.parent / "274_art_new_buildings" / "cards" / "prompts.json").read_text(encoding="utf-8"))
MATCH = "Match its painting style, brushwork, level of detail, sun from the left and white-and-orange palette, but draw the new subject described below"

p = {
    "_note": "579, written by make_prompts.py: card art for Orbital Drydock and Science Institute Grant. Style parts are 274's card recipe; new here: preamble_orbit, framing_orbit and yard (a shipyard in orbit), and the *_earth parts, framing_earth and not_odd (a building on Earth).",
    "shape": src["shape"],
    "painterly": src["painterly"],
    "touch_float": src["touch_float"],
    "sun": src["sun"],
    "closing": src["closing"],
    "no_digits": src["no_digits"].replace("displays, tanks or crates", "hulls, signs, doors or walls"),
    "preamble_orbit": "Project art for a sci-fi idle game about an AI running helium-3 mining on the Moon. Each project is an undertaking, shown as one object or installation that stands for it. Near-future, clean and plausible engineering: modular structures in white and light grey with orange safety trim. No people, no text, letters, numbers, logos, flags or UI anywhere.",
    "framing_orbit": "Fully transparent background (alpha) around the subject: no sky, no backdrop, no stars, no haze or glow around it. The subject fills about 85% of the image, centered, nothing cut off at the edges.",
    "yard": "It must read as a shipyard, a building site in space, and never as a ship: the open lattice structure is much bigger than the hull inside it, and the hull is plainly unfinished, with bare ribs and missing plates, no engines lit.",
    "preamble_earth": "Project art for a sci-fi idle game about an AI running helium-3 mining on the Moon. This project is a new science institute built on Earth, paid for by the AI. Near-future, clean, plausible and welcoming public architecture: white and pale stone walls, large clear windows, restrained orange trim. No people, no vehicles, no text, letters, numbers, signs, clocks, logos, flags or UI anywhere.",
    "painterly_earth": "Style: painterly concept art for a game. Bright clear daylight on Earth, crisp light, painted surfaces with visible brush strokes, large readable masses of light and shadow, fresh greens. A hand-painted illustration, never a photograph, never a photoreal 3D render, never a clean vector or cel-shaded sprite, never pixel art.",
    "touch_earth": "Loose confident brushwork, painted surfaces, crisp detail only on the subject, no outlines. The subject seen at a natural 3/4 angle from slightly above, standing on a small irregular patch of green lawn with a pale path and a few trees or shrubs, its shadow falling on that patch. No grey moon rock anywhere: this is plainly Earth.",
    "sun_earth": "One bright sun, from the left of the image, so surfaces facing left are brightly lit, surfaces facing right are in soft blue shade, and shadows fall toward the right.",
    "framing_earth": "Fully transparent background (alpha) around the subject and its ground patch: no sky, no clouds, no backdrop, no shadow beyond the patch. The patch and subject fill about 80% of the image, centered, nothing cut off at the edges.",
    "not_odd": "It looks bright, open and respectable: no purple, no glowing rings, no strange machines, no cables, no bunker.",
    "refs": {
        "float": ["project_float.png", f"project card picture already in the game (a power satellite floating in space), a painted cut-out on a transparent background. {MATCH}, not a satellite"],
        "accord": ["accord.png", "project card picture already in the game, showing how this set paints Earth from orbit. Use it only for the look of Earth; do not copy its white tank"],
        "bld": ["building_a.png", "building card picture already in the game (a lunar refinery), a painted cut-out on a transparent background. Match its painting style, brushwork, camera angle and how the subject sits on a small patch of ground, but this subject stands on green Earth ground, and is not a refinery"],
        "bld_b": ["building_b.png", "second building card picture already in the game (a lunar data center), in the same cut-out style. Match its style too; do not copy its building or its moon rock"],
    },
    "body": ["<refs>", "<parts>", "<subject>", "no_digits", "closing"],
}

ORBIT = ["preamble_orbit", "painterly", "touch_float", "sun", "framing_orbit", "yard"]
EARTH = ["preamble_earth", "painterly_earth", "touch_earth", "sun_earth", "framing_earth", "not_odd"]
BLD = ["bld", "bld_b"]

DRAWS = {
    "drydock-cage": (["float"], ORBIT, "an orbital drydock: a big open box-shaped lattice of white trusses with orange corner joints, like a scaffold cage open at the front, floating in space. Inside it hangs a half-built spaceship hull, its front half plated in light grey, its back half still bare curved ribs. Four small robotic arms reach in from the trusses, one with a bright welding spark. Amber work lamps on the frame."),
    "drydock-earth": (["float", "accord"], ORBIT, "an orbital drydock above Earth: a long U-shaped cradle of white lattice trusses with orange trim, seen from slightly above, holding an unfinished spaceship hull with bare ribs, two cranes on rails over it. Below and behind the yard is a round blue Earth with white clouds and brown-green land in daylight, about as wide as the yard, cleanly cut out as a globe with no glow around it. The yard is in front and overlaps the globe's upper half."),
    "drydock-rings": (["float"], ORBIT, "an orbital drydock made of four large open hoops of white truss with orange clamps, set in a row like the ribs of a tunnel and joined by long thin beams. An unfinished spaceship hull floats along the middle of the hoops: finished grey nose plates sticking out at one end, open skeleton frames at the other. Two gold solar panel wings on one side of the yard and small amber work lamps on the hoops."),
    "drydock-slips": (["float"], ORBIT, "an orbital shipyard station: one tall white central tower with orange bands and a small round control cabin on top, and from it two open lattice docking bays spread left and right like open arms. In the left bay is a ship's bare skeleton of ribs, in the right bay a nearly plated grey hull with a few plates missing, a crane arm over each. Behind the foot of the station floats a small whole round Earth in plain daylight, blue seas, white clouds and green-brown land, about half as wide as the station, with no lights on it and no glow around it, the whole globe inside the picture."),
    "institute-campus": (BLD, EARTH, "a new science institute campus on Earth: a low modern building of white walls and long bands of clear glass, two wings meeting at a tall bright glass entrance hall with a gently curved white roof with a thin orange edge, a round green lawn with a small blue pool in front, a few leafy trees."),
    "institute-hilltop": (BLD, EARTH, "a public astronomical observatory on a green grassy hilltop on Earth: two classic smooth white domes of different sizes, both closed except a narrow slit in the bigger one with a plain white telescope tube showing, joined by a long low pale-stone building with tall windows and wide steps, pine trees on the slope, a pale path winding up the hill."),
    "institute-hall": (BLD, EARTH, "a dignified university science hall on Earth: a warm red-brick and pale-stone building with a row of tall arched windows, a columned entrance with wide steps, a green copper roof and one slim central bell tower with a plain pointed copper top (no clock), clipped hedges, a lawn and two big leafy trees."),
    "institute-tower": (BLD, EARTH, "a slim modern research tower on Earth: six or seven rounded floors of clear blue-tinted glass and white balconies, stacked a little off from each other, green plants and small trees growing on every terrace, a glass greenhouse hall at its foot, standing in a small park with leafy trees and a pale path."),
}
p["draws"] = {k: {"refs": r, "parts": parts, "subject": s} for k, (r, parts, s) in DRAWS.items()}

for f in REFS.values():
    assert f.exists(), f
OUT = REPO / "art" / "placeholders_r1" / "refs"
OUT.mkdir(parents=True, exist_ok=True)
for name, f in REFS.items():
    shutil.copy(f, OUT / name)
(CARDS / "prompts.json").write_bytes((json.dumps(p, indent=1, ensure_ascii=False) + "\n").encode("utf-8"))
print(len(DRAWS), "draws,", len(REFS), "refs ->", CARDS)
