"""trace.py EXE SEED TIMELINE EVERY PLAYER [KNOBS...]: `trace --economy` of one career's timeline as a compact table, a
column set an arm: per row the run's day, stocks and launches so far. `-` for no knobs. A look, not a read."""
import concurrent.futures as cf
import os
import re
import subprocess
import sys

exe, seed, tl, every, player = sys.argv[1:6]
KEYS = ("energy", "he3", "titanium", "circuits", "propellant", "credits", "science", "boredom")
OUT = "out/519_sim_players_adapt_to_new_rules/"


def play(k):
    cmd = [os.path.abspath(exe), "trace", "--player", player, "--seed", seed, "--economy", "--timeline", tl, "--every", every,
           "--max-ticks", "90000"] + (["--knobs", k] if k != "-" else [])
    t = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", creationflags=0x4000).stdout
    open(OUT + "tr_" + re.sub(r"\W+", "_", k)[:60] + ".txt", "w", encoding="utf-8").write(t)
    rows, run, day = [], "", None
    for l in t.splitlines():
        if l.startswith("## Run"):
            run = l.split()[2]
        m = re.match(r"day +(\d+)  stocks: (.*)", l)
        if m:
            day = m.group(1)
            got = dict(re.findall(r"(\w+) (-?\d+) \(", m.group(2)))
        elif day and "buildings:" in l:
            own = dict(re.findall(r"(\w+) (\d+)[,;]", l))
            ship = re.search(r"processors (\d+); shipments (\d+)", l)
            rows.append((run, day, got, own, ship.groups()))
            day = None
    return k, rows


with cf.ThreadPoolExecutor(3) as ex:
    for k, rows in ex.map(play, sys.argv[6:]):
        print("==", k)
        print("run   day " + " ".join(f"{x[:6]:>6}" for x in KEYS) + "  proc ship | panel cell pad fab ref smelt vault dome")
        for run, day, g, own, (proc, ship) in rows:
            b = [own.get(x, "0") for x in ("solar_panel", "fuel_cell", "launch_pad", "fabricator", "refinery", "smelter", "lava_tube_vault", "recreation_dome")]
            print(f"{run:>3} {day:>5} " + " ".join(f"{g.get(x, 0):>6}" for x in KEYS) + f"  {proc:>4} {ship:>4} | " + " ".join(f"{x:>4}" for x in b))
