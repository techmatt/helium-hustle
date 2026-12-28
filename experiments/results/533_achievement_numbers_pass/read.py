"""533: what a program aimed at an achievement entry reaches at timeline n, and at n + 2.

  python read.py states                     the careers played on: medium (the average player) and
                                            casual (the mediocre one), Nationalist, seeds 7101-7108,
                                            each saved at the start of every timeline it is read at
  python read.py play SET N [ENTRY...]      SET (a folder of programs) takes over the medium career
                                            at timeline N and the casual one at N + 2, for that one
                                            timeline; prints each entry's best standing by seed
                                            (a bare SET: configs/sim/achievements/SET; --vars A=1,B=2)
  python read.py batch FILE                 a play a line of FILE, all in one pool of threads
  python read.py own [ENTRY...]             the bests of the careers' own ordinary play
  python read.py full N ENTRY...            the players' own play of timeline N (medium) and N + 2 (casual)
                                            from the same states the programs get

A career that has reached Act 3 and repelled the swarm meets the draft entanglement
(docs/rules/timeline.md), which brings the swarm a third sooner in every later timeline. `states` also writes such a state with it undone (states_full/), and `play`
reads those: Act 2's calendar, to 2200. SHORT=1 reads the states as they were saved.

Each row ends with how many seeds reach the goal in content/achievements.json.
Run from the repo root with target/release/hh-sim.exe built. States and outputs: out/533.../
"""
import json, os, statistics, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

OUT = Path("out/533_achievement_numbers_pass")
SIM = str(Path("target/release/hh-sim.exe").resolve())
SEEDS = [int(x) for x in os.environ.get("SEEDS", "7101,7102,7103,7104,7105,7106,7107,7108").split(",")]
LAST = {"medium": 6, "casual": 8}  # the last timeline each career is read at
THREADS = int(os.environ.get("THREADS", "6"))


def sim(args):
    p = subprocess.run([SIM, *map(str, args)], capture_output=True, text=True, encoding="utf-8")
    if p.returncode:
        raise SystemExit(f"{args}: {p.stderr[-800:]}")
    return p.stdout


def state(who, seed, t):
    return OUT / "states" / f"{who}_{seed}_t{t}.json"


def begin(who, seed, t):
    """The state a program takes over."""
    f = state(who, seed, t)
    return f if os.environ.get("SHORT") else OUT / "states_full" / f.name


def undo_entanglement(f):
    s = json.loads(f.read_text(encoding="utf-8"))
    if s["saga"]["entangled"]:
        s["saga"]["entangled"] = False
        s["saga"]["timeline"]["arrival"] = 36500
    (OUT / "states_full" / f.name).write_text(json.dumps(s), encoding="utf-8")


def chain(job):
    """One career, a timeline at a time, its state saved at each timeline's start."""
    who, seed = job
    for t in range(2, LAST[who] + 1):
        to, own = state(who, seed, t), OUT / "own" / f"{who}_{seed}_t{t - 1}.json"
        if to.exists() and own.exists():
            continue
        start = [] if t == 2 else ["--from", state(who, seed, t - 1)]
        out = sim(["timelines", "--seed", seed, "--timelines", 1, "--player", who, "--ideology", "nationalist",
                   "--json", "--save", to, *start])
        own.write_text(out, encoding="utf-8")
    print(who, seed, "done", flush=True)


def goals():
    """Each entry's bar: the condition's one number, or the share kept for Arbitrageur."""
    out = {}
    for a in json.loads(Path("content/achievements.json").read_text(encoding="utf-8")):
        c = a["condition"]
        keys = [k for k in ("at_least", "days", "rank", "rows", "classes") if k in c]
        out[a["id"]] = (float(c[keys[0]]) if keys else 1 - float(c["share_under"]) if "share_under" in c
                        else 1 if c["type"] == "project_in_run" else len(c.get("projects", [])))
    return out


GOALS = goals()


def num(v):
    return float(v)


def fmt(v):
    if v is None:
        return "-"
    return f"{v:,.0f}" if abs(v) >= 20 else f"{v:.2f}".rstrip("0").rstrip(".")


def row(name, vals):
    have = [v for v in vals if v is not None]
    mid = statistics.median(have) if have else None
    bare = name.split("(")[0]
    print(f"  {name:32} median {fmt(mid):>9} | " + " ".join(f"{fmt(v):>8}" for v in vals)
          + (f" | {sum(v is not None and v >= GOALS[bare] for v in vals)} of {len(vals)} at {fmt(GOALS[bare])}" if GOALS.get(bare) else ""),
          flush=True)


def play(jobs):
    """Every job (folder, n, entries, extra options) in one pool, so a batch fills the threads."""
    runs = [(j, who, t, seed) for j, (_, n, _, _) in enumerate(jobs) for who, t in (("medium", n), ("casual", n + 2))
            for seed in SEEDS]

    def one(run):
        j, who, t, seed = run
        folder, _, _, extra = jobs[j]
        out = sim(["handsfree", "--programs", folder, "--seeds", seed, "--timelines", 1, "--json",
                   "--from", begin(who, seed, t), *extra])
        return json.loads(out.splitlines()[-1])

    with ThreadPoolExecutor(THREADS) as ex:
        got = dict(zip(runs, ex.map(one, runs)))
    (OUT / "play").mkdir(parents=True, exist_ok=True)
    for j, (folder, n, entries, extra) in enumerate(jobs):
        name = Path(folder).name + ("".join(extra[1:]) and " " + "".join(extra[1:]))
        for who, t in (("medium", n), ("casual", n + 2)):
            mine = [got[(j, who, t, s)] for s in SEEDS]
            f = OUT / "play" / f"{name.replace(' ', '_').replace('=', '-').replace(',', '_')}_{who}_t{t}.json"
            f.write_text(json.dumps(mine), encoding="utf-8")
            print(f"{name}: {who} at timeline {t}")
            bests = [{e: num(v) for e, tl, v in g["by_timeline"] if tl == t} for g in mine]
            for e in entries or sorted({k for b in bests for k in b}):
                row(e, [b.get(e, b.get(e + "(hands-free)")) for b in bests])


def job(words):
    extra = []
    if "--vars" in words:
        i = words.index("--vars")
        extra, words = words[i:i + 2], words[:i] + words[i + 2:]
    folder = words[0] if "/" in words[0] else f"configs/sim/achievements/{words[0]}"
    return folder, int(words[1]), words[2:], extra


def own(entries):
    for who in LAST:
        for t in range(1, LAST[who]):
            files = [OUT / "own" / f"{who}_{s}_t{t}.json" for s in SEEDS]
            got = [json.loads(f.read_text(encoding="utf-8")) for f in files]
            print(f"{who}'s own timeline {t}")
            bests = [{e: num(v) for e, tl, v in g["bests"] if tl == t} for g in got]
            for e in entries or sorted({k for b in bests for k in b}):
                row(e, [b.get(e) for b in bests])


def full(n, entries):
    for who, t in (("medium", n), ("casual", n + 2)):
        def one(seed):
            out = sim(["timelines", "--seed", seed, "--timelines", 1, "--player", who, "--ideology", "nationalist",
                       "--json", "--from", begin(who, seed, t)])
            return {e: num(v) for e, tl, v in json.loads(out)["bests"] if tl == t}
        with ThreadPoolExecutor(THREADS) as ex:
            bests = list(ex.map(one, SEEDS))
        print(f"{who}'s own play of timeline {t}, full calendar")
        for e in entries:
            row(e, [b.get(e) for b in bests])


if __name__ == "__main__":
    what, rest = sys.argv[1], sys.argv[2:]
    if what == "states":
        for d in ("states", "states_full", "own"):
            (OUT / d).mkdir(parents=True, exist_ok=True)
        with ThreadPoolExecutor(THREADS) as ex:
            list(ex.map(chain, [(w, s) for w in LAST for s in SEEDS]))
        for f in (OUT / "states").glob("*.json"):
            undo_entanglement(f)
    elif what == "play":
        play([job(rest)])
    elif what == "batch":
        play([job(line.split()) for line in Path(rest[0]).read_text(encoding="utf-8").splitlines() if line.strip()])
    elif what == "full":
        full(int(rest[0]), rest[1:])
    elif what == "own":
        own(rest)
    else:
        raise SystemExit(__doc__)
