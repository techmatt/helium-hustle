"""171: add 164's medium-start axis plans (rules56 before 170) as search seeds
`axis_<axis>_medium_start`, so the two-case axis search can start from them."""
import json
import subprocess

PATH = "configs/sim/plans/rules56.json"
old = json.loads(subprocess.check_output(["git", "show", "d26b3cf:" + PATH], text=True))
with open(PATH, encoding="utf-8") as f:
    cur = json.load(f)
added = []
for axis in ["humanist", "nationalist", "rationalist"]:
    name = f"axis_{axis}_medium"
    plan = dict(old["tiers"][name])
    plan["note"] = f"164's {name} plan (searched from the medium start, rules 56 before 170), a start for the two-case search (171)"
    key = name + "_start"
    assert key not in cur["seeds"], key
    cur["seeds"][key] = plan
    added.append(key)
cur["seeds"] = dict(sorted(cur["seeds"].items()))
text = json.dumps(cur, indent=2, ensure_ascii=False) + "\n"
with open(PATH, "w", encoding="utf-8", newline="\n") as f:
    f.write(text)
print("added", added)
