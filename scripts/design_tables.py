"""The design tables: docs/tables/, one readable page per built design list (Cortex talents,
Earth Tech grid, achievements, ideology milestones), written from content/ and
configs/baseline.json. The pages are never edited by hand: edit the content, then rerun this.

    python scripts/design_tables.py             write every page
    python scripts/design_tables.py check       name each page out of date, write nothing (exit 1)
        [--rows FILE]                           read a saved `hh-sim effect-rows` dump, build nothing
    python scripts/design_tables.py --help      this text; an unknown argument prints it too

What an effect reads as: the content's own text where it has some (a talent's `text`, an
achievement's `description`), and the engine's effect line (`hh-sim effect-rows`, the effect
audit's source, docs/effect-audit.md) with a sign on its number, as the cards draw it. So a run
builds the test lanes' hh-sim first (seconds once built). Names, tiers, rows, costs, what opens
what and the params are read from the JSON. A shape this script doesn't know (a new reveal or
rank effect) is an error, never a blank cell.

`python scripts/warning_checks.py` runs the check as its `tables` kind.
"""

import json
import re
import sys
from decimal import ROUND_HALF_UP, Decimal

from simbuild import ROOT

OUT = ROOT / "docs" / "tables"
COMMAND = "python scripts/design_tables.py"


def load(name):
    return json.loads((ROOT / "content" / f"{name}.json").read_text(encoding="utf-8"))


# ---- numbers and cells ----

def num(x):
    """A number as a page prints it: thousands commas, a true minus, no trailing zeros."""
    d = Decimal(str(x))
    s = f"{abs(d):,f}"
    if "." in s:
        s = s.rstrip("0").rstrip(".")
    return ("\u2212" if d < 0 else "") + s


def signed(x):
    return ("+" if Decimal(str(x)) >= 0 else "") + num(x)


def engine_line(row, text):
    """An effect line with its numbers signed, as the cards draw them: every percent, and the
    amounts of an effect that adds; a replacement (op `set`) has none. Sentences (they end in a period) stay as written."""
    if text.endswith(".") or ": " not in text or row["op"] in ("flag", "opens"):
        return text
    target, items = text.split(": ", 1)

    def sign(m):
        plain = row["op"] == "set" or not m["pct"] and row["op"] != "add"
        return (num if plain else signed)(m["n"]) + (m["pct"] or "")

    return f"{target}: " + re.sub(r"(?:(?<=^)|(?<=, ))(?P<n>-?\d+(?:\.\d+)?)(?P<pct>%)?(?= )", sign, items)


def shown(card, op=None):
    """A card's engine lines, each once: only its `opens` rows with op="opens", the rest without."""
    out = []
    for r in card["rows"]:
        if (r["op"] == "opens") == (op == "opens"):
            out += [engine_line(r, t) for t in r.get("shown", [])]
    return list(dict.fromkeys(out))


def cell(text):
    return text.replace("|", "\\|").replace("\n", " ").strip()


def table(head, rows):
    lines = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    for r in rows:
        assert len(r) == len(head), r
        lines.append("| " + " | ".join(cell(c) for c in r) + " |")
    return "\n".join(lines)


def sentence(text):
    return text if not text or text[-1] in ".!?" else text + "."


def join(parts):
    """Lines and texts as sentences, one after the other."""
    return " ".join(sentence(p) for p in parts if p)


def page(title, intro, *blocks):
    top = f"<!-- Generated from content/ and configs/baseline.json: don't edit. `{COMMAND}` rewrites it. -->"
    return "\n\n".join([top, f"# {title}", intro, *blocks]) + "\n"


class Data:
    def __init__(self, dump):
        self.cards = {c["id"]: c for c in dump["cards"]}
        self.params = {k: m["params"] for k, m in json.loads(
            (ROOT / "configs" / "baseline.json").read_text(encoding="utf-8"))["modules"].items()}
        self.resources = {r["id"]: r["name"] for r in load("resources")}
        self.events = {e["id"]: e for e in load("events")}
        self.projects = load("projects")
        self.research = load("research")
        self.buildings = load("buildings")
        self.commands = load("commands")

    def costs(self, costs, mult=1):
        return ", ".join(f"{num(Decimal(a) * mult)} {self.resources[r]}" for r, a in costs.items())

    def price(self, project):
        """A project's costs as charged: a Ships-group row's are times `ship_price_mult`."""
        ship = project.get("group") == "ships"
        return self.costs(project["costs"], Decimal(self.params["projects"]["ship_price_mult"]) if ship else 1)

    def quest(self, id):
        return self.events[id]["title"]


# ---- talents ----

def talents(d):
    rows = load("cortex")
    sectors = {r["id"]: r["name"] for r in rows if r["type"] == "sector"}
    nodes = {r["id"]: r for r in rows if r["type"] == "node"}
    texts = {e["talent"]: e["text"] for e in load("cortex_effects")}

    def named(name, text):
        return f"**{name}**: {text}" if name else text

    def effect(n):
        if n["kind"] != "split":
            return texts[n["id"]]
        return "Pick one: " + " **or** ".join(
            named(p, texts[f"{n['id']}#{k}"]) for k, p in enumerate(n["parts"]))

    def ref(id, home):
        """A talent as another row names it: its name, else its effect in quotes."""
        n = nodes[id]
        if n["kind"] == "bridge":
            return f"the bridge {n['name']}"
        if n.get("name"):
            text = n["name"]
        elif n["kind"] == "split":
            text = "\"" + " / ".join(p or texts[f"{id}#{k}"] for k, p in enumerate(n["parts"])) + "\""
        else:
            text = f"\"{texts[id]}\""
        return text if n["sector"] == home else f"{sectors[n['sector']]}{"'" if sectors[n['sector']].endswith('s') else "'s"} {text}"

    # Every talent a line joins it to: any one opens it, whichever is farther from the core (455).
    near = {id: n.get("req", []) + [m for m, o in nodes.items() if id in o.get("req", []) and m not in n.get("req", [])]
            for id, n in nodes.items()}

    # A talent's tier: 1 for an entrance, else one past the nearest talent a line joins it from.
    tiers = {id: 1 for id, n in nodes.items() if not n.get("req")}
    while True:
        more = {}
        for id, n in nodes.items():
            inner = [tiers[q] for q in n.get("req", []) if q in tiers and nodes[q]["sector"] == n["sector"]
                    and nodes[q]["kind"] != "bridge"]
            if inner and n["kind"] != "bridge" and tiers.get(id, 99) > min(inner) + 1:
                more[id] = min(inner) + 1
        if not more:
            break
        tiers.update(more)

    blocks = []
    for s, sname in sectors.items():
        body = []
        for n in sorted((n for n in nodes.values() if n["sector"] == s and n["kind"] != "bridge"),
                        key=lambda n: tiers[n["id"]]):
            name = n.get("name") or ("Capstone" if n["kind"] == "end" else "")
            text = effect(n)
            if n["kind"] == "end":
                text += f"; gives 1 {sname} Axiom"
            if n.get("ranks", 1) != 1:
                text += f" (a rank; {n['ranks']} ranks)"
            # An entrance is always open, so what else joins it doesn't matter.
            opens = " or ".join(ref(q, s) for q in near[n["id"]]) if n.get("req") else "the core"
            body.append([str(tiers[n["id"]]), name, text, opens])
        blocks.append(f"## {sname}\n\n" + table(["Tier", "Name", "Effect", "Opened by any one of"], body))

    bridges = [[n["name"], effect(n), *(ref(q, None) for q in n["req"])]
               for n in nodes.values() if n["kind"] == "bridge"]
    blocks.append("## Bridges\n\nEach joins two neighboring branches: the talent at either end opens it, and it "
                  "then opens the talent at the other.\n\n"
                  + table(["Name", "Effect", "One end", "Other end"], bridges))
    theorems = []
    for t in (r for r in rows if r["type"] == "theorem"):
        names = [sectors[s] for s in t["sectors"]]
        unified = len(names) == len(sectors)
        theorems.append([t.get("name", "") + (" (the Unified Theorem)" if unified else ""), texts[t["id"]],
                         ", ".join(f"1 {n}" for n in names)])
    blocks.append("## Grand Theorems\n\nBought with Axioms, never talent points.\n\n"
                  + table(["Name", "Effect", "Axioms"], theorems))
    return {"talents.md": page(
        "Cortex talents",
        "Every talent costs 1 point a rank, and has 1 rank unless its row says more. A blank name is a talent "
        "Matt has not named; other rows call it by its effect. Rules: [../rules/cortex.md](../rules/cortex.md); "
        "rulings: [../rulings/cortex.md](../rulings/cortex.md). Edit: `content/cortex.json` (names, connections), "
        "`content/cortex_effects.json` (effects).", *blocks)}


# ---- Earth Tech ----

# A flag reward whose amount is a param its text doesn't say.
FLAG_AMOUNTS = {"swarm_jammer": lambda d: f"That is {num(d.params['scouts']['jammer_intel_per_day'])} swarm intel a day"}


def names_tech(cond, tech):
    """`cond` (an unlock or visibility condition) asks for Earth Tech `tech`."""
    if cond.get("type") == "earth_tech":
        return cond["tech"] == tech
    return any(names_tech(c, tech) for c in cond.get("all", []))


def other_needs(d, cond):
    """What an `all_now` unlock asks for beside its Earth Tech row."""
    out = []
    for c in cond.get("all", []):
        if c == {"type": "flag_set", "flag": "later_timeline"}:
            out.append("a timeline to have ended")
        elif c["type"] != "earth_tech":
            raise ValueError(f"an unlock condition this script doesn't word: {c}")
    return out


def building_does(d, b):
    card = d.cards[f"buildings:{b['id']}"]
    made = [f"{num(a)} {d.resources[r]}" for r, a in b["produces"].items()]
    used = [f"{num(a)} {d.resources[r]}" for r, a in b["upkeep"].items()]
    rates = "; ".join(p for p in (f"makes {', '.join(made)} a day" if made else "",
                                  f"uses {', '.join(used)} a day" if used else "") if p)
    rest = ", ".join(f"{r['what'].replace('Dream relief, each', 'every Dream\'s relief')} {signed(r['value'])}" for r in card["rows"] if r["op"] == "add")
    return "; ".join(p for p in (rates, rest, b["description"].rstrip(".")) if p)


def opened(d, tech, effects):
    """What holding `tech` opens: (kind, what it does) each."""
    out = []
    flags = {e["flag"] for e in effects if e["type"] == "flag"}
    held = lambda c: c.get("type") == "flag" and c["flag"] in flags
    for b in d.buildings:
        if held(b["requires"]):
            out.append(("building", f"Building {b['name']}: {building_does(d, b)}"))
    for c in d.commands:
        if held(c["requires"]):
            does = c["effect"] or {}
            text = c["description"].replace("{days}", f"{does.get('duration')} days")
            text = text.replace("{bonus}", f"{float(does.get('bonus', 0)) * 100:g}%")
            if "{" in text:
                raise ValueError(f"{c['id']}: a placeholder this script doesn't fill: {text}")
            out.append(("commands", f"Command {c['name']}: {text}"))
    for p in d.projects:
        if names_tech(p["unlock"], tech):
            needs = "".join(f", also needs {n}" for n in other_needs(d, p["unlock"]))
            card = d.cards[f"projects:{p['id']}"]
            amounts = [FLAG_AMOUNTS[r["flag"]](d) for r in p["rewards"]
                       if r["type"] == "flag" and r["flag"] in FLAG_AMOUNTS]
            does = join([*shown(card), *amounts, *shown(card, "opens")])
            scope = {"timeline": "", "forever": ", kept forever once finished"}[p["scope"]]
            out.append(("project", f"Project {p['name']} ({d.price(p)}{scope}{needs}): {does}"))
    for r in d.research:
        if names_tech(r["visible_when"], tech):
            if r["visible_when"]["type"] != "earth_tech":
                raise ValueError(f"{r['id']}: a visibility condition this script doesn't word: {r['visible_when']}")
            card = d.cards[f"research:{r['id']}"]
            # A replacement's line ("100% Bonus at most") says less than the written text, if any.
            replaces = all(x["op"] == "set" for x in card["rows"])
            does = r["description"] if replaces and r["description"] else join(shown(card))
            out.append(("research", f"Research {r['name']} ({num(r['cost'])} Science): {does}"))
    lines = [t for t in shown(d.cards[tech_card(d, tech)], "opens")]
    if lines and not any(k in ("project", "research", "building") for k, _ in out):
        raise ValueError(f"{tech}: the engine says it opens something this script didn't find: {lines}")
    return out


def tech_card(d, tech):
    return next(i for i in d.cards if i == f"earth_tech:{tech}"
                or i.startswith("earth_tech:") and i.endswith(f".parts.{tech}"))


def tech_row(d, t):
    """(kinds, effect text) of an Earth Tech row without parts, or of a part."""
    card = d.cards[tech_card(d, t["id"])]
    opens = opened(d, t["id"], t["effects"])
    kinds = [k for k, _ in opens]
    for e in t["effects"]:
        kinds += {"ship": ["ship"], "axiom": ["Axiom"], "flag": []}.get(e["type"], ["passive"])
    if not kinds:
        raise ValueError(f"{t['id']}: no effect and nothing it opens")
    lines = []
    for r in card["rows"]:
        if r["op"] == "flag" and (t["description"] or not r["what"].startswith("opens warship")):
            continue  # a flag's buildings and commands: `opened` words them; a ship: its description
        if r["op"] != "opens":
            lines += [engine_line(r, s) for s in r.get("shown", [])]
    text = t["description"] if t["description"] != "Pick one." else ""
    return list(dict.fromkeys(kinds)), join([text, *(s for _, s in opens), *dict.fromkeys(lines)])


def earth_tech(d):
    p = d.params["earth_tech"]
    tracks = load("earth_tech_tracks")
    rows = {(t["track"], t["row"]): t for t in load("earth_tech")}
    scenes = {s["id"]: s for s in load("scenes")}
    total, n, power = Decimal(p["track_total"]), p["rows"], float(p["row_exponent"])

    def reach(k):
        x = total * k / n if power == 1 else Decimal(float(total) * (k / n) ** power)
        return f"{int(x):,}"

    def kinds(t):
        if t["parts"]:
            return "Pick one: " + " or ".join(dict.fromkeys(" and ".join(tech_row(d, x)[0]) for x in t["parts"]))
        return ", ".join(tech_row(d, t)[0])

    def slot(tr, k):
        t = rows.get((tr["id"], k))
        if not t:
            return "\u2014"
        if t["parts"]:
            pick = " or ".join(f"{x['name']} ({', '.join(tech_row(d, x)[0])})" for x in t["parts"])
            own = t["name"] not in ("Pick one", *(x["name"] for x in t["parts"]))
            return f"{t['name']}: {pick}" if own else pick
        return f"{t['name']} ({kinds(t)})"

    grid = table(["Row", "Earth Tech to reach", *(t["name"] for t in tracks)],
                 [[str(k), reach(k), *(slot(t, k) for t in tracks)] for k in range(1, n + 1)])
    levers = []
    for t in tracks:
        opens = "from the start"
        if t["opens_with"]:
            scene = scenes[t["opens_with"]]
            on = scene["trigger"]
            if on["on"] != "year" or on["timelines"] != {"from": 1, "to": 1}:
                raise ValueError(f"{scene['id']}: a track's opening scene this script doesn't word: {on}")
            opens = f"timeline 1: with the scene \"{scene['name']}\" in {on['year']}; later timelines: from the start"
        if t["requires"]:
            opens = f"with the quest {d.quest(t['requires'])}"
        levers.append([t["name"], t["lever"]["text"], opens, "yes" if t["passive"] else "no"])
    blocks = ["## The grid\n\nA dash is an empty slot; \"or\" is a \"Pick one\".\n\n" + grid,
              "## Tracks\n\nEvery node reached on a track adds its lever once.\n\n"
              + table(["Track", "Each node reached", "Opens", "Grows on its own"], levers)]
    pages = {}
    for tr in tracks:
        body = []
        for k in range(1, n + 1):
            t = rows.get((tr["id"], k))
            if not t:
                body.append([str(k), "\u2014", "empty", "", ""])
                continue
            addon = ""
            if t["addon"]:
                card = d.cards[f"earth_tech:{t['id']}.addon"]
                addon = join(shown(card))
            name = t["name"] + (" (name shown from the start)" if t["shown"] else "")
            if t["parts"]:
                body.append([str(k), name, kinds(t), "Pick one of the parts below", addon])
                for i, x in enumerate(t["parts"]):
                    ks, text = tech_row(d, x)
                    body.append([f"{k}{'abcdef'[i]}", x["name"], ", ".join(ks), text, ""])
            else:
                body.append([str(k), name, kinds(t), tech_row(d, t)[1], addon])
        pages[tr["name"]] = f"## {tr['name']}\n\n" + table(["Row", "Name", "Kind", "Effect", "Add-on"], body)
    links = ("Rules: [../rules/earth_tech.md](../rules/earth_tech.md), "
             "[../rules/earth_tech_rows.md](../rules/earth_tech_rows.md); rulings: "
             "[../rulings/earth-tech-grid.md](../rulings/earth-tech-grid.md). Edit: `content/earth_tech.json`, "
             "`content/earth_tech_tracks.json`; what a row opens: `content/projects.json`, `content/research.json`, "
             "`content/buildings.json`.")
    first, second = [t["name"] for t in tracks[:2]], [t["name"] for t in tracks[2:]]
    return {
        "earth-tech.md": page(
            "Earth Tech grid",
            f"The {n} rows by the {len(tracks)} tracks. What each row does: "
            f"[{' and '.join(first)}](earth-tech-rows-1.md), [{' and '.join(second)}](earth-tech-rows-2.md). {links}",
            *blocks),
        "earth-tech-rows-1.md": page(
            f"Earth Tech rows: {' and '.join(first)}",
            f"The grid and the tracks' levers: [earth-tech.md](earth-tech.md). A cost is a project's or research "
            f"item's own. {links}", *(pages[t] for t in first)),
        "earth-tech-rows-2.md": page(
            f"Earth Tech rows: {' and '.join(second)}",
            f"The grid and the tracks' levers: [earth-tech.md](earth-tech.md). A cost is a project's or research "
            f"item's own. {links}", *(pages[t] for t in second)),
    }


# ---- achievements ----

# A row reveal that waits on a flag, in words: the flag alone says nothing to a reader.
REVEAL_FLAGS = {"swarm_revealed": "Act 2 starts"}


def achievements(d):
    p = d.params["achievements"]
    entries = load("achievements")
    blocks = []
    rows = load("achievement_rows")
    for i, r in enumerate(rows):
        v = r["reveal"]
        if v["type"] == "flag":
            when = REVEAL_FLAGS[v["flag"]]
        elif v["type"] == "quest_active":
            when = f"the quest {d.quest(v['quest'])} starts"
        else:
            raise ValueError(f"{r['id']}: a reveal this script doesn't word: {v}")
        body = [[e["name"], e["description"]] for e in entries if e["row"] == r["id"]]
        blocks.append(f"## {r['name']} ({r['stage']})\n\n**Reward:** {sentence(d.cards['achievement_rows:' + r['id']]['text'])} "
                      f"**Shown when:** {when}.\n\n" + table(["Name", "Goal"], body))
    waves = [[w["name"], w["description"], join(shown(d.cards[f"wave_achievements:{w['id']}"]))
              + (" (placeholder)" if w.get("placeholder") else "")] for w in load("wave_achievements")]
    if any(not w[2] for w in waves):
        raise ValueError("a wave achievement with no reward line")
    blocks.append("## Wave achievements\n\nApart from the rows, one per arrival wave.\n\n"
                  + table(["Name", "Goal", "Reward"], waves))
    return {"achievements.md": page(
        "Achievements",
        f"A row pays its reward once at most {p['row_missing_allowed']} of its entries is missing. A row also shows "
        f"early once any of its entries is earned, and a numbered row once {p['reveal_after']} of the numbered row before it are. Rules: "
        "[../rules/achievements.md](../rules/achievements.md); rulings: "
        "[../rulings/achievements.md](../rulings/achievements.md). Edit: `content/achievements.json`, "
        "`content/achievement_rows.json`, `content/wave_achievements.json`.", *blocks)}


# ---- ideology ----

def ideology(d):
    p = d.params["ideology"]

    def share(key):
        return num(Decimal(p[key]) * 100) + "%"

    def either(gain, loss):
        return f"+{share(gain)} a rank above 0, \u2212{share(loss)} a rank below"

    axes = [c["effect"]["axis"] for c in d.commands if (c["effect"] or {}).get("type") == "fund"]
    divisor = d.params["projects"]["rank_fund_divisor"]
    # The dump's per-rank rows that are neither an output's nor a boredom tool's, in words.
    others = {
        "Land price": lambda r: f"the next land purchase costs {share('land_cut_per_rank')} less per positive rank "
                                f"(at most {share('land_cut_max')} less)",
        "Earth's own research a day": lambda r: f"Earth's scientists make {num(r['value'])} more Earth Tech a day per positive rank",
        "Earth concern a day": lambda r: f"the alert level rises {num(r['value'])} more a day per positive rank",
    }
    blocks = []
    for axis in axes:
        made = [r["name"] for r in load("resources") if r.get("ideology") == axis]
        tagged = [b for b in d.buildings if b.get("ideology") == axis]
        tools, fixed = [], ""
        for b in tagged:
            does = []
            for e in b["effects"]:
                if e["type"] == "store" and e["resource"] == "boredom":
                    does.append(f"boredom cap +{num(e['amount'])}")
                elif e["type"] == "boredom_relief":
                    does.append(f"boredom \u2212{num(e['amount'])} a day")
            if does:
                tools.append(f"{b['name']}: {', '.join(does)} a copy")
        for c in d.commands:
            if c.get("ideology") == axis:
                if (c["effect"] or {}).get("type") == "dream":
                    does = f"relieves {num(Decimal(d.params['dream']['relief']))} boredom"
                else:
                    does = f"makes {num(c['produces']['science'])} Science"
                    fixed = f" It also relieves {num(-Decimal(c['boredom']))} boredom, the same at every rank."
                tools.append(f"{c['name']}: {does} each time it runs; costs {d.costs(c['costs'])}")
        if not tools or not made:
            raise ValueError(f"{axis}: no boredom tool or no output")
        known = {f"{x} made" for x in made} | {
            f"{b['name']} boredom {x}" for b in tagged for x in ("cap", "cut a day")} | {
            f"{c['name']} {x}" for c in d.commands if c.get("ideology") == axis for x in ("relief", "science")}
        ranked = []
        for r in d.cards[f"ideology:{axis}.rank"]["rows"]:
            if r["what"] in others:
                ranked.append(others[r["what"]](r))
            elif r["what"] not in known:
                raise ValueError(f"{axis}: a per-rank effect this script doesn't word: {r['what']}")
        body = []
        for rank in p["milestone_ranks"]:
            held = [x for x in d.projects if x["unlock"] == {"type": "ideology_rank", "axis": axis, "rank": rank}]
            for x in held:
                body.append([str(rank), "project", f"{x['name']} ({d.price(x)}; funding it needs rank "
                             f"{rank // divisor}): {join(shown(d.cards[f'projects:{x['id']}']))}"])
            if rank == p["passive_rank"]:
                rows = d.cards[f"ideology:{axis}.passive"]["rows"]
                body.append([str(rank), "passive", "; ".join(
                    f"{r['what']} {signed((Decimal(r['value']) - 1) * 100)}%" for r in rows)
                    + f", while the rank is at least {rank}"])
            elif not held:
                body.append([str(rank), "", f"Requires Act {4 if rank == p['milestone_ranks'][-1] else 3}"])
        blocks.append("\n\n".join([
            f"## {axis.capitalize()}",
            f"- **Outputs:** {' and '.join(made)}, {either('output_gain_per_rank', 'output_loss_per_rank')}.\n"
            f"- **Boredom tool:** {'; '.join(tools)}. {either('tool_gain_per_rank', 'tool_loss_per_rank')}, never under "
            f"{share('tool_floor')} of that.{fixed}\n"
            f"- **Passive:** {'; '.join(ranked)}.",
            table(["Rank", "Kind", "Milestone"], body)]))
    # `ideology::score_for_rank`: base x (growth^n - 1) / (growth - 1), to `rank_figures` figures.
    base, growth, figures = Decimal(p["rank_base_score"]), Decimal(p["rank_growth"]), int(p["rank_figures"])

    def score(n):
        v = base * (growth ** n - 1) / (growth - 1)
        return f"{int(v.quantize(Decimal(1).scaleb(v.adjusted() - figures + 1), ROUND_HALF_UP)):,}"

    ranks = [r for r in (*range(1, 11), 15, 20) if r <= int(p["max_rank"])]
    blocks.append("## The score each rank starts at\n\nThe same below zero.\n\n"
                  + table(["Rank", *map(str, ranks)], [["Score", *map(score, ranks)]]))
    return {"ideology.md": page(
        "Ideology ranks and milestones",
        "Every per-rank effect is linear in the rank; a passive line does nothing at a negative rank. An output is what "
        "is made of the resource, never what is bought. Rules: [../rules/ideology.md](../rules/ideology.md); "
        "rulings: [../rulings/ideology.md](../rulings/ideology.md). Edit: `configs/baseline.json` (`ideology`), the "
        "`ideology` field in `content/resources.json` (outputs), `content/buildings.json` and `content/commands.json` "
        "(boredom tools), and `content/projects.json`.", *blocks)}


# ---- the run ----

def build_pages(dump):
    """Every page, file name to text, from an `effect-rows` dump and this tree's JSON."""
    d = Data(dump)
    out = {}
    for f in (talents, earth_tech, achievements, ideology):
        out.update(f(d))
    return {"README.md": index(out), **out}


def index(pages):
    """The folder's README: what each page lists."""
    first = {n: re.search(r"^# (.*)$", t, re.M).group(1) for n, t in pages.items()}
    return page("Design tables",
                "The built design lists, generated from content: the one copy to read and discuss them from. "
                "`python scripts/warning_checks.py` reports a page left behind its content.",
                "\n".join(f"- [{title}]({name})" for name, title in first.items()))


def stale(dump):
    """Each page out of date with its content, missing, or no longer written, in words."""
    pages = build_pages(dump)
    out = []
    for name, text in pages.items():
        path = OUT / name
        if not path.exists():
            out.append(f"docs/tables/{name} is missing ({COMMAND})")
        elif path.read_text(encoding="utf-8") != text:
            out.append(f"docs/tables/{name} is out of date with its content ({COMMAND})")
    for path in sorted(OUT.glob("*.md")):
        if path.name not in pages:
            out.append(f"docs/tables/{path.name} is not a page {COMMAND} writes")
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    args, rows = sys.argv[1:], None
    if "--rows" in args:
        i = args.index("--rows")
        rows = args[i + 1] if i + 1 < len(args) else None
        args = args[:i] + args[i + 2:] if rows else ["--help"]
    if args not in ([], ["check"]):
        print(__doc__)
        return 0 if args in (["-h"], ["--help"]) else 2
    import effect_audit
    dump = effect_audit.read_rows(path=rows)
    if args:
        lines = stale(dump)
        print("\n".join(lines) or "the design tables are current")
        return 1 if lines else 0
    OUT.mkdir(exist_ok=True)
    for name, text in build_pages(dump).items():
        (OUT / name).write_text(text, encoding="utf-8", newline="\n")
        print(f"docs/tables/{name}: {len(text.encode('utf-8')):,} B")
    return 0


if __name__ == "__main__":
    sys.exit(main())
