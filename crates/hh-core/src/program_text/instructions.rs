//! The instruction panel's list (334): every line shape the Text view's panel offers, with
//! its choices, for one game and cursor. Split from `program_text.rs` (397); it reads that
//! file's grammar (`op_text` and its helpers) and adds none.

use serde::Serialize;

use super::*;
use crate::state::{Named, VarLife, VarValue};

/// One entry of the instruction panel (334): one per instruction shape, never one per thing.
/// `label` is the shape in words, an optional part in brackets (359: `build <building> [up to N]`); `text` the line it inserts,
/// filled with defaults; `card` the card a hover shows (`command:<id>`, `building:<id>`,
/// `research:<id>`, `project:<id>`; 293: `track:<id>`, `part:<id>`, `funnel`,
/// `cortex_setup:<name>`; 420: `help:<id>`, the verb's own card, its text the panels row
/// `programs.<id>_help`: a shape whose choices' cards differ shows this one, never one
/// choice's). A shape with a thing slot lists its `choices`, every thing it can
/// name (376: unlocked at any point this career), each filled in: the panel's filter shows
/// them (typing "solar" finds `build solar panel`); the list itself shows only the shape.
/// (376) `unavailable`: a line naming a thing unlocked earlier this career but locked this
/// run (absent when false): the panel grays it, still insertable.
/// (509) An entry is the instruction's simplest useful form; `forms` are its longer ones, listed
/// under it with the panel's "Show all forms" and always found by its filter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Instruction {
    pub label: String,
    pub text: String,
    pub card: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<InstructionChoice>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unavailable: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub forms: Vec<Instruction>,
}

/// One thing a shape can name: its name, the line filled with it and its card (376: grayed
/// when `unavailable`, as [`Instruction`]'s).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstructionChoice {
    pub name: String,
    pub text: String,
    pub card: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unavailable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstructionGroup {
    pub name: &'static str,
    pub items: Vec<Instruction>,
}

impl InstructionGroup {
    /// (509) Every form, each entry's longer ones after it.
    pub fn all(&self) -> impl Iterator<Item = &Instruction> {
        self.items.iter().flat_map(|i| std::iter::once(i).chain(&i.forms))
    }
}

/// (509) An entry with its longer forms under it; with no entry to stand under, each form is one.
fn with_forms(entry: Option<Instruction>, forms: Vec<Option<Instruction>>) -> Vec<Option<Instruction>> {
    match entry {
        Some(i) => vec![Some(Instruction { forms: forms.into_iter().flatten().collect(), ..i })],
        None => forms,
    }
}

/// (393) The Fund commands' verb (`view::CommandView::verb`): one `fund <ideology>` entry.
const FUND_VERB: &str = "Fund";

/// (524) The shape of a line that declares a variable, (527) `timeline` or `forever` before it in its
/// longer forms.
const VAR: &str = "var <NAME> = <value>";

/// (487) The shape of a line that gives a variable a value.
const ASSIGN: &str = "<variable> = <value>";

/// (496) The shapes of a list and of the line that reads one.
const LIST: &str = "<list> = [<entry>, <entry>, ...]";
const LOOKUP: &str = "<variable> = <list>[<number>]";

/// The number a shape's count or amount slot starts at (334: Matt, "N = 2").
const DEFAULT_N: u32 = 2;

/// The speed the `set speed` entry starts at.
const DEFAULT_SPEED: u32 = 10;

/// (523) The science `research cheapest below N` starts at, its card's example.
const DEFAULT_BELOW: u32 = 500;

/// The instruction panel's groups (334): one entry per instruction, (509) its longer forms under it, so the list's
/// length doesn't grow with content. Only what the game has revealed (the editor's lists:
/// visible commands, buildings and research, open projects, the library, the readings on
/// offer; 376: each unlocked at any point this career) and the player can use: a line
/// `programs::locked` this run is left out unless only the thing it names is locked and that
/// thing was unlocked earlier this career (`programs::feature_locked`; then `unavailable`),
/// a shape with no thing left with it, and a group left empty with them. A shape's line
/// names its first thing, preferring one usable now (a building or research affordable, a
/// row's part reached and unpicked); a count or amount is 2 ([`DEFAULT_N`]), the funnel's
/// share is today's, a condition `> 0` (`while credits < 1000`). `else` is listed only when
/// an `else` line inserted below text line `cursor` of `text` reads where it stands; its text
/// carries the indent it takes ([`else_indent`]); 438: `else if` likewise ([`chain_indent`]);
/// 463: `break` only where it reads there ([`break_fits`]). The variables are the game's: a tab's
/// draft is asked about in [`super::drafted`].
pub fn instructions(r: &Rules, g: &GameState, text: &str, cursor: usize) -> Vec<InstructionGroup> {
    let v = r.view(g);
    let usable = |op: &Op| programs::locked(r, g, &Entry::new(op.clone())).is_none();
    // 376: a line kept: usable now, or its kind open and the thing it names unlocked at any
    // point this career (the view's lists).
    let kept_op = |op: &Op| {
        usable(op) || (known_thing(r, &v, g, op) && programs::feature_locked(r, g, &Entry::new(op.clone())).is_none())
    };
    // 376: usable now and not grayed in Blocks: the view's choice for an `act` line's target
    // and its reading for an `if` or `while` (`unavailable`), so both editors gray alike.
    let now = |op: &Op| {
        let grayed = match op {
            Op::Act { verb, target: Some(t), .. } => v
                .verbs
                .iter()
                .find(|x| x.verb == *verb)
                .and_then(|x| x.targets.as_ref())
                .and_then(|ts| ts.iter().find(|c| c.value == *t))
                .is_some_and(|c| c.unavailable),
            Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
                v.readings.iter().any(|o| o.unavailable && o.reading == when.first.reading)
            }
            _ => false,
        };
        usable(op) && !grayed
    };
    // A shape with no thing slot: its line, if kept.
    let plain = |op: Op, card: Option<String>| {
        kept_op(&op).then(|| Instruction {
            label: op_text(&op),
            text: op_text(&op),
            card,
            choices: Vec::new(),
            unavailable: !now(&op),
            forms: Vec::new(),
        })
    };
    // A shape with a thing slot: each thing's line (name, op, card, preferred), the kept ones
    // listed; the entry's line is the first preferred usable one's, else the first usable,
    // else the first.
    // 420: `help` names the shape's own card (`help:<id>`: what the verb does, whatever it
    // names); with none the entry shows its line's card (one that is the same for every
    // choice). Each choice keeps its own card either way; 424: one with none shows `help`'s.
    let shape = |label: &str, help: Option<&str>, things: Vec<(String, Op, Option<String>, bool)>| {
        let kept: Vec<_> = things.into_iter().filter(|(_, op, _, _)| kept_op(op)).collect();
        let first = kept
            .iter()
            .find(|t| t.3 && now(&t.1))
            .or_else(|| kept.iter().find(|t| now(&t.1)))
            .or_else(|| kept.first())?;
        let (text, card) = (op_text(&first.1), help.map(|h| format!("help:{h}")).or_else(|| first.2.clone()));
        let choices = kept
            .iter()
            .map(|(name, op, card, _)| InstructionChoice {
                name: name.clone(),
                text: op_text(op),
                // 424: a choice with no card of its own (`set speed pause`) shows the shape's.
                card: card.clone().or_else(|| help.map(|h| format!("help:{h}"))),
                unavailable: !now(op),
            })
            .collect();
        Some(Instruction { label: label.to_string(), text, card, choices, unavailable: false, forms: Vec::new() })
    };
    let act = |verb, target: Option<&str>, tab: Option<u32>, amount: Option<Amount>| {
        Op::act(verb, target, tab.map(Tab::At), amount)
    };
    let n = Some(Amount::N(DEFAULT_N));
    // 424: a plain entry's own card (`buy land`, `pay atlas`, `assign processors`).
    let help = |id: &str| Some(format!("help:{id}"));
    let targets = |verb: Verb| -> Vec<(String, String)> {
        v.verbs
            .iter()
            .find(|x| x.verb == verb)
            .and_then(|x| x.targets.as_ref())
            .map_or(Vec::new(), |t| t.iter().map(|c| (c.value.clone(), c.label.clone())).collect())
    };
    let buildings: Vec<_> = v.buildings.iter().filter(|b| b.known).collect();
    // A building the next copy of which can be bought now.
    let buyable = |b: &crate::view::BuildingView| b.short.is_empty();
    let mut groups = Vec::new();
    let mut group = |name: &'static str, items: Vec<Option<Instruction>>| {
        let items: Vec<Instruction> = items.into_iter().flatten().collect();
        if !items.is_empty() {
            groups.push(InstructionGroup { name, items });
        }
    };

    // Commands stay concrete: a short fixed list; a parameterized command (351: Buy, Promote)
    // is one shape where its first shown row stands, a choice per shown target. 393: the pad
    // commands are the Pads group's lines; the commands of one family (Overclock, Fund) are
    // one shape, a choice per shown command, Fund's beside `fund <project>` below.
    let shown: Vec<_> = v.commands.iter().filter(|c| c.known).collect();
    let card = |id: &str| Some(format!("command:{id}"));
    // A command's family: its verb, for a per-target command in no group.
    let fam = |c: &crate::view::CommandView| c.verb.filter(|_| c.group.is_none());
    let family = |verb: &str, slot: &str| {
        let rows: Vec<_> = shown.iter().filter(|c| fam(c) == Some(verb)).collect();
        let things = rows
            .iter()
            .map(|x| {
                let op = Op::command(x.id, None, 1);
                (x.target.unwrap_or(x.name).to_string(), op, card(x.id), true)
            })
            .collect();
        let slot = if slot.is_empty() {
            rows.iter().map(|x| norm(x.target.unwrap_or(x.name))).collect::<Vec<_>>().join(" | ")
        } else {
            slot.to_string()
        };
        // The Fund commands' card is apart from `fund <project>`'s.
        let help = if verb == FUND_VERB { "fund_ideology".to_string() } else { norm(verb).replace(' ', "_") };
        shape(&format!("{} <{slot}>", norm(verb)), Some(&help), things)
    };
    let is_pads = |id: &str| content().command(id).is_some_and(|c| c.pads());
    group(
        "Commands",
        shown
            .iter()
            .enumerate()
            .filter(|(i, c)| c.group.is_none() || shown.iter().position(|x| x.group == c.group) == Some(*i))
            .filter(|(_, c)| !is_pads(c.id) && fam(c) != Some(FUND_VERB))
            .filter(|(i, c)| fam(c).is_none() || shown.iter().position(|x| fam(x) == fam(c)) == Some(*i))
            .map(|(_, c)| {
                if let Some(f) = fam(c) {
                    return family(f, "");
                }
                let (Some(group), Some(g)) = (c.group, c.group.and_then(|g| content().command_group(g))) else {
                    return plain(Op::command(c.id, None, 1), card(c.id));
                };
                let things = shown
                    .iter()
                    .filter(|x| x.group == Some(group))
                    .map(|x| {
                        let op = Op::command(group, x.target_id, 1);
                        (x.target.unwrap_or(x.name).to_string(), op, card(x.id), true)
                    })
                    .collect();
                shape(&format!("{} <{}>", norm(&g.name), g.slot), Some(&g.id), things)
            })
            .collect(),
    );

    let build_things = |up_to: Option<u32>| {
        buildings
            .iter()
            .map(|b| {
                let op = Op::Build { building: b.id.to_string(), up_to };
                (b.name.to_string(), op, Some(format!("building:{}", b.id)), buyable(b))
            })
            .collect::<Vec<_>>()
    };
    group(
        "Build",
        vec![
            // 359: an optional part in brackets, one entry with it.
            shape("build <building> [up to N]", Some("build"), build_things(None)),
            // 388: `up to N` optional too; the entry inserts plain `buy land`.
            plain(Op::BuyLand { up_to: None }, help("buy_land"))
                .map(|i| Instruction { label: "buy land [up to N]".into(), ..i }),
        ],
    );

    // 393: the pad commands' lines once shown, one shape each: every pad (none named) first,
    // then a choice per good.
    // Traded goods the player has seen.
    let goods: Vec<(String, String)> = targets(Verb::SetPads)
        .into_iter()
        .filter(|(good, _)| v.resources.iter().any(|x| x.known && x.id == good.as_str()))
        .collect();
    let mut pads = Vec::new();
    for launch in [false, true] {
        let Some(c) = content().pad_command(launch).filter(|c| v.commands.iter().any(|x| x.visible && x.id == c.id))
        else {
            continue;
        };
        let line = |good: Option<&String>| Op::command(&c.id, good.map(String::as_str), 1);
        let things = std::iter::once(("all".to_string(), line(None), card(&c.id), true))
            .chain(goods.iter().map(|(id, name)| (name.clone(), line(Some(id)), card(&c.id), false)))
            .collect();
        pads.push(shape(&format!("{} [good]", norm(&c.name)), (!launch).then_some("load_pads"), things));
    }
    if !pads.is_empty() {
        // 569: every good (`all`) or one, exactly N; the entry inserts the first good's line.
        let things = std::iter::once(("all".to_string(), act(Verb::SetPads, None, None, n), None, false))
            .chain(goods.iter().map(|(id, name)| (name.clone(), act(Verb::SetPads, Some(id), None, n), None, true)))
            .collect();
        pads.push(shape("set pads <good | all> N", Some("set_pads"), things));
        // 560: the loading priority, one good or (a longer form) several.
        let line = |ids: &[&String]| {
            let target = crate::state::join_target(ids);
            act(Verb::Prioritize, Some(&target), None, None)
        };
        let things = goods.iter().map(|(id, name)| (name.clone(), line(&[id]), None, true)).collect();
        let several = match goods.as_slice() {
            [(a, _), (b, _), ..] => plain(line(&[a, b]), help("prioritize_several"))
                .map(|i| Instruction { label: "prioritize <good>, <good>".into(), ..i }),
            _ => None,
        };
        pads.extend(with_forms(shape("prioritize <good>", Some("prioritize"), things), vec![several]));
    }
    group("Pads", pads);

    // Only buildings that can be switched off (269: those with upkeep); one owned now first.
    let run_things = buildings
        .iter()
        .filter(|b| b.pausable)
        .map(|b| {
            let op = act(Verb::Run, Some(b.id), None, n);
            (b.name.to_string(), op, Some(format!("building:{}", b.id)), b.owned > 0)
        })
        .collect();
    group("Buildings on/off", vec![shape("run <building> <N | all>", Some("run"), run_things)]);

    // 293: the Mass Driver's good; Metaprogramming's Earth Tech lines.
    let mut tl = Vec::new();
    // 376: once the Mass Driver is unlocked at any point this career (the view's verb).
    if v.verbs.iter().any(|x| x.verb == Verb::SetMassDriver) {
        let card = Some(format!("building:{}", crate::modules::shipments::MASS_DRIVER));
        // 513: and No cargo, which stops it.
        let none = (programs::NO_CARGO.to_string(), "No cargo".to_string());
        let things = goods
            .iter()
            .chain([&none])
            .map(|(id, name)| (name.clone(), act(Verb::SetMassDriver, Some(id), None, None), card.clone(), true))
            .collect();
        tl.push(shape("set mass driver <good | no cargo>", None, things));
    }
    let named = targets(Verb::Focus);
    let two = crate::modules::earth_tech::focus_target(named.iter().take(2).map(|(id, _)| id.as_str()));
    let two = two.filter(|_| named.len() > 1);
    let tracks = named
        .into_iter()
        .map(|(id, name)| (name, act(Verb::Focus, Some(&id), None, None), Some(format!("track:{id}")), true));
    let several = two.and_then(|t| {
        plain(act(Verb::Focus, Some(&t), None, None), help("focus_several"))
            .map(|i| Instruction { label: "focus <track>, <track>".into(), ..i })
    });
    tl.extend(with_forms(shape("focus <track>", Some("focus"), tracks.collect()), vec![several]));
    // A part waiting for its pick is preferred (reached, its row unpicked).
    let waiting = |part: &str| {
        v.earth_tech.as_ref().is_some_and(|et| {
            et.tracks
                .iter()
                .flat_map(|t| &t.upgrades)
                .any(|u| u.reached && !u.held && u.parts.iter().any(|p| p.id == part))
        })
    };
    let parts = targets(Verb::Pick)
        .into_iter()
        .map(|(id, name)| {
            // 664: a pick of Chorus Tech's has its own card; one that can be taken now is preferred.
            let (card, w) = match crate::modules::chorus::of_line(&id) {
                Some((p, track)) => {
                    (format!("chorus:{}", p.id), crate::modules::chorus::blocked(r, g, p, track).is_none())
                }
                None => (format!("part:{id}"), waiting(&id)),
            };
            (name, act(Verb::Pick, Some(&id), None, None), Some(card), w)
        })
        .collect();
    tl.push(shape("pick <part>", Some("pick"), parts));
    if v.verbs.iter().any(|x| x.verb == Verb::SendScience) {
        let funnel = Some(Amount::N(g.saga.earth_tech.funnel));
        tl.push(
            plain(act(Verb::SendScience, None, None, funnel), Some("funnel".into()))
                .map(|i| Instruction { label: "send science N%".into(), ..i }),
        );
    }
    if v.verbs.iter().any(|x| x.verb == Verb::PayAtlas) {
        tl.push(
            plain(act(Verb::PayAtlas, None, None, Some(Amount::N(ATLAS_PERCENT))), help("pay_atlas"))
                .map(|i| Instruction { label: "pay atlas [N%]".into(), ..i }),
        );
    }
    if v.verbs.iter().any(|x| x.verb == Verb::PayCipher) {
        tl.push(plain(act(Verb::PayCipher, None, None, None), help("pay_cipher")));
    }
    group("Timeline", tl);

    let cheapest = crate::modules::programs::CHEAPEST;
    let research = targets(Verb::Research)
        .into_iter()
        .filter(|(id, _)| id != cheapest)
        .map(|(id, name)| {
            let now = v.research.iter().any(|x| x.id == id.as_str() && x.affordable && !x.done);
            (name, act(Verb::Research, Some(&id), None, None), Some(format!("research:{id}")), now)
        })
        .collect();
    let on_offer = targets(Verb::Research).iter().any(|(id, _)| id == cheapest);
    let any = on_offer.then(|| plain(act(Verb::Research, Some(cheapest), None, None), help("research_cheapest")));
    // 523: beside it, only what costs less.
    let below = on_offer.then(|| {
        let n = Some(Amount::N(DEFAULT_BELOW));
        plain(act(Verb::Research, Some(cheapest), None, n), help("research_cheapest_below"))
            .map(|i| Instruction { label: "research cheapest below N".into(), ..i })
    });
    let forms = vec![any.flatten(), below.flatten()];
    let mut rp = with_forms(shape("research <research>", Some("research"), research), forms);
    if v.verbs.iter().any(|x| x.verb == Verb::Fund) {
        // 509: a plain line funds at `max` (405); the longer form writes it.
        let projects = |amount: Option<Amount>| {
            targets(Verb::Fund)
                .into_iter()
                .map(|(id, name)| (name, act(Verb::Fund, Some(&id), None, amount), Some(format!("project:{id}")), true))
                .collect()
        };
        // 470: one line a project and cost.
        let one = |id: &str, res: &str| match act(Verb::Fund, Some(id), None, Some(Amount::All)) {
            Op::Act { verb, target, tab, amount, up_to, .. } => {
                Op::Act { verb, target, resource: Some(res.to_string()), tab, amount, up_to }
            }
            op => op,
        };
        let costs = targets(Verb::Fund)
            .into_iter()
            .flat_map(|(id, name)| {
                let ids = content().project(&id).map(crate::modules::projects::cost_ids).unwrap_or_default();
                ids.into_iter().map(move |res| (id.clone(), name.clone(), res)).collect::<Vec<_>>()
            })
            .map(|(id, name, res)| {
                let shown = content().resource(res).map_or(res, |x| x.name.as_str());
                (format!("{name}: {shown}"), one(&id, res), Some(format!("project:{id}")), true)
            })
            .collect();
        rp.extend(with_forms(
            shape("fund <project>", Some("fund"), projects(None)),
            vec![
                shape("fund <project> <N | max> [up to N]", Some("fund_amount"), projects(Some(Amount::All))),
                shape("fund <project> <resource> <N | max> [up to N]", Some("fund_resource"), costs),
            ],
        ));
    }
    // 393: the Fund commands, one entry beside it; 431: with a rank to stop at.
    let ranked = shown
        .iter()
        .filter(|x| fam(x) == Some(FUND_VERB))
        .map(|x| {
            let rank = i32::try_from(DEFAULT_N).ok();
            let op = Op::fund_to(x.id, None, 1, rank);
            (x.target.unwrap_or(x.name).to_string(), op, card(x.id), true)
        })
        .collect();
    let ranked = shape("fund <ideology> up to rank K", Some("fund_ideology_rank"), ranked);
    rp.extend(with_forms(family(FUND_VERB, "ideology"), vec![ranked]));
    group("Research and projects", rp);

    // 663: the reserves, each resource's with what is set on it now, or a first step up from nothing.
    let kept = targets(Verb::Reserve)
        .into_iter()
        .map(|(id, name)| {
            use crate::state::Reserve;
            let amount = match crate::modules::reserves::set_on(g, &id) {
                Reserve::N(0) if content().resource(&id).is_some_and(|x| x.cap.is_none()) => {
                    Amount::N(u32::try_from(r.p.projects.reserve_stops[1]).unwrap_or(1))
                }
                Reserve::N(0) => Amount::Percent(u32::try_from(r.p.projects.reserve_step).unwrap_or(1)),
                Reserve::N(n) => Amount::N(n),
                Reserve::Percent(n) => Amount::Percent(n),
            };
            (name, act(Verb::Reserve, Some(&id), None, Some(amount)), None, true)
        })
        .collect();
    let switch = |word: &str| {
        plain(act(Verb::Reserve, Some(word), None, None), help("reserve_switch"))
            .map(|i| Instruction { label: format!("reserve {word}"), ..i })
    };
    let switches = vec![switch(crate::modules::reserves::ON), switch(crate::modules::reserves::OFF)];
    group("Reserves", with_forms(shape("reserve <resource> <N | N%>", Some("reserve"), kept), switches));

    // 360: a saved talent setup, by name.
    let setups = targets(Verb::LoadTalents)
        .into_iter()
        .map(|(id, _)| {
            // 391: the empty library's placeholder has no setup card (424: so it shows the
            // shape's, `help:load_talents`).
            let card = (id != programs::NO_SAVED_TALENTS).then(|| format!("cortex_setup:{id}"));
            (id.clone(), act(Verb::LoadTalents, Some(&id), None, None), card, true)
        })
        .collect();
    let library = targets(Verb::LoadProgram)
        .into_iter()
        .map(|(id, _)| (id.clone(), act(Verb::LoadProgram, Some(&id), Some(0), None), None, true))
        .collect();
    // 410: inline code, filled with the first command the Commands group lists.
    let inline_code = shown
        .iter()
        .find(|c| c.group.is_none() && fam(c).is_none() && !is_pads(c.id))
        .map(|c| command_name(c.id, None));
    let inline = inline_code.and_then(|code| {
        plain(act(Verb::LoadInline, Some(&code), Some(0), None), Some("help:load_inline".to_string()))
            .map(|i| Instruction { label: "load {<lines>} into <tab>".into(), ..i })
    });
    // 491: empty braces.
    let clear = plain(act(Verb::LoadInline, Some(""), Some(0), None), help("load_clear"))
        .map(|i| Instruction { label: "load {} into <tab>".into(), ..i });
    // 509: several tabs, one of them taking the rest.
    let several = {
        let share = |tab, amount| Share { tab: Tab::At(tab), amount };
        let shares = vec![share(0, ShareAmount::N(DEFAULT_N)), share(1, ShareAmount::All)];
        plain(Op::Assign { shares }, help("assign_several"))
            .map(|i| Instruction { label: "assign processors <tab> N, <tab> all".into(), ..i })
    };
    // 359: the game speed, each one the player has; `pause` a breakpoint.
    let speeds = programs::GAME_SPEEDS
        .iter()
        .map(|&s| {
            let op = act(Verb::SetGameSpeed, None, None, Some(Amount::N(s)));
            let name = if s == 0 { "pause".to_string() } else { format!("{s}x") };
            (name, op, None, s == DEFAULT_SPEED)
        })
        .collect();
    // 524: a variable to fill in, under a name nothing has yet, and so a list's below.
    let entries = read_text(r, g, text).entries;
    let lists = programs::lists::Lists::of(&entries);
    let free = |stem: &str| {
        let names = std::iter::once(stem.to_string()).chain((2..).map(|k| format!("{stem}_{k}")));
        let taken = |n: &String| programs::variables::known(g, n) || lists.named().any(|(x, _)| x == n);
        names.into_iter().find(|n| !taken(n))
    };
    // 563: Act 1 has no timeline and one run: no `timeline var`, and cards and examples without them.
    let act1 = crate::modules::career::act1(g);
    let var = |life: VarLife| {
        if !crate::view::variable_lives(g).contains(&life) {
            return None;
        }
        let op = Op::Var { name: free("VARIABLE")?, value: VarValue::Number(Fx::ZERO), life };
        plain(op, help(if act1 { "var_act1" } else { "var" }))
            .map(|i| Instruction { label: format!("{}{VAR}", life.lead()), ..i })
    };
    // 328, 487: one line a variable, giving it the value it starts at; with none declared, a line to
    // fill in, grayed.
    let assign = {
        let line = |name: &str, v: &VarValue| Op::Set {
            var: name.to_string(),
            value: match v {
                VarValue::Number(n) => SetValue::Number(*n),
                VarValue::Named(Named::Resource(id)) => SetValue::Reading(Reading::Amount { resource: id.clone() }),
                VarValue::Named(n) => SetValue::Name(n.id().to_string()),
                VarValue::Text { text } => SetValue::Text(text.clone()),
            },
        };
        let start = |x: &crate::view::VariableView| x.start.clone().unwrap_or_else(|| x.current.clone());
        let things = v.variables.iter().map(|x| (x.name.clone(), line(&x.name, &start(x)), None, true)).collect();
        shape(ASSIGN, Some("assign"), things).or_else(|| {
            plain(line("VARIABLE", &VarValue::Number(Fx::ZERO)), help("assign")).map(|i| Instruction {
                label: ASSIGN.into(),
                unavailable: true,
                ..i
            })
        })
    };
    // 496: a list to fill in; and a line a variable and a list of this program its type takes,
    // reading the entry of the run's number, or a line to fill in, grayed.
    let list = free("LIST").and_then(|name| {
        let entries = (1..=3).map(|n| VarValue::Number(Fx::from_int(n))).collect();
        plain(Op::List { name, entries }, help("list")).map(|i| Instruction { label: LIST.into(), ..i })
    });
    let lookup = {
        let line = |var: &str, list: &str| Op::Lookup {
            var: var.to_string(),
            list: list.to_string(),
            key: if act1 { ListKey::Number(Fx::ONE) } else { ListKey::Reading(Reading::RunNumber) },
        };
        let fits = |k| v.variables.iter().filter(move |x| x.kind == k).map(|x| &x.name);
        let things = lists
            .named()
            .flat_map(|(l, k)| fits(k).map(move |v| (format!("{v}: {l}"), line(v, l), None, true)))
            .collect();
        let card = if act1 { "lookup_act1" } else { "lookup" };
        shape(LOOKUP, Some(card), things).or_else(|| {
            plain(line("VARIABLE", "LIST"), help(card)).map(|i| Instruction {
                label: LOOKUP.into(),
                unavailable: true,
                ..i
            })
        })
    };
    // 452: these lines open with Metaprogramming (the view lists their verbs once it is owned).
    let meta = if programs::meta_open(g) {
        let load = shape("load \"<program>\" into <tab>", Some("load_program"), library);
        let one_tab = plain(act(Verb::AssignProcessors, None, Some(0), n), help("assign_processors"))
            .map(|i| Instruction { label: "assign processors <tab> <N | all>".into(), ..i });
        let mut out = with_forms(var(VarLife::Run), vec![var(VarLife::Timeline), var(VarLife::Forever)]);
        out.extend(with_forms(assign, vec![list, lookup]));
        out.extend(with_forms(load, vec![inline, clear]));
        out.extend(with_forms(one_tab, vec![several]));
        out.extend([
            shape("load talents \"<setup>\"", Some("load_talents"), setups),
            shape("set speed <speed | pause>", Some("set_speed"), speeds),
            plain(act(Verb::Retire, None, None, None), None),
        ]);
        out
    } else {
        Vec::new()
    };
    group("Metaprogramming", meta);

    // One `if` and one `while` (311), the reading, comparison and number edited in the row
    // (a per-thing gauge's things among the readings, 295).
    // 472: a yes-or-no reading's: `if` it is so, `while` it isn't (what a loop waits for).
    // 487: a variable that holds a name is compared with the one it holds.
    let condition = |reading: &Reading, cmp: Cmp, at: Fx| {
        let held = match reading {
            Reading::Variable { name } => programs::variables::id(g, name),
            _ => None,
        };
        // 616: a text variable's with the text it holds.
        let text = match reading {
            Reading::Variable { name } => programs::variables::text(g, name),
            _ => None,
        };
        let first = if let Some(text) = text {
            Clause { text: Some(text.to_string()), ..Clause::new(reading.clone(), Cmp::Eq, Fx::ZERO) }
        } else if let Some(id) = held {
            Clause { name: Some(id.to_string()), ..Clause::new(reading.clone(), Cmp::Eq, Fx::ZERO) }
        } else if reading.yes_no() {
            Clause::yes_no(reading.clone(), cmp != Cmp::Lt)
        } else {
            Clause::new(reading.clone(), cmp, at)
        };
        Condition { first, rest: None }
    };
    // 431: each reading under its list title (the filter finds "markets", "capacity"): a
    // per-thing gauge whose entry is its title once ("Daily rate: Energy").
    let reading_name = |o: &crate::view::ReadingView| match (o.group, (*o.item).clone()) {
        (Some(group), Some(item)) if group == o.section => format!("{group}: {item}"),
        // 472: not "Projects: Project: Foundation Grant".
        (Some(_), Some(item)) if matches!(o.reading, Reading::Complete { .. }) => format!("{}: {item}", o.section),
        (Some(group), Some(item)) => format!("{}: {group}: {item}", o.section),
        _ => format!("{}: {}", o.section, *o.label),
    };
    let ifs = v
        .readings
        .iter()
        .map(|o| (reading_name(o), Op::If { when: condition(&o.reading, Cmp::Gt, Fx::ZERO) }, None, true))
        .collect();
    // 438: `else if`, the same readings, listed where one fits (below).
    let else_ifs = v
        .readings
        .iter()
        .map(|o| (reading_name(o), Op::ElseIf { when: condition(&o.reading, Cmp::Gt, Fx::ZERO) }, None, true))
        .collect();
    // `while credits < 1000`, credits being the reading a loop most often waits on, else the
    // first reading on offer.
    let is_credits =
        |x: &Reading| matches!(x, Reading::Amount { resource } if resource == crate::modules::economy::CREDITS);
    let whiles = v
        .readings
        .iter()
        .map(|o| {
            (
                reading_name(o),
                Op::While { when: condition(&o.reading, Cmp::Lt, Fx::from_int(1000)) },
                None,
                is_credits(&o.reading),
            )
        })
        .collect();
    // 311: an `if` may sit in a body, so the `else` entry's text carries its indent
    // (the web's `insertLine` keeps an `else`'s own).
    // 438: an `else if` likewise, wherever its line reads (after an `else` it doesn't).
    let else_if = shape("else if <reading> <comparison> N:", Some("else_if"), else_ifs).and_then(|i| {
        let indent = chain_indent(r, g, text, cursor, &i.text)?;
        let choices =
            i.choices.into_iter().map(|c| InstructionChoice { text: format!("{indent}{}", c.text), ..c }).collect();
        Some(Instruction { text: format!("{indent}{}", i.text), choices, ..i })
    });
    let mut flow = with_forms(shape("if <reading> <comparison> N:", Some("if"), ifs), vec![else_if]);
    flow.push(shape("while <reading> <comparison> N:", Some("while"), whiles));
    // 374: `until done:`, its lines indented under it.
    flow.push(plain(Op::UntilDone {}, Some("help:until_done".to_string())));
    if let Some(indent) = else_indent(r, g, text, cursor) {
        flow.push(plain(Op::Else {}, None).map(|i| Instruction { text: format!("{indent}{}", i.text), ..i }));
    }
    // 463: `continue`, and `break` where one reads.
    flow.push(plain(Op::Continue {}, Some("help:continue".to_string())));
    if break_fits(r, g, text, cursor) {
        flow.push(plain(Op::Break {}, Some("help:break".to_string())));
    }
    // 416: `breakpoint`, a pause where the pointer passes.
    flow.push(plain(Op::Breakpoint {}, Some("help:breakpoint".to_string())));
    flow.push(plain(Op::Note { text: String::new() }, None));
    group("Control flow", flow);
    groups
}

/// (376) The thing `op` names was unlocked at any point this career, or a panel names it (495)
/// (the view's lists, `Career.unlocked`, `career::project_known` and `track_known`): a building, command, research item, project or Earth Tech track. A
/// line naming none is not kept by this.
fn known_thing(r: &Rules, v: &crate::view::View, g: &GameState, op: &Op) -> bool {
    let u = &g.career.unlocked;
    let building = |id: &str| v.buildings.iter().any(|b| b.id == id && b.known);
    match op {
        Op::Build { building: b, .. } => building(b),
        Op::Command { command, target, .. } => content()
            .line_command(command, target.as_deref())
            .is_some_and(|c| v.commands.iter().any(|x| x.id == c.id && x.known)),
        Op::Act { verb, target: Some(t), .. } => match verb {
            Verb::Run => building(t),
            Verb::SetMassDriver => building(crate::modules::shipments::MASS_DRIVER),
            Verb::Research => u.research.contains(t),
            Verb::Fund => content().project(t).is_some_and(|p| crate::modules::career::project_known(r, g, p)),
            Verb::Focus => crate::state::target_names(t)
                .all(|x| content().earth_tech_track(x).is_some_and(|t| crate::modules::career::track_known(r, g, t))),
            _ => false,
        },
        _ => false,
    }
}
