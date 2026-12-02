"""197, bar B(3): a content variant that changes which income line is best.

Writes `variant/commands.json` and `variant/buildings.json` beside this script: the
game's own files with a handful of prices and yields changed (listed in CHANGES and
printed). Never the game's content: only `hh-sim strategy --content DIR` reads it.

Today Run Simulations (6 credits a step for 1 ice, no boredom) on a second processor is
the best line and launches are a side income. The variant halves what a simulation pays
and doubles its ice, makes a processor dearer, and makes the export chain cheap and rich
(a Refinery makes twice the He-3, an Electrolysis Plant twice the propellant, a Launch
Pad costs half), so shipping should be the line to build.

usage: python make_variant.py   (from anywhere; paths are relative to the repo root)
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))

# (file, row id, field path, new value)
CHANGES = [
    ("commands.json", "run_simulations", ("produces", "credits"), "3"),
    ("commands.json", "run_simulations", ("costs", "ice"), "2"),
    ("buildings.json", "data_center", ("cost", "credits"), "300"),
    ("buildings.json", "refinery", ("produces", "he3"), "2"),
    ("buildings.json", "electrolysis", ("produces", "propellant"), "2"),
    ("buildings.json", "launch_pad", ("cost", "credits"), "75"),
    ("buildings.json", "launch_pad", ("cost", "titanium"), "10"),
]


def main():
    out = os.path.join(HERE, "variant")
    os.makedirs(out, exist_ok=True)
    files = {}
    for name, row_id, path, value in CHANGES:
        rows = files.setdefault(name, json.load(open(os.path.join(ROOT, "content", name), encoding="utf-8")))
        row = next(r for r in rows if r["id"] == row_id)
        node = row
        for key in path[:-1]:
            node = node[key]
        print(f"{name}: {row_id}.{'.'.join(path)}: {node[path[-1]]} -> {value}")
        node[path[-1]] = value
    for name, rows in files.items():
        with open(os.path.join(out, name), "w", encoding="utf-8", newline="\n") as f:
            json.dump(rows, f, indent=2)
            f.write("\n")


if __name__ == "__main__":
    main()
