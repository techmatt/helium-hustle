"""What skilled axis careers produce from 1.6's start to the retirement ending that run.

usage: python produce.py TAG SEED [SEED ...]
Per seed, the axis is seed % 3 (0 nationalist, 1 humanist, 2 rationalist). Plays the career
(`hh-sim trace`, 3 retirements), finds 1.6's start (qa_voice's completion) and the retirement
after it, then reads the run's `produced` at both with `trace --at` and prints the window's
output per resource, credits earned, and the Telescope's done tick if any. Careers run
3 at a time, 2 threads each.
"""
import json
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

tag = sys.argv[1]
seeds = [int(s) for s in sys.argv[2:]]
out = Path("out/177_telescope_capstone_costs")
exe = "./target/release/hh-sim.exe"
AXES = [("nationalist", 1), ("humanist", 2), ("rationalist", 3)]
log_re = re.compile(r"^\s+(\d+)\s+run (\d+) day\s+(\d+)\s+(\S+)\s*(\S*)")
prod_re = re.compile(r"^run produced: (.*); credits earned (-?\d+)")


def spec(seed):
    axis, k = AXES[seed % 3]
    return axis, f"oracle:profile=4,commit={k},plan=axis_{axis}_skilled"


def trace(seed, at=None):
    axis, sp = spec(seed)
    args = [exe, "trace", "--agents", sp, "--first-seed", str(seed), "--threads", "2"]
    args += ["--at", str(at)] if at is not None else ["--retirements", "3"]
    return subprocess.run(args, capture_output=True, text=True).stdout


def produced(text):
    for line in text.splitlines():
        m = prod_re.match(line)
        if m:
            d = {k: int(v) for k, v in (p.rsplit(" ", 1) for p in m[1].split(", ") if p)}
            d["credits_earned"] = int(m[2])
            return d
    return {}


def one(seed):
    axis, _ = spec(seed)
    text = trace(seed)
    (out / f"{tag}_{seed}.txt").write_text(text)
    rows = [log_re.match(l) for l in text.splitlines()]
    rows = [(int(m[1]), int(m[2]), int(m[3]), m[4], m[5]) for m in rows if m]
    qa = next((r for r in rows if r[4] == "qa_voice"), None)
    if not qa:
        return {"seed": seed, "axis": axis, "qa": None}
    end = next((r for r in rows if r[0] >= qa[0] and r[3] in ("retired", "forced_retirement")), None)
    done = next((r for r in rows if r[4] == "deep_space_telescope"), None)
    res = {"seed": seed, "axis": axis, "qa": qa[:3], "end": end[:3] if end else None, "done": done[:3] if done else None}
    if end:
        a = produced(trace(seed, qa[0]))
        b = produced(trace(seed, end[0] - 1))
        res["window_days"] = end[0] - 1 - qa[0]
        res["made"] = {k: b.get(k, 0) - a.get(k, 0) for k in sorted(set(a) | set(b))}
    return res


with ThreadPoolExecutor(3) as ex:
    results = list(ex.map(one, seeds))
for r in results:
    print(json.dumps(r))
(out / f"{tag}.json").write_text(json.dumps(results, indent=1))
