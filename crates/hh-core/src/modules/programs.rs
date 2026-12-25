//! **programs**: program tabs and their lines (checks and locked lines),
//! processors and overclocks (docs/rules/programs.md); the loadout library in
//! `programs/loadouts.rs`; the interpreter (readings and conditions, `if`/`else`,
//! the `act`, `build` and `buy land` instructions, command execution with
//! output-cap skips, full cost or nothing) in `programs/interpreter.rs`, where its blocks send
//! the pointer in `programs/blocks.rs`.

use std::borrow::Cow;
use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Command, CommandEffect, ProjectReward, ResearchEffect};
use crate::fx::Fx;
use crate::modifiers::modifier;
use crate::rules::Rules;
use crate::state::{
    same_lines, slot_letter, Amount, Clause, Cleared, Condition, Entry, GameState, Join, Joined, LineOutcome, Op,
    Overclock, Program, Reading, Repeat, Saved, SetValue, Tab, Verb, FUND,
};

use super::economy::{BOREDOM, PROCESSORS};

mod blocks;
mod interpreter;
mod loadouts;
pub mod variables;
/// The research verb's target that buys the cheapest research on sale (290, `research
/// cheapest`; opened by Conditional Logic).
pub const CHEAPEST: &str = "cheapest";
/// (391) The name dropdowns' one entry while the program library is empty: a `load` line
/// left on it does nothing and is done.
pub const NO_SAVED_PROGRAMS: &str = "<no saved programs>";
/// (391) The same for `load talents` while the Talents library is empty.
pub const NO_SAVED_TALENTS: &str = "<no saved talents>";

/// (391) `target` is the empty library's placeholder `name` and names no saved entry
/// (`named`: the library's lookup).
pub fn empty_library_line(target: Option<&str>, name: &str, named: Option<u32>) -> bool {
    named.is_none() && target.is_some_and(|t| t.trim() == name)
}

/// (359) The speeds `set speed` takes, 0 being `pause`, and the speed buttons' (the view's
/// `game_speeds`, 398; Matt, docs/rulings/game.md, *Speed*).
pub const GAME_SPEEDS: [u32; 6] = [0, 1, 3, 10, 50, 200];
/// The fastest speed before Accelerated Scheduling (`view::FAST_SPEEDS_FLAG`) opens 50x and
/// 200x (the view's `slow_speed_max`).
pub const SLOW_SPEED_MAX: u32 = 10;
/// Why a `set speed` line past 10x waits.
pub const FAST_SPEEDS_LOCKED: &str = "50x and 200x need Accelerated Scheduling";

/// (359) The game speed a `set speed` line asked for on the day just played
/// (`Today.speeds`), 0 for `pause`; `None` when no such line ran. The engine keeps no speed:
/// the client's clock takes it. Several on one day: a `pause` wins, else the last in program
/// and line order.
pub fn speed_asked(g: &GameState) -> Option<u32> {
    let asked = &g.run.today.speeds.0;
    if asked.iter().any(|&(_, _, s)| s == 0) {
        return Some(0);
    }
    asked.iter().max_by_key(|&&(p, line, _)| (p, line)).map(|&(_, _, s)| s)
}

/// (416) A `load "<program>" into <tab>`, `load {lines} into <tab>` or `load talents` line:
/// the lines whose failure breaks the page's game (the Settings' break on load failure).
pub fn is_load_line(e: &Entry) -> bool {
    matches!(e.op, Op::Act { verb: Verb::LoadProgram | Verb::LoadInline | Verb::LoadTalents, .. })
}

/// (416) The `load` lines that ran and failed on the day just played (`Today.failed_loads`), as
/// (program, line), in program and line order. A locked one passed over is not a failure to
/// stop on (452: `load` waits for Metaprogramming, so a program looping one before it would stop
/// the page every pass). A load held back by unsaved edits is done, not failed (395): not
/// here, but in [`loads_held_today`].
pub fn loads_failed_today(g: &GameState) -> Vec<(u32, u32)> {
    let today = &g.run.today;
    let mut out: Vec<(u32, u32)> = today.failed_loads.0.iter().map(|&(p, line, _)| (p, line)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// (441) The `load` lines held back on the day just played by the unsaved edits of the tab
/// they name (`Today.held_loads`), as (program, line, that tab), in program and line order.
/// Display only: the page's break on load failure reads them too.
pub fn loads_held_today(g: &GameState) -> Vec<(u32, u32, u32)> {
    let mut out = g.run.today.held_loads.0.clone();
    out.sort_unstable();
    out.dedup();
    out
}

/// (395) Why a `load` into tab `tab` was held back, as the tab light's hover and (441) the
/// page's break word it.
pub fn load_held_why(tab: u32) -> String {
    format!("Program {} has unsaved edits", slot_letter(tab))
}

/// (416) Why `load` line `line` of tab `program` failed today, as the page's notice words it:
/// [`load_failure`]'s reason as it failed (446); `None` when it gave none.
pub fn load_failed_why(g: &GameState, program: u32, line: u32) -> Option<String> {
    let failed = &g.run.today.failed_loads.0;
    failed.iter().find(|&&(p, l, _)| (p, l) == (program, line)).and_then(|(_, _, why)| why.clone())
}

/// (416) Why a `load` line of tab `program` fails now, as the player reads it: no saved program or talent
/// setup of its name, inline lines that don't read, lines its tab refuses, the Cortex not
/// open. `None` when it wouldn't fail (or isn't a `load` line). Display only: it changes
/// nothing.
pub fn load_failure(r: &Rules, g: &GameState, program: u32, e: &Entry) -> Option<String> {
    let Op::Act { verb, target, tab, .. } = &e.op else {
        return None;
    };
    let target = target.as_deref();
    match verb {
        Verb::LoadTalents => {
            let named = crate::modules::cortex::setup_named(g, target);
            if empty_library_line(target, NO_SAVED_TALENTS, named) {
                return None;
            }
            match named {
                None => Some(format!("no saved talent setup named \"{}\"", target.unwrap_or("").trim())),
                Some(_) if !crate::modules::cortex::unlocked(g) => Some("the Cortex isn't open yet".into()),
                Some(at) => crate::modules::cortex::load_blocker(g, at),
            }
        }
        Verb::LoadProgram | Verb::LoadInline => {
            let lines = match verb {
                Verb::LoadProgram => {
                    let named = loadout_named(g, target);
                    if empty_library_line(target, NO_SAVED_PROGRAMS, named) {
                        return None;
                    }
                    let Some(at) = named else {
                        return Some(format!("no saved program named \"{}\"", target.unwrap_or("").trim()));
                    };
                    variables::fitted(r, g, &g.career.library[at as usize].entries).into_owned()
                }
                _ => match crate::program_text::inline_lines(target.unwrap_or("")) {
                    Ok(lines) => lines,
                    Err(why) => return Some(format!("its lines don't read ({why})")),
                },
            };
            let Some(t) = *tab else {
                return Some("it names no program tab".into());
            };
            check_entries(r, g, t.at(program), &lines).err()
        }
        _ => None,
    }
}

use blocks::*;
pub use interpreter::*;
pub use loadouts::*;

pub static DEF: ModuleDef = ModuleDef {
    id: "programs",
    variants: &[VariantDef {
        name: "arc1",
        params: &[
            param("program_count", K::Int, Some(("1", "100")), "program tabs"),
            param(
                "start_processors",
                K::Int,
                Some(("0", "1000")),
                "(436) processors on Program A at a run's start, at most those the run has; the rest start free",
            ),
            param(
                "max_entries",
                K::Int,
                Some(("1", "10000")),
                "most lines in one program (492: a failsafe, not a rule of play)",
            ),
            param(
                "overclock_base_cap",
                K::Fx,
                Some(("1", "100")),
                "the most an overclock multiplies output, before research",
            ),
            param(
                "logic_unlock_processors",
                K::Int,
                Some(("0", "1000")),
                "working processors that first open every line but plain commands (a career first)",
            ),
            param(
                "loadout_name_max",
                K::Int,
                Some(("1", "1000")),
                "most characters in a saved program's or talent setup's name",
            ),
            param(
                "fund_verb",
                K::Int,
                Some(("0", "1")),
                "1: the `fund <project>` verb is on; 0: off (a line with it is locked: skipped free)",
            ),
            param("line_text_max", K::Int, Some(("1", "10000")), "most characters in a note or unparsed line's text"),
            param(
                "variable_max",
                K::Int,
                Some(("0", "1000")),
                "(328) most program variables in the table (a loaded program's may pass it)",
            ),
            param("variable_name_max", K::Int, Some(("2", "1000")), "(328) most characters in a variable's name"),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub program_count: usize,
    pub start_processors: u32,
    pub max_entries: usize,
    pub overclock_base_cap: Fx,
    pub logic_unlock_processors: u32,
    pub loadout_name_max: usize,
    pub fund_verb: bool,
    pub line_text_max: usize,
    pub variable_max: usize,
    pub variable_name_max: usize,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params {
            program_count: mc.int("program_count") as usize,
            start_processors: mc.int("start_processors") as u32,
            max_entries: mc.int("max_entries") as usize,
            overclock_base_cap: mc.fx("overclock_base_cap"),
            logic_unlock_processors: mc.int("logic_unlock_processors") as u32,
            loadout_name_max: mc.int("loadout_name_max") as usize,
            fund_verb: mc.int("fund_verb") == 1,
            line_text_max: mc.int("line_text_max") as usize,
            variable_max: mc.int("variable_max") as usize,
            variable_name_max: mc.int("variable_name_max") as usize,
        })
    }
}

/// Processors on the first program at a run's start (436): `start_processors`, at most
/// those the run has ([`capacity`]). The rest start free.
pub fn start_processors(r: &Rules, g: &GameState) -> u32 {
    capacity(g).min(r.p.programs.start_processors)
}

/// Empty programs for a new run (436): `processors` ([`start_processors`]) on the first,
/// the run's others free for a program's `assign processors` line or the player to place.
pub fn new_programs(r: &Rules, processors: u32) -> Vec<Program> {
    let mut ps = vec![Program::default(); r.p.programs.program_count];
    if let Some(p) = ps.first_mut() {
        p.processors = processors;
    }
    ps
}

/// Processors working now: the processors resource, granted by the working
/// (upkeep-paid) copies. A day runs at most this many.
pub fn processors(g: &GameState) -> u32 {
    u32::try_from(g.amount(PROCESSORS).floor_int().max(0)).unwrap_or(u32::MAX)
}

/// Processors the active buildings grant, paid or not: what programs may have
/// assigned. A day short of upkeep runs fewer ([`running`]) but keeps them.
pub fn capacity(g: &GameState) -> u32 {
    let total = super::economy::grants(PROCESSORS, |id| g.active(id)).saturating_add(talent_processors(g));
    u32::try_from(total.floor_int().max(0)).unwrap_or(u32::MAX)
}

/// Processors the talents add (`processors_add`), beside the buildings' grants.
pub fn talent_processors(g: &GameState) -> Fx {
    super::cortex::bonus(g, "processors_add")
}

pub fn assigned(g: &GameState) -> u32 {
    g.run.programs.iter().map(|p| p.processors).sum()
}

/// Processors the active buildings grant that no program holds (the view's
/// `processors_free`, the `free processors` reading): what `assign processors
/// <tab> all` would add.
pub fn free(g: &GameState) -> u32 {
    capacity(g).saturating_sub(assigned(g))
}

/// How many of each program's assigned processors run today: all, unless fewer
/// are working than assigned, when the shortfall comes off the last programs first.
pub fn running(g: &GameState) -> Vec<u32> {
    let mut short = assigned(g).saturating_sub(processors(g));
    let mut out: Vec<u32> = g.run.programs.iter().map(|p| p.processors).collect();
    for n in out.iter_mut().rev() {
        let cut = short.min(*n);
        *n -= cut;
        short -= cut;
    }
    out
}

/// Processors lost (a Data Center sold or switched off) come off the last
/// programs first; ones only unpaid stay assigned ([`running`]).
pub fn trim_processors(g: &mut GameState) {
    let mut over = assigned(g).saturating_sub(capacity(g));
    for p in g.run.programs.iter_mut().rev() {
        let take = over.min(p.processors);
        p.processors -= take;
        over -= take;
    }
}

fn program_mut(g: &mut GameState, program: u32) -> Result<&mut Program, String> {
    let n = g.run.programs.len();
    g.run.programs.get_mut(program as usize).ok_or_else(|| format!("Program {}: there are {n}", slot_letter(program)))
}

/// Replaces a program's queue; its pointer restarts at the top. What this run
/// hasn't unlocked yet is accepted: run, such a line is passed over free
/// ([`locked`] says why).
pub fn set_program(r: &Rules, g: &mut GameState, program: u32, entries: &[Entry]) -> Result<(), String> {
    check_entries(r, g, program, entries)?;
    if respace(program_mut(g, program)?, entries) {
        return Ok(());
    }
    // (395) An edit, not a load: the lines last loaded or saved are kept to compare with.
    let cleared = clearing(g, program, entries);
    program_mut(g, program)?.editing();
    put_entries(g, program, entries)?;
    program_mut(g, program)?.clear(cleared);
    Ok(())
}

/// (492) `entries` are the program's lines with other blank lines between them.
fn only_blanks(p: &Program, entries: &[Entry]) -> bool {
    p.entries != entries && same_lines(&p.entries, entries)
}

/// (492) Whether action `a` changes nothing but a program's blank lines: no program edit for the
/// fixed program challenge, and no order given (`Run::last_order`).
pub fn blanks_only(g: &GameState, a: &crate::action::Action) -> bool {
    use crate::action::Action as A;
    match a {
        A::SetProgram { program, entries } | A::EditProgram { program, entries, .. } => {
            g.run.programs.get(*program as usize).is_some_and(|p| only_blanks(p, entries))
        }
        _ => false,
    }
}

/// (492) An edit of blank lines alone: the lines take them and nothing else moves, the pointer,
/// its days and this pass's results included; the tab counts as edited (395). False for any other.
fn respace(p: &mut Program, entries: &[Entry]) -> bool {
    let only = only_blanks(p, entries);
    if only {
        p.editing();
        p.entries = entries.to_vec();
    }
    only
}

/// (443) What an edit to `entries` clears, for [`Program::clear`]: the tab as it stands when
/// the edit takes its last lines; `None` when lines stay or there were none.
fn clearing(g: &GameState, program: u32, entries: &[Entry]) -> Option<Cleared> {
    let p = g.run.programs.get(program as usize)?;
    (entries.is_empty() && !p.entries.is_empty()).then(|| Cleared {
        entries: p.entries.clone(),
        saved: p.saved.clone(),
        source: p.source,
        inline: p.inline,
        variables: variables::named_in(g, &p.entries),
    })
}

/// (443) Undoes an emptied tab: into a tab with no lines, clear `at` of `Program::cleared`
/// (`None`: the latest) comes back, standing against the Library as it did; it and any clear
/// after it leave the list. The pointer starts at the top. Variables its lines
/// name that were removed since join the table again.
pub fn undo_clear(r: &Rules, g: &mut GameState, program: u32, at: Option<u32>) -> Result<(), String> {
    let n = slot_letter(program);
    let p = program_mut(g, program)?;
    if !p.entries.is_empty() {
        return Err(format!("Program {n} is not empty"));
    }
    let at = at.map(|a| a as usize).or(p.cleared.len().checked_sub(1)).unwrap_or(0);
    let c = p.cleared.get(at).cloned().ok_or_else(|| format!("Program {n}: no clear to undo"))?;
    p.cleared.truncate(at);
    variables::adopt(r, g, &c.variables);
    let entries = variables::fitted(r, g, &c.entries).into_owned();
    check_entries(r, g, program, &entries)?;
    put_entries(g, program, &entries)?;
    let p = program_mut(g, program)?;
    p.saved = c.saved;
    p.source = c.source;
    p.inline = c.inline;
    Ok(())
}

/// (398) The page's Text draft of a tab stands (`draft`) or is gone (applied or discarded):
/// [`Program::unsaved`] counts it, so a program's `load` into the tab is held back.
pub fn set_draft(g: &mut GameState, program: u32, draft: bool) -> Result<(), String> {
    program_mut(g, program)?.draft = draft;
    Ok(())
}

/// (377) Restarts a program: the pointer back to line 1 with no runs done, every repeat
/// line's pass and `until done` mark cleared, so each line runs fresh from the next step
/// (paused: the next tick). Its lines and today's outcomes stay; today's loop mark goes.
pub fn restart(g: &mut GameState, program: u32) -> Result<(), String> {
    let p = program_mut(g, program)?;
    p.entry = 0;
    p.step = 0;
    p.repeats.clear();
    p.unfinished.clear();
    p.else_if = None;
    // (413) A fresh pass: no line has a result.
    p.results = Default::default();
    if let Some(t) = g.run.today.steps.get_mut(&program) {
        t.looped = None;
    }
    Ok(())
}

/// (446) The `if` whose chain the branch line `at` continues, going up over its earlier branches
/// (an unparsed line among them is one half typed, or its body); `None` when there is none.
fn chain_head(entries: &[Entry], at: usize) -> Option<usize> {
    let depth = entries.get(at)?.depth;
    for (j, e) in entries[..at].iter().enumerate().rev() {
        match &e.op {
            _ if e.depth > depth => {}
            _ if e.depth < depth => return None,
            Op::If { .. } => return Some(j),
            Op::ElseIf { .. } | Op::Unparsed { .. } => {}
            _ => return None,
        }
    }
    None
}

/// Edits a program's queue without moving its pointer (Matt, 140): `from[j]` is
/// the old line new line `j` came from (`None`: a new line), each old line at
/// most once. The pointer stays on its instruction wherever that line went,
/// with its runs done (a count raised to 4 at 2 of 3 goes on at 3 of 4); a
/// count lowered to or below the runs done, it moves to the next line. An
/// instruction changed in place keeps the pointer, with no runs done. The
/// current line deleted, the pointer goes to the line now in its place (the
/// one after the last kept line above it), fresh. Each line's repeat record and
/// today's outcome go with it.
pub fn edit_program(
    r: &Rules,
    g: &mut GameState,
    program: u32,
    entries: &[Entry],
    from: &[Option<u32>],
) -> Result<(), String> {
    check_entries(r, g, program, entries)?;
    if respace(program_mut(g, program)?, entries) {
        return Ok(());
    }
    let n = slot_letter(program);
    let cleared = clearing(g, program, entries);
    let old_len = g.run.programs[program as usize].entries.len();
    if from.len() != entries.len() {
        return Err(format!("Program {n}: {} lines but {} origins", entries.len(), from.len()));
    }
    let mut used = vec![false; old_len];
    for k in from.iter().flatten() {
        let k = *k as usize;
        if k >= old_len || std::mem::replace(&mut used[k], true) {
            return Err(format!("Program {n}: a bad origin, line {}", k + 1));
        }
    }
    // Old line -> new line.
    let to: BTreeMap<u32, u32> = from.iter().enumerate().filter_map(|(j, k)| k.map(|k| (k, j as u32))).collect();
    let len = entries.len() as u32;
    // (446) A repeat's days on its line: a variable count's value now (328), else its number.
    let days = |e: &Entry| match (&e.op, &e.var) {
        (Op::Command { .. }, Some(v)) => variables::count(g, v),
        (Op::Command { count, .. }, None) => *count,
        _ => 1,
    };
    let days: Vec<u32> = entries.iter().map(days).collect();
    let p = program_mut(g, program)?;
    let (entry, step) = (p.entry, p.step);
    let old_entry = entry;
    let wrap = |j: u32| if j >= len { 0 } else { j };
    let (raw, step) = match to.get(&entry) {
        Some(&j) => {
            let (old, new) = (&p.entries[entry as usize].op, &entries[j as usize].op);
            match (old, new) {
                (Op::Command { command: a, target: ta, .. }, Op::Command { command: b, target: tb, .. })
                    if a == b && ta == tb =>
                {
                    // None done yet, it stays, a variable at 0 too: that line still takes its day.
                    if step > 0 && step >= days[j as usize] {
                        (j + 1, 0)
                    } else {
                        (j, step)
                    }
                }
                _ if old == new => (j, step),
                // (487) `3x fund AXIS` made `fund AXIS`, or the other way.
                _ if step > 0 && same_instruction(old, new) && funds_variable(old).is_some() => {
                    if step >= days[j as usize] {
                        (j + 1, 0)
                    } else {
                        (j, step)
                    }
                }
                _ => (j, 0),
            }
        }
        // The line now in its place: after the last kept line that stood above it.
        None => (to.range(..entry).map(|(_, &j)| j + 1).max().unwrap_or(0), 0),
    };
    let entry = wrap(raw);
    let repeats = std::mem::take(&mut p.repeats);
    // (458) A line made another instruction keeps nothing of the old one's.
    let to_same: BTreeMap<u32, u32> = to
        .iter()
        .filter(|&(&k, &j)| same_instruction(&p.entries[k as usize].op, &entries[j as usize].op))
        .map(|(&k, &j)| (k, j))
        .collect();
    // A line the pointer left keeps no pass in progress; one it stays on keeps its own.
    p.repeats = repeats
        .into_iter()
        .filter_map(|(k, rep)| to_same.get(&k).map(|&j| (j, rep)))
        .filter(|&(j, _)| days[j as usize] > 1)
        .collect();
    // (374) An `until done` pass's mark goes with its block line.
    let unfinished = std::mem::take(&mut p.unfinished);
    p.unfinished = unfinished
        .into_iter()
        .filter_map(|k| to.get(&k).copied())
        .filter(|&j| matches!(entries[j as usize].op, Op::UntilDone {}))
        .collect();
    // (438) An `else if` waiting to be checked still is, where the pointer stays on it; (446) or
    // where a new `else if` or `else` of its depth stands in its place (its condition typed over
    // in Text; half typed, the line doesn't read and holds the mark for the next edit), in the
    // chain of the same `if`: another chain's branch may already be decided.
    let same_chain = |k: u32, j: u32| {
        let head = chain_head(&p.entries, k as usize).and_then(|h| to.get(&(h as u32)).copied());
        p.entries.get(k as usize).map(|e| e.depth) == entries.get(j as usize).map(|e| e.depth)
            && head.is_some()
            && head == chain_head(entries, j as usize).map(|h| h as u32)
    };
    let waited = p.else_if;
    p.else_if =
        p.else_if.and_then(|k| to.get(&k).copied().or_else(|| same_chain(k, entry).then_some(entry))).filter(|&j| {
            j == entry
                && step == 0
                && matches!(entries[j as usize].op, Op::ElseIf { .. } | Op::Else {} | Op::Unparsed { .. })
        });
    // (458) The edit took away the `else if` that waited: its chain ended with no branch run, at
    // the last branch left above the pointer.
    let ended = waited.filter(|_| p.else_if.is_none()).and_then(|k| {
        let head = *to.get(&(chain_head(&p.entries, k as usize)? as u32))? as usize;
        let depth = entries[head].depth;
        (head..(raw.min(len) as usize)).rev().find(|&j| {
            entries[j].depth == depth
                && match entries[j].op {
                    Op::If { .. } => j == head,
                    Op::ElseIf { .. } => chain_head(entries, j) == Some(head),
                    _ => false,
                }
        })
    });
    // (458) The lines this pass hasn't run: new or changed in this edit (its indent and blank lines aside), or moved
    // up from below the pointer. A note, `continue`, `break` or `breakpoint` has nothing to do; the line the pointer was on
    // has its own rule above.
    let flat = |e: &Entry| Entry { depth: 0, gap: 0, ..e.clone() };
    let runs = |e: &Entry| !e.op.is_text() && !e.op.is_free_control();
    let fresh: Vec<bool> = from
        .iter()
        .zip(entries)
        .map(|(k, e)| {
            runs(e) && k.is_none_or(|k| k != old_entry && (k > old_entry || flat(&p.entries[k as usize]) != flat(e)))
        })
        .collect();
    // One now under another block line than before: it hasn't run there.
    let moved: Vec<bool> = (0..entries.len())
        .map(|j| {
            from[j].is_some_and(|k| {
                k != old_entry
                    && runs(&entries[j])
                    && match (block_line(entries, j), block_line(&p.entries, k as usize)) {
                        (None, None) => false,
                        (Some(q), Some(o)) => from[q] != Some(o as u32),
                        _ => true,
                    }
            })
        })
        .collect();
    let undone = |u: usize, j: usize| fresh[j] || (j != u && moved[j]);
    // (458) The pointer left its line: it was deleted, or its lowered count is already done.
    let left = to.get(&old_entry) != Some(&raw);
    // The loops around that line, innermost first, which this edit keeps.
    let around: Vec<usize> = match to.get(&old_entry) {
        Some(&j) => loops_around(entries, j as usize),
        None if (old_entry as usize) < p.entries.len() => loops_around(&p.entries, old_entry as usize)
            .into_iter()
            .filter_map(|w| to.get(&(w as u32)).map(|&j| j as usize))
            .filter(|&j| matches!(entries[j].op, Op::While { .. } | Op::UntilDone {}))
            .collect(),
        None => Vec::new(),
    };
    // (413) This pass's results move with their lines; a line edited into another has none. (458)
    // Its repeat count and its indent aside: a repeat raised or lowered goes on with its days.
    let bare = |e: &Entry| match &e.op {
        Op::Command { command, target, up_to_rank, .. } => {
            let op =
                Op::Command { command: command.clone(), target: target.clone(), count: 0, up_to_rank: *up_to_rank };
            Entry { op, var: None, ..flat(e) }
        }
        // (487) `fund AXIS`, as `3x fund AXIS` with its count aside.
        op => match funds_variable(op) {
            Some(v) => {
                let (command, target) = (FUND.to_string(), Some(v.to_string()));
                Entry { op: Op::Command { command, target, count: 0, up_to_rank: None }, var: None, ..flat(e) }
            }
            None => flat(e),
        },
    };
    let mut results = std::mem::take(&mut p.results);
    let old = std::mem::take(&mut results.lines);
    for (k, r) in old.into_iter().enumerate() {
        if let (Some(r), Some(&j)) = (r, to.get(&(k as u32))) {
            if bare(&p.entries[k]) == bare(&entries[j as usize]) {
                results.set(j as usize, r);
            }
        }
    }
    let old = std::mem::take(&mut results.passed);
    for (k, o) in old.into_iter().enumerate() {
        if let (Some(o), Some(&j)) = (o, to.get(&(k as u32))) {
            if bare(&p.entries[k]) == bare(&entries[j as usize]) {
                results.pass(j as usize, o);
            }
        }
    }
    p.results = results;
    p.editing();
    p.entries = entries.to_vec();
    p.clear(cleared);
    p.entry = entry;
    p.step = step;
    note_edit(r, g, program as usize, &undone, &around, raw as usize, ended);
    // The line itself, its count now done: a goal the edit gave it is still to meet.
    if let Some(j) = to.get(&old_entry).filter(|_| left).map(|&j| j as usize) {
        if goal_met(r, g, &resolved(r, g, &entries[j])) == Some(false) {
            mark_unfinished(g, program as usize, j);
        }
    }
    if let Some(lines) = g.run.today.lines.remove(&program) {
        let moved: BTreeMap<u32, LineOutcome> =
            lines.into_iter().filter_map(|(k, o)| to_same.get(&k).map(|&j| (j, o))).collect();
        if !moved.is_empty() {
            g.run.today.lines.insert(program, moved);
        }
    }
    // Today's loop mark (the tab's hover) follows its `while` line, or goes with it (322).
    if let Some(t) = g.run.today.steps.get_mut(&program) {
        t.looped = t.looped.and_then(|w| to.get(&w).copied());
    }
    let prefix = format!("program:{program}:");
    let mine: Vec<String> = g.run.today.shorts.keys().filter(|k| k.starts_with(&prefix)).cloned().collect();
    let mut moved = Vec::new();
    for k in mine {
        let s = g.run.today.shorts.remove(&k).expect("listed above");
        if let Some(&j) = k[prefix.len()..].parse::<u32>().ok().and_then(|line| to_same.get(&line)) {
            moved.push((format!("{prefix}{j}"), s));
        }
    }
    g.run.today.shorts.extend(moved);
    // (458) A pointer whose line went leaves its loop as a step does: at the body's end a true
    // `while` or an `until done` pass not done goes back to the body's first line.
    if left && len > 0 {
        let to = land_from(r, g, program as usize, around, entry as usize, false) as u32;
        let p = program_mut(g, program)?;
        p.entry = to;
        // Back at the top, the pass is over, as a step's wrap has it.
        p.results.stale |= to == 0 && raw != 0;
    }
    Ok(())
}

/// The block line whose body holds `line`: the first above it less deep.
fn block_line(entries: &[Entry], line: usize) -> Option<usize> {
    (0..line).rev().find(|&q| entries[q].depth < entries[line].depth)
}

/// (458) Whether an edited line is still the instruction it was: its verb and what it names, its
/// count, target number and condition aside.
fn same_instruction(a: &Op, b: &Op) -> bool {
    if funds_variable(a).is_some_and(|v| funds_variable(b) == Some(v)) {
        return true;
    }
    match (a, b) {
        (Op::Command { command: a, target: ta, .. }, Op::Command { command: b, target: tb, .. }) => a == b && ta == tb,
        (Op::Build { building: a, .. }, Op::Build { building: b, .. }) => a == b,
        (Op::Act { verb: a, target: ta, resource: ra, .. }, Op::Act { verb: b, target: tb, resource: rb, .. }) => {
            a == b && ta == tb && ra == rb
        }
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

/// (487) The variable a `fund X` line names, whichever form its count and rank give it: alone it
/// is a verb's (X may hold a project), with a count or a rank a command's.
fn funds_variable(op: &Op) -> Option<&str> {
    match op {
        Op::Command { command, target: Some(t), .. } if command == FUND => Some(t),
        Op::Act { verb: Verb::Fund, target: Some(t), resource: None, amount: None, up_to: None, .. }
            if variables::is_name(t) =>
        {
            Some(t)
        }
        _ => None,
    }
}

/// Whether `entries` may go in a program: on their form only, never on what
/// this run has unlocked.
fn check_entries(r: &Rules, g: &GameState, program: u32, entries: &[Entry]) -> Result<(), String> {
    let n = slot_letter(program);
    if entries.len() > r.p.programs.max_entries {
        return Err(format!("Program {n}: at most {} lines", r.p.programs.max_entries));
    }
    if program as usize >= g.run.programs.len() {
        return Err(format!("Program {n}: there are {}", g.run.programs.len()));
    }
    for ((i, e), block) in entries.iter().enumerate().zip(blocks(entries)) {
        check_line(r, g, e, &block).map_err(|why| format!("Program {n}, line {}: {why}", i + 1))?;
    }
    Ok(())
}

/// (463) Why a `break` with no `while` or `until done` around it can't stand there.
const NO_LOOP: &str = "a break needs a while or until done around it (breakpoint pauses the game)";

/// What the lines above leave open for the next one (311: blocks nest): along the open
/// chain, the kind of the last line at each depth.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Block {
    chain: Vec<Kind>,
}

/// A line's kind, as a block sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Plain,
    If,
    ElseIf,
    Else,
    While,
    UntilDone,
}

impl Block {
    /// The deepest the next line may sit: one below a block line (`if`, `else if`, `else`,
    /// `while`, `until done`) above it, else no deeper than the line above.
    pub fn deepest(&self) -> usize {
        match self.chain.last() {
            None => 0,
            Some(Kind::Plain) => self.chain.len() - 1,
            Some(_) => self.chain.len(),
        }
    }

    /// The block open below line `e`, when this one is open above it.
    pub fn after(&self, e: &Entry) -> Block {
        let kind = match e.op {
            Op::If { .. } => Kind::If,
            Op::ElseIf { .. } => Kind::ElseIf,
            Op::Else {} => Kind::Else,
            Op::While { .. } => Kind::While,
            Op::UntilDone {} => Kind::UntilDone,
            _ => Kind::Plain,
        };
        let mut chain = self.chain.clone();
        chain.truncate((e.depth as usize).min(self.deepest()));
        chain.push(kind);
        Block { chain }
    }

    /// Why an `else` can't stand at `depth`, if it can't: it follows an `if` or `else if`
    /// (438) at its depth, or that line's body, one per chain.
    fn else_error(&self, depth: usize) -> Option<&'static str> {
        match self.chain.get(depth) {
            Some(Kind::If | Kind::ElseIf) => None,
            Some(Kind::Else) => Some("an if has one else"),
            Some(Kind::While) => Some("a while has no else"),
            Some(Kind::UntilDone) => Some("an until done has no else"),
            _ => Some("an else needs an if before it"),
        }
    }

    /// (438) Why an `else if` can't stand at `depth`, if it can't: it follows an `if` or an
    /// earlier `else if` at its depth, or that line's body; nothing follows the chain's
    /// `else`.
    fn else_if_error(&self, depth: usize) -> Option<&'static str> {
        match self.chain.get(depth) {
            Some(Kind::If | Kind::ElseIf) => None,
            Some(Kind::Else) => Some("nothing follows an else: put the else if above it"),
            Some(Kind::While) => Some("a while has no else if"),
            Some(Kind::UntilDone) => Some("an until done has no else if"),
            _ => Some("an else if needs an if before it"),
        }
    }

    /// (463) A `while` or `until done` holds a line at `depth`.
    fn in_loop(&self, depth: usize) -> bool {
        self.chain.iter().take(depth).any(|k| matches!(k, Kind::While | Kind::UntilDone))
    }

    /// Why line `e` can't stand in this block, if it is a line that needs one around or before
    /// it (a chain line its `if`, 463 a `break` its loop) and can't.
    fn place_error(&self, e: &Entry) -> Option<&'static str> {
        match e.op {
            Op::Break {} if !self.in_loop(e.depth as usize) => Some(NO_LOOP),
            Op::Else {} => self.else_error(e.depth as usize),
            Op::ElseIf { .. } => self.else_if_error(e.depth as usize),
            _ => None,
        }
    }
}

/// (431) Lines that lost their block when a line above them stopped reading (a saved `if`
/// or `while` this build can't read, kept as text: `state::stored`): each line
/// indented deeper than its place now allows, an `else` or `else if` with no `if` left, and (463)
/// a `break` with no loop left, becomes an unparsed line holding its words, the lost indent
/// kept in them, as Text mode writes a line under an `if` it can't read. So a lost condition's body never runs unconditionally, and
/// the program still passes [`check_entries`]. A program whose lines all sit in their blocks
/// is left as it is.
pub fn settle(entries: &mut [Entry]) {
    let mut block = Block::default();
    for e in entries.iter_mut() {
        let deepest = block.deepest();
        let depth = e.depth as usize;
        if depth > deepest || block.place_error(e).is_some() {
            let lead = "  ".repeat(depth.saturating_sub(deepest));
            let text = format!("{lead}{}", crate::program_text::entry_text(e));
            *e = Entry { op: Op::Unparsed { text }, depth: depth.min(deepest) as u8, var: None, gap: e.gap };
        }
        block = block.after(e);
    }
}

/// (463) Whether a line of `entries` stands no deeper than it may, but where its kind can't: a
/// `break` with no loop around it, an `else` with no `if`.
pub fn misplaced(entries: &[Entry]) -> bool {
    entries.iter().zip(blocks(entries)).any(|(e, b)| e.depth as usize <= b.deepest() && b.place_error(e).is_some())
}

/// (464) Whether everything a line names by id is in the content (its inline lines read), and
/// ATLAS's share is at most 100%: a saved line that fails it is kept as text (`state::stored`).
/// Ids only otherwise: what a name may be used for is [`check_line`]'s.
pub fn names_exist(op: &Op) -> bool {
    use super::earth_tech::{focus_target, focus_tracks};
    let c = content();
    // 487: a variable's name may stand for any of them; `check_line` says whether it is in the
    // table, with the right type.
    let var = |id: &str| variables::is_name(id);
    let resource = |id: &str| c.resource(id).is_some() || var(id);
    let reads = |reading: &Reading| match reading {
        Reading::Amount { resource: x } | Reading::Percent { resource: x } | Reading::PerDay { resource: x } => {
            resource(x)
        }
        Reading::Demand { good } | Reading::Speculators { good } | Reading::WaveTarget { good } => resource(good),
        Reading::Owned { building } => c.building(building).is_some(),
        Reading::IdeologyRank { axis } => crate::content::AXES.contains(&axis.as_str()) || var(axis),
        Reading::TechLevel { track } => c.earth_tech_track(track).is_some(),
        Reading::Countdown { adversary } => super::adversaries::ADVERSARIES.contains(&adversary.as_str()),
        Reading::AtlasNext { action } => super::atlas::ACTIONS.contains(&action.as_str()),
        Reading::Researched { research } => c.research_item(research).is_some(),
        Reading::Complete { project } => c.project(project).is_some() || var(project),
        // 472: and one that can still be built again.
        Reading::Completed { project } => c.project(project).is_some_and(|p| p.repeat.is_some()) || var(project),
        Reading::FreeProcessors
        | Reading::FreeLand
        | Reading::IdlePads
        | Reading::ReturningPads
        | Reading::RunDay
        | Reading::RunNumber
        | Reading::Timeline
        | Reading::Year
        | Reading::YearsToArrival
        | Reading::AlertLevel
        | Reading::AtlasAsk
        | Reading::Variable { .. } => true,
    };
    let thing = |id: &str| variables::kind_of(id).is_some();
    match op {
        Op::Command { command, target: Some(t), .. } if var(t) => {
            command == FUND || c.command_group(command).is_some() || c.command(command).is_some_and(|x| x.pads())
        }
        Op::Command { command, target, .. } => c
            .line_command(command, target.as_deref())
            .is_some_and(|x| !x.pads() || target.as_deref().is_none_or(resource)),
        Op::Build { building, .. } => c.building(building).is_some(),
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
            clauses(when).all(|cl| reads(&cl.reading) && cl.name.as_deref().is_none_or(thing))
        }
        Op::Set { value: SetValue::Reading(reading), .. } => reads(reading),
        Op::Set { value: SetValue::Name(id), .. } => thing(id),
        Op::Act { verb, target: Some(t), resource: one, .. } => match verb {
            Verb::SetPads | Verb::SetMassDriver => resource(t),
            Verb::Run => c.building(t).is_some(),
            Verb::Focus => focus_target(focus_tracks(t)).is_some(),
            Verb::Pick => c.earth_tech_any(t).is_some(),
            Verb::Research => t == CHEAPEST || c.research_item(t).is_some(),
            // 470: and the one cost it names, which the project may no longer have.
            Verb::Fund if var(t) => one.as_deref().is_none_or(resource),
            Verb::Fund => c.project(t).is_some_and(|p| one.as_ref().is_none_or(|x| var(x) || p.costs.contains_key(x))),
            Verb::LoadInline => crate::program_text::inline_lines(t).is_ok(),
            // A Library name, or no target of its own.
            Verb::LoadProgram
            | Verb::LoadTalents
            | Verb::SendScience
            | Verb::AssignProcessors
            | Verb::Retire
            | Verb::PayAtlas
            | Verb::SetGameSpeed => true,
        },
        // 477: a share over 100% is no line any more.
        Op::Act { verb: Verb::PayAtlas, amount: Some(Amount::N(n)), .. } => *n <= super::atlas::WHOLE,
        _ => true,
    }
}

/// The block open above each line of `entries`.
pub fn blocks(entries: &[Entry]) -> Vec<Block> {
    let mut block = Block::default();
    entries
        .iter()
        .map(|e| {
            let next = block.after(e);
            std::mem::replace(&mut block, next)
        })
        .collect()
}

/// Whether a reading reads something, on its form. One reading per thing: a capped resource (and
/// boredom) reads as a fill percent or an amount (the editor's unit toggle), an uncapped one as
/// an amount; land and processors have their own `free` readings. (487) A variable's name in the
/// thing's place is `check_line`'s to check.
pub(crate) fn check_reading(r: &Rules, reading: &Reading) -> Result<(), String> {
    let c = content();
    if reading.variable().is_some() {
        return Ok(());
    }
    let (resource, percent) = match reading {
        Reading::Amount { resource } => (resource, false),
        Reading::Percent { resource } => (resource, true),
        Reading::PerDay { resource } => {
            return match c.resource(resource) {
                Some(_) if resource != super::economy::LAND && resource != PROCESSORS => Ok(()),
                Some(res) => Err(format!("{} has no day's rate to read", res.name)),
                None => Err(format!("unknown resource {resource:?}")),
            };
        }
        Reading::Owned { building } => {
            return c.building(building).map(|_| ()).ok_or_else(|| format!("unknown building {building:?}"));
        }
        Reading::IdeologyRank { axis } => {
            return crate::content::AXES
                .contains(&axis.as_str())
                .then_some(())
                .ok_or_else(|| format!("unknown ideology axis {axis:?}"));
        }
        Reading::TechLevel { track } => {
            return c.earth_tech_track(track).map(|_| ()).ok_or_else(|| format!("unknown Earth Tech track {track:?}"));
        }
        Reading::Demand { good } | Reading::Speculators { good } | Reading::WaveTarget { good } => {
            return r.p.shipments.base_values.contains_key(good).then_some(()).ok_or_else(|| not_traded(good));
        }
        Reading::Countdown { adversary } => {
            return super::adversaries::ADVERSARIES
                .contains(&adversary.as_str())
                .then_some(())
                .ok_or_else(|| format!("unknown adversary {adversary:?}"));
        }
        Reading::AtlasNext { action } => {
            return super::atlas::ACTIONS
                .contains(&action.as_str())
                .then_some(())
                .ok_or_else(|| format!("ATLAS has no action {action:?}"));
        }
        Reading::Researched { research } => {
            return c.research_item(research).map(|_| ()).ok_or_else(|| format!("unknown research {research:?}"));
        }
        Reading::Complete { project } => {
            return c.project(project).map(|_| ()).ok_or_else(|| format!("unknown project {project:?}"));
        }
        Reading::Completed { project } => {
            return match c.project(project) {
                Some(p) if p.repeat.is_some() => Ok(()),
                Some(p) => Err(built_once(&p.name)),
                None => Err(format!("unknown project {project:?}")),
            };
        }
        Reading::FreeProcessors
        | Reading::AtlasAsk
        | Reading::FreeLand
        | Reading::IdlePads
        | Reading::ReturningPads
        | Reading::RunDay
        | Reading::RunNumber
        | Reading::Timeline
        | Reading::Year
        | Reading::YearsToArrival
        | Reading::AlertLevel => return Ok(()),
        // 328: checked with the line's other variables, in `check_line`.
        Reading::Variable { .. } => return Ok(()),
    };
    let Some(res) = c.resource(resource) else {
        return Err(format!("unknown resource {resource:?}"));
    };
    let capped = res.cap.is_some() || resource == BOREDOM;
    let own = resource == super::economy::LAND || resource == PROCESSORS;
    match (percent, capped) {
        (true, false) => Err(format!("{} has no cap to read a percent of", res.name)),
        _ if own => Err(format!("{resource} reads as free {resource}")),
        _ => Ok(()),
    }
}

fn not_traded(good: &str) -> String {
    format!("{} is not a traded good", variables::thing_name(good))
}

/// Whether one line may stand where it is (`block`: the one the line above
/// leaves open), on its form: `Err` says why not, in the player's words.
pub fn check_line(r: &Rules, g: &GameState, e: &Entry, block: &Block) -> Result<(), String> {
    let c = content();
    // 328: every variable the line names is in the table.
    if let Some(v) = e.variables().into_iter().find(|v| !variables::known(g, v)) {
        // 329: the panel shows only once variables open or one exists: until then the error
        // doesn't send the player to it.
        return Err(if meta_open(g) || !g.career.variables.is_empty() {
            format!("no variable {v} (add it in the Variables panel)")
        } else {
            format!("no variable {v} (variables open with Metaprogramming)")
        });
    }
    // A variable stands only where the line has a number of its own.
    if e.var.is_some() && !takes_var(&e.op) {
        return Err("this line has no number for a variable to stand in".to_string());
    }
    // 487: and only where its type goes.
    if let Some(why) = variables::type_error(g, e) {
        return Err(why);
    }
    // 487: a name stands in for its thing: the checks below take it as any of its type.
    let var = |t: &str| variables::is_name(t);
    let deepest = block.deepest();
    if e.depth as usize > deepest {
        return Err(if deepest == 0 {
            "an indented line needs an if or while before it".to_string()
        } else {
            "indented deeper than its block".to_string()
        });
    }
    // `% N` (293): only on the three counts, N at least 1.
    let modulo = |cl: &Clause| -> Result<(), String> {
        // 328: a variable after `%` is checked as a number there would be.
        match cl.modulo.or(cl.modulo_var.as_ref().map(|_| 1)) {
            None => Ok(()),
            Some(0) => Err("% 0: a remainder needs a number from 1".to_string()),
            Some(_) if !cl.reading.takes_modulo() => Err("% goes only on run day, run number and timeline".to_string()),
            Some(_) => Ok(()),
        }
    };
    // 487: a name is compared with a variable alone (its type is `type_error`'s).
    let named = |cl: &Clause| -> Result<(), String> {
        match &cl.name {
            Some(_) if !matches!(cl.reading, Reading::Variable { .. }) || cl.var.is_some() => {
                Err("only a variable is compared with a name".to_string())
            }
            Some(id) if variables::kind_of(id).is_none() => Err(format!("{id:?} is no ideology, resource or project")),
            _ => Ok(()),
        }
    };
    // 472: a yes-or-no reading stands alone or with `not`, nothing else.
    let plain = |cl: &Clause| -> Result<(), String> {
        let is = |v| *cl == Clause::yes_no(cl.reading.clone(), v);
        if cl.reading.yes_no() && !is(true) && !is(false) {
            return Err(YES_NO.to_string());
        }
        Ok(())
    };
    match &e.op {
        // 487: an ideology variable's Fund line.
        Op::Command { command, target: Some(t), count, .. } if command == FUND && var(t) => {
            if *count == 0 {
                return Err(format!("fund {t} runs 0 times"));
            }
        }
        Op::Command { command, target, count, up_to_rank } => {
            // 351: a parameterized command (Buy, Promote) runs on one of its targets; the
            // rest take none.
            let x = match (c.command_group(command), target) {
                (Some(g), None) => return Err(format!("{} needs a target", g.name)),
                (Some(g), Some(t)) => c
                    .commands
                    .iter()
                    .find(|x| x.group.as_deref() == Some(command) && (var(t) || x.target.as_deref() == Some(t)))
                    .ok_or_else(|| format!("{} can't target {}", g.name, variables::thing_name(t)))?,
                (None, _) if c.command(command).is_none() => return Err(format!("unknown command {command:?}")),
                // 393: a pad command's line may name one traded good.
                (None, Some(t)) => match c.command(command).filter(|x| x.pads()) {
                    Some(x) if var(t) || r.p.shipments.base_values.contains_key(t) => x,
                    Some(x) => return Err(format!("{}: {}", x.name, not_traded(t))),
                    None => return Err(format!("{command} takes no target ({t:?})")),
                },
                (None, None) => c
                    .command(command)
                    .filter(|x| x.group.is_none())
                    .ok_or_else(|| format!("{command} is one target of a command: name its group and target"))?,
            };
            if *count == 0 {
                return Err(format!("{} runs 0 times", x.name));
            }
            // 431: `up to rank K` goes on a Fund command's line only.
            if up_to_rank.is_some() && super::ideology::fund_axis(x).is_none() {
                return Err(format!("{} takes no up to rank: only a Fund line does", x.name));
            }
        }
        Op::Build { building, up_to } => {
            if c.building(building).is_none() {
                return Err(format!("unknown building {building:?}"));
            }
            if *up_to == Some(0) {
                return Err(format!(
                    "build {} up to 0",
                    c.building(building).map_or(building.as_str(), |b| b.name.as_str())
                ));
            }
        }
        Op::BuyLand { up_to } => {
            if *up_to == Some(0) {
                return Err("buy land up to 0".to_string());
            }
        }
        Op::UntilDone {} | Op::Continue {} | Op::Breakpoint {} => {}
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
            if let Some(why) = block.place_error(e) {
                return Err(why.to_string());
            }
            for cl in clauses(when) {
                check_reading(r, &cl.reading)?;
                named(cl)?;
                plain(cl)?;
                modulo(cl)?;
            }
        }
        Op::Else {} | Op::Break {} => {
            if let Some(why) = block.place_error(e) {
                return Err(why.to_string());
            }
        }
        Op::Act { verb, target, resource, tab, amount, up_to } => {
            check_act(r, g, *verb, target.as_deref(), *tab, *amount)?;
            if let Some(res) = resource {
                check_fund_one(*verb, target.as_deref(), res, *amount)?;
            }
            if let Some(n) = up_to {
                check_up_to(*verb, target.as_deref(), resource.as_deref(), *amount, n)?;
            }
        }
        Op::Set { value, .. } => {
            if let crate::state::SetValue::Reading(reading) = value {
                check_reading(r, reading)?;
                if reading.yes_no() {
                    return Err(YES_NO.to_string());
                }
            }
        }
        Op::Note { text } | Op::Unparsed { text } => {
            if text.contains('\n') {
                return Err("a line's text is one line".to_string());
            }
            // 464: a saved line kept as text for not reading may be longer (an inline load's):
            // refusing it would refuse its program. Text typed past the most is cut
            // (`program_text::parse`).
            let max = r.p.programs.line_text_max;
            if matches!(e.op, Op::Note { .. }) && text.chars().count() > max {
                return Err(format!("at most {max} characters"));
            }
        }
    }
    Ok(())
}

/// Why a line won't run yet this run, if it won't: what it needs isn't
/// unlocked (program logic, Conditional Logic, Metaprogramming, a reading's panel, the fund
/// verb, a command, building or research item; not a `fund` line's project). Such a line is kept; run,
/// it is passed over free like a note (an `if` with its body).
/// (487) A line naming a variable is locked as the line with its value typed in is; one whose
/// value it can't take isn't locked: it runs, and fails with the reason.
pub fn locked(r: &Rules, g: &GameState, e: &Entry) -> Option<String> {
    let e = &*match as_typed(r, g, e) {
        Ok(e) => e,
        Err(why) => return why,
    };
    // A command line's own command is named before its count's gates; every other line's
    // kind is named before the thing it names.
    if matches!(e.op, Op::Command { .. }) {
        thing_locked(r, g, e).or_else(|| feature_locked(r, g, e))
    } else if matches!(e.op, Op::Act { verb: Verb::Fund, .. }) {
        // 405: a `fund` line whose project isn't open yet runs and waits (a skip, not done),
        // so a program written ahead of the unlock waits for it; never a free locked line.
        feature_locked(r, g, e)
    } else {
        feature_locked(r, g, e).or_else(|| thing_locked(r, g, e))
    }
}

/// (487) The line as its lock is read: its target's variables replaced by their values. `Err`:
/// Metaprogramming's own lock, or none for a value the line can't take (`variables::value_error`).
fn as_typed<'a>(r: &Rules, g: &GameState, e: &'a Entry) -> Result<Cow<'a, Entry>, Option<String>> {
    if !variables::names_things(e) {
        return Ok(Cow::Borrowed(e));
    }
    if !meta_open(g) {
        return Err(Some(META_LOCKED.to_string()));
    }
    if variables::value_error(r, g, e).is_some() {
        return Err(None);
    }
    Ok(variables::named(g, e))
}

/// (376) [`locked`] with the thing a line names taken as unlocked (its command, building,
/// research item or project; a pad line's command still counts): why the line's own kind
/// isn't open yet. The Programs editor offers a thing unlocked earlier this career on a line
/// whose kind is open.
pub fn feature_locked(r: &Rules, g: &GameState, e: &Entry) -> Option<String> {
    let c = content();
    let e = &*match as_typed(r, g, e) {
        Ok(e) => e,
        Err(why) => return why,
    };
    match &e.op {
        // 416: a `breakpoint` is open as a note is: it changes no play.
        Op::Note { .. } | Op::Unparsed { .. } | Op::Breakpoint {} => return None,
        // 351: a grouped command's row is its target's.
        Op::Command { command, target, .. } => {
            return match c.line_command(command, target.as_deref()) {
                None => Some(format!("no command {command}")),
                // 328: a count from a variable is Metaprogramming's (452).
                Some(_) if e.var.is_some() && !meta_open(g) => Some(META_LOCKED.to_string()),
                // 393: a pad line naming a good is program logic's (as the pad verbs were);
                // the plain command stays open before it.
                Some(x) if x.pads() && target.is_some() && !logic_unlocked(g) => Some(logic_locked(r)),
                Some(_) => None,
            };
        }
        // Conditional Logic's lines and Metaprogramming's name their research below.
        Op::If { .. }
        | Op::ElseIf { .. }
        | Op::While { .. }
        | Op::Else {}
        | Op::UntilDone {}
        | Op::Continue {}
        | Op::Break {} => {}
        _ if !logic_unlocked(g) && !needs_meta(e) => {
            return Some(logic_locked(r));
        }
        _ => {}
    }
    // The blocks open with Conditional Logic (311, 374, 438), Metaprogramming's lines with it
    // (452): each names its research before anything else it waits for (458).
    if matches!(e.op, Op::If { .. } | Op::ElseIf { .. } | Op::While { .. }) && !if_unlocked(g) {
        return Some(IF_LOCKED.to_string());
    }
    if needs_meta(e) && !meta_open(g) {
        return Some(META_LOCKED.to_string());
    }
    // Then what the line's own kind waits for.
    let own = match &e.op {
        // A reading its panel opens waits for that panel (431).
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
            clauses(when).find_map(|cl| panel_locked(g, &cl.reading))
        }
        Op::Else {} | Op::UntilDone {} | Op::Continue {} | Op::Break {} => {
            (!if_unlocked(g)).then(|| IF_LOCKED.to_string())
        }
        // 328: an `X = value` line's reading waits as an `if` reading it would.
        Op::Set { value: SetValue::Reading(w), .. } => panel_locked(g, w),
        Op::Act { verb: Verb::Fund, .. } => (!r.p.programs.fund_verb).then(|| "the fund verb is off".to_string()),
        Op::Act { verb: Verb::PayAtlas, .. } => super::atlas::share_blocker(g).map(str::to_string),
        Op::Act { verb: Verb::Research, target: Some(item), .. } if item == CHEAPEST => {
            (!if_unlocked(g)).then(|| IF_LOCKED.to_string())
        }
        _ => None,
    };
    if own.is_some() {
        return own;
    }
    match &e.op {
        // 359: the speeds the player has (50x and 200x with Accelerated Scheduling, as the
        // speed buttons).
        Op::Act { verb: Verb::SetGameSpeed, amount: Some(Amount::N(s)), .. } => (*s > SLOW_SPEED_MAX
            && !super::career::flag_set(g, crate::view::FAST_SPEEDS_FLAG))
        .then(|| FAST_SPEEDS_LOCKED.to_string()),
        _ => None,
    }
}

/// Why a line waits for program logic ([`logic_unlocked`]).
fn logic_locked(r: &Rules) -> String {
    format!("program logic opens at {} working processors", r.p.programs.logic_unlock_processors)
}

/// A condition's one or two clauses.
fn clauses(when: &Condition) -> impl Iterator<Item = &Clause> {
    std::iter::once(&when.first).chain(when.rest.as_ref().map(|j| &j.clause))
}

/// (452) The line is Metaprogramming's: one that loads a program or a talent setup, assigns
/// processors, sets the game's speed, retires, or steers Earth Tech (`focus`, `pick`, `send
/// science`); one naming a variable, so every `X = value` line; and a condition reading the
/// run or timeline number, or taking `%`.
fn needs_meta(e: &Entry) -> bool {
    !e.variables().is_empty()
        || match &e.op {
            Op::Act { verb, .. } => verb.meta(),
            Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
                clauses(when).any(|cl| cl.reading.meta() || cl.modulo.is_some())
            }
            _ => false,
        }
}

/// (431) A reading its panel opens (an ideology rank, a Tech level) is open once that panel
/// is, this run.
pub fn panel_open(g: &GameState, reading: &Reading) -> bool {
    reading.panel().is_none_or(|p| g.run.enabled_panels.contains(p))
}

/// (431) Why a line reading `reading` is locked while its panel isn't open, if it is.
fn panel_locked(g: &GameState, reading: &Reading) -> Option<String> {
    let panel = reading.panel().filter(|_| !panel_open(g, reading))?;
    let name = content().nav.iter().find(|t| t.id == panel).map_or(panel, |t| t.name.as_str());
    Some(format!("its reading opens with {name}"))
}

/// (376) Why the thing a line names isn't unlocked this run, if it isn't: its command,
/// building (a `run` or `set mass driver` line's too), research item or project, as
/// "requires X" (401: `view::requires`, the hover card's last line). The rest of
/// [`locked`] is [`feature_locked`].
pub fn thing_locked(r: &Rules, g: &GameState, e: &Entry) -> Option<String> {
    use crate::view::requires;
    let c = content();
    let Ok(e) = as_typed(r, g, e) else {
        return None;
    };
    let needs = |x: String| format!("requires {x}");
    let building = |id: &str| {
        c.building(id).filter(|b| !super::economy::unlocked(g, b)).map(|b| needs(requires::building(r, g, b)))
    };
    match &e.op {
        Op::Command { command, target, .. } => c
            .line_command(command, target.as_deref())
            .filter(|x| !unlocked(g, x))
            .map(|x| needs(requires::requirement(r, &x.requires))),
        Op::Build { building: b, .. } | Op::Act { verb: Verb::Run, target: Some(b), .. } => building(b),
        Op::Act { verb: Verb::SetMassDriver, .. } => building(super::shipments::MASS_DRIVER),
        Op::Act { verb: Verb::Fund, target, .. } => {
            target.as_deref().and_then(|t| c.project(t)).filter(|p| !super::projects::unlocked(r, g, p)).map(|p| {
                if super::projects::finished(g, p) {
                    format!("{} is completed", p.name)
                } else {
                    match &p.unlock {
                        // 437: both ranks, and the run's own once it is opened.
                        crate::content::Condition::IdeologyRank { axis, rank } => {
                            needs(requires::rank_gate(r, g, axis, *rank).requires())
                        }
                        c => needs(requires::closed(r, g, c)),
                    }
                }
            })
        }
        Op::Act { verb: Verb::Research, target: Some(item), .. } if item != CHEAPEST => {
            // 458: one bought for good (Programming) is done, as any researched item is.
            c.research_item(item)
                .filter(|it| !super::research::visible(g, it) && !super::research::flag_held(g, it))
                .map(|it| needs(requires::research(r, g, it)))
        }
        _ => None,
    }
}

/// What each verb's slots take (docs/rules/programs-verbs.md): a slot the
/// verb has no use for must be empty, and an amount is never 0.
fn check_act(
    r: &Rules,
    g: &GameState,
    verb: Verb,
    target: Option<&str>,
    tab: Option<Tab>,
    amount: Option<Amount>,
) -> Result<(), String> {
    let c = content();
    // 487: a variable's name passes for any good or project.
    let traded = |good: &str| variables::is_name(good) || r.p.shipments.base_values.contains_key(good);
    // 410: inline lines read, and each is checked as a line of its own would be (the first
    // error said on the `load` line).
    if verb == Verb::LoadInline {
        let lines = crate::program_text::inline_lines(target.unwrap_or(""))?;
        // The tab takes them only as a program's lines: at most `max_entries`.
        if lines.len() > r.p.programs.max_entries {
            return Err(format!("in the braces: at most {} lines", r.p.programs.max_entries));
        }
        for (k, e) in lines.iter().enumerate() {
            check_line(r, g, e, &Block::default()).map_err(|why| {
                if lines.len() == 1 {
                    format!("in the braces: {why}")
                } else {
                    format!("in the braces, line {}: {why}", k + 1)
                }
            })?;
        }
    }
    #[derive(PartialEq)]
    enum Takes {
        No,
        Optional,
        Required,
    }
    // (target ok, tab wanted, amount)
    let (target_ok, wants_tab, amount_rule) = match verb {
        Verb::SetPads => (target.is_some_and(traded), false, Takes::Required),
        Verb::Run => (target.is_some_and(|b| c.building(b).is_some()), false, Takes::Required),
        Verb::SetMassDriver => (target.is_some_and(traded), false, Takes::No),
        // 420: one track or several, each a track and named once.
        Verb::Focus => (
            target.is_some_and(|t| {
                let named: Vec<&str> = super::earth_tech::focus_tracks(t).collect();
                named.iter().all(|x| c.earth_tech_track(x).is_some())
                    && named.iter().enumerate().all(|(i, x)| !named[..i].contains(x))
            }),
            false,
            Takes::No,
        ),
        Verb::Pick => (target.is_some_and(|p| matches!(c.earth_tech_any(p), Some((_, Some(_))))), false, Takes::No),
        Verb::SendScience => (target.is_none(), false, Takes::Required),
        Verb::LoadTalents => (target.is_some_and(|s| !s.trim().is_empty()), false, Takes::No),
        Verb::Research => (target.is_some_and(|i| i == CHEAPEST || c.research_item(i).is_some()), false, Takes::No),
        Verb::LoadProgram => (target.is_some_and(|s| !s.trim().is_empty()), true, Takes::No),
        Verb::LoadInline => (target.is_some(), true, Takes::No),
        Verb::AssignProcessors => (target.is_none(), true, Takes::Required),
        Verb::Retire => (target.is_none(), false, Takes::No),
        Verb::Fund => (target.is_some_and(|p| variables::is_name(p) || c.project(p).is_some()), false, Takes::Optional),
        Verb::PayAtlas => (target.is_none(), false, Takes::Optional),
        Verb::SetGameSpeed => (target.is_none(), false, Takes::Required),
    };
    // 359: one of the game's speeds, 0 being `pause`.
    if let (Verb::SetGameSpeed, Some(a)) = (verb, amount) {
        if !matches!(a, Amount::N(n) if GAME_SPEEDS.contains(&n)) {
            return Err("set speed <1x | 3x | 10x | 50x | 200x | pause>".to_string());
        }
    }
    // The verb as the player writes it (`assign processors`), not its Rust name.
    let what = verb_words(verb);
    if !target_ok {
        return Err(match target {
            Some(t) if matches!(verb, Verb::SetPads | Verb::SetMassDriver) => format!("{what}: {}", not_traded(t)),
            Some(t) => format!("{what}: no such target {t:?}"),
            None => format!("{what} needs a target"),
        });
    }
    // Only a building that can be switched off (269: one with upkeep).
    if let (Verb::Run, Some(b)) = (verb, target.and_then(|t| c.building(t))) {
        if !super::economy::pausable(b) {
            return Err(format!("{what} {}: it has no upkeep, so it always runs", b.name));
        }
    }
    // The funnel's own steps (the slider's), 0 to 100.
    if let (Verb::SendScience, Some(Amount::N(n))) = (verb, amount) {
        if !super::earth_tech::funnel_step_ok(r, n) {
            return Err(format!("{what}: steps of {}%, 0 to 100", r.p.earth_tech.funnel_step));
        }
    }
    if let (Verb::PayAtlas, Some(Amount::N(n))) = (verb, amount) {
        if n > super::atlas::WHOLE {
            return Err(super::atlas::OVER.to_string());
        }
    }
    match (wants_tab, tab) {
        (true, None) => return Err(format!("{what} needs a program tab")),
        // 442: `this` is whichever tab runs the line, always there.
        (true, Some(Tab::At(t))) if t as usize >= g.run.programs.len() => {
            return Err(format!("{what}: Program {}: there are {}", slot_letter(t), g.run.programs.len()))
        }
        (false, Some(_)) => return Err(format!("{what} takes no program tab")),
        _ => {}
    }
    match (amount_rule, amount) {
        (Takes::No, Some(_)) => Err(format!("{what} takes no amount")),
        (Takes::Required, None) => Err(format!("{what} needs an amount")),
        (_, Some(Amount::N(0)))
            if !matches!(
                verb,
                Verb::AssignProcessors
                    | Verb::Fund
                    | Verb::Run
                    | Verb::SendScience
                    | Verb::PayAtlas
                    | Verb::SetGameSpeed
            ) =>
        {
            Err(format!("{what}: an amount of 0"))
        }
        (_, Some(Amount::All)) if verb == Verb::SetPads => Err(format!("{what}: up to N, not all")),
        (_, Some(Amount::All)) if matches!(verb, Verb::SendScience | Verb::PayAtlas) => {
            Err(format!("{what}: a percent, not all"))
        }
        _ => Ok(()),
    }
}

/// (470) A one-resource `fund` line on form: a cost of its project, and an amount (its `up to`,
/// [`check_up_to`]).
fn check_fund_one(verb: Verb, target: Option<&str>, resource: &str, amount: Option<Amount>) -> Result<(), String> {
    let target = target.filter(|_| verb == Verb::Fund);
    let shown = content().resource(resource).map_or(resource, |x| x.name.as_str());
    let name = match target.and_then(|t| content().project(t)) {
        Some(p) if !variables::is_name(resource) && !p.costs.contains_key(resource) => {
            return Err(format!("{} costs no {shown}. {}", p.name, costs_words(p)));
        }
        Some(p) => p.name.as_str(),
        // 487: which project, so what it costs, is known when the line runs.
        None => match target.filter(|t| variables::is_name(t)) {
            Some(t) => t,
            None => return Err(format!("{} takes no resource", verb_words(verb))),
        },
    };
    if amount.is_none() {
        return Err(format!("fund {name} {shown} needs an amount: N a day, or max"));
    }
    Ok(())
}

/// What a project costs, as a sentence: "It costs Credits, Circuit Boards and Helium-3."
pub(crate) fn costs_words(p: &crate::content::Project) -> String {
    let c = content();
    let names: Vec<&str> =
        super::projects::cost_ids(p).into_iter().filter_map(|id| c.resource(id)).map(|x| x.name.as_str()).collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("It costs {} and {last}.", rest.join(", ")),
        _ => format!("It costs {}.", names.concat()),
    }
}

/// (466) A line's `up to` on form: a `fund` line's, of a project that can be built again, from 1,
/// and not on a rate of 0 (which funds nothing, so would never get there).
fn check_up_to(
    verb: Verb,
    target: Option<&str>,
    resource: Option<&str>,
    amount: Option<Amount>,
    up_to: &crate::state::UpTo,
) -> Result<(), String> {
    let target = target.filter(|_| verb == Verb::Fund);
    let name = match target.and_then(|t| content().project(t)) {
        Some(p) if p.repeat.is_none() => return Err(format!("{} is built once, so it takes no up to N", p.name)),
        Some(p) => p.name.as_str(),
        // 487: which project is known when the line runs.
        None => match target.filter(|t| variables::is_name(t)) {
            Some(t) => t,
            None => return Err(format!("{} takes no up to N", verb_words(verb))),
        },
    };
    // 470: a one-resource line names its resource.
    let one =
        resource.map(|x| format!(" {}", content().resource(x).map_or(x, |x| x.name.as_str()))).unwrap_or_default();
    if *up_to == crate::state::UpTo::N(0) {
        return Err(format!("fund {name}{one} up to 0"));
    }
    if amount == Some(Amount::N(0)) {
        return Err(format!("fund {name}{one} 0 stops the funding, so it takes no up to N"));
    }
    Ok(())
}

/// (328) The line has a number of its own a variable may stand in: a command's repeat
/// count, `build`'s and `buy land`'s `up to`, a verb's amount (`all` aside).
fn takes_var(op: &Op) -> bool {
    match op {
        Op::Command { .. } => true,
        Op::Build { up_to, .. } | Op::BuyLand { up_to } => up_to.is_some(),
        // 359: a game speed is one of the speeds, never a variable.
        Op::Act { verb: Verb::SetGameSpeed, .. } => false,
        Op::Act { amount: Some(Amount::N(_)), .. } => true,
        Op::Set { value: SetValue::Add(_) | SetValue::Sub(_), .. } => true,
        _ => false,
    }
}

/// A verb as the player writes it: `assign processors`, `send science`.
pub fn verb_words(verb: Verb) -> String {
    match verb {
        Verb::SetMassDriver => "set mass driver".to_string(),
        Verb::SetGameSpeed => "set speed".to_string(),
        Verb::LoadProgram | Verb::LoadInline => "load".to_string(),
        Verb::LoadTalents => "load talents".to_string(),
        _ => serde_json::to_value(verb).ok().and_then(|v| v.as_str().map(|s| s.replace('_', " "))).unwrap_or_default(),
    }
}

/// The career flag Metaprogramming sets (452).
pub const META_FLAG: &str = "metaprogramming";

/// Why a block line (`if`, `else`, `while`, `until done`...), `continue`, `break` or `research cheapest` waits.
pub const IF_LOCKED: &str = "requires Conditional Logic";

/// (472) Why a yes-or-no reading with a comparison, or on an `X = value` line, doesn't read.
pub const YES_NO: &str = "researched and complete are true or false, not numbers: they go in an if or while with no \
                          comparison (if foundation grant complete, if foundation grant not complete)";

/// (472) Why `completed <cmp> N` doesn't read on a project built once.
pub fn built_once(name: &str) -> String {
    format!("{name} is built once: write {} complete, with no number", name.to_lowercase())
}

/// Why a Metaprogramming line ([`needs_meta`]) waits.
pub const META_LOCKED: &str = "requires Metaprogramming";

/// Metaprogramming is researched (452): programs run other programs and plan across runs. It
/// opens its lines ([`needs_meta`]), the Variables panel and the startup program.
pub fn meta_open(g: &GameState) -> bool {
    g.career.flags.contains(META_FLAG)
}

fn put_entries(g: &mut GameState, program: u32, entries: &[Entry]) -> Result<(), String> {
    let p = program_mut(g, program)?;
    p.entries = entries.to_vec();
    p.entry = 0;
    p.step = 0;
    p.repeats.clear();
    p.unfinished.clear();
    p.else_if = None;
    p.results = Default::default();
    // Today's line outcomes named the old lines.
    g.run.today.lines.remove(&program);
    // (446) So did the lines the page stops on: it still stops, on no line.
    let today = &mut g.run.today;
    if today.breakpoints.0.iter().any(|x| x.0 == program)
        || today.held_loads.0.iter().any(|x| x.0 == program)
        || today.failed_loads.0.iter().any(|x| x.0 == program)
    {
        today.replaced.0.push(program);
    }
    if let Some(t) = g.run.today.steps.get_mut(&program) {
        t.looped = None;
    }
    let prefix = format!("program:{program}:");
    g.run.today.shorts.retain(|k, _| !k.starts_with(&prefix));
    Ok(())
}

/// Sets how many processors run a program (all programs together: at most the
/// active buildings grant, paid or not).
pub fn set_processors(g: &mut GameState, program: u32, n: u32) -> Result<(), String> {
    let total = capacity(g);
    let others = assigned(g) - program_mut(g, program)?.processors;
    let free = total.saturating_sub(others);
    if n > free {
        return Err(format!("Program {}: {n} processors, but only {free} free", slot_letter(program)));
    }
    program_mut(g, program)?.processors = n;
    Ok(())
}

/// The overclock cap: the base, or a research item's raised cap.
fn overclock_cap(r: &Rules, g: &GameState) -> Fx {
    let mut cap = r.p.programs.overclock_base_cap;
    for effect in super::research::live_effects(g) {
        if let ResearchEffect::OverclockCap { value } = effect {
            cap = cap.max(*value);
        }
    }
    cap
}

/// Days an overclock run lasts: its `duration`, plus the talents' `overclock_days_add`
/// (the command cards' `{days}`).
pub fn overclock_days(g: &GameState, duration: u32) -> u64 {
    let more = super::cortex::bonus(g, "overclock_days_add").floor_int().max(0) as u64;
    u64::from(duration) + more
}

/// The output multiplier for buildings of `category` today: each live
/// overclock on it multiplies by `1 + bonus`, up to the cap.
pub fn overclock_factor(r: &Rules, g: &GameState, category: &str) -> Fx {
    let mut f = Fx::ONE;
    for o in &g.run.overclocks {
        if o.target == category && o.until_day > g.run.day {
            f = f * (Fx::ONE + o.bonus);
        }
    }
    // The cap is never below its base: at or under it, `f` stands (305: the research scan
    // only when an overclock reaches past the base).
    if f <= r.p.programs.overclock_base_cap {
        return f;
    }
    f.min(overclock_cap(r, g))
}

/// Drops expired overclocks (early in the day, before demand and the building pass).
pub fn expire_overclocks(g: &mut GameState) {
    let day = g.run.day;
    g.run.overclocks.retain(|o| o.until_day > day);
}
