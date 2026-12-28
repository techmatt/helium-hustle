"""Paying for a project against never paying for it, from saved careers (537). Runs locally.

arms.py states EXE PLAYER AXIS TL FIRST N [KNOBS]     saves N careers at timeline TL's start (TL 2 or more)
arms.py run EXE NAME PLAYER AXIS TL FIRST N KNOBS ... plays that timeline from each state, one file an arm
        (KNOBS of one arm: `k=v+k=v`, or `-` for none; the file: arms/<PLAYER>.<AXIS>.t<TL>.<NAME>.<FIRST>.jsonl;
        NAME=KNOBS pairs)
arms.py cmp BASE.jsonl ARM.jsonl ...                  the arms against BASE, paired by seed

Results sit under out/537_project_costs_and_sim_players/, states in this folder's farm/. A state is saved by the player's own play (its knobs
as shipped), so every arm starts from the same career.
"""
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from statistics import mean, stdev

OUT = "out/537_project_costs_and_sim_players"
STATES = "experiments/results/537_project_costs_and_sim_players/farm"  # where `farm --from` may read; deleted after the reads
AX = {"n": "nationalist", "h": "humanist", "r": "rationalist"}
THREADS = int(os.environ.get("ARM_THREADS", "6"))
LOW = subprocess.BELOW_NORMAL_PRIORITY_CLASS if os.name == "nt" else 0


def state(player, axis, tl, seed):
    return f"{STATES}/{player}.{axis}.t{tl}.{seed}.json"


def states(exe, player, axis, tl, first, n, knobs=""):
    os.makedirs(STATES, exist_ok=True)

    def one(seed):
        to = state(player, axis, tl, seed)
        if os.path.exists(to):
            return 0
        cmd = [exe, "timelines", "--seed", str(seed), "--timelines", str(tl - 1), "--player", player, "--ideology", AX[axis], "--json", "--lean", "--save", to]
        if knobs:
            cmd += ["--knobs", knobs.replace("+", ",")]
        r = subprocess.run(cmd, capture_output=True, text=True, creationflags=LOW)
        if r.returncode:
            print(seed, r.stderr[-400:])
        return r.returncode

    with ThreadPoolExecutor(THREADS) as ex:
        bad = sum(1 for x in ex.map(one, range(first, first + n)) if x)
    print(f"{n - bad} states of {n}", flush=True)


def run(exe, player, axis, tl, first, n, arms, extra=()):
    os.makedirs(f"{OUT}/arms", exist_ok=True)
    for arm in arms:
        name, _, knobs = arm.partition("=")
        out = f"{OUT}/arms/{player}.{axis}.t{tl}.{name}.{first}.jsonl"
        if os.path.exists(out):
            continue
        cmd = [exe, "farm", "--threads", str(THREADS), "timelines", "--timelines", "1", "--player", player, "--ideology", AX[axis], "--json", *extra]
        if tl > 1:
            cmd += ["--from", state(player, axis, tl, "{seed}")]
        if knobs and knobs != "-":
            cmd += ["--knobs", knobs.replace("+", ",")]
        r = subprocess.run(cmd + ["--seed", str(first), "--games", str(n), "--out", out + ".part"], capture_output=True, text=True, creationflags=LOW)
        if r.returncode:
            print(name, r.stderr[-600:], flush=True)
            continue
        os.replace(out + ".part", out)
        print("done", os.path.basename(out), flush=True)


def load(path):
    out = {}
    for line in open(path, encoding="utf-8"):
        if line.strip():
            r = json.loads(line)
            f = r.get("career", r)["falls"]
            if f:
                out[r["seed"]] = f[-1]
    return out


def of(f, key):
    e = f["end"]
    if key == "fleet":
        return float(e["fleet_strength"])
    if key == "credits":
        return float(e["credits_earned"])
    if key == "insight":
        return float(e["insight"])
    if key == "tech":
        return sum(float(t[3]) for t in f["earth_tech"]["tracks"])
    if key == "ships":
        return float(sum(f["ship_funding"]["built"].values()))
    raise KeyError(key)


def paid(f, project):
    return {r: float(x) for r, x in f.get("projects_paid", {}).get(project, {}).items()}


def pair(base, arm, key):
    s = sorted(set(base) & set(arm))
    d = [of(arm[x], key) - of(base[x], key) for x in s]
    return mean(d), stdev(d) / len(d) ** 0.5 if len(d) > 1 else 0.0, len(d)


def main():
    a = sys.argv[1:]
    if a[0] != "cmp":
        a[1] = os.path.abspath(a[1])
    if a[0] == "states":
        states(a[1], a[2], a[3], int(a[4]), int(a[5]), int(a[6]), a[7] if len(a) > 7 else "")
    elif a[0] == "run":
        run(a[1], a[2], a[3], int(a[4]), int(a[5]), int(a[6]), a[7:])
    else:
        base = load(a[1])
        print(f"{os.path.basename(a[1])}: fleet {mean(of(f, 'fleet') for f in base.values()):.0f}, credits {mean(of(f, 'credits') for f in base.values()) / 1000:.0f}k ({len(base)} seeds)")
        for p in a[2:]:
            arm = load(p)
            cells = [f"{k} {pair(base, arm, k)[0]:+.0f} ({pair(base, arm, k)[1]:.0f})" for k in ("fleet", "credits", "insight", "tech", "ships")]
            print(f"  {os.path.basename(p):40} " + " | ".join(cells))


if __name__ == "__main__":
    main()
