"""Art gaps: which entries in content/ show no art of their own in the game.

    python scripts/art/gaps.py

Prints one line per gap, grouped by kind, then the count per kind. A gap is an entry with
no art (no file, or no stem naming one) or one borrowing another entry's art (the line names
the lender). Read-only; exit code 0 whatever it finds.

How the web client finds each kind's art (what this mirrors; change both together):

- building: `web/src/assets/buildings/<id>.webp` (`cardArt.ts` `buildingArt(b.id)`)
- project: `web/src/assets/projects/<id>.webp` (`cardArt.ts` `projectArt(p.id)`); a
  warship's project `ship_<ship>` without one shows its ship's `web/src/assets/space/<ship>.webp`
  (P2, 311), its designed art, so it is no gap
- research: `web/src/assets/research/<id>.svg`, the card's chip glyph (`icons.tsx`
  `ResearchChip`)
- quest (a chain or side quest in `content/events.json`; one-off events carry no picture):
  its `picture` stem, `web/src/assets/quests/<stem>.webp` (`art.tsx` `questPicture`). A quest
  using the same stem as an earlier quest borrows it.
- slide (`content/scenes.json`, each scene's `slides`): its `image` stem,
  `web/src/assets/scenes/<stem>.webp` (`art.tsx` `scenePanel`). A stem is the own art of the
  slide whose id it is (else of the first slide using it); any other slide using it borrows.

An objective modal's `image` (a scene panel shown in place of its quest's picture) is not a
kind here: the quest keeps its own picture everywhere else. Nor are Earth Tech rows: they
have no art of their own, only their track's emblem drawn in code (`EarthTechView.tsx`).
"""

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ASSETS = Path("web/src/assets")
KINDS = ("buildings", "projects", "research", "quests", "slides")
# Each kind's asset folder and file extension.
FILES = {
    "buildings": ("buildings", ".webp"),
    "projects": ("projects", ".webp"),
    "research": ("research", ".svg"),
    "quests": ("quests", ".webp"),
    "slides": ("scenes", ".webp"),
}


def by_own_id(rows, have, folder, ext):
    """Gaps for a kind whose art is the file named by the entry's own id."""
    return [f"{r['id']}: no art ({folder}/{r['id']}{ext}){note(r)}" for r in rows if r["id"] not in have]


def note(row):
    """A gap line's tail: a Ships-group project's card is compact and never shows a
    picture (`Projects.tsx`, 299), so only its completion popup would."""
    return "; a Ships card: art would show only in its completion popup" if row.get("group") == "ships" else ""


def stem_gaps(entries, have, folder, ext, owner):
    """Gaps for entries naming a stem: `entries` is (id, label, stem) in content order;
    `owner(stem, users)` gives the id whose own art a stem is."""
    users = {}
    for eid, _, stem in entries:
        if stem:
            users.setdefault(stem, []).append(eid)
    out = []
    for eid, label, stem in entries:
        if not stem:
            out.append(f"{label}: no art (no stem)")
        elif stem not in have:
            out.append(f"{label}: no art ({folder}/{stem}{ext} missing)")
        else:
            lender = owner(stem, users[stem])
            if lender != eid:
                out.append(f"{label}: borrows {lender}'s art ({stem}{ext})")
    return out


def gaps(content, files):
    """Every gap, by kind. `content` maps a content file's name (`buildings`, `projects`,
    `research`, `events`, `scenes`) to its loaded rows; `files` maps a kind to the set of
    file stems in its asset folder."""
    out = {}
    for kind in ("buildings", "projects", "research"):
        out[kind] = by_own_id(content[kind], files[kind], *FILES[kind])
    # A warship's project shows its ship's space art when it has none of its own.
    ships = files.get("space", set())
    out["projects"] = [g for g in out["projects"] if not (g.startswith("ship_") and g.split(":")[0][len("ship_"):] in ships)]
    quests = [
        (e["id"], e["id"], e.get("picture"))
        for e in content["events"]
        if e.get("category") in ("story", "side")
    ]
    out["quests"] = stem_gaps(quests, files["quests"], *FILES["quests"], owner=lambda stem, users: users[0])
    slides = [
        (sl["id"], f"{sl['id']} (scene {s['id']})", sl.get("image"))
        for s in content["scenes"]
        for sl in s.get("slides", [])
    ]
    ids = {sl[0] for sl in slides}
    out["slides"] = stem_gaps(
        slides,
        files["slides"],
        *FILES["slides"],
        owner=lambda stem, users: stem if stem in ids else users[0],
    )
    return out


def load(root):
    """The content rows and asset stems `gaps` reads, from a checkout at `root`."""
    names = {"buildings": "buildings", "projects": "projects", "research": "research", "events": "events", "scenes": "scenes"}
    content = {k: json.loads((root / "content" / f"{v}.json").read_text(encoding="utf-8")) for k, v in names.items()}
    files = {}
    for kind, (folder, ext) in FILES.items():
        files[kind] = {p.name[: -len(ext)] for p in (root / ASSETS / folder).glob(f"*{ext}")}
    files["space"] = {p.stem for p in (root / ASSETS / "space").glob("*.webp")}
    return content, files


def report(found, totals):
    lines = []
    for kind in KINDS:
        lines.append(f"{kind} ({len(found[kind])} of {totals[kind]})")
        lines.extend(f"  {g}" for g in found[kind]) if found[kind] else lines.append("  (none)")
    lines.append("")
    lines.append("counts: " + ", ".join(f"{k} {len(found[k])}" for k in KINDS) + f"; total {sum(len(v) for v in found.values())}")
    return "\n".join(lines)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", type=Path, default=ROOT, help="the checkout to read (default: this one)")
    a = ap.parse_args(argv)
    content, files = load(a.root)
    found = gaps(content, files)
    totals = {
        "buildings": len(content["buildings"]),
        "projects": len(content["projects"]),
        "research": len(content["research"]),
        "quests": sum(e.get("category") in ("story", "side") for e in content["events"]),
        "slides": sum(len(s.get("slides", [])) for s in content["scenes"]),
    }
    sys.stdout.write(report(found, totals) + "\n")


if __name__ == "__main__":
    main()
