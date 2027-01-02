//! The view's programs part: each program's lines as they run now, the
//! conditions' readings, the readings on offer, and `LinesRun` (lines run
//! over a span of days).

use std::collections::BTreeMap;
use std::rc::Rc;

use serde::Serialize;

use super::breakdown::{short_view, ShortView};
use super::line_reason::{self, LineNow, LineSays, Trouble};
use super::numbers::capitalize;
use super::{names, BuildingView, ResourceView, Shown};
use crate::content::{content, ResearchEffect};
use crate::fx::Fx;
use crate::modules::*;
use crate::rules::Rules;
use crate::said::{say, text, whole, within, Said};
use crate::state::{
    same_lines, Clause, Condition as When, Declared, Entry, GameState, Idle, LineOutcome, LineResult, Op, Program,
    ProgramAt, Reading, Repeat, ResultKind, VarLife, VarType, VarValue, Verb,
};

#[derive(Debug, Clone, Serialize)]
pub struct ProgramView {
    pub entries: Vec<Entry>,
    /// Assigned processors.
    pub processors: u32,
    /// (666) The processors CIPHER took out of it, which come back to it; not in `processors`.
    pub hacked: u32,
    /// Of `processors`, the ones running: fewer while Data Centers go unpaid.
    pub running: u32,
    /// The line the program's next day starts at, the pointer's or (645) one run again before it, and
    /// days done of it (a repeated command line).
    pub entry: u32,
    pub step: u32,
    /// What each line did the last time it ran today (`None`: not run today).
    pub outcomes: Vec<Option<LineOutcome>>,
    /// Per line, the input it was short of the last time it ran today
    /// (it failed), if it was.
    pub shorts: Vec<Option<ShortView>>,
    /// Per line, an `if` line's condition as it reads now.
    pub conditions: Vec<Option<ConditionView>>,
    /// (388) Per line, its target held now (`programs::target_met`; `until done` uses the same test, but
    /// 592 for `set pads`, no goal): Blocks tints it; `None` for a line with no target.
    pub targets_met: Vec<Option<bool>>,
    /// (328) Per line, its text as the Text mode writes it, for a line naming a program
    /// variable (Blocks shows it, with an Edit button); `None` for any other line.
    pub texts: Vec<Option<String>>,
    /// Per line, why it won't run yet this run (`programs::locked`): kept,
    /// and skipped free when run (an `if` with its body).
    pub locked: Vec<Option<String>>,
    /// (401) Per line, what the building, research item, command or project it names waits
    /// on ("requires 4 shipments", `programs::thing_locked`), while that thing is locked: its
    /// hover card's Locked line (`locked` when only the line's kind is).
    pub requires: Vec<Option<String>>,
    /// (466) Per line, what the editors warn of on it (`programs::warning`); it still runs.
    pub warnings: Vec<Option<programs::Warning>>,
    /// Per line, an `unparsed` line's reason it doesn't read.
    pub errors: Vec<Option<String>>,
    /// Per repeated command line, its current or last pass (the gutter's dots).
    pub repeats: Vec<Option<Repeat>>,
    /// (413) Per line, its last result since the pointer last wrapped to the top (the grip's
    /// tint and hover); `None` not run this pass, and always for a block line.
    pub results: Vec<Option<ResultView>>,
    /// (543) Per line, the trouble of its last run, kept until it runs again (`LineResults::kept`):
    /// the note beside it.
    pub kept: Vec<Option<ResultView>>,
    /// (468) Per line, what else this pass did at it (`LineResults::passed`): a block line's
    /// last check, or `jumped` for a line passed over; for the row's hover where `results` has none.
    pub passed: Vec<Option<LineOutcome>>,
    /// (581) Per line, what it says of itself wherever it shows: what it did this pass, why not
    /// what it asks for, and the note beside it; `None` for a note.
    pub says: Shown<Vec<Option<LineSays>>>,
    /// The tab's light, judged on the last day played; `None` with no
    /// processors assigned.
    pub status: Option<ProgramStatus>,
    /// (398) The engine holds that the page has a Text draft of this tab not applied yet
    /// (`SetProgramDraft`): the page tells it only when that changes.
    pub draft: bool,
    /// (402) The Library program the tab came from or was last saved to (`Program::source`);
    /// none for an empty tab (443).
    pub source: Option<u32>,
    /// (402) The tab holds unsaved edits (`Program::unsaved`, a draft included): its label's
    /// "*" and its source row's yellow.
    pub unsaved: bool,
    /// (410) The tab's lines came from an inline `load {...}` line (`Program::inline`), it
    /// has no source and holds lines: the label reads "Program B (inline)".
    pub inline: bool,
    /// (443) While the tab is empty, its latest clear that can be undone (`UndoClear::at`).
    pub undo_clear: Option<u32>,
    /// (667) How many times a program was loaded into it (`Program::loads`).
    pub loads: u32,
    /// (645) The `load` line that failed or was held back on the day just played, where it stands now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broke: Option<BrokeView>,
}

/// (645) A `load` line that broke, and whether it is run again when play goes on (`programs::broken_line`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BrokeView {
    pub line: u32,
    pub again: bool,
}

/// (413) A line's last result this pass (`state::LineResults`), display only.
#[derive(Debug, Clone, Serialize)]
pub struct ResultView {
    pub kind: ResultKind,
    /// The line's outcome (`skipped` and `done` name why a skip was one).
    pub outcome: LineOutcome,
    /// What a failure was short of, when it noted it.
    pub short: Option<ShortView>,
    /// A locked line passed over: why (`programs::locked` when it was passed).
    pub locked: Option<String>,
    /// (468) Why it failed, as it did (`LineResult::why`), or (442) the tab whose unsaved edits
    /// held a `load` back, or (470) why a one-resource `fund` line set nothing, or (569)
    /// why a `set pads` line that did what it could left its good short of N.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<Said>,
    /// A line with several runs this pass (430: a repeated command line's days, or one day's
    /// runs on several processors): its runs that did something, of those had so far and of
    /// those due (`count`: the same once its days are done); `so_far` while the pass is still going.
    pub ran: Option<u32>,
    pub done: Option<u32>,
    pub count: Option<u32>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub so_far: bool,
    /// (417) A `buy` that found its resource full this pass (done): "success: already full",
    /// "partial: bought 1 of 3, at cap"; (658) or a `warn earth` of several runs that found the alert level full.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub at_cap: bool,
    /// (581) Its runs that were skipped, for its reason.
    #[serde(skip)]
    pub skipped: u32,
}

/// (413) Program `i`'s line `l`'s result `res` (this pass's, or 543 the kept one), from its runs (`state::Runs`, 430: a
/// line runs once per processor, a repeated command line on each of its days): every run in
/// full, success; none that did something, failed (or skipped, with no failure; 417: success
/// when every one was done at a cap, `Idle::Full`); some, partial.
fn result_view(r: &Rules, g: &GameState, (i, l): (usize, usize), p: &Program, res: &LineResult) -> ResultView {
    let k = format!("program:{i}:{l}");
    let mut v = ResultView {
        kind: res.kind,
        outcome: res.outcome,
        short: res.short.as_ref().map(|s| short_view(r, g, &k, s)),
        locked: res.locked.clone(),
        why: res.why.clone(),
        ran: None,
        done: None,
        count: None,
        so_far: false,
        at_cap: false,
        skipped: res.runs.skipped,
    };
    // 417: a `buy` line's `done` with a count to run is its resource full (a count of 0 is
    // the other `done`). (487) By its group: what a variable in it holds may have changed since.
    let entry = p.entries.get(l);
    let days = entry.map_or(1, |e| programs::line_days(g, e));
    if let (Some(Op::Command { command, target: Some(_), .. }), LineOutcome::Done) = (entry.map(|e| &e.op), res.outcome)
    {
        v.at_cap = programs::group_full_is_done(command) && days > 0;
    }
    // (430) A line with several runs this pass (a repeated command line's days, or one
    // day's runs on several processors): how many did something, of those it had; while a
    // repeated line's pass goes on, of those it is due at its last day's processors.
    let runs = res.runs;
    if runs.runs > 0 && res.locked.is_none() {
        let (entry, step) = p.next();
        let left = if entry as usize == l && step > 0 { days.saturating_sub(step) } else { 0 };
        if runs.runs > 1 || left > 0 {
            v.at_cap = runs.idle_for(Idle::Full) > 0;
            v.ran = Some(runs.did);
            v.done = Some(runs.runs);
            v.count = Some(runs.runs.saturating_add(left.saturating_mul(runs.per_day)));
            v.so_far = left > 0;
        }
    }
    v
}

/// A program tab's status light: how its runs went the last day played (430: its one line
/// a day runs once per running processor; a block line's check counts once).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Light {
    /// Every run in full.
    Green,
    /// Some runs were short, skipped (an output would pass its cap, nothing to act on) or
    /// failed, a line is locked, or a processor didn't run (Data Centers unpaid).
    Yellow,
    /// Nothing useful ran: no lines, no run today, every run failed, or a
    /// line that doesn't read.
    Red,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProgramStatus {
    pub light: Light,
    /// Runs made today (`StepTally::taken`), and of those run in full.
    pub steps: u32,
    pub full: u32,
    /// The hover, its parts in order: processors, runs, and the line in most trouble with its
    /// reason, in the words of its row (581, `line_reason::trouble`).
    pub tip: Shown<Vec<Said>>,
    /// (311) The last loop line (`while`, `until done`) that went round again that day, if one did:
    /// for tests (the page reads `tip`, which names it).
    pub looping: Option<u32>,
}

#[cfg(test)]
impl ProgramStatus {
    /// The hover as text.
    pub fn words(&self) -> String {
        self.tip.iter().map(Said::plain).collect::<Vec<_>>().join(" · ")
    }
}

/// A line for the light's hover: a command or building by its display name,
/// else its text with the first letter capitalized.
fn line_name(e: &Entry) -> String {
    let names = super::names();
    let name = |id: &str| names.get(id).copied().unwrap_or(id).to_string();
    let t = match &e.op {
        // 487: a target that is a variable by its name ("Promote GOOD").
        _ if programs::variables::names_things(e) => crate::program_text::entry_text(e),
        // 351: a grouped command by its target's row ("Buy Ice"). 393: a pad line naming a
        // good by its text ("Load pads helium-3").
        Op::Command { target, .. } if target.is_none() || !programs::pads_line(&e.op) => {
            return name(e.command_id().unwrap_or_default())
        }
        Op::Build { building, .. } => return format!("Build {}", name(building)),
        // 328: a variable standing for the line's number by its name.
        _ => crate::program_text::entry_text(e),
    };
    // 492: a block line's colon belongs to the text.
    capitalize(if e.op.opens_block() { t.trim_end_matches(':') } else { &t })
}

/// (393) Whether program `i`'s pad line `e`, if done today, was no pad ready: not one whose count is
/// a variable at 0, nor (561, 663) one whose goods are all at or under their reserves.
fn unready(g: &GameState, i: usize, e: &Entry) -> bool {
    let tally = g.run.today.steps.get(&(i as u32)).copied().unwrap_or_default();
    programs::pads_line(&e.op)
        && tally.full < tally.taken
        && !e.var.as_ref().is_some_and(|v| programs::variables::count(g, v) == 0)
}

/// Program `i`'s light from the day just played (`state::StepTally`, each
/// line's last outcome and shortfall), `running` of its processors running; `None` without
/// processors. `results` and `locks`: its lines' (`result_view`, `programs::locked`).
fn status(
    r: &Rules,
    g: &GameState,
    (i, running): (usize, u32),
    (results, locks): (&[Option<ResultView>], &[Option<String>]),
    skip: bool,
) -> Option<ProgramStatus> {
    let p = &g.run.programs[i];
    if p.processors == 0 {
        return None;
    }
    let tally = g.run.today.steps.get(&(i as u32)).copied().unwrap_or_default();
    let errored = p.entries.iter().any(|e| matches!(e.op, Op::Unparsed { .. }));
    let locked = locks.iter().any(Option::is_some);
    let skipped = locked || running < p.processors;
    // A `breakpoint` is free like a note (416; 463: `continue` and `break` too): a tab of those
    // alone has no line to run.
    let runnable = p.entries.iter().any(|e| !e.op.is_text() && !e.op.is_free_control());
    // 549: the startup program held back by the tab's unsaved edits: yellow as a held-back `load`,
    // from the run's first day, before a line has run.
    let held = p.startup_held && p.unsaved();
    let light = if held && !errored && (tally.taken == 0 || tally.failed < tally.taken) {
        Light::Yellow
    } else if errored || !runnable || tally.taken == 0 || tally.failed == tally.taken {
        Light::Red
    } else if tally.full < tally.taken || skipped {
        Light::Yellow
    } else {
        Light::Green
    };
    // 311: a loop is the player's to judge; the light says it is going round (374: an
    // `until done` going round for another pass too).
    let looping = tally
        .looped
        .filter(|&w| p.entries.get(w as usize).is_some_and(|e| matches!(e.op, Op::While { .. } | Op::UntilDone {})));
    let tip = Shown::new(skip, "programs.status.tip", || {
        let mut head = match p.processors {
            1 => say("light.processor", []),
            n => say("light.processors", [("n", whole(n))]),
        };
        if running < p.processors {
            head = say("light.running", [("processors", within(head)), ("n", whole(running))]);
        }
        let today = g.run.today.lines.get(&(i as u32));
        // The line in most trouble, the first of its kind: one that doesn't read, else one with a run
        // that failed or was skipped, else one this run hasn't unlocked (skipped: programs-locked.md, *Locked
        // lines*), else (581) one that fell short of its count. A line an `if`, a `while`, a `continue`
        // or a `break` passed over is a program working as written: never named (587, Matt).
        let lists = programs::lists::Lists::of(&p.entries);
        let unread = p.entries.iter().enumerate().zip(programs::blocks(&p.entries)).find_map(|((l, e), block)| {
            let Op::Unparsed { text: line } = &e.op else { return None };
            let why = crate::program_text::unparsed_reason(r, g, line, e.depth, &block, (&lists, l));
            Some(say("light.unread", [("n", whole(l as i64 + 1)), ("why", text(why))]))
        });
        let mut worst: Option<(Trouble, Said)> = None;
        let named = if unread.is_some() { &[][..] } else { &p.entries[..] };
        for (l, e) in named.iter().enumerate() {
            let mut found = None;
            if let Some(why) = &locks[l] {
                found = Some((Trouble::Locked, line_reason::locked(why)));
            }
            match today.and_then(|t| t.get(&(l as u32))).copied() {
                Some(LineOutcome::Jumped) | None => {}
                Some(outcome) => {
                    let k = format!("program:{i}:{l}");
                    let short = g.run.today.shorts.get(&k).map(|s| short_view(r, g, &k, s));
                    let res =
                        results.get(l).and_then(Option::as_ref).zip(p.results.get(l)).map(|(v, x)| (v, x.troubled));
                    found = line_reason::trouble(g, e, outcome, res, short.as_ref(), unready(g, i, e)).or(found);
                }
            }
            if let Some((how, why)) = found {
                if worst.as_ref().is_none_or(|(w, _)| how < *w) {
                    worst = Some((how, say("light.line", [("line", text(line_name(e))), ("why", within(why))])));
                }
            }
        }
        let problem = unread.or(worst.map(|(_, said)| said));
        let ran = if p.entries.is_empty() {
            say("light.empty", [])
        } else if !runnable {
            say("light.no_lines", [])
        } else if tally.taken == 0 {
            say("light.no_runs", [])
        } else {
            say("light.runs", [("full", whole(tally.full)), ("taken", whole(tally.taken))])
        };
        let mut tip = vec![head, ran];
        if held {
            tip.push(programs::load_held_why(i as u32));
        }
        tip.extend(problem);
        if let Some(w) = looping {
            let line = crate::program_text::op_text(&p.entries[w as usize].op);
            tip.push(say("light.looping", [("text", text(line.trim_end_matches(':'))), ("n", whole(w + 1))]));
        }
        tip
    });
    Some(ProgramStatus { light, steps: tally.taken, full: tally.full, tip, looping })
}

/// A condition now: whether it holds, and each clause's reading (`None`:
/// nothing to read) and whether that clause holds.
#[derive(Debug, Clone, Serialize)]
pub struct ConditionView {
    pub holds: bool,
    pub clauses: Vec<ClauseView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClauseView {
    pub value: Option<Fx>,
    pub holds: bool,
    /// (487) In a comparison of names, the name its variable holds now (`value` is then none); (616) of
    /// texts, its text in quotes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// (487) Why a variable's value can't be read there, or (493) a reading before its research,
    /// so the clause is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// (328, 487) A program variable: its name, type, lifetime (527), start value (524: its `var` line's)
/// and current value; the names of both where they are not numbers, as the game writes them (616: a text
/// in its quotes). One no
/// program declares any more (527: `by` is `None`) has its last line's lifetime and start, the start
/// `None` where that isn't known. `listed`: the Variables panel shows it, a declared one or one a
/// program names (527: any other value that lasts is here for the lines that may name it).
#[derive(Debug, Clone, Serialize)]
pub struct VariableView {
    pub name: String,
    pub kind: VarType,
    pub life: VarLife,
    pub start: Option<VarValue>,
    pub current: VarValue,
    pub start_name: Option<String>,
    pub current_name: Option<String>,
    /// (524) The program whose `var` line gives it.
    pub by: Option<ProgramAt>,
    pub listed: Shown<bool>,
    pub programs: Shown<VariablePrograms>,
}

/// (524) The programs a variable stands in, as the player knows them
/// (`programs::variables::program_name`): the one whose `var` line gives it, those with a line that
/// uses it, and each other one that declares it with another value, and that value (527: the whole
/// `var` line where its lifetime differs). `declared`: with no such program now, the one that last did,
/// where that is known.
#[derive(Debug, Clone, Serialize)]
pub struct VariablePrograms {
    pub declares: Option<String>,
    pub declared: Option<String>,
    pub uses: Vec<String>,
    pub others: Vec<OtherVariable>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OtherVariable {
    pub program: String,
    pub value: String,
}

/// (487) A type a variable may have, as the Variables panel offers it, and what one of it can
/// start at (the names, by id; none for a number or 616 a text, which are typed).
#[derive(Debug, Clone, Serialize)]
pub struct VariableTypeView {
    pub kind: VarType,
    pub label: String,
    pub choices: Vec<Choice>,
}

/// The program variables, by name.
pub(super) fn variables(r: &Rules, g: &GameState, skip: bool) -> Vec<VariableView> {
    let mentions = if skip { BTreeMap::new() } else { programs::variables::mentions(r, g) };
    let named = |at| programs::variables::program_name(g, at);
    let name = |v: &VarValue| match v {
        VarValue::Number(_) => None,
        VarValue::Named(_) | VarValue::Text { .. } => Some(programs::lists::shown(v)),
    };
    let stands = |n: &String, d: Option<&Declared>| {
        let mut out = VariablePrograms {
            declares: d.map(|d| named(d.by)),
            declared: g.run.kept.get(n).filter(|_| d.is_none()).map(|k| k.by.clone()),
            uses: Vec::new(),
            others: Vec::new(),
        };
        for m in mentions.get(n).into_iter().flatten() {
            let program = named(m.program);
            match (&m.declares, d) {
                (None, _) if !out.uses.contains(&program) => out.uses.push(program),
                (Some((v, life)), Some(d)) if *life != d.life => {
                    let line = Op::Var { name: n.clone(), value: v.clone(), life: *life };
                    out.others
                        .push(OtherVariable { program, value: crate::program_text::entry_text(&Entry::new(line)) });
                }
                (Some((v, _)), Some(d)) if *v != d.start => {
                    let value = name(v).unwrap_or_else(|| crate::program_text::value_text(v));
                    out.others.push(OtherVariable { program, value });
                }
                _ => {}
            }
        }
        out
    };
    programs::variables::names(g)
        .filter_map(|n| {
            let d = g.run.declared.get(n);
            let kept = g.run.kept.get(n);
            let start = d.map(|d| &d.start).or(kept.map(|k| &k.start));
            let current = g.run.variables.get(n)?;
            Some(VariableView {
                kind: programs::variables::kind(g, n)?,
                life: d.map(|d| d.life).or(kept.map(|k| k.life)).unwrap_or_default(),
                start: start.cloned(),
                current: current.clone(),
                start_name: start.and_then(name),
                current_name: name(current),
                by: d.map(|d| d.by),
                listed: Shown::new(skip, "variables.listed", || d.is_some() || mentions.contains_key(n)),
                programs: Shown::new(skip, "variables.programs", || stands(n, d)),
                name: n.clone(),
            })
        })
        .collect()
}

/// (563) How long a new variable may last, as the editors offer it: `timeline` once there is one
/// (Act 2 on).
pub fn variable_lives(g: &GameState) -> Vec<VarLife> {
    let met = |life: &VarLife| *life != VarLife::Timeline || !career::act1(g);
    VarLife::ALL.iter().copied().filter(met).collect()
}

/// (487) The types a variable may have; none while no variable can be made.
pub(super) fn variable_types(r: &Rules, g: &GameState) -> Vec<VariableTypeView> {
    let types = VarType::ALL.iter().copied().filter(|_| programs::meta_open(g));
    types
        .map(|kind| VariableTypeView {
            kind,
            label: capitalize(kind.word()),
            choices: programs::variables::choices(r, g, kind)
                .into_iter()
                .map(|(id, name)| Choice::new(id, name))
                .collect(),
        })
        .collect()
}

/// A reading a condition may use now, with its display label.
#[derive(Debug, Clone, Serialize)]
pub struct ReadingView {
    pub reading: Reading,
    pub label: super::Shown<String>,
    pub value: super::Shown<Option<Fx>>,
    /// A per-thing gauge's entry (295): the one entry its kind shows in the instructions
    /// panel and Blocks ("Daily rate", "Buildings owned", "Ideology rank", "Demand"), and
    /// the thing's name in its dropdown. `None` for a reading that is its own entry.
    pub group: Option<&'static str>,
    pub item: super::Shown<Option<String>>,
    /// (431) The title it is listed under wherever readings are listed
    /// ([`reading_section`]); the list holds each title's readings together, titles in
    /// [`READING_SECTIONS`]' order.
    pub section: &'static str,
    /// (376) Its resource was shown earlier this career but isn't now: the editor grays it,
    /// still choosable. Absent when false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unavailable: bool,
}

/// A per-thing gauge's one entry (295): its kind's entry label, `None` for a reading that is
/// an entry of its own.
pub fn reading_group(reading: &Reading) -> Option<&'static str> {
    match reading {
        Reading::PerDay { .. } => Some("Daily rate"),
        Reading::Owned { .. } => Some("Buildings owned"),
        Reading::IdeologyRank { .. } => Some("Ideology rank"),
        Reading::TechLevel { .. } => Some("Tech level"),
        Reading::Demand { .. } => Some("Demand"),
        Reading::Speculators { .. } => Some("Speculators"),
        Reading::WaveTarget { .. } => Some("Wave target"),
        Reading::Researched { .. } => Some("Research"),
        Reading::Complete { .. } => Some("Project"),
        Reading::Completed { .. } => Some("Times completed"),
        _ => None,
    }
}

/// (431, Matt: a placeholder set) The reading list's titles, in the order they show.
pub const READING_SECTIONS: &[&str] = &[
    "Resources",
    "Capacity",
    "Pads",
    "Run",
    "Daily rate",
    "Buildings owned",
    "Ideology rank",
    "Tech level",
    "Markets",
    "Adversaries",
    "Calendar",
    "Research",
    "Projects",
    VARIABLES_SECTION,
];

/// (431) The title the program variables are listed under, last, (487) with the readings of what
/// each one holds.
pub const VARIABLES_SECTION: &str = "Variables";

/// (431) The title a reading is listed under: one of [`READING_SECTIONS`].
pub fn reading_section(reading: &Reading) -> &'static str {
    if reading.variable().is_some() {
        return VARIABLES_SECTION;
    }
    match reading {
        Reading::Amount { .. } | Reading::Percent { .. } => "Resources",
        Reading::FreeProcessors | Reading::TotalProcessors => "Capacity",
        Reading::FreeLand | Reading::Cores => "Capacity",
        Reading::IdlePads | Reading::ReturningPads => "Pads",
        Reading::RunDay | Reading::RunNumber => "Run",
        Reading::PerDay { .. } => "Daily rate",
        Reading::Owned { .. } => "Buildings owned",
        Reading::IdeologyRank { .. } => "Ideology rank",
        Reading::TechLevel { .. } => "Tech level",
        Reading::Demand { .. } | Reading::Speculators { .. } | Reading::WaveTarget { .. } => "Markets",
        Reading::Countdown { .. }
        | Reading::AtlasAsk
        | Reading::AtlasNext { .. }
        | Reading::CipherAsk
        | Reading::CipherProcessors => "Adversaries",
        Reading::Year | Reading::YearsToArrival | Reading::AlertLevel | Reading::Timeline => "Calendar",
        Reading::Researched { .. } => "Research",
        Reading::Complete { .. } | Reading::Completed { .. } => "Projects",
        Reading::Variable { .. } => VARIABLES_SECTION,
    }
}

/// A reading's label, as the lists, Blocks and the hovers name it; one of a variable's thing by
/// the variable's name ("GOOD demand").
pub(crate) fn reading_label(reading: &Reading) -> String {
    let c = content();
    let thing = programs::variables::thing_name;
    let building = |id: &str| c.building(id).map_or(id.to_string(), |x| x.name.clone());
    let research = |id: &str| c.research_item(id).map_or(id.to_string(), |x| x.name.clone());
    let track = |id: &str| c.earth_tech_track(id).map_or(id.to_string(), |x| x.name.clone());
    match reading {
        Reading::Amount { resource } | Reading::Percent { resource } => thing(resource),
        Reading::FreeProcessors => "Free processors".to_string(),
        Reading::TotalProcessors => "Total processors".to_string(),
        Reading::CipherProcessors => "CIPHER processors".to_string(),
        Reading::CipherAsk => "CIPHER ask".to_string(),
        Reading::FreeLand => "Free land".to_string(),
        Reading::Cores => "Free cores".to_string(),
        Reading::IdlePads => "Idle pads".to_string(),
        Reading::ReturningPads => "Returning pads".to_string(),
        Reading::PerDay { resource } => format!("{} per day", thing(resource)),
        Reading::Owned { building: b } => format!("{} owned", building(b)),
        Reading::RunDay => "Run day".to_string(),
        Reading::RunNumber => "Run number".to_string(),
        Reading::Timeline => "Timeline".to_string(),
        Reading::Year => "Year".to_string(),
        Reading::YearsToArrival => "Years to the arrival".to_string(),
        Reading::AlertLevel => "Alert level".to_string(),
        Reading::IdeologyRank { axis } => format!("{} rank", thing(axis)),
        Reading::TechLevel { track: t } => format!("{} Tech level", track(t)),
        Reading::Demand { good } => format!("{} demand", thing(good)),
        Reading::Speculators { good } => format!("{} speculators", thing(good)),
        Reading::Countdown { adversary } if adversary == adversaries::ATLAS => "ATLAS countdown".to_string(),
        Reading::Countdown { adversary } if adversary == adversaries::CIPHER => "CIPHER countdown".to_string(),
        Reading::Countdown { adversary } => format!("{} countdown", capitalize(adversary)),
        Reading::AtlasAsk => "ATLAS ask".to_string(),
        Reading::AtlasNext { action } => format!("ATLAS next {}", capitalize(&action.replace('_', " "))),
        Reading::WaveTarget { good } => format!("Wave target {}", thing(good)),
        Reading::Researched { research: x } => format!("{} researched", research(x)),
        Reading::Complete { project } => format!("{} complete", thing(project)),
        Reading::Completed { project } => format!("{} completed", thing(project)),
        Reading::Variable { name } => name.clone(),
    }
}

/// (493) Why a reading has no value now: the research that shows it isn't done this run.
pub(crate) fn unread(g: &GameState, reading: &Reading) -> Option<String> {
    let (what, shows) = match reading {
        Reading::Demand { .. } => ("demand", ResearchEffect::RevealDemand),
        _ if research::reveals_forecast(g) => return None,
        Reading::WaveTarget { .. } => ("the next wave's target", ResearchEffect::RevealForecast),
        Reading::AtlasNext { .. } => ("ATLAS's next action", ResearchEffect::RevealForecast),
        _ => return None,
    };
    let item = content().research.iter().find(|x| x.effect.as_ref() == Some(&shows))?;
    Some(format!("a program can't read {what} until {} is researched this run", item.name))
}

fn condition_view(r: &Rules, g: &GameState, c: &When) -> ConditionView {
    use programs::variables;
    let clause = |cl: &Clause| {
        let holds = programs::clause_holds(r, g, cl);
        if let (Some(_), Reading::Variable { name }) = (variables::names_match(g, cl), &cl.reading) {
            let name = g.run.variables.get(name).map(programs::lists::shown);
            return ClauseView { value: None, holds, name, why: None };
        }
        let value = programs::clause_value(r, g, cl);
        let why = variables::reading_now(r, g, &cl.reading).and_then(Result::err);
        let why = why.or_else(|| if value.is_none() { unread(g, &cl.reading) } else { None });
        ClauseView { value, holds, name: None, why }
    };
    ConditionView { holds: programs::holds(r, g, c), clauses: c.clauses().map(clause).collect() }
}

/// Every program as it runs now (`running`: `programs::running(g)`).
/// `skip`: the sim players' view (`view::Shown`), without what a line or a light says.
pub(super) fn programs(r: &Rules, g: &GameState, running: &[u32], skip: bool) -> Vec<ProgramView> {
    // 616: read once, and only for a line that compares a text.
    let given = std::cell::OnceCell::new();
    let texts = || given.get_or_init(|| Rc::new(programs::variables::walk(r, g, &[]).texts())).clone();
    g.run
        .programs
        .iter()
        .zip(LinesRun::today(g).lines)
        .enumerate()
        .map(|(i, (p, outcomes))| {
            let lines = 0..p.entries.len();
            let shorts: Vec<Option<ShortView>> = lines
                .clone()
                .map(|l| {
                    let k = format!("program:{i}:{l}");
                    g.run.today.shorts.get(&k).map(|s| short_view(r, g, &k, s))
                })
                .collect();
            let locked: Vec<Option<String>> = p.entries.iter().map(|e| programs::locked(r, g, e)).collect();
            let blocks = programs::blocks(&p.entries);
            let lists = programs::lists::Lists::of(&p.entries);
            let errors: Vec<Option<String>> = p
                .entries
                .iter()
                .zip(blocks)
                .enumerate()
                .map(|(l, (e, block))| match &e.op {
                    Op::Unparsed { text } => {
                        Some(crate::program_text::unparsed_reason(r, g, text, e.depth, &block, (&lists, l)))
                    }
                    _ => None,
                })
                .collect();
            let results: Vec<Option<ResultView>> =
                lines.clone().map(|l| p.results.get(l).map(|x| result_view(r, g, (i, l), p, x))).collect();
            let kept: Vec<Option<ResultView>> = lines
                .clone()
                .map(|l| p.results.kept.get(l)?.as_ref().map(|x| result_view(r, g, (i, l), p, x)))
                .collect();
            let says = Shown::new(skip, "programs.says", || {
                let now = |l: usize| LineNow {
                    result: results[l].as_ref(),
                    kept: kept[l].as_ref(),
                    error: errors[l].as_deref(),
                    locked: locked[l].as_deref(),
                    last_day: outcomes[l].filter(|_| results[l].is_none()).and_then(|o| {
                        let e = &p.entries[l];
                        line_reason::trouble(g, e, o, None, shorts[l].as_ref(), unready(g, i, e)).map(|(_, why)| why)
                    }),
                };
                lines.clone().map(|l| line_reason::says(g, p, l, now(l))).collect()
            });
            let status = status(r, g, (i, running[i]), (&results, &locked), skip);
            ProgramView {
                entries: p.entries.clone(),
                processors: p.processors,
                hacked: cipher::hacked_from(g, i as u32),
                running: running[i],
                entry: p.next().0,
                step: p.next().1,
                outcomes,
                shorts,
                conditions: p
                    .entries
                    .iter()
                    .map(|e| match &e.op {
                        Op::If { when } | Op::ElseIf { when } | Op::While { when } => Some(condition_view(r, g, when)),
                        _ => None,
                    })
                    .collect(),
                targets_met: p.entries.iter().map(|e| programs::target_met(r, g, e)).collect(),
                texts: p
                    .entries
                    .iter()
                    .map(|e| {
                        // 496: a list too, shown so in Blocks as a line naming a variable is (503:
                        // not a `load {...}` line whose braces do, nor 509 an `assign processors` line
                        // of several tabs: their boxes take any text).
                        let text = match e.op {
                            Op::List { .. } => true,
                            Op::Assign { .. } => false,
                            _ => !e.variables().is_empty(),
                        };
                        text.then(|| crate::program_text::entry_text(e))
                    })
                    .collect(),
                locked,
                requires: p.entries.iter().map(|e| programs::thing_locked(r, g, e)).collect(),
                warnings: (0..p.entries.len()).map(|l| programs::warning(g, &p.entries, l, &texts)).collect(),
                errors,
                repeats: (0..p.entries.len() as u32).map(|l| p.repeats.get(&l).copied()).collect(),
                results,
                kept,
                passed: (0..p.entries.len()).map(|l| p.results.passed.get(l).copied().flatten()).collect(),
                says,
                status,
                draft: p.draft,
                source: p.source.filter(|_| !p.entries.is_empty()),
                unsaved: p.unsaved(),
                loads: p.loads,
                undo_clear: p.cleared.len().checked_sub(1).filter(|_| p.entries.is_empty()).map(|at| at as u32),
                inline: p.inline && p.source.is_none() && !p.entries.is_empty(),
                broke: programs::broken_line(r, g, i as u32).map(|(line, again)| BrokeView { line, again }),
            }
        })
        .collect()
}

/// (664) Chorus Tech's picks as a `pick` line's targets, once it is open: each by name, one that
/// takes a track once for each track the Earth Tech screen knows.
fn chorus_choices(r: &Rules, g: &GameState) -> Vec<Choice> {
    use crate::modules::{career, chorus, earth_tech};
    if !chorus::open(g) {
        return Vec::new();
    }
    let c = content();
    let of = |p: &'static crate::content::ChorusPick| -> Vec<Choice> {
        if !p.takes_track() {
            return vec![Choice::new(p.id.clone(), p.name.clone())];
        }
        let known = c.earth_tech_tracks.iter().filter(|t| career::track_known(r, g, t));
        let one = |t: &crate::content::EarthTechTrack| {
            let name = format!("{} {}", p.name, t.name);
            Choice::new(chorus::line_target(&p.id, Some(&t.id)), name).now(earth_tech::track_open(r, g, t))
        };
        known.map(one).collect()
    };
    c.chorus_tech.iter().flat_map(of).collect()
}

/// The readings on offer, one per thing, only what the player has unlocked:
/// the fill percent of each capped resource shown this career (376), then boredom's; the
/// amount of each such uncapped one (credits, science); free and total
/// processors and free land; idle and returning pads once there is a pad; with `if` (Conditional Logic)
/// every other but the run and timeline numbers, which are Metaprogramming's (452).
/// A capped resource's entry is its percent; a clause may read its amount
/// instead (the editor's unit toggle). A per-thing gauge carries its group
/// (`reading_group`) and the thing's name.
/// `skip`: the sim players' view (`view::Shown`), with each reading alone (305: they read no
/// label or value).
pub(super) fn readings(r: &Rules, g: &GameState, resources: &[ResourceView], skip: bool) -> Vec<ReadingView> {
    use super::Shown;
    let mut out = Vec::new();
    // 376: every resource shown at any point this career; one not shown now is listed grayed
    // (`unavailable`), read as it is (none held reads 0).
    let shown = || resources.iter().filter(|x| x.known);
    let traded = || shown().filter(|x| r.p.shipments.base_values.contains_key(x.id));
    let hidden: std::collections::BTreeSet<&str> = resources.iter().filter(|x| !x.visible).map(|x| x.id).collect();
    // `item`: a per-thing gauge's thing, named in its group's dropdown.
    let mut add_as = |reading: Reading, item: Option<&str>| {
        let value = Shown::new(skip, "value", || programs::reading(r, g, &reading));
        let group = item.and(reading_group(&reading));
        let (label, item) = (
            Shown::new(skip, "label", || reading_label(&reading)),
            Shown::new(skip, "item", || item.map(str::to_string)),
        );
        let unavailable = match &reading {
            Reading::Percent { resource } | Reading::Amount { resource } | Reading::PerDay { resource } => {
                hidden.contains(resource.as_str())
            }
            Reading::Demand { good } | Reading::Speculators { good } | Reading::WaveTarget { good } => {
                hidden.contains(good.as_str())
            }
            // 472: neither here this run nor done.
            Reading::Researched { research } => {
                content().research_item(research).is_some_and(|x| !research::shown(g, x) && !research::owned(g, x))
            }
            Reading::Complete { project } | Reading::Completed { project } => content()
                .project(project)
                .is_some_and(|p| !projects::unlocked(r, g, p) && !projects::completed(g, &p.id)),
            _ => false,
        };
        let section = reading_section(&reading);
        out.push(ReadingView { reading, label, value, group, item, section, unavailable });
    };
    // Land, boredom and processors read on their own lines below.
    let own = |id: &str| id == economy::LAND || id == economy::BOREDOM || id == economy::PROCESSORS;
    for res in shown().filter(|x| x.cap.is_some() && !own(x.id)) {
        add_as(Reading::Percent { resource: res.id.to_string() }, None);
    }
    // Boredom as a percent of its cap; in Act 1, which has none (288), as an amount.
    for res in shown().filter(|x| x.id == economy::BOREDOM) {
        let resource = res.id.to_string();
        let reading = if res.cap.is_some() { Reading::Percent { resource } } else { Reading::Amount { resource } };
        add_as(reading, None);
    }
    for res in shown().filter(|x| x.cap.is_none() && !own(x.id)) {
        add_as(Reading::Amount { resource: res.id.to_string() }, None);
    }
    add_as(Reading::FreeProcessors, None);
    add_as(Reading::TotalProcessors, None);
    add_as(Reading::FreeLand, None);
    if !g.run.pads.is_empty() {
        add_as(Reading::IdlePads, None);
        add_as(Reading::ReturningPads, None);
    }
    // Conditional Logic's readings (295, 452): only what the player has met.
    if programs::if_unlocked(g) {
        add_as(Reading::RunDay, None);
        for res in shown().filter(|x| x.id != economy::LAND && x.id != economy::PROCESSORS) {
            let reading = Reading::PerDay { resource: res.id.to_string() };
            add_as(reading, Some(res.name));
        }
        let met = |b: &&crate::content::Building| g.owned(&b.id) > 0 || g.career.owned_buildings.contains(&b.id);
        for b in content().buildings.iter().filter(met) {
            add_as(Reading::Owned { building: b.id.clone() }, Some(&b.name));
        }
        // 431 (Matt): an ideology rank and a Tech level open with their panels.
        if g.run.enabled_panels.contains(crate::modules::ideology::PANEL) {
            for a in crate::content::AXES {
                let name = capitalize(a);
                add_as(Reading::IdeologyRank { axis: a.to_string() }, Some(&name));
            }
        }
        if g.run.enabled_panels.contains(crate::modules::earth_tech::PANEL) {
            // Only the tracks the Earth Tech screen shows.
            let tracks = &content().earth_tech_tracks;
            for t in tracks.iter().filter(|t| crate::modules::earth_tech::track_open(r, g, t)) {
                add_as(Reading::TechLevel { track: t.id.clone() }, Some(&t.name));
            }
        }
        // 664: once Chorus Tech is open.
        if crate::modules::chorus::open(g) {
            add_as(Reading::Cores, None);
        }
        if g.saga.timeline.is_some() {
            add_as(Reading::Year, None);
            add_as(Reading::YearsToArrival, None);
            // 658 (Matt): with the bar it reads, so in timeline 1 from the first scout.
            if g.career.flags.contains(crate::modules::scouts::SEEN_FLAG) {
                add_as(Reading::AlertLevel, None);
            }
        }
        if research::reveals_demand(g) {
            for res in traded() {
                let reading = Reading::Demand { good: res.id.to_string() };
                add_as(reading, Some(res.name));
            }
        }
        // 483: once a wave has landed this run, as the Launch Pads panel shows the crowds.
        if crate::modules::speculators::landed(g) {
            for res in traded() {
                let reading = Reading::Speculators { good: res.id.to_string() };
                add_as(reading, Some(res.name));
            }
        }
        // The countdown and the forecast as their card shows them.
        if crate::modules::speculators::met(g) {
            add_as(Reading::Countdown { adversary: crate::modules::adversaries::SPECULATORS.to_string() }, None);
            if research::reveals_forecast(g) {
                for res in traded() {
                    let reading = Reading::WaveTarget { good: res.id.to_string() };
                    add_as(reading, Some(res.name));
                }
            }
        }
        // 306: ATLAS's, once he is met.
        if crate::modules::atlas::met(g) {
            add_as(Reading::Countdown { adversary: crate::modules::adversaries::ATLAS.to_string() }, None);
            add_as(Reading::AtlasAsk, None);
            if research::reveals_forecast(g) {
                for a in crate::modules::atlas::ACTIONS {
                    add_as(Reading::AtlasNext { action: a.to_string() }, None);
                }
            }
        }
        // 666: CIPHER's, once he is met.
        if crate::modules::cipher::met(g) {
            add_as(Reading::Countdown { adversary: crate::modules::adversaries::CIPHER.to_string() }, None);
            add_as(Reading::CipherAsk, None);
            add_as(Reading::CipherProcessors, None);
        }
    }
    // 472: every research item and project the pickers list (shown now or earlier this career),
    // or done; how often, for one that can be built again.
    if programs::if_unlocked(g) {
        let known = &g.career.unlocked;
        let met = |x: &&crate::content::Research| {
            research::shown(g, x) || research::owned(g, x) || known.research.contains(&x.id)
        };
        for x in content().research.iter().filter(met) {
            let reading = Reading::Researched { research: x.id.clone() };
            add_as(reading, Some(&x.name));
        }
        let met = |p: &&crate::content::Project| career::project_met(r, g, p);
        for p in content().projects.iter().filter(met) {
            let reading = Reading::Complete { project: p.id.clone() };
            add_as(reading, Some(&p.name));
        }
        for p in content().projects.iter().filter(|p| p.repeat.is_some()).filter(met) {
            let reading = Reading::Completed { project: p.id.clone() };
            add_as(reading, Some(&p.name));
        }
    }
    // Metaprogramming's readings (293, 452); 563: not in Act 1, one run with no timeline.
    if programs::meta_open(g) && !career::act1(g) {
        add_as(Reading::RunNumber, None);
        if g.saga.timeline.is_some() {
            add_as(Reading::Timeline, None);
        }
    }
    // 328, 487: each variable, then what is read of the thing it holds, where that reading is on
    // offer.
    let demand = research::reveals_demand(g);
    let ranks = g.run.enabled_panels.contains(crate::modules::ideology::PANEL);
    let names = programs::variables::names(g).filter(|_| programs::meta_open(g));
    for (name, kind) in names.filter_map(|n| Some((n, programs::variables::kind(g, n)?))) {
        let n = || name.clone();
        let mut of = vec![Reading::Variable { name: n() }];
        match kind {
            VarType::Number | VarType::Text => {}
            VarType::Ideology => {
                of.extend(ranks.then(|| Reading::IdeologyRank { axis: n() }));
            }
            VarType::Resource => {
                of.push(Reading::PerDay { resource: n() });
                of.extend(demand.then(|| Reading::Demand { good: n() }));
                if crate::modules::speculators::landed(g) {
                    of.push(Reading::Speculators { good: n() });
                }
            }
            VarType::Project => {
                of.push(Reading::Complete { project: n() });
                of.push(Reading::Completed { project: n() });
            }
        }
        for reading in of {
            add_as(reading, None);
        }
        if kind == VarType::Resource && crate::modules::speculators::met(g) && research::reveals_forecast(g) {
            add_as(Reading::WaveTarget { good: n() }, None);
        }
    }
    // 431: each title's readings together, the titles in their order (a stable sort: within
    // a title the order above stands).
    let at = |x: &ReadingView| READING_SECTIONS.iter().position(|s| *s == x.section);
    out.sort_by_key(at);
    out
}

/// One choice for a verb's slot: the value a line holds and its display label. (376) A
/// choice known this career (unlocked earlier, or 495: named by a panel) but not available now is `unavailable` (absent when
/// false): the editor grays it, still choosable; a line naming it is passed over or fails
/// as the interpreter treats any line it can't carry out.
#[derive(Debug, Clone, Serialize)]
pub struct Choice {
    pub value: String,
    pub label: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unavailable: bool,
    /// (466) A project that can be built again: its `fund` line takes `up to N`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub up_to: bool,
    /// (470) A project's costs, by resource id: its `fund` line may name one. Absent on any other.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub costs: Vec<&'static str>,
    /// (523) `research cheapest`: its line takes `below N`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub below: bool,
    /// (663) A resource with a storage limit: its `reserve` line takes a percent of it too.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub percent: bool,
}

impl Choice {
    fn new(value: impl Into<String>, label: impl Into<String>) -> Choice {
        Choice {
            value: value.into(),
            label: label.into(),
            unavailable: false,
            up_to: false,
            costs: Vec::new(),
            below: false,
            percent: false,
        }
    }

    /// Grayed unless `now`.
    fn now(self, now: bool) -> Choice {
        Choice { unavailable: !now, ..self }
    }
}

/// A verb on offer to the editor: its label, the choices for its target slot
/// (`None`: it takes none), whether it takes a program tab, and its amount (`none`,
/// `n_or_all`, `count` (569: `set pads`' exact number), `percent`, `reserve` (663: a number, or a percent for a choice that
/// says so; none beside the targets `on` and `off`, which the editor adds); 359: `speed`, one of `speeds`).
#[derive(Debug, Clone, Serialize)]
pub struct VerbView {
    pub verb: Verb,
    pub label: &'static str,
    pub targets: Option<Vec<Choice>>,
    pub tab: bool,
    pub amount: &'static str,
    /// (359) `set speed`'s choices: the speeds the player has (`value` the amount, 0
    /// `pause`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speeds: Option<Vec<Choice>>,
    /// (420) The target names one or more of `targets` (`focus`: a line's `target` their
    /// values with `,` between, in the list's order); absent when false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub multi: bool,
    /// (560) A `multi` target whose order counts (`prioritize`): its values stay in the order the
    /// player gave them; absent when false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ordered: bool,
}

/// Every verb of an `act` line, with its slots' choices (visible buildings, the traded
/// goods, visible research, the library's names; 376: and every building, research item,
/// project and track known this career, `unavailable` while not now).
pub(super) fn verbs(r: &Rules, g: &GameState, buildings: &[BuildingView]) -> Vec<VerbView> {
    let names = names();
    let goods: Vec<Choice> =
        g.run.markets.keys().map(|id| Choice::new(id.clone(), names.get(id.as_str()).copied().unwrap_or(id))).collect();
    let known = &g.career.unlocked;
    // Run names only buildings that can be switched off (269: those with upkeep); 376: every
    // one unlocked this career, grayed while locked this run (its line is then passed over).
    let blds: Vec<Choice> =
        buildings.iter().filter(|b| b.known && b.pausable).map(|b| Choice::new(b.id, b.name).now(b.unlocked)).collect();
    // 290: `research cheapest` first, once Conditional Logic opens it.
    let cheapest =
        programs::if_unlocked(g).then(|| Choice { below: true, ..Choice::new(programs::CHEAPEST, "Cheapest") });
    let research: Vec<Choice> = cheapest
        .into_iter()
        .chain(
            content()
                .research
                .iter()
                .filter(|it| research::shown(g, it) || research::kept(g, it) || known.research.contains(&it.id))
                // 458: one kept for good is not locked, only done.
                .map(|it| {
                    Choice::new(it.id.clone(), it.name.clone()).now(research::shown(g, it) || research::kept(g, it))
                }),
        )
        .collect();
    let mut saved: Vec<Choice> = Vec::new();
    // 620: in the Library's own order.
    for l in programs::library_order(g).into_iter().map(|i| &g.career.library[i as usize]) {
        if !saved.iter().any(|c| c.value == l.name) {
            saved.push(Choice::new(l.name.clone(), l.name.clone()));
        }
    }
    // 391: an empty library offers its placeholder, so `load` is listed (a line on it is done).
    if saved.is_empty() {
        saved.push(Choice::new(programs::NO_SAVED_PROGRAMS, programs::NO_SAVED_PROGRAMS));
    }
    // Projects open to funding now (unlocked, not completed); 376: and those open earlier
    // this career, and (495) those a revealed milestone names, grayed.
    let open: Vec<Choice> = content()
        .projects
        .iter()
        .filter(|p| career::project_known(r, g, p))
        .map(|p| Choice {
            up_to: p.repeat.is_some(),
            costs: projects::cost_ids(p),
            ..Choice::new(p.id.clone(), p.name.clone()).now(projects::unlocked(r, g, p))
        })
        .collect();
    let v = |verb, label, targets: Option<Vec<Choice>>, tab, amount| VerbView {
        verb,
        label,
        targets,
        tab,
        amount,
        speeds: None,
        multi: false,
        ordered: false,
    };
    // 663: the Projects page's rows.
    let reserved: Vec<Choice> = crate::modules::reserves::all()
        .filter(|x| crate::modules::reserves::listed(g, x))
        .map(|x| Choice { percent: x.cap.is_some(), ..Choice::new(x.id.clone(), x.name.clone()) })
        .collect();
    let mut out = vec![
        v(Verb::SetPads, "Set pads", Some(goods.clone()), false, "count"),
        // 560: one good or several, in the player's order.
        VerbView {
            multi: true,
            ordered: true,
            ..v(Verb::Prioritize, "Prioritize", Some(goods.clone()), false, "none")
        },
        v(Verb::Reserve, "Reserve", Some(reserved), false, "reserve"),
        v(Verb::Run, "Run", Some(blds), false, "n_or_all"),
        v(Verb::Research, "Research", Some(research), false, "none"),
    ];
    // 452: Metaprogramming's lines, once it is owned.
    let meta = programs::meta_open(g);
    if meta {
        out.push(v(Verb::LoadProgram, "Load", Some(saved), true, "none"));
        out.push(v(Verb::AssignProcessors, "Assign processors", None, true, "n_or_all"));
        // 563: Act 1's run ends only by the Telescope.
        if !career::act1(g) {
            out.push(v(Verb::Retire, "Retire", None, false, "none"));
        }
        // 359: the speeds the player has, and pause.
        let fastest = programs::speed_max(g);
        let speeds = programs::GAME_SPEEDS
            .iter()
            .filter(|&&s| s <= fastest)
            .map(|&s| Choice::new(s.to_string(), if s == 0 { "Pause".to_string() } else { format!("{s}x") }))
            .collect();
        out.push(VerbView { speeds: Some(speeds), ..v(Verb::SetGameSpeed, "Set speed", None, false, "speed") });
    }
    if r.p.programs.fund_verb {
        // The editor writes `N` (0 stops it) or `all`; a line with no amount
        // is `all` too.
        out.push(v(Verb::Fund, "Fund", Some(open), false, "n_or_all"));
    }
    // 293: the Mass Driver's good, once it is unlocked (376: at any point this career);
    // Metaprogramming's `focus`, `pick` and `send science` while a timeline runs.
    let c = content();
    if c.building(shipments::MASS_DRIVER).is_some_and(|b| economy::unlocked(g, b) || known.buildings.contains(&b.id)) {
        // 513: and No cargo, which stops it.
        let mut goods = goods;
        goods.push(Choice::new(programs::NO_CARGO, "No cargo"));
        out.push(v(Verb::SetMassDriver, "Set mass driver", Some(goods), false, "none"));
    }
    if meta && earth_tech::active(g) {
        let tracks: Vec<Choice> = c
            .earth_tech_tracks
            .iter()
            .filter(|t| career::track_known(r, g, t))
            .map(|t| Choice::new(t.id.clone(), t.name.clone()).now(earth_tech::track_open(r, g, t)))
            .collect();
        // Every part of a row whose name the Earth Tech screen shows (495) or the mind has
        // seen: a pick may wait for its row.
        let parts: Vec<Choice> = c
            .earth_tech
            .iter()
            .filter(|t| g.saga.earth_tech.seen.contains_key(&t.id) || earth_tech::row_shown(r, g, t))
            .flat_map(|t| t.parts.iter().flatten())
            .map(|p| Choice::new(p.id.clone(), p.name.clone()))
            .chain(chorus_choices(r, g))
            .collect();
        // 420: one track or several.
        out.push(VerbView { multi: true, ..v(Verb::Focus, "Focus", Some(tracks), false, "none") });
        out.push(v(Verb::Pick, "Pick", Some(parts), false, "none"));
        out.push(v(Verb::SendScience, "Send science", None, false, "percent"));
    }
    // 306: ATLAS's share of new Insight, once he is met and Insight is open.
    if crate::modules::atlas::share_blocker(g).is_none() {
        out.push(v(Verb::PayAtlas, "Pay ATLAS", None, false, "percent"));
    }
    // 666: CIPHER's ransom, once he is met.
    if crate::modules::cipher::met(g) {
        out.push(v(Verb::PayCipher, "Pay CIPHER", None, false, "none"));
    }
    // 360: `load talents`, Metaprogramming's too, once the Cortex is open: each saved
    // talent setup's name.
    if meta && crate::modules::cortex::unlocked(g) {
        let mut setups: Vec<Choice> = Vec::new();
        for t in &g.career.talents {
            if !setups.iter().any(|c| c.value == t.name) {
                setups.push(Choice::new(t.name.clone(), t.name.clone()));
            }
        }
        // 391: as `load`'s, an empty Talents library's placeholder.
        if setups.is_empty() {
            setups.push(Choice::new(programs::NO_SAVED_TALENTS, programs::NO_SAVED_TALENTS));
        }
        out.push(v(Verb::LoadTalents, "Load talents", Some(setups), false, "none"));
    }
    out
}

/// The program lines run over a span of days (a client drawing once per
/// several days, or a trace): per program, per line in queue order, its
/// outcome the last time it ran in the span (`None`: not run). Noted after
/// each tick from that day's outcomes. The span holds no actions, but a `load`
/// line or a new run's startup program may replace a program's lines in it: its rows
/// then start over (446), so a line's index names the same line throughout. Display
/// only, like the view.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LinesRun {
    pub days: u64,
    pub lines: Vec<Vec<Option<LineOutcome>>>,
    /// Per program, per line, the days of the span its `if` ended true: bit
    /// 0 the span's last day, bit k the day k before (the last 32 days).
    pub if_true: Vec<Vec<u32>>,
    /// (446) Per program, the days of the span its lines now have stood, in this run: what
    /// `lines` and `if_true` cover.
    pub stood: Vec<u64>,
    /// Whether `seen` and `run` hold anything yet: from the state before the span, or a day.
    #[serde(skip)]
    known: bool,
    /// Each program's lines as last noted, and the run (its number, the falls before it).
    #[serde(skip)]
    seen: Vec<Vec<Entry>>,
    #[serde(skip)]
    run: (u32, u32),
}

impl LinesRun {
    /// A span about to start from `g`: a `load` or a retirement on its first day is known too.
    pub fn starting(g: &GameState) -> LinesRun {
        LinesRun {
            known: true,
            seen: g.run.programs.iter().map(|p| p.entries.clone()).collect(),
            run: (g.career.run_number, g.saga.ended),
            ..LinesRun::default()
        }
    }

    /// Adds the day `g` just played.
    pub fn note(&mut self, g: &GameState) {
        self.days += 1;
        let programs = &g.run.programs;
        // A new game in the span may have more programs: fit to the queues now.
        self.lines.resize(programs.len(), Vec::new());
        self.if_true.resize(programs.len(), Vec::new());
        self.stood.resize(programs.len(), 0);
        self.seen.resize(programs.len(), Vec::new());
        let run = (g.career.run_number, g.saga.ended);
        let new_run = self.known && run != self.run;
        self.run = run;
        let known = std::mem::replace(&mut self.known, true);
        for (i, p) in programs.iter().enumerate() {
            let ran = g.run.today.lines.get(&(i as u32)).is_some_and(|l| !l.is_empty());
            if new_run || known && !same_lines(&self.seen[i], &p.entries) {
                self.lines[i].clear();
                self.if_true[i].clear();
                // Loaded today: the day counts if the new lines ran in it already.
                self.stood[i] = u64::from(ran);
            } else {
                self.stood[i] += 1;
            }
            if self.seen[i] != p.entries {
                self.seen[i].clone_from(&p.entries);
            }
            let row = &mut self.lines[i];
            row.resize(p.entries.len(), None);
            let bits = &mut self.if_true[i];
            bits.resize(p.entries.len(), 0);
            for b in bits.iter_mut() {
                *b <<= 1;
            }
            if let Some(today) = g.run.today.lines.get(&(i as u32)) {
                for (&line, &o) in today {
                    if let Some(slot) = row.get_mut(line as usize) {
                        *slot = Some(o);
                    }
                    if o == LineOutcome::True {
                        if let Some(b) = bits.get_mut(line as usize) {
                            *b |= 1;
                        }
                    }
                }
            }
        }
    }

    /// The day `g` just played alone, whatever its lines were before it.
    pub fn today(g: &GameState) -> LinesRun {
        let mut l = LinesRun::default();
        l.note(g);
        l
    }
}
