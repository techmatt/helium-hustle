"""The effect audit (docs/effect-audit.md): every effect the content grants as one small
table, and flags on the rows that look like mistakes. Always exits 0; it warns, never gates.

    python scripts/effect_audit.py              the table, then the flags
    python scripts/effect_audit.py --flags      the flags alone (`no flags` when clean)
    python scripts/effect_audit.py --excepted   the flags, the excepted ones too (marked)
    python scripts/effect_audit.py --rows FILE  read a saved `hh-sim effect-rows` dump, build nothing
                                                (the key, kind and name checks still read this tree)
    python scripts/effect_audit.py --help       this text; an unknown argument prints it too

It builds the test lanes' hh-sim (seconds after `cargo test-fast`) and reads `hh-sim
effect-rows`: a card per source (a project, a research item, an Earth Tech row, part, add-on
or track lever, a Cortex talent, a building, a command, a quest or event, an achievement, an
achievement row, a wave achievement, an ideology's ranks and passive), a row per effect.

A table line is `what it changes: the change | what the engine prints for it`, under the
card's id and its written text. A change reads `before -> after` when the base is one content
number, else the factor or amount alone (`x1.25`, `+50`): a base that lives in a config or a
formula is not looked up.

Flag kinds (each a function in KINDS; add one there):
- no-change: an effect that changes nothing: x1, +0, a replacement equal to its base, a
  card's own number of 0.
- zero-base: a multiplier on a base of zero.
- direction: the shown text says the opposite of the effect: "less" or "more" against the
  sign of the change, "less" of something that was zero, relief worded as making less
  boredom, a cost worded as a yield or a yield as a cost.
- number: a number in the shown text that neither the effect nor its card's data holds
  (as itself, a percent, a change in percent, or days as years).
- duplicate: two cards of one source kind with the same written text, or (buildings and
  commands aside) the same factors, amounts and replacements.
- no-data: a quest's reward text with no unlock, grant or requirement behind it.
- key-unread: a modifier or talent key some effect writes that no content row and no rule
  in hh-core's modules reads.
- key-unwritten: a key the rules read that no effect writes.
- kind-unused: a kind the content types define (an effect: a `ProjectReward`, a
  `ResearchEffect`...; or a gate: a `Condition`, `Requirement`, `Visibility`...) that no
  content row uses, or one of its fields that no row sets: rule code with nothing behind it.
- exception: an exception in scripts/effect_audit.json that matches no flag (a stale one).

Exceptions: scripts/effect_audit.json lists each intentional flag by `kind` and `source`
(and `match`, a piece of its text, when one source has several of a kind), with `why`,
citing the ruling or item. A flag with an exception is silent.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

from simbuild import ROOT, build_sim

SETTINGS = ROOT / "scripts" / "effect_audit.json"
ARGS = ("--flags", "--excepted", "--rows")


def num(s):
    """A row's number as a float; None for none."""
    return None if s is None else float(s)


def trim(x):
    """A float as the table prints it: six places at most, no trailing zeros."""
    s = f"{x:.6f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def change(row):
    """A row's change in the table's words."""
    b, a, v = row.get("before"), row.get("after"), row.get("value")
    if b is not None and a is not None:
        return f"{b} -> {a}"
    if v is None:
        return ""
    if row["op"] == "mult":
        return f"x{v}"
    if row["op"] == "add":
        return v if v.startswith("-") else f"+{v}"
    return v


def sign(row):
    """+1 when the effect raises its number, -1 when it lowers it, 0 for neither or unknown."""
    v, b, a = num(row.get("value")), num(row.get("before")), num(row.get("after"))
    if row["op"] == "mult" and v is not None:
        return (v > 1) - (v < 1)
    if row["op"] == "add" and v is not None:
        return (v > 0) - (v < 0)
    if row["op"] == "set" and b is not None and a is not None:
        return (a > b) - (a < b)
    return 0


# ---- flag kinds: each takes the dump and yields (kind, source, text) ----

def no_change(dump):
    for c in dump["cards"]:
        for r in c["rows"]:
            v, b, a = num(r.get("value")), num(r.get("before")), num(r.get("after"))
            same = (
                (r["op"] == "mult" and v == 1)
                or (r["op"] in ("add", "base") and v == 0)
                or (r["op"] == "set" and b is not None and b == a)
            )
            if same:
                yield "no-change", c["id"], f"{r['what']}: {change(r) or r['op']} changes nothing"


def zero_base(dump):
    for c in dump["cards"]:
        for r in c["rows"]:
            if r["op"] == "mult" and num(r.get("before")) == 0 and num(r.get("value")) != 1:
                yield "zero-base", c["id"], f"{r['what']}: x{r['value']} of a base of 0"


# "more slowly" is less; a minus sign counts only before a number that starts a word.
DOWN = re.compile(r"\b(less|fewer|lower|slower|shorter|cheaper|half|more slowly)\b|(?<![\w.])[-\u2212]\d", re.I)
UP = re.compile(r"\b(more(?! slowly)|higher|faster|longer|harder|raises?|rises?|twice|doubles?)\b|\+\d", re.I)
YIELD_WORDS = re.compile(r"\b(makes?|pays?|gives?|yields?|gains?)\b", re.I)
COST_WORDS = re.compile(r"\b(costs?|prices?|upkeep|uses?)\b", re.I)


def direction(dump):
    for c in dump["cards"]:
        numbered = [r for r in c["rows"] if sign(r)]
        lines = [t for r in c["rows"] for t in r.get("shown", []) + r.get("also", [])]
        for r in c["rows"]:
            texts = r.get("shown", []) + r.get("also", [])
            # A card's written text speaks for its one numbered effect.
            if c["text"] and len(numbered) == 1 and r is numbered[0]:
                texts.append(c["text"])
            s, unit = sign(r), r.get("unit")
            b, a = num(r.get("before")), num(r.get("after"))
            # A quantity named for its direction ("Years shorter") says it in every line.
            named = bool(DOWN.search(r["what"]) or UP.search(r["what"]))
            for t in texts:
                plain = _unnamed(t, dump)
                down, up = bool(DOWN.search(plain)), bool(UP.search(plain))
                relief = unit == "boredom" and a is not None and a < 0 and (b is None or b >= 0)
                if relief and re.search(r"\bmakes?\b.*\bboredom\b", t, re.I):
                    yield "direction", c["id"], f"{r['what']} {change(r)} is relief, worded as boredom made: \"{t}\""
                elif b == 0 and s < 0 and re.search(r"\b(less|fewer)\b", t, re.I):
                    yield "direction", c["id"], f"{r['what']} {change(r)}: \"less\" of a base of 0: \"{t}\""
                elif s and down != up and (s > 0) == down and not named:
                    word = "less" if down else "more"
                    yield "direction", c["id"], f"{r['what']} {change(r)} goes {'up' if s > 0 else 'down'}, worded \"{word}\": \"{t}\""
                # A line of this row alone (a merged line speaks for several).
                if lines.count(t) == 1 and t != c["text"]:
                    if unit == "cost" and YIELD_WORDS.search(t) and not COST_WORDS.search(t):
                        yield "direction", c["id"], f"{r['what']} is a cost, worded as a yield: \"{t}\""
                    if unit == "yield" and COST_WORDS.search(t) and not YIELD_WORDS.search(t):
                        yield "direction", c["id"], f"{r['what']} is a yield, worded as a cost: \"{t}\""


TEXT_NUM = re.compile(r"(?<![\w.])(\d[\d,]*(?:\.\d+)?)")


def held(text_number, pool):
    """`text_number` is one of the pool's numbers as a text would say it."""
    x = float(text_number.replace(",", ""))
    for d in pool:
        forms = [d, abs(d), d * 100, abs(d) * 100, (d - 1) * 100, (1 - d) * 100, d / 365, d * 365, d + 1]
        if d:
            forms += [(1 / d - 1) * 100, (1 - 1 / d) * 100, 1 / d]
        if any(abs(x - f) < 1e-4 * max(1, abs(x)) for f in forms):
            return True
    return False


def number(dump):
    for c in dump["cards"]:
        pool = [float(n) for n in c["numbers"]]
        for r in c["rows"]:
            pool += [num(r.get(k)) for k in ("value", "before", "after") if r.get(k) is not None]
        texts = [c["text"]] + [t for r in c["rows"] if r["op"] != "opens" for t in r.get("shown", []) + r.get("also", [])]
        seen = set()
        for t in texts:
            for m in TEXT_NUM.finditer(_unnamed(t, dump)):
                n = m.group(1)
                if (t, n) not in seen and not held(n, pool):
                    seen.add((t, n))
                    yield "number", c["id"], f"\"{t}\" says {n}, which its data doesn't hold"


def _unnamed(text, dump):
    """`text` without the names it quotes (a resource "Helium-3", a card's own name), and
    without act, rank, row and wave numbers, which are names too."""
    for name in dump["_names"]:
        text = text.replace(name, " ")
    text = re.sub(r"\b(Acts?|ranks?|rows?|waves?|tiers?|run|timeline)[ -]\d+", " ", text, flags=re.I)
    # "above \u00d71": the identity, not a claim.
    return re.sub(r"[\u00d7x]1(?![\d.])", " ", text)


def duplicate(dump):
    by_text, by_rows = {}, {}
    for c in dump["cards"]:
        kind = c["id"].split(":")[0]
        if c["text"]:
            by_text.setdefault((kind, c["text"]), []).append(c["id"])
        sig = tuple(sorted((r["op"], r.get("key") or r["what"], r.get("value", "")) for r in c["rows"]
                           if r["op"] in ("mult", "add", "set")))
        # Within one kind of source: a project and a talent may give the same factor.
        if sig and kind not in ("buildings", "commands"):
            by_rows.setdefault((kind, sig), []).append(c["id"])
    for (_, text), ids in by_text.items():
        if len(ids) > 1:
            yield "duplicate", ids[0], f"the same text as {', '.join(ids[1:])}: \"{text}\""
    for (_, sig), ids in by_rows.items():
        if len(ids) > 1:
            what = "; ".join(f"{k} {v}" for _, k, v in sig)
            yield "duplicate", ids[0], f"the same effects as {', '.join(ids[1:])}: {what}"


def no_data(dump):
    for c in dump["cards"]:
        if c["id"].startswith("events:") and c["text"] and not c["rows"]:
            yield "no-data", c["id"], f"\"{c['text']}\" has no unlock, grant or requirement behind it"


def rule_text():
    """hh-core's rule sources (its modules, the battle, the rules and modifiers files), tests
    left out: where a key named in code is read. `DISPLAY_NAMES`, a table of labels, is no
    read and is cut."""
    src = ROOT / "crates" / "hh-core" / "src"
    files = [*(src / "modules").rglob("*.rs"), *(src / "battle").rglob("*.rs"), src / "rules.rs", src / "modifiers.rs"]
    text = "\n".join(p.read_text(encoding="utf-8") for p in files if "tests" not in p.parts)
    return re.sub(r"const DISPLAY_NAMES:.*?\n\];", "", text, flags=re.S)


def keys(dump):
    code = rule_text()
    writers = {}
    for c in dump["cards"]:
        for r in c["rows"]:
            if r.get("key"):
                writers.setdefault(r["key"], []).append(c["id"])
    for k in dump["keys"]:
        key = k["key"]
        read = bool(k["readers"]) or f'"{key}"' in code
        if key in writers and not read:
            yield "key-unread", key, f"written by {', '.join(sorted(set(writers[key]))[:3])}; no content row or rule reads it"
        if key not in writers:
            yield "key-unwritten", key, f"a {k['kind']} key no effect writes"


# The content types' effect and gate enums, and where content names their variants (`type`).
ENUMS = {
    "ProjectReward": ("content/projects.rs", "projects.json", ["rewards"]),
    "ResearchEffect": ("content.rs", "research.json", ["effect", "effects"]),
    "BuildingEffect": ("content.rs", "buildings.json", ["effects"]),
    "CommandEffect": ("content.rs", "commands.json", ["effect"]),
    "Unlock": ("content/events.rs", "events.json", ["unlocks", "on_complete"]),
    "TechEffect": ("content/earth_tech.rs", "earth_tech.json", ["effects"]),
    "TechWhen": ("content/earth_tech.rs", "earth_tech.json", ["when", "all"]),
    "AchievementReward": ("content/achievements.rs", "achievement_rows.json", ["reward"]),
    "WaveReward": ("content/achievements.rs", "wave_achievements.json", ["reward"]),
    "Condition": ("content/events.rs", {"events.json": ["condition", "all"], "projects.json": ["unlock", "all"]}),
    "Trigger": ("content/events.rs", "events.json", ["trigger"]),
    "Requirement": ("content.rs", {"buildings.json": ["requires"], "commands.json": ["requires"]}),
    "Visibility": ("content.rs", {"research.json": ["visible_when", "reveal_when", "all", "any"],
                                  "achievement_rows.json": ["reveal", "all", "any"]}),
    "AchievementCondition": ("content/achievements.rs", "achievements.json", ["condition"]),
}


def variants(source, enum):
    """An enum's variants as content names them (snake case), each with its fields."""
    m = re.search(rf"pub enum {enum} \{{\n(.*?)\n\}}\n", source, re.S)
    out = {}
    for v in re.finditer(r"^    ([A-Z]\w*)(?: \{(.*?)\})?,?$", m.group(1) if m else "", re.M | re.S):
        body = re.sub(r"///[^\n]*|#\[[^\n]*", "", v.group(2) or "")
        tag = re.sub(r"(?<!^)(?=[A-Z])", "_", v.group(1)).lower()
        out[v.group(1)] = (tag, re.findall(r"(\w+):", body))
    return out


NOT_EFFECTS = ("requires", "visible_when", "reveal_when", "unlock", "condition", "trigger")


def used_types(node, fields, inside=False, out=None):
    """Every `type` under one of `fields`, anywhere in a content file, with the keys its
    rows carry."""
    out = {} if out is None else out
    if isinstance(node, dict):
        if inside and isinstance(node.get("type"), str):
            out.setdefault(node["type"], set()).update(node)
        for k, v in node.items():
            used_types(v, fields, k in fields or (inside and k not in NOT_EFFECTS), out)
    elif isinstance(node, list):
        for v in node:
            used_types(v, fields, inside, out)
    return out


def kind_unused(dump):
    src = ROOT / "crates" / "hh-core" / "src"
    for enum, (rs, *where) in ENUMS.items():
        files = where[0] if isinstance(where[0], dict) else {where[0]: where[1]}
        names = variants((src / rs).read_text(encoding="utf-8"), enum)
        used = {}
        for name, fields in files.items():
            used_types(json.loads((ROOT / "content" / name).read_text(encoding="utf-8")), fields, out=used)
        data = " or ".join(files)
        for variant, (tag, parts) in names.items():
            if tag not in used:
                yield "kind-unused", f"{enum}::{variant}", f"no row of content/{data} uses `{tag}`"
                continue
            for part in parts:
                if part not in used[tag]:
                    yield "kind-unused", f"{enum}::{variant}.{part}", f"no `{tag}` row of content/{data} sets `{part}`"


KINDS = [no_change, zero_base, direction, number, duplicate, no_data, keys, kind_unused]


# ---- the run ----

def build():
    """The test lanes' hh-sim, built (simbuild.py); None if the build fails."""
    return build_sim()[0]


def read_rows(exe=None, path=None):
    """The dump: from `path` if given, else from hh-sim (`exe`, or one built here)."""
    if path:
        text = Path(path).read_text(encoding="utf-8")
    else:
        exe = exe or build()
        if exe is None:
            raise RuntimeError("hh-sim build failed")
        r = subprocess.run([str(exe), "effect-rows"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
        if r.returncode != 0:
            raise RuntimeError(f"hh-sim effect-rows failed: {(r.stderr or r.stdout).strip()[-200:]}")
        text = r.stdout
    dump = json.loads(text)
    # Names a text may quote, longest first: a number inside one ("Helium-3") is no claim.
    names = {c["name"] for c in dump["cards"]}
    for f in ("resources.json", "buildings.json", "commands.json", "research.json", "projects.json"):
        names |= {x["name"] for x in json.loads((ROOT / "content" / f).read_text(encoding="utf-8"))}
    dump["_names"] = sorted((n for n in names if re.search(r"\d", n)), key=len, reverse=True)
    return dump


def flags(dump):
    """(shown, excepted): each flag as (kind, source, text); an exception matching none is a
    flag of kind `exception`."""
    exceptions = json.loads(SETTINGS.read_text(encoding="utf-8"))["exceptions"]
    used = [False] * len(exceptions)
    shown, excepted = [], []
    for kind in KINDS:
        for f in kind(dump):
            hit = next((i for i, e in enumerate(exceptions)
                        if e["kind"] == f[0] and e["source"] == f[1] and e.get("match", "") in f[2]), None)
            if hit is None:
                shown.append(f)
            else:
                used[hit] = True
                excepted.append(f)
    for e, u in zip(exceptions, used):
        if not u:
            match = f" ({e['match']})" if e.get("match") else ""
            shown.append(("exception", e["source"], f"the {e['kind']} exception{match} matches no flag "
                          "(remove it from scripts/effect_audit.json)"))
    return shown, excepted


def table(dump):
    """The table's lines: a card's id, name and text, then a line per effect."""
    out = []
    for c in dump["cards"]:
        if not c["rows"] and not c["text"]:
            continue
        out.append(f"{c['id']}  {c['name']}" if c["name"] != c["text"] else c["id"])
        if c["text"]:
            out.append(f"    text: {c['text']}")
        own = [f"{r['what']} {r['value']}" for r in c["rows"] if r["op"] == "base"]
        if own:
            out.append(f"    {'; '.join(own)}")
        for r in c["rows"]:
            if r["op"] == "base":
                continue
            left = f"{r['what']}: {change(r)}" if change(r) else r["what"]
            shown = " / ".join(r.get("shown", []) + [f"stats: {t}" for t in r.get("also", [])])
            out.append(f"    {left} | {shown}" if shown and r["op"] != "opens" else f"    {shown or left}")
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    args = sys.argv[1:]
    path = None
    if "--rows" in args:
        i = args.index("--rows")
        path = args[i + 1] if i + 1 < len(args) else None
        args = args[:i] + args[i + 2:]
        if path is None:
            args = ["--help"]
    if any(a not in ARGS for a in args):
        bad = [a for a in args if a not in ARGS and a not in ("-h", "--help")]
        if bad:
            print(f"unknown argument {' '.join(bad)}; nothing was read\n")
        print(__doc__)
        return
    try:
        dump = read_rows(path=path)
        shown, excepted = flags(dump)
    except Exception as e:  # it warns, never fails a run
        print(f"effects: scripts/effect_audit.py failed: {type(e).__name__}: {e}")
        return
    if "--flags" not in args and "--excepted" not in args:
        for line in table(dump):
            print(line)
        print()
    for kind, source, text in shown:
        print(f"{kind}: {source}: {text}")
    if "--excepted" in args:
        for kind, source, text in excepted:
            print(f"(excepted) {kind}: {source}: {text}")
    if not shown:
        print("no flags" + (f" ({len(excepted)} excepted)" if excepted else ""))


if __name__ == "__main__":
    main()
