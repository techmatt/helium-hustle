"""One line per play log: which log is which, without opening each.

    python scripts/playlogs.py [DIR] [--last N] [--checkpoint ID] [--revision N]

DIR defaults to where the web writes play logs, in vite's and warning_checks' order:
`HH_PLAYLOG_DIR`, else Matt's synced C:\\Code\\gdrive-sync\\helium-hustle\\playlogs, else
`out/playlogs/` (web/README.md, *Play logs*). Newest first, a Markdown table: the log's file, its rules revision, the
checkpoint it began from (`-`: a new game), where it ended (run and day), each run that ended
in it (run: days, credits earned), the quests completed in it (the last is the furthest) and
what its last snapshot had paid into each project under way. Reads the lines as written: no
replay, so a log from any rules revision reads. `--last N` keeps the newest N (default 15);
`--checkpoint` and `--revision` keep only matching logs.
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


def main(argv):
    opts = {"--last": "15", "--checkpoint": None, "--revision": None}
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
