"""One line per play log: which log is which, without opening each.

    python scripts/playlogs.py [DIR] [--last N] [--checkpoint ID] [--revision N]
    python scripts/playlogs.py --runs LOG.jsonl      one log's finished runs, a row each

DIR defaults to where the web writes play logs, in vite's and warning_checks' order:
`HH_PLAYLOG_DIR`, else Matt's synced C:\\Code\\gdrive-sync\\helium-hustle\\playlogs, else
`out/playlogs/` (web/PLAYLOGS.md). Newest first, a Markdown table: the log's file, its rules revision, the
checkpoint it began from (`-`: a new game), where it ended (run and day), each run that ended
in it (run: days, credits earned), the quests completed in it (the last is the furthest) and
what its last snapshot had paid into each project under way. Reads the lines as written: no
replay, so a log from any rules revision reads. `--last N` keeps the newest N (default 15);
`--checkpoint` and `--revision` keep only matching logs.

`--runs`: each run's days, credits, launches, research, Insight, processors, best rank and buildings,
again from the log's lines alone (`hh-sim playlog` replays the log instead). Timelines are counted from
the log's start: a new one begins where the run number starts over.
"""

import json
import os
import sys

SYNCED = r"C:\Code\gdrive-sync\helium-hustle"


def default_dir():
    """Where the web's play logs go, in the order web/vite.config.ts and
    scripts/warning_checks.py use: `HH_PLAYLOG_DIR`, else the synced folder on Matt's
    machine, else `out/playlogs/` in the repo."""
    if os.environ.get("HH_PLAYLOG_DIR"):
        return os.path.abspath(os.environ["HH_PLAYLOG_DIR"])
    if os.path.isdir(SYNCED):
        return os.path.join(SYNCED, "playlogs")
    return os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "out", "playlogs")


def read(path):
    """A log's facts, or None when it has no header."""
    head, last, ends, quests, funding = None, None, [], [], {}
    with open(path, encoding="utf-8") as f:
        for raw in f:
            if not raw.strip():
                continue
            try:
                r = json.loads(raw)
            except ValueError:
                continue
            kind = r.get("kind")
            if kind == "header" and head is None:
                head = r
            elif kind == "career_end":
                continue
            elif kind == "run_end":
                ends.append(f"{r.get('run')}: {r.get('day')} d, {r.get('earned')} cr")
            elif kind == "event" and str(r.get("event", "")).startswith("quest_done:"):
                q = r["event"].split(":", 1)[1]
                if q not in quests:
                    quests.append(q)
            elif kind == "snapshot":
                funding = r.get("funding") or {}
            if "tick" in r and kind != "header":
                last = r
    if head is None:
        return None
    cp = head.get("checkpoint") or {}
    paid = "; ".join(f"{p} " + ", ".join(f"{k} {v}" for k, v in sorted(m.items())) for p, m in sorted(funding.items()))
    return {
        "file": os.path.basename(path),
        "revision": head.get("rules_revision"),
        "checkpoint": cp.get("id") or "-",
        "end": f"run {last.get('run')} day {last.get('day')}" if last else "-",
        "runs": "; ".join(ends) or "-",
        "quests": ", ".join(quests) or "-",
        "paid": paid or "-",
    }


def runs(path):
    """The rows of `--runs`: a run is the lines up to its `run_end`. Its number and days come from its
    snapshots, since before 618 the `run_end` a fall wrote carried the run before's."""
    timeline, last, snaps, dream = 1, 0, [], "never"
    with open(path, encoding="utf-8") as f:
        for raw in f:
            try:
                r = json.loads(raw)
            except ValueError:
                continue
            kind = r.get("kind")
            if kind == "snapshot":
                snaps.append(r)
            elif kind == "event" and r.get("event") == "research:dream_protocols":
                dream = f"{r['day']:,}"
            elif kind == "run_end" and snaps:
                first, end = snaps[0], snaps[-1]
                timeline += end["run"] <= last
                last = end["run"]
                insight = [(s["day"], float(s["resources"].get("insight") or 0)) for s in snaps]
                day, held = insight[-1]
                day_before, before = next(x for x in insight if x[0] >= day - 1000)
                calm = max((s["day"] for s in snaps if float(s.get("boredom", 0)) < 100), default=0)
                axis, rank = max((end.get("ranks") or {"-": 0}).items(), key=lambda x: x[1])
                did = r.get("summary") or {}
                yield (timeline, last, f"{r['tick'] - first['tick'] + first['day']:,}", f"{r['earned'] / 1000:.0f}",
                       did.get("shipments", "-"), did.get("research", "-"), f"{insight[0][1]:,.0f} to {held:,.0f}",
                       f"{(held - before) / max(1, day - day_before):.1f}", end["resources"].get("processors", "-"), dream,
                       f"{calm:,}", f"{axis} {rank}", did.get("buildings_built", "-"))
                snaps, dream = [], "never"


RUN_HEADS = ("Timeline", "Run", "Days", "Credits k", "Launches", "Research", "Insight, start to end", "A day, last 1,000 days",
             "Processors at the end", "Daydreaming researched, day", "Boredom under 100 until day", "Best rank", "Buildings")


def main(argv):
    opts = {"--last": "15", "--checkpoint": None, "--revision": None, "--runs": None}
    args = []
    it = iter(argv)
    for a in it:
        if a in ("-h", "--help"):
            sys.exit(__doc__)
        if a in opts:
            opts[a] = next(it, None)
            if opts[a] is None:
                sys.exit(f"{a} needs a value")
        else:
            args.append(a)
    if len(args) > 1 or not opts["--last"].isdigit() or int(opts["--last"]) < 1:
        sys.exit(__doc__)
    if opts["--runs"]:
        sys.stdout.reconfigure(encoding="utf-8", newline="\n")
        for row in (RUN_HEADS, ["---"] * len(RUN_HEADS), *runs(opts["--runs"])):
            print("| " + " | ".join(map(str, row)) + " |")
        return
    folder = args[0] if args else default_dir()
    if not os.path.isdir(folder):
        sys.exit(f"{folder}: not a folder")
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    rows = []
    for name in sorted((n for n in os.listdir(folder) if n.endswith(".jsonl")), reverse=True):
        row = read(os.path.join(folder, name))
        if row is None:
            continue
        if opts["--checkpoint"] and row["checkpoint"] != opts["--checkpoint"]:
            continue
        if opts["--revision"] and str(row["revision"]) != opts["--revision"]:
            continue
        rows.append(row)
        if len(rows) == int(opts["--last"]):
            break
    print("| Log | Rules | Checkpoint | Ended | Runs ended (days, credits earned) | Quests done in it | Last snapshot paid |")
    print("|---|---|---|---|---|---|---|")
    for r in rows:
        print(f"| {r['file']} | {r['revision']} | {r['checkpoint']} | {r['end']} | {r['runs']} | {r['quests']} | {r['paid']} |")


if __name__ == "__main__":
    main(sys.argv[1:])
