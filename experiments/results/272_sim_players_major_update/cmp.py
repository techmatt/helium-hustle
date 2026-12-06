"""Compares two reads' summaries: cmp.py BEFORE_TAG AFTER_TAG [--md]

Per seed and player: first win, waves won (all timelines), ships left (summed), then
timeline-2 credits; the verdict is lexicographic on (first win sooner, waves won, ships
left, t2 credits). Also prints t1/t3 credits, Artificial Cognition year and fleet strength.
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
OUT = os.path.join(ROOT, "out", "272_sim_players_major_update", "reads")


def load(tag):
    with open(os.path.join(OUT, tag, "summary.json")) as fh:
        return json.load(fh)


def key(m):
    fw = m["first_win"]
    tl = m["tl"]
    return (
        -(fw if fw is not None else 99),
        sum(t["waves_won"] for t in tl),
        sum(t["ships_left"] for t in tl),
        next((t["credits"] for t in tl if t["n"] == 2), 0),
    )


def main():
    b, a = load(sys.argv[1]), load(sys.argv[2])
    md = "--md" in sys.argv
    for player in a:
        if player not in b:
            continue
        rows = []
        worse = better = 0
        sb = sa = 0
        for seed in a[player]:
            if seed not in b[player]:
                continue
            mb, ma = b[player][seed], a[player][seed]
            if "error" in ma or "error" in mb:
                print(player, seed, "ERROR")
                worse += 1
                continue
            kb, ka = key(mb), key(ma)
            verdict = "better" if ka > kb else ("worse" if ka < kb else "tie")
            worse += verdict == "worse"
            better += verdict == "better"
            sb += kb[3]
            sa += ka[3]
            t = lambda m, n, f: next((x[f] for x in m["tl"] if x["n"] == n), None)
            rows.append((seed, mb["first_win"], ma["first_win"], kb[1], ka[1], kb[2], ka[2],
                         t(mb, 1, "credits"), t(ma, 1, "credits"), kb[3], ka[3], t(mb, 3, "credits"), t(ma, 3, "credits"),
                         t(mb, 1, "ac"), t(ma, 1, "ac"), t(mb, 2, "strength"), t(ma, 2, "strength"),
                         t(mb, 2, "rows"), t(ma, 2, "rows"), verdict))
        hdr = ("seed", "win b", "win a", "waves b", "waves a", "ships b", "ships a", "t1 cr b", "t1 cr a",
               "t2 cr b", "t2 cr a", "t3 cr b", "t3 cr a", "AC b", "AC a", "t2 str b", "t2 str a",
               "t2 rows b", "t2 rows a", "verdict")
        print(f"## {player}")
        if md:
            print("| " + " | ".join(hdr) + " |")
            print("|" + "---|" * len(hdr))
            for r in rows:
                print("| " + " | ".join(str(x) for x in r) + " |")
        else:
            print(" ".join(f"{h:>9}" for h in hdr))
            for r in rows:
                print(" ".join(f"{str(x):>9}" for x in r))
        n = max(len(rows), 1)
        print(f"{player}: better {better}, worse {worse}, tie {len(rows) - better - worse}; "
              f"mean t2 credits {sb // n} -> {sa // n} ({(sa - sb) * 100 // max(sb, 1)}%)")


if __name__ == "__main__":
    main()
