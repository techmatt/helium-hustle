"""Runs `hh-sim timelines --json` for a binary over seeds and players, writes one JSON per
career and a summary table.

    python experiments/results/272_sim_players_major_update/read.py BIN TAG SEEDS PLAYERS [--timelines N] [--jobs J]

SEEDS: 1-8 or 4067,4068. PLAYERS: comma list of player[:ideology] (skilled, medium,
skilled:humanist). Output: out/272_sim_players_major_update/reads/TAG/<player>_<seed>.json
and TAG/summary.json.
"""
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
OUT = os.path.join(ROOT, "out", "272_sim_players_major_update", "reads")


def seeds_of(s):
    out = []
    for part in s.split(","):
        if "-" in part:
            a, b = part.split("-")
            out += list(range(int(a), int(b) + 1))
        else:
            out.append(int(part))
    return out


def fx(v):
    if isinstance(v, (int, float)):
        return v / 1e6
    if isinstance(v, str):
        return float(v)
    return 0.0


def measure(career):
    falls = career.get("falls", [])
    tls = []
    for f in falls:
        end = f["end"]
        battles = f.get("battles", [])
        waves_won = sum(1 for b in battles if b["outcome"] in ("won", "win", "held"))
        last = battles[-1] if battles else None
        ac = next((y for q, y in f.get("done", []) if q == "project:artificial_cognition"), None)
        tls.append({
            "n": end["number"],
            "outcome": end["outcome"],
            "waves": len(battles),
            "waves_won": waves_won,
            "ships_left": last["ships_left"] if last else 0,
            "ships_start": battles[0]["ships_start"] if battles else 0,
            "strength": round(fx(end.get("fleet_strength", 0)), 1),
            "credits": round(fx(end["credits_earned"])),
            "et_made": round(fx(end.get("earth_tech_made", 0))),
            "ac": ac,
            "runs": f.get("runs"),
            "rows": [t[1] for t in f.get("earth_tech", {}).get("tracks", [])],
            "battle_outcomes": [b["outcome"] for b in battles],
        })
    won = next((t["n"] for t in tls if t["outcome"] not in ("fell",)), None)
    return {"timelines": len(tls), "first_win": won, "tl": tls}


def run_one(binary, tag, player, seed, timelines):
    name, _, ideo = player.partition(":")
    args = [binary, "timelines", "--seed", str(seed), "--timelines", str(timelines), "--player", name, "--json"]
    if ideo:
        args += ["--ideology", ideo]
    d = os.path.join(OUT, tag)
    os.makedirs(d, exist_ok=True)
    path = os.path.join(d, f"{player.replace(':', '-')}_{seed}.json")
    r = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    if r.returncode != 0:
        return player, seed, {"error": r.stderr[-2000:]}
    txt = r.stdout
    start = txt.find("{")
    career = json.loads(txt[start:])
    with open(path, "w") as fh:
        json.dump(career, fh)
    return player, seed, measure(career)


def main():
    a = sys.argv[1:]
    binary, tag, seeds, players = os.path.abspath(a[0]), a[1], seeds_of(a[2]), a[3].split(",")
    timelines = int(a[a.index("--timelines") + 1]) if "--timelines" in a else 3
    jobs = int(a[a.index("--jobs") + 1]) if "--jobs" in a else 3
    work = [(p, s) for p in players for s in seeds]
    res = {}
    with ThreadPoolExecutor(jobs) as ex:
        for player, seed, m in ex.map(lambda w: run_one(binary, tag, w[0], w[1], timelines), work):
            res.setdefault(player, {})[str(seed)] = m
            if "error" in m:
                print(player, seed, "ERROR", m["error"][-300:])
            else:
                t = m["tl"]
                print(player, seed, "first_win", m["first_win"], " | ".join(
                    f"t{x['n']} {x['outcome']} w{x['waves_won']}/{x['waves']} s{x['ships_left']}/{x['ships_start']} "
                    f"str{x['strength']} cr{x['credits']} ac{x['ac']} rows{x['rows']}" for x in t), flush=True)
    os.makedirs(os.path.join(OUT, tag), exist_ok=True)
    with open(os.path.join(OUT, tag, "summary.json"), "w") as fh:
        json.dump(res, fh, indent=1)


if __name__ == "__main__":
    main()
