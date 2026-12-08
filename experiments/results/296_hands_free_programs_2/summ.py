"""summ.py LOG...: one line per log from hh-sim handsfree output (the growth table and score lines).

Mean wave-1 ratio (all timelines, as the score line), mean fleet t2 on, mean credits a run
t2 on, waves won of fought, wins (timeline of the win per seed), length.
"""
import re
import sys

for path in sys.argv[1:]:
    text = open(path, encoding="utf-8", errors="replace").read()
    w1 = [float(x) for x in re.findall(r"mean wave-1 ratio x([\d.]+)", text)]
    fleet = [int(x) for x in re.findall(r"mean fleet \(t2 on\) (\d+)", text)]
    cred = [int(x) for x in re.findall(r"mean credits a run \(t2 on\) (\d+)", text)]
    won = re.findall(r"waves won (\d+) of (\d+)", text)
    wins = re.findall(r"seed (\d+) score: won in timeline (\d+)", text)
    length = re.search(r"length (\d+) lines", text)
    # Wave-3 ratios from the long lines, if any.
    w3 = [float(x) for x in re.findall(r"w3 \w+ x([\d.]+)", text)]
    w2 = [float(x) for x in re.findall(r"w2 \w+ x([\d.]+)", text)]
    m = lambda v: sum(v) / len(v) if v else 0
    # Timelines played from t2 on (the growth table's rows) and the share won.
    played = len(re.findall(r"^seed \d+ t([2-9]|\d\d) ", text, re.M))
    score = [int(t) for _, t in wins]
    nseeds = len(re.findall(r"^seed \d+ score:", text, re.M))
    tl = re.search(r"in (\d+) timelines", text)
    cap = int(tl.group(1)) + 1 if tl else 0
    mean_score = (sum(score) + cap * (nseeds - len(score))) / nseeds if nseeds else 0
    print(f"  {path}: score {mean_score:.2f} (no win counts {cap}); won {len(score)} of {played} timelines t2 on "
          f"({len(score) / played if played else 0:.2f})")
    print(
        f"{path}: w1 {m(w1):.2f} {w1} | fleet {m(fleet):.0f} {fleet} | credits/run {m(cred):.0f} | "
        f"waves won {sum(int(a) for a, _ in won)} of {sum(int(b) for _, b in won)} | "
        f"w2 mean {m(w2):.2f} (n {len(w2)}) | w3 mean {m(w3):.2f} (n {len(w3)}) | wins {wins or '-'} | "
        f"length {length.group(1) if length else '-'}"
    )
