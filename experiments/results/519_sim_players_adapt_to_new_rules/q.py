"""q.py SHA FIRST N NAME[=k=v,k=v] ... [--player P,P] [--axes nhr] [--tl 4] [--full]
Farms each arm for each player on each axis in turn, at one commit.
Files: out/<item>/r/<NAME>.<player>.<axis>.<FIRST>.jsonl (skipped when it is there). --full keeps
the reads `--lean` leaves out (credits by source, ship funding, science).
`+` between two knobs of an arm reads as a comma, so an arm holds no comma for the shell; `~` reads as `+`
(between a `talents=` order's entries)."""
import os
import subprocess
import sys
import time

OUT = "out/519_sim_players_adapt_to_new_rules/r"
AX = {"n": "nationalist", "h": "humanist", "r": "rationalist"}


def main():
    a = sys.argv[1:]
    opt = {"--player": "skilled", "--axes": "n", "--tl": "4"}
    pos, full = [], False
    i = 0
    while i < len(a):
        if a[i] == "--full":
            full = True
            i += 1
        elif a[i] in opt:
            opt[a[i]] = a[i + 1]
            i += 2
        else:
            pos.append(a[i])
            i += 1
    sha, first, n, arms = pos[0], pos[1], pos[2], pos[3:]
    os.makedirs(OUT, exist_ok=True)
    for arm in arms:
        name, _, knobs = arm.partition("=")
        for p in opt["--player"].split(","):
            for x in opt["--axes"]:
                f = f"{OUT}/{name}.{p}.{x}.{first}.jsonl"
                if os.path.exists(f):
                    continue
                cmd = ["farm-seeds", "--at", sha, first, n, f, "timelines", "--timelines", opt["--tl"],
                       "--player", p, "--ideology", AX[x], "--json"] + ([] if full else ["--lean"])
                if knobs:
                    cmd += ["--knobs", '"' + knobs.replace("+", ",").replace("~", "+") + '"']
                t = time.time()
                r = subprocess.run(["bash", "-c", " ".join(cmd)], capture_output=True, text=True)
                tail = (r.stderr.strip().splitlines() or [""])[-1]
                print(f"{time.strftime('%H:%M:%S')} {name} {p} {x} rc={r.returncode} {time.time() - t:.0f}s {tail[:160]}", flush=True)
                if r.returncode:
                    print(r.stderr[-1500:], flush=True)
    print("QDONE", flush=True)


main()
