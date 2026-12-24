"""q.py SHA FIRST N NAME[=k=v,k=v] ... [--player P] [--axes nhr] [--tl 4]: farms each arm on each axis in turn.
Files: out/<item>/r/<NAME>.<player>.<axis>.<FIRST>.jsonl (skipped when it is there)."""
import os
import subprocess
import sys
import time

OUT = "out/484_overnight_sim_players_and_balance/r"
AX = {"n": "nationalist", "h": "humanist", "r": "rationalist"}


def main():
    a = sys.argv[1:]
    opt = {"--player": "skilled", "--axes": "nhr", "--tl": "4", "--extra": ""}
    pos = []
    i = 0
    while i < len(a):
        if a[i] in opt:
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
                       "--player", p, "--ideology", AX[x], "--json"] + ([] if "full" in name else ["--lean"])
                if knobs:
                    cmd += ["--knobs", knobs]
                cmd += opt["--extra"].split()
                t = time.time()
                r = subprocess.run(" ".join(cmd), shell=True, capture_output=True, text=True,
                                   executable=os.environ.get("QSH"))
                tail = (r.stderr.strip().splitlines() or [""])[-1]
                print(f"{time.strftime('%H:%M:%S')} {name} {p} {x} rc={r.returncode} {time.time()-t:.0f}s {tail[:160]}", flush=True)
                if r.returncode:
                    print(r.stderr[-1500:], flush=True)
    print("QDONE", flush=True)


main()
