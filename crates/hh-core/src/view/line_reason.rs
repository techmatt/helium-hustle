//! (581) What a program line says of itself: what it did this pass and why it didn't do what it
//! asks for. The one place that words it: the tab light's hover, the line's row and ⠿ handle, its
//! gutter dot and its note in Text all show what is made here, and a row's slot its short form
//! (docs/rules/programs-results.md, *The reason*). Display only.

use serde::Serialize;

use super::breakdown::ShortView;
use super::programs::ResultView;
use crate::content::content;
use crate::modules::programs;
use crate::program_text::{left_text, reading_text};
use crate::said::{resource, say, text, whole, within, Fill, Said};
use crate::state::{
    quoted, Clause, ClauseRead, Entry, GameState, How, Jump, LineOutcome, Named, Op, Program, Reading, ResultKind,
    VarValue, Verb,
};
use crate::Fx;

/// What a line says, wherever it shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LineSays {
    /// Its hover: what it did this pass and why, a sentence each, their full stops left out.
    pub pass: Vec<Said>,
    /// The note beside it, while it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<Note>,
    /// (614) What its condition read the last time it was checked, a phrase a clause: beside an
    /// `if`, `else if` or `while`. Empty for any other line, and where every clause is yes or no.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub read: Vec<Said>,
}

/// The note beside a line: why it can't run, or (543) the trouble of its last run, kept until it
/// runs again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Note {
    pub kind: NoteKind,
    /// Text's notes column.
    pub text: Said,
    /// A row's slot, its parts in order; empty where the slot keeps what it had (a skip, or a
    /// partial that is no shortage).
    pub short: Vec<Said>,
    /// It needs more than the resource's storage holds: waiting never meets it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub over_cap: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteKind {
    /// It doesn't read.
    Invalid,
    /// Not unlocked yet this run.
    Locked,
    Failed,
    Partial,
    Skipped,
}

/// Every row a line or a tab's light says, with the placeholders it fills: a test holds
/// `content/panels.json` to it. The reasons the interpreter gives are here too.
#[cfg(test)]
pub const ROWS: &[(&str, &[&str])] = &[
    ("light.empty", &[]),
    ("light.line", &["line", "why"]),
    ("light.looping", &["n", "text"]),
    ("light.no_lines", &[]),
    ("light.no_runs", &[]),
    ("light.processor", &[]),
    ("light.processors", &["n"]),
    ("light.running", &["n", "processors"]),
    ("light.runs", &["full", "taken"]),
    ("light.unread", &["n", "why"]),
    ("line.alert_full", &[]),
    ("line.already_at", &["target"]),
    ("line.and", &["did", "why"]),
    ("line.at_cap", &[]),
    ("line.at_reserve", &[]),
    ("line.because", &["said", "why"]),
    ("line.bought", &["count", "ran"]),
    ("line.built", &["count", "ran"]),
    ("line.divide_zero", &["name"]),
    ("line.earlier_pass", &["said"]),
    ("line.failed", &[]),
    ("line.full", &[]),
    ("line.fund_complete", &["funding", "nth", "project"]),
    ("line.fund_ended", &["funding", "nth", "project"]),
    ("line.fund_ended_zero", &["funding", "project"]),
    ("line.fund_stopped", &["funding", "project"]),
    ("line.funding", &[]),
    ("line.funding_of", &["resource"]),
    ("line.if_false", &[]),
    ("line.if_true", &[]),
    ("line.invalid", &[]),
    ("line.jump_false", &["n", "word"]),
    ("line.jump_locked", &["n", "why", "word"]),
    ("line.jump_loop", &["n", "word"]),
    ("line.jump_taken", &["n", "word"]),
    ("line.last_day", &["why"]),
    ("line.list_ends", &["at", "list", "n"]),
    ("line.list_ends_key", &["at", "key", "list", "n"]),
    ("line.list_ends_round", &["at", "key", "list", "n"]),
    ("line.load_held", &["program"]),
    ("line.load_no_program", &["name"]),
    ("line.load_no_tab", &[]),
    ("line.load_no_talents", &["name"]),
    ("line.load_unread", &["why"]),
    ("line.locked", &["why"]),
    ("line.loop_false", &[]),
    ("line.no_list", &["list"]),
    ("line.no_pad", &[]),
    ("line.no_room", &["made", "resource", "room"]),
    ("line.no_value", &["reading"]),
    ("line.not_yet", &[]),
    ("line.note_failed", &["why"]),
    ("line.note_partial", &["why"]),
    ("line.note_skipped", &["why"]),
    ("line.nothing", &[]),
    ("line.over_storage", &["cap", "need", "resource"]),
    ("line.pad_unpaid", &[]),
    ("line.pads_none", &["n"]),
    ("line.pads_not_allowed", &["resource"]),
    ("line.pads_one", &["n"]),
    ("line.pads_short", &["have", "n"]),
    ("line.partial", &[]),
    ("line.processors_shared", &[]),
    ("line.processors_short", &["have", "program"]),
    ("line.ran", &["count", "ran"]),
    ("line.read_at_check", &["read"]),
    ("line.read_both", &["first", "second"]),
    ("line.read_many", &["reading", "value"]),
    ("line.read_none", &["reading"]),
    ("line.read_one", &["reading", "value"]),
    ("line.refused", &["why"]),
    ("line.said_again", &[]),
    ("line.said_done", &[]),
    ("line.said_failed", &[]),
    ("line.said_invalid", &[]),
    ("line.said_left", &[]),
    ("line.said_partial", &[]),
    ("line.said_skipped", &[]),
    ("line.said_started", &[]),
    ("line.said_waiting", &[]),
    ("line.slot_cap", &["cap"]),
    ("line.slot_locked", &[]),
    ("line.slot_needs", &["need", "resource"]),
    ("line.so_far", &["did"]),
    ("line.sold", &["count", "ran"]),
    ("line.this_pass", &["said"]),
    ("line.valid", &["why"]),
    ("line.wait_cap", &[]),
    ("line.wait_project", &[]),
    ("line.wait_row", &[]),
    ("line.wait_core", &[]),
    ("line.wait_cores", &["count"]),
    ("line.wait_track", &["track"]),
    ("resources.needed", &["had", "need", "resource"]),
];

/// `did`, and why no more, or either alone.
fn both(did: Option<Said>, why: Option<Said>) -> Option<Said> {
    match (did, why) {
        (Some(did), Some(why)) => Some(say("line.and", [("did", within(did)), ("why", within(why))])),
        (did, why) => did.or(why),
    }
}

/// What a line was short of: the resource, how much it needed and what there was, or (267) the
/// most its storage holds.
pub(super) fn shortage(s: &ShortView) -> Said {
    let (what, need) = (("resource", resource(&s.resource)), ("need", Fill::Cost(s.need)));
    match s.cap {
        Some(cap) => say("line.over_storage", [what, need, ("cap", Fill::Cost(cap))]),
        None => say("resources.needed", [what, need, ("had", Fill::Had { had: s.had, need: s.need })]),
    }
}

/// Why a line is locked (`programs::locked`).
pub(super) fn locked(why: &str) -> Said {
    say("line.locked", [("why", text(why))])
}

/// How many of its runs did something, of those it has ("bought 2 of 5 so far"), for a line with
/// several (`ResultView::ran`).
fn runs_said(e: &Entry, res: &ResultView) -> Option<Said> {
    let (ran, count) = res.ran.zip(res.count)?;
    let row = match &e.op {
        Op::Build { .. } => "line.built",
        Op::BuyLand { .. } => "line.bought",
        Op::Command { command, target, .. } => {
            let named = content().line_command(command, target.as_deref()).map(|c| c.name.as_str()).unwrap_or_default();
            match named.split(' ').next() {
                // 493: `buy GOOD` has no row of its own.
                Some("Buy") => "line.bought",
                _ if command == "buy" => "line.bought",
                Some("Sell") => "line.sold",
                _ => "line.ran",
            }
        }
        _ => "line.ran",
    };
    Some(so_far(res, say(row, [("ran", whole(ran)), ("count", whole(count))])))
}

/// `did`, "so far" while its pass is still going.
fn so_far(res: &ResultView, did: Said) -> Said {
    if res.so_far {
        say("line.so_far", [("did", within(did))])
    } else {
        did
    }
}

/// (293, 405) A `pick` or `fund` line waiting for its row or project: neither trouble nor done.
fn waits(e: &Entry, res: &ResultView) -> Option<Said> {
    match &e.op {
        _ if res.kind != ResultKind::Success || res.outcome != LineOutcome::Skipped => None,
        // 664: a pick of Chorus Tech's says what it waited for as it ran.
        Op::Act { verb: Verb::Pick, .. } => Some(res.why.clone().unwrap_or_else(|| say("line.wait_row", []))),
        Op::Act { verb: Verb::Fund, .. } => Some(say("line.wait_project", [])),
        _ => None,
    }
}

/// Why a line did what it did (`res`, this pass's result or 543 its kept one): what it was short
/// of, why it is locked, was refused or waits, how many of its runs did something. `None` for a
/// line that simply did its job.
pub(super) fn reason(g: &GameState, e: &Entry, res: &ResultView) -> Option<Said> {
    let did = runs_said(e, res);
    let pads = programs::pads_line(&e.op);
    if res.kind == ResultKind::Success {
        if let Some(wait) = waits(e, res) {
            return Some(wait);
        }
        // 417: a `buy` that found its resource full (658: a `warn earth` says what is full itself).
        if res.at_cap && res.ran.unwrap_or(0) == 0 {
            return Some(so_far(res, res.why.clone().unwrap_or_else(|| say("line.full", []))));
        }
        // 561, 570, 663: a load done for want of anything over a reserve (any other reason is no success); a
        // count of 0 asks for no load.
        let reserve = programs::loads_pads(&e.op) && programs::line_days(g, e) > 0;
        let target = match &e.op {
            Op::Build { up_to: Some(n), .. } | Op::BuyLand { up_to: Some(n) } => Some(n),
            _ => None,
        };
        // 470, 569: a line that is done and says why it did no more.
        let why = if res.why.is_some() {
            res.why.clone()
        } else if reserve && if did.is_some() { res.ran < res.done } else { res.outcome == LineOutcome::Done } {
            Some(say("line.at_reserve", []))
        } else if did.is_some() || res.outcome != LineOutcome::Done {
            None
        } else if let Some(n) = target {
            let named = e.var.clone().map_or_else(|| whole(*n), Fill::Text);
            Some(say("line.already_at", [("target", named)]))
        } else {
            Some(say("line.nothing", []))
        };
        return both(did, why);
    }
    let why = if let Some(why) = &res.locked {
        Some(locked(why))
    } else if let Some(s) = &res.short {
        // Its shortage says more than a refusal's words, or that an earlier run found no room.
        Some(shortage(s))
    } else if res.at_cap && res.kind == ResultKind::Partial {
        Some(res.why.clone().unwrap_or_else(|| say("line.at_cap", [])))
    } else if res.why.is_some() {
        res.why.clone()
    } else if pads && res.skipped > 0 {
        Some(say("line.no_pad", []))
    } else if res.outcome == LineOutcome::Skipped {
        Some(say("line.wait_cap", []))
    } else {
        None
    };
    match res.kind {
        ResultKind::Failed => why.or(did).or_else(|| Some(say("line.failed", []))),
        ResultKind::Partial => both(did.or_else(|| Some(say("line.partial", []))), why),
        _ => both(did, why),
    }
}

/// (468, 543) A result as its hover's sentence: "Failed this pass: no Mass Driver built";
/// `earlier`: kept from a pass before this one.
fn sentence(g: &GameState, e: &Entry, res: &ResultView, earlier: bool) -> Said {
    let said = match res.kind {
        _ if waits(e, res).is_some() => "line.said_waiting",
        ResultKind::Success => "line.said_done",
        ResultKind::Partial => "line.said_partial",
        ResultKind::Skipped => "line.said_skipped",
        ResultKind::Failed => "line.said_failed",
    };
    because(when(said, earlier), reason(g, e, res))
}

fn when(said: &'static str, earlier: bool) -> Said {
    let row = if earlier { "line.earlier_pass" } else { "line.this_pass" };
    say(row, [("said", within(say(said, [])))])
}

fn because(said: Said, why: Option<Said>) -> Said {
    match why {
        Some(why) => say("line.because", [("said", within(said)), ("why", within(why))]),
        None => said,
    }
}

/// Why the program passed over a line: the line that sent it on, and what that one did.
pub(super) fn jumped(p: &Program, j: &Jump) -> Said {
    let word = p.entries.get(j.by as usize).map_or("", |e| match e.op {
        Op::If { .. } => "if",
        Op::ElseIf { .. } => "else if",
        Op::Else {} => "else",
        Op::While { .. } => "while",
        Op::UntilDone {} => "until done",
        Op::Continue {} => "continue",
        Op::Break {} => "break",
        _ => "",
    });
    let (word, n) = (("word", text(word)), ("n", whole(j.by + 1)));
    match &j.how {
        How::False => say("line.jump_false", [word, n]),
        How::Taken => say("line.jump_taken", [word, n]),
        How::Loop => say("line.jump_loop", [word, n]),
        How::Locked(why) => say("line.jump_locked", [word, n, ("why", within(locked(why)))]),
    }
}

/// What this pass did at line `l` where it has no result: a block line's last check, or a line
/// passed over; `None`: the pass hasn't reached it.
fn passed(p: &Program, l: usize) -> Option<Said> {
    let e = &p.entries[l];
    let o = p.results.passed.get(l).copied().flatten()?;
    let until = matches!(e.op, Op::UntilDone {});
    Some(match o {
        LineOutcome::Jumped => because(when("line.said_skipped", false), p.results.jump(l).map(|j| jumped(p, j))),
        LineOutcome::Done if until => when("line.said_done", false),
        LineOutcome::True if until => when("line.said_again", false),
        // Left by a `break`, or by a `while` around it turning false.
        LineOutcome::False if until => when("line.said_left", false),
        _ if until => when("line.said_started", false),
        // A `while` turned false may have gone round first: its lines ran.
        LineOutcome::False if matches!(e.op, Op::While { .. }) => say("line.loop_false", []),
        LineOutcome::False => say("line.if_false", []),
        _ => say("line.if_true", []),
    })
}

/// A line that doesn't read, and why.
fn invalid(why: Option<&str>) -> LineSays {
    let (said, slot) = (say("line.said_invalid", []), say("line.invalid", []));
    let why = why.filter(|w| !w.is_empty()).map(crate::said::refused);
    let text = why.clone().unwrap_or_else(|| slot.clone());
    let note = Note { kind: NoteKind::Invalid, text, short: vec![slot], over_cap: false };
    LineSays { pass: vec![because(said, why)], note: Some(note), read: Vec::new() }
}

/// A line not unlocked yet this run, and what it waits on.
fn waiting(why: &str) -> LineSays {
    let why = locked(why);
    let pass = vec![say("line.valid", [("why", within(why.clone()))])];
    let short = vec![say("line.slot_locked", [])];
    let note = Note { kind: NoteKind::Locked, text: why, short, over_cap: false };
    LineSays { pass, note: Some(note), read: Vec::new() }
}

/// What a line of a text says before any program runs it, by how it reads
/// (`program_text::TextLine::status`); none for a note or a blank line.
pub(crate) fn read(status: &str, why: Option<&str>) -> Option<LineSays> {
    match status {
        "red" => Some(invalid(why)),
        "amber" => Some(waiting(why.unwrap_or_default())),
        "ok" => Some(LineSays { pass: vec![say("line.not_yet", [])], note: None, read: Vec::new() }),
        _ => None,
    }
}

/// (543) The note a line's kept trouble leaves beside it.
fn note(g: &GameState, e: &Entry, res: &ResultView) -> Note {
    // A repeated line whose last day skipped after days that failed: the skip is what it says.
    let skipped = res.outcome == LineOutcome::Skipped;
    let (kind, row) = match res.kind {
        ResultKind::Partial => (NoteKind::Partial, "line.note_partial"),
        ResultKind::Failed if !skipped => (NoteKind::Failed, "line.note_failed"),
        _ => (NoteKind::Skipped, "line.note_skipped"),
    };
    let why = reason(g, e, res).unwrap_or_else(|| say("line.failed", []));
    let mut short = Vec::new();
    let mut over_cap = false;
    if kind != NoteKind::Skipped {
        if let Some(s) = &res.short {
            short.push(say("line.slot_needs", [("resource", resource(&s.resource)), ("need", Fill::Cost(s.need))]));
            if let Some(cap) = s.cap {
                over_cap = true;
                short.push(say("line.slot_cap", [("cap", Fill::Cost(cap))]));
            }
        } else if kind == NoteKind::Failed {
            // 487: a failure that is no shortage says why on its row.
            short.extend(res.why.clone());
        }
    }
    Note { kind, text: say(row, [("why", within(why))]), short, over_cap }
}

/// Everything about line `l` of program `i` that its words need, as the view has it.
pub(super) struct LineNow<'a> {
    pub result: Option<&'a ResultView>,
    pub kept: Option<&'a ResultView>,
    /// Why it doesn't read, and why it is locked.
    pub error: Option<&'a str>,
    pub locked: Option<&'a str>,
    /// What is still known of today's trouble with no result kept: the light's words.
    pub last_day: Option<Said>,
}

/// What line `l` of `p` says; `None` for a note.
pub(super) fn says(g: &GameState, p: &Program, l: usize, now: LineNow) -> Option<LineSays> {
    let e = &p.entries[l];
    match e.op {
        Op::Note { .. } => return None,
        Op::Unparsed { .. } => return Some(invalid(now.error)),
        _ => {}
    }
    if let Some(why) = now.locked {
        return Some(waiting(why));
    }
    let mut pass = match (now.result, now.kept) {
        (Some(res), _) => vec![sentence(g, e, res, false)],
        // 543: a line not run this pass says its kept trouble, then that this pass went past it.
        (None, Some(kept)) => std::iter::once(sentence(g, e, kept, true)).chain(passed(p, l)).collect(),
        (None, None) => {
            // 468: after a reload the results are gone, but not what the last day was short of.
            let last = now.last_day.map(|why| say("line.last_day", [("why", within(why))]));
            std::iter::once(passed(p, l).unwrap_or_else(|| say("line.not_yet", []))).chain(last).collect()
        }
    };
    let read = reads(g, p, l);
    let both = match &read[..] {
        [one] => Some(one.clone()),
        [first, second] => {
            Some(say("line.read_both", [("first", within(first.clone())), ("second", within(second.clone()))]))
        }
        _ => None,
    };
    pass.extend(both.map(|read| say("line.read_at_check", [("read", within(read))])));
    Some(LineSays { pass, note: now.kept.map(|k| note(g, e, k)), read })
}

/// (614) What line `l`'s condition read the last time it was checked, a phrase a clause; none for a
/// yes-or-no one, whose value is the check's own answer.
fn reads(g: &GameState, p: &Program, l: usize) -> Vec<Said> {
    let (Op::If { when } | Op::ElseIf { when } | Op::While { when }) = &p.entries[l].op else {
        return Vec::new();
    };
    let Some(read) = p.results.reads.get(l).and_then(Option::as_ref) else {
        return Vec::new();
    };
    let clauses = when.clauses().zip(read).filter(|(c, _)| !c.reading.yes_no());
    clauses.map(|(c, read)| clause_read(g, c, read)).collect()
}

/// (614) One clause's phrase: its left side as the line writes it, and what it read.
fn clause_read(g: &GameState, c: &Clause, read: &ClauseRead) -> Said {
    let reading = ("reading", text(left_text(c)));
    let row = if many(&c.reading) { "line.read_many" } else { "line.read_one" };
    match read {
        ClauseRead::Nothing => say("line.read_none", [reading]),
        ClauseRead::Name(id) => say(row, [reading, ("value", text(programs::variables::thing_name(id)))]),
        ClauseRead::Text(held) => say(row, [reading, ("value", text(quoted(held)))]),
        ClauseRead::Number { value, against } => {
            // In the reading's own unit, a stock as the Resources panel writes it.
            let fill = |v: Fx| match &c.reading {
                Reading::Amount { resource } if resource != crate::modules::economy::BOREDOM => Fill::Stock(v),
                // A variable that holds a resource reads its stock.
                Reading::Variable { name }
                    if matches!(g.run.variables.get(name), Some(VarValue::Named(Named::Resource(_)))) =>
                {
                    Fill::Stock(v)
                }
                Reading::Percent { .. } => Fill::StockPercent(v),
                Reading::Demand { .. } | Reading::AlertLevel => Fill::Percent(v),
                // Never "2,134".
                Reading::Year => text(v.floor_int().to_string()),
                // Every one written out, so a new reading has to choose its unit here.
                Reading::Amount { .. }
                | Reading::Variable { .. }
                | Reading::PerDay { .. }
                | Reading::FreeProcessors
                | Reading::TotalProcessors
                | Reading::CipherProcessors
                | Reading::CipherAsk
                | Reading::FreeLand
                | Reading::Cores
                | Reading::IdlePads
                | Reading::ReturningPads
                | Reading::Owned { .. }
                | Reading::RunDay
                | Reading::RunNumber
                | Reading::Timeline
                | Reading::YearsToArrival
                | Reading::IdeologyRank { .. }
                | Reading::TechLevel { .. }
                | Reading::Speculators { .. }
                | Reading::Countdown { .. }
                | Reading::AtlasAsk
                | Reading::AtlasNext { .. }
                | Reading::WaveTarget { .. }
                | Reading::Researched { .. }
                | Reading::Complete { .. }
                | Reading::Completed { .. } => Fill::Amount(v),
            };
            let fill = Fill::Against { value: Box::new(fill(*value)), against: Box::new(fill(*against)) };
            say(row, [reading, ("value", fill)])
        }
    }
}

/// Whether a reading's words are a plural ("credits were 40").
fn many(r: &Reading) -> bool {
    match r {
        Reading::Amount { .. } | Reading::Percent { .. } => reading_text(r).ends_with('s'),
        Reading::FreeProcessors
        | Reading::TotalProcessors
        | Reading::CipherProcessors
        | Reading::Cores
        | Reading::IdlePads
        | Reading::ReturningPads
        | Reading::Speculators { .. } => true,
        // (Every other one written out, so a new reading has to choose.)
        Reading::FreeLand
        | Reading::PerDay { .. }
        | Reading::Owned { .. }
        | Reading::RunDay
        | Reading::RunNumber
        | Reading::Timeline
        | Reading::Year
        | Reading::YearsToArrival
        | Reading::AlertLevel
        | Reading::IdeologyRank { .. }
        | Reading::TechLevel { .. }
        | Reading::Demand { .. }
        | Reading::Countdown { .. }
        | Reading::AtlasAsk
        | Reading::CipherAsk
        | Reading::AtlasNext { .. }
        | Reading::WaveTarget { .. }
        | Reading::Researched { .. }
        | Reading::Complete { .. }
        | Reading::Completed { .. }
        | Reading::Variable { .. } => false,
    }
}

/// Why a tab's light names line `e`, that ran today with `outcome`, in the words of its row:
/// its trouble (a run failed or was skipped), or with none that it fell short of what it asks for.
/// `res`: its result (none after a reload); `short`: what it was short of today; `unready`: a pad
/// line that is done and was no goal met.
pub(super) fn trouble(
    g: &GameState,
    e: &Entry,
    outcome: LineOutcome,
    res: Option<(&ResultView, bool)>,
    short: Option<&ShortView>,
    unready: bool,
) -> Option<(Trouble, Said)> {
    if let Some((res, troubled)) = res {
        // 509, 569: a line that sets a number of pads or processors and got fewer.
        let sets = matches!(e.op, Op::Assign { .. } | Op::Act { verb: Verb::SetPads | Verb::AssignProcessors, .. });
        let fell = if troubled {
            Trouble::Real
        } else if res.kind == ResultKind::Partial || (sets && res.kind == ResultKind::Success && res.why.is_some()) {
            Trouble::FellShort
        } else {
            return None;
        };
        return reason(g, e, res).map(|why| (fell, why));
    }
    let why = match (outcome, short) {
        (_, Some(s)) => shortage(s),
        (LineOutcome::Failed, None) => say("line.failed", []),
        (LineOutcome::Skipped, None) if !matches!(e.op, Op::Act { verb: Verb::Pick | Verb::Fund, .. }) => {
            say("line.wait_cap", [])
        }
        (LineOutcome::Done, None) if unready => say("line.no_pad", []),
        _ => return None,
    };
    Some((Trouble::Real, why))
}

/// How much a line in a light's hover matters: the worst is named, the first of its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Trouble {
    Real,
    Locked,
    FellShort,
}
