"""Fleet-gap read (283): Nationalist vs Humanist committed medium generalists, 2 timelines.

python fleet_read.py TAG ROOT BINARY SEEDS [CONFIG]
  SEEDS: a-b. Writes out/283_ideology_rank_milestones/reads/TAG.json and prints a table.
  Per run: timeline 2's fleet strength at the arrival, ships, Earth Tech rows per track, outcome.
"""
import json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
tag, root, binary, seeds = sys.argv[1:5]
config = os.path.abspath(sys.argv[5]) if len(sys.argv) > 5 else None
a, b = (int(x) for x in seeds.split("-"))
jobs = [(s, ax) for s in range(a, b + 1) for ax in ("nationalist", "humanist")]
os.makedirs(os.path.join(HERE, "reads", tag), exist_ok=True)

TL = re.compile(r"^timeline (\d+): .*\((\w+)\), (\d+) runs")
FLEET = re.compile(r"fleet (\d+) ships at the arrival, strength (\d+)")
ET = re.compile(r"(industry|space|society|fringe) (\d+)/10")
RANKS = re.compile(r"ranks \[humanist (-?\d+), nationalist (-?\d+), rationalist (-?\d+)\]")


def one(job):
    s, ax = job
    cmd = [binary, "timelines", "--seed", str(s), "--timelines", "2", "--player", "medium", "--ideology", ax]
    if config:
        cmd += ["--config", config]
    out = subprocess.run(cmd, cwd=root, capture_output=True, text=True).stdout
    open(os.path.join(HERE, "reads", tag, f"{ax}_{s}.txt"), "w").write(out)
    tls = {}
    cur = None
    for line in out.splitlines():
        m = TL.match(line)
        if m:
            cur = int(m.group(1))
            tls[cur] = {"outcome": m.group(2), "runs": int(m.group(3))}
            continue
        if cur is None:
            continue
        m = FLEET.search(line)
        if m:
            tls[cur]["ships"] = int(m.group(1))
            tls[cur]["strength"] = int(m.group(2))
        if line.strip().startswith("earth tech:"):
            tls[cur]["rows"] = {k: int(v) for k, v in ET.findall(line)}
        m = RANKS.search(line)
        if m:
            tls[cur]["record_ranks"] = {"humanist": int(m.group(1)), "nationalist": int(m.group(2)), "rationalist": int(m.group(3))}
    return {"seed": s, "axis": ax, "timelines": tls}


with ThreadPoolExecutor(int(os.environ.get("WORKERS", "3"))) as ex:
    res = list(ex.map(one, jobs))
json.dump(res, open(os.path.join(HERE, "reads", f"{tag}.json"), "w"), indent=1)
print(f"{tag}: seed axis | t1 str rows | t2 str ships rows outcome")
by = {"nationalist": [], "humanist": []}
for r in res:
    t1, t2 = r["timelines"].get(1, {}), r["timelines"].get(2, {})
    rows = lambda t: sum(t.get("rows", {}).values())
    print(f"  {r['seed']} {r['axis'][:3]} | {t1.get('strength')} {rows(t1)} | {t2.get('strength')} {t2.get('ships')} {rows(t2)} {t2.get('outcome')}")
    if "strength" in t2:
        by[r["axis"]].append((t2["strength"], rows(t2)))
for ax, v in by.items():
    if v:
        st = sorted(x for x, _ in v)
        print(f"  {ax}: t2 strength mean {sum(st)/len(st):.0f} range {st[0]}-{st[-1]}, rows mean {sum(y for _, y in v)/len(v):.1f} (n={len(v)})")
