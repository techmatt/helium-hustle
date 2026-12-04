"""244: writes prompts.json (gen.mjs's recipe) and labels.json (compose.py's row and option
labels) for round 2 of the swarm's ship art (picker `swarm_art`). Edit this, not the JSON.

    python experiments/results/244_swarm_art_round/make_prompts.py

Round 1 (240) looked too organic. Matt's direction: strange and alien but mostly technological
(built, not grown, by a non-human logic), clearly different from Earth's white, gunmetal and
titanium ships; the mothership unique; Scout and Surveyor unarmed probes. Colors are Matt's
round-1 picks: Drone, mothership and Surveyor cyan (240's B); Lancer and Scout violet-magenta (C).
Each type gets four concepts (a-d): four different shapes, one color.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent

STYLE = {
    "preamble": "Art for a sci-fi idle game about HELIOS, an artificial intelligence that runs helium-3 mining on the Moon and later defends Earth against an alien swarm that falls on it.",
    "painterly": "Style: match the painting technique of the attached panel icons: soft painterly game-icon rendering with gentle brush texture, clean readable shapes, smooth soft-focus shading, crisp silhouettes. Take only their technique, not their warm palette: this subject has no orange and no warm rim light. A hand-painted illustration, never a photograph, never a photoreal 3D render, never a clean flat vector, never pixel art.",
    "black": "The background is pure flat black (#000000) everywhere outside the subject: no stars, no nebula, no glow halo spilling far beyond the subject, no ground, no shadow, no frame or border. The hull itself is dark but clearly lighter than the black background, with cool lit edges, so its outline reads against black.",
    "no_text": "No readable text, letters, numbers, glyphs, insignia or logos anywhere in the picture.",
    "topdown": "Seen exactly from straight above (top-down, plan view, no perspective tilt), the craft heading to the right: its front at the right. One craft alone, centered, its whole length spanning about four fifths of the picture's width, nothing cut off. It will be shown small on a dark battle map beside others, so its outline must be bold and instantly recognizable by shape alone: a clear, distinctive silhouette, a few large forms rather than fine clutter.",
    "alien": "This is one of the alien swarm's five craft types. The swarm is strange and alien but technological: engineered hulls with precise, clearly built geometry, made by a logic that is not human. Unfamiliar symmetry (three-fold, five-fold, or a deliberate off-balance), impossible joins where parts meet without touching, light that comes from inside through slits, seams and cores, and parts that float or orbit unattached, held by nothing visible. Hull material: smooth dark obsidian-like glass and black ceramic, seamless, with no plates, rivets, bolts, panel lines or stripes. Absolutely nothing organic: no flesh, no veins, no tentacles, no fins, no eyes, no insect shells or mandibles, no creature shapes. And nothing human: no cockpit windows, no engine nozzles or exhaust, no gun turrets or barrels, no antennas made of struts, no white, grey or metal-silver hull. Earth's warships are white, gunmetal and titanium with orange trim and blue engine nozzles; this craft must look nothing like them.",
    "cyan": "Palette: hull of dark black-teal obsidian glass; every light is electric cyan glowing from inside through seams, slits and cores, with a faint cool cyan edge light. No orange, no warm colors.",
    "violet": "Palette: hull of dark plum-black obsidian glass; every light is violet and hot magenta glowing from inside through seams, slits and cores, with a faint cool violet edge light. No orange, no warm colors.",
}

# Each type: id, label, palette part, role sentence, then four concepts (key: (label, subject)).
SWARM = [
    ("drone", "Drone: the swarm's small fighter (cyan)", "cyan",
     "the Drone, the swarm's smallest and most numerous fighter, a tiny armed attack craft. Keep it extremely simple: it is shown only 36 pixels long.",
     {"a": ("triangle with a floating core",
            "A flat, sharp equilateral triangle of black glass pointing right, its center cut out, and a bright cyan sphere hovering inside the cutout without touching the frame."),
      "b": ("three shards around a core",
            "Three long narrow glass shards arranged with three-fold symmetry around a small blazing cyan core, the shards hovering apart from it and from each other, together forming an arrowhead pointing right."),
      "c": ("crystal dart with one seam",
            "A single solid faceted crystal dart, long and diamond-shaped, pointing right, one bright cyan seam running along its whole spine and one tiny glowing mote orbiting just off its side."),
      "d": ("split chevron, light between",
            "A bold chevron pointing right, split down its centerline into two mirror halves held a small gap apart, cyan light blazing out of the gap between them.")}),
    ("lancer", "Lancer: the swarm's beam attacker (violet-magenta)", "violet",
     "the Lancer, a medium attack craft that fires a beam forward from its front (at the right).",
     {"a": ("twin rails, spark held between",
            "Two long, parallel black-glass rails with no visible connection between them, a crackling magenta beam spark held in the gap between their front tips, and a single flat ring floating behind them."),
      "b": ("needle threaded with floating rings",
            "A long slender spindle needle, sharp at the right, threaded through three thin rings that float around it at intervals without touching it, each larger toward the rear; the needle's tip glows bright magenta."),
      "c": ("forked prongs, lens between",
            "A long, angular tuning-fork shape: one narrow rear body splitting into two long straight prongs at the front, with a glowing violet lens suspended between the prong tips."),
      "d": ("off-balance blade, detached counterweight",
            "A deliberately lopsided craft: one long straight cutting blade with a glowing violet edge, and beside it, held apart by nothing, a smaller detached block that balances it; magenta light pours from slits along the blade.")}),
    ("mothership", "Mothership: the swarm's unique boss, Act 2 (cyan)", "cyan",
     "the Mothership, the swarm's colossal boss and the carrier that births its Drones. It is unique: not a bigger warship of the same class but a different kind of thing, with features no other swarm craft has. Overwhelmingly huge and heavy, a vast structure; tiny cyan Drones (small triangles) are a speck beside it.",
     {"a": ("segmented ring around a blazing core",
            "A vast segmented ring, its segments separated by gaps and slightly offset as if each turns on its own, around an enormous blazing cyan core suspended in the ring's empty middle and held there by thin beams of light; a few tiny drones leaving slots in the ring."),
      "b": ("hollow lattice with an orbiting halo",
            "An enormous geometric lattice of interlocking black frames, like a hollow polyhedron seen from above, a bright cyan core trapped inside it, a halo of small detached plates orbiting the whole structure, and a glowing birthing slot at the front releasing a stream of tiny drones."),
      "c": ("concentric rings, eye core, drone forge",
            "A colossal flat disc of concentric rings, each ring turned a little against the next as if they rotate independently, a single great cyan eye-like core at the center, and at the rear a cradle-like forge where half-built drones hang in glowing cyan frames."),
      "d": ("split sphere, shell fragments in a spiral",
            "A giant sphere broken open into many large floating shell fragments arranged in a slow, unfamiliar spiral around an exposed blazing cyan core, with tiny drones streaming out through the gaps between the fragments.")}),
    ("scout", "Scout: unarmed, fast, watches (violet-magenta)", "violet",
     "the Scout, a small, fast, unarmed probe. It only watches: a sensor craft, with no weapons, no blades, no spikes, no prongs.",
     {"a": ("orb with orbiting sensor shards",
            "A small polished black-glass orb with one large glowing violet lens on its front (right) side, and three small sensor shards orbiting it at a distance, unattached."),
      "b": ("lens disc with an iris",
            "A thin, flat, perfectly round disc like a giant lens, a ring of glowing magenta slits around its rim and one glowing violet iris-like aperture at its center, a faint scanning fan of light reaching forward to the right."),
      "c": ("capsule trailing floating beads",
            "A slim smooth teardrop capsule, rounded front at the right, trailing behind it a straight line of three glowing violet sensor beads that float free, linked only by a faint thread of light."),
      "d": ("four spars around a core",
            "A small glowing magenta core with four thin straight sensor spars arranged around it in an X, none of them touching the core or each other, the front pair longer.")}),
    ("surveyor", "Surveyor: unarmed, fast, maps (cyan)", "cyan",
     "the Surveyor, a fast unarmed sensor probe, larger than the Scout. It only maps and probes: a sensor craft, with no weapons, no blades, no spikes.",
     {"a": ("core with detached sensor wings",
            "A slim central core with two large flat sensor arrays on either side, black glass with a fine glowing cyan grid, the arrays floating detached from the core with a clear gap."),
      "b": ("open ring with a suspended core",
            "A wide open ring, with a small glowing core suspended at its exact center by nothing, and a fan of thin cyan scanning lines spreading forward to the right from the ring."),
      "c": ("telescope of nested floating dishes",
            "A long straight spine with a chain of nested shallow dishes floating in front of it, one after another, opening toward the right like a telescope made of separate hovering parts, cyan light passing through their centers."),
      "d": ("pentagon frame, nodes at each corner",
            "A five-sided frame of thin black rods with a glowing cyan sensor node at each of its five corners, a bright core suspended inside the frame, one corner pointing right.")}),
]

# Labels for draws that didn't follow their concept, saying what came back (read after the draw).
MISSED = {
    "drone": {"d": "solid chevron, bright spine seam (asked split halves)"},
    "lancer": {"d": "curved blade, detached counterweight"},
    "mothership": {"c": "concentric rings, core, drone forge"},
    "scout": {"d": "core with four bulb-tipped spars"},
}

REF = {"icons": ["panel_icons.png", "sheet of four of the game's painted panel icons (a habitat dome, a flask, a crane, a rocket on its pad): match their painting technique and finish, not their subjects or colors"]}


def main():
    p = dict(STYLE)
    p["_note"] = "244: written by make_prompts.py; edit that, not this file."
    p["shape"] = "Image shape: square, 1:1."
    p["refs"] = REF
    p["body"] = ["preamble", "<refs>", "painterly", "<parts>", "<subject>", "black", "no_text"]
    draws = {}
    rows = []
    for sid, label, palette, role, concepts in SWARM:
        for key, (clabel, subj) in concepts.items():
            draws[f"{sid}-{key}"] = {"refs": ["icons"], "parts": ["topdown", "alien", palette],
                                     "subject": f"{role} {subj}"}
        opts = {k: v[0] for k, v in concepts.items()}
        opts.update(MISSED.get(sid, {}))
        rows.append({"id": sid, "label": label, "options": opts})
    p["draws"] = draws
    (HERE / "prompts.json").write_text(json.dumps(p, indent=1) + "\n", encoding="utf-8", newline="\n")
    (HERE / "labels.json").write_text(json.dumps({"rows": rows}, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(len(draws), "draws,", len(rows), "rows")


if __name__ == "__main__":
    main()
