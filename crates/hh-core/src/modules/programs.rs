//! **programs**: program tabs, processors and overclocks (docs/rules/programs.md); a program's
//! edits in `programs/edit.rs`; what a line may say and what is locked in `programs/checks.rs`; the
//! loadout library in `programs/loadouts.rs`; program variables in `programs/variables.rs`, a
//! program's lists in `programs/lists.rs`; which commands are open, what one costs and its
//! execution (output-cap skips, full cost or nothing) in `programs/commands.rs`; the
//! interpreter (readings and conditions, `if`/`else`,
//! the `act`, `build` and `buy land` instructions) in `programs/interpreter.rs`, where its blocks send
//! the pointer in `programs/blocks.rs`.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Command, CommandEffect, ProjectReward, ResearchEffect};
use crate::fx::Fx;
use crate::modifiers::modifier;
use crate::rules::Rules;
use crate::said::{refused, resource, say, text, whole, within, Fill, Said};
use crate::state::{
    same_lines, slot_letter, Amount, Clause, Cleared, Condition, Entry, GameState, Join, Joined, LineOutcome, ListKey,
    Op, Overclock, Program, Reading, Repeat, Reserve, Saved, SetValue, Share, ShareAmount, Tab, Verb, FUND,
};

use super::economy::{BOREDOM, PROCESSORS};

mod blocks;
mod checks;
mod commands;
mod edit;
mod interpreter;
pub mod lists;
mod loadouts;
mod retry;
pub mod variables;
/// The research verb's target that buys the cheapest research on sale (290, `research
/// cheapest`; opened by Conditional Logic). (523) With an amount N, `research cheapest below N`: only
/// one that costs less.
pub const CHEAPEST: &str = "cheapest";
/// (391) The name dropdowns' one entry while the program library is empty: a `load` line
/// left on it does nothing and is done.
pub const NO_SAVED_PROGRAMS: &str = "<no saved programs>";
/// (391) The same for `load talents` while the Talents library is empty.
pub const NO_SAVED_TALENTS: &str = "<no saved talents>";
/// (513) `set mass driver`'s target that stops it. With a space, so it is never a variable's name.
pub const NO_CARGO: &str = "no cargo";

/// (391) `target` is the empty library's placeholder `name` and names no saved entry
/// (`named`: the library's lookup).
pub fn empty_library_line(target: Option<&str>, name: &str, named: Option<u32>) -> bool {
    named.is_none() && target.is_some_and(|t| t.trim() == name)
}

/// (359) The speeds `set speed` takes, 0 being `pause`, and the speed buttons' (the view's
/// `game_speeds`, 398; Matt, docs/rulings/game.md, *Speed*).
pub const GAME_SPEEDS: [u32; 6] = [0, 1, 3, 10, 50, 200];
/// (563) The speeds a research opens, slowest first, each with the career flag its item sets
/// (`content/research.json`); every other speed is open from the start.
pub const SPEED_FLAGS: &[(u32, &str)] = &[(50, "fast_speeds"), (200, "fastest_speed")];

/// (563) The fastest speed open now (the view's `speed_max`): the buttons, the keys and `set speed`
/// go no faster. Of play, only a `set speed` line's lock reads it ([`speed_locked`]).
pub fn speed_max(g: &GameState) -> u32 {
    let closed = SPEED_FLAGS.iter().find(|(_, flag)| !g.career.flags.contains(*flag)).map(|(speed, _)| *speed);
    GAME_SPEEDS.into_iter().filter(|s| closed.is_none_or(|c| *s < c)).max().unwrap_or(0)
}

/// (563) Why a `set speed` line to `speed` waits: "requires " and the research that opens it.
pub fn speed_locked(g: &GameState, speed: u32) -> Option<String> {
    let (_, flag) = SPEED_FLAGS.iter().find(|(s, _)| *s == speed).filter(|_| speed > speed_max(g))?;
    let opens = |x: &&crate::content::Research| matches!(&x.effect, Some(crate::content::ResearchEffect::CareerFlag { flag: f, .. }) if f == flag);
    let item = crate::content::content().research.iter().find(opens);
    Some(format!("requires {}", item.map_or(*flag, |x| x.name.as_str())))
}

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

/// Tab `tab` as a line's reason names it ("Program B").
fn program_name(tab: u32) -> Fill {
    text(format!("Program {}", slot_letter(tab)))
}

/// (395) Why a `load` into tab `tab` was held back, as the tab light's hover and (441) the
/// page's break word it.
pub fn load_held_why(tab: u32) -> Said {
    say("line.load_held", [("program", program_name(tab))])
}

/// (416) Why `load` line `line` of tab `program` failed today, as the page's notice words it:
/// [`load_failure`]'s reason as it failed (446), or that it couldn't run when it gave none.
pub fn load_failed_why(g: &GameState, program: u32, line: u32) -> Said {
    let failed = &g.run.today.failed_loads.0;
    let why = failed.iter().find(|&&(p, l, _)| (p, l) == (program, line)).and_then(|(_, _, why)| why.clone());
    why.unwrap_or_else(|| say("line.failed", []))
}

/// (616) A `load` line's name where nothing is saved under it, and what it names: a saved program or
/// a talent setup. `None` for the empty library's placeholder, which loads nothing and is done (391), and for
/// any other line. `op` has its variable's text in it ([`variables::named`]).
pub(crate) fn nothing_saved<'a>(g: &GameState, op: &'a Op) -> Option<(&'static str, &'a str)> {
    let Op::Act { verb, target, .. } = op else {
        return None;
    };
    let target = target.as_deref();
    let (what, placeholder, at) = match verb {
        Verb::LoadProgram => ("saved program", NO_SAVED_PROGRAMS, loadout_named(g, target)),
        Verb::LoadTalents => ("saved talent setup", NO_SAVED_TALENTS, crate::modules::cortex::setup_named(g, target)),
        _ => return None,
    };
    (at.is_none() && !empty_library_line(target, placeholder, at)).then(|| (what, target.unwrap_or("").trim()))
}

/// (416) Why a `load` line of tab `program` fails now, as the player reads it: no saved program or talent
/// setup of its name (616: or of the text its variable holds), inline lines that don't read, lines its tab refuses. `None` when it wouldn't
/// fail (or isn't a `load` line); a locked one never runs (532: `load talents` before the
/// Cortex opens). Display only: it changes nothing.
pub fn load_failure(r: &Rules, g: &GameState, program: u32, e: &Entry) -> Option<Said> {
    let e = &*variables::named(g, e);
    let Op::Act { verb, target, tab, .. } = &e.op else {
        return None;
    };
    if let Some((_, name)) = nothing_saved(g, &e.op) {
        let row = if *verb == Verb::LoadTalents { "line.load_no_talents" } else { "line.load_no_program" };
        return Some(say(row, [("name", text(name))]));
    }
    let target = target.as_deref();
    match verb {
        Verb::LoadTalents => {
            let at = crate::modules::cortex::setup_named(g, target)?;
            crate::modules::cortex::load_blocker(g, at).map(|why| refused(&why))
        }
        Verb::LoadProgram | Verb::LoadInline => {
            let lines = match verb {
                Verb::LoadProgram => {
                    let at = loadout_named(g, target)?;
                    g.career.library[at as usize].entries.clone()
                }
                _ => match crate::program_text::inline_lines(target.unwrap_or("")) {
                    Ok(lines) => lines,
                    Err(why) => return Some(say("line.load_unread", [("why", text(why))])),
                },
            };
            let Some(t) = *tab else {
                return Some(say("line.load_no_tab", []));
            };
            // On a copy: the variables are read with the lines in their tab.
            placed(r, &mut g.clone(), t.at(program), &lines, None).err().map(|why| refused(&why))
        }
        _ => None,
    }
}

use blocks::*;
pub use checks::*;
pub use commands::*;
pub use edit::*;
pub use interpreter::*;
pub use loadouts::*;
pub use retry::{broken_line, retry_line};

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
                "the most an overclock multiplies output and materials used, before research",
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
            param("variable_name_max", K::Int, Some(("2", "1000")), "(328) most characters in a variable's name"),
        ],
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

            variable_name_max: mc.int("variable_name_max") as usize,
        })
    }
}

/// Processors on the first program at a run's start (436): `start_processors`, at most
/// those the run has ([`capacity`]). The rest start free.
pub fn start_processors(r: &Rules, g: &GameState) -> u32 {
    capacity(g).min(r.p.programs.start_processors)
}

/// A new run's programs: the last run's tabs `ps` as they are (549; a new game has none, so empty
/// ones), each from its top ([`Program::rewind`]), `processors` ([`start_processors`]) on the first
/// (436), the run's others free for a program's `assign processors` line or the player to place.
pub fn new_programs(r: &Rules, mut ps: Vec<Program>, processors: u32) -> Vec<Program> {
    ps.resize(r.p.programs.program_count, Program::default());
    for (i, p) in ps.iter_mut().enumerate() {
        p.rewind();
        p.startup_held = false;
        p.processors = if i == 0 { processors } else { 0 };
    }
    ps
}

/// Processors working now: the processors resource, granted by the working
/// (upkeep-paid) copies, less those CIPHER holds (666). A day runs at most this many.
pub fn processors(g: &GameState) -> u32 {
    let working = u32::try_from(g.amount(PROCESSORS).floor_int().max(0)).unwrap_or(u32::MAX);
    super::cipher::usable(g, working)
}

/// Processors the player can put on programs: those the active buildings grant, paid or not
/// ([`owned_processors`]), less those CIPHER holds (666). A day short of upkeep runs fewer
/// ([`running`]) but keeps them.
pub fn capacity(g: &GameState) -> u32 {
    owned_processors(g).saturating_sub(super::cipher::hacked(g))
}

/// Processors the active buildings grant, paid or not, those CIPHER holds too.
pub fn owned_processors(g: &GameState) -> u32 {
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

/// Processors of [`capacity`] that no program holds (the view's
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

fn put_entries(g: &mut GameState, program: u32, entries: &[Entry]) -> Result<(), String> {
    let p = program_mut(g, program)?;
    p.entries = entries.to_vec();
    p.rewind();
    // Today's line outcomes named the old lines.
    g.run.today.lines.remove(&program);
    retry::forget_broken(g, program);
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

/// (509) What a several-tab `assign processors` line running in tab `running` gives each tab it
/// names, in its order, and whether that is less than its numbers ask for. The pool is the free
/// processors and those the named tabs hold: the numbers come out of it in order, then `all` takes
/// the rest. `Err`: the line names one tab twice, once as `this`.
pub fn shared_out(g: &GameState, shares: &[Share], running: u32) -> Result<(Vec<(u32, u32)>, bool), String> {
    let mut out: Vec<(u32, u32)> = Vec::with_capacity(shares.len());
    let mut pool = free(g);
    for s in shares {
        let t = s.tab.at(running);
        if out.iter().any(|&(x, _)| x == t) {
            return Err(format!("this is Program {0} here, so the line names Program {0} twice", slot_letter(t)));
        }
        let p = g.run.programs.get(t as usize).ok_or_else(|| format!("no Program {}", slot_letter(t)))?;
        pool += p.processors;
        out.push((t, 0));
    }
    let mut short = false;
    for (s, given) in shares.iter().zip(&mut out) {
        let want = match &s.amount {
            ShareAmount::N(n) => *n,
            ShareAmount::Var(v) => variables::count(g, v),
            ShareAmount::All => continue,
        };
        given.1 = want.min(pool);
        pool -= given.1;
        short |= given.1 < want;
    }
    if let Some(k) = shares.iter().position(|s| s.amount == ShareAmount::All) {
        out[k].1 = pool;
    }
    Ok((out, short))
}

/// (509) Runs such a line in tab `running`: done when each named tab already holds its share.
fn share_processors(g: &mut GameState, shares: &[Share], running: u32, why: &mut Option<Said>) -> LineOutcome {
    let (out, short) = match shared_out(g, shares, running) {
        Ok(x) => x,
        Err(e) => return interpreter::failed(why, refused(&e)),
    };
    if short {
        *why = Some(say("line.processors_shared", []));
    }
    let mut moved = false;
    for (t, n) in out {
        let p = &mut g.run.programs[t as usize].processors;
        moved |= *p != n;
        *p = n;
    }
    if moved {
        LineOutcome::Ran
    } else {
        LineOutcome::Done
    }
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

/// What an overclock run made now is worth: its row's `bonus`, plus the talents'
/// `overclock_bonus_add` (577; the command cards' `{bonus}`). The run keeps it until it ends.
pub fn overclock_bonus(g: &GameState, bonus: Fx) -> Fx {
    bonus + super::cortex::bonus(g, "overclock_bonus_add")
}

/// The multiplier on what buildings of `category` make and on the materials they use
/// (`economy::upkeep_overclock`) today: each live overclock on it multiplies by `1 + bonus`,
/// up to the cap.
pub fn overclock_factor(r: &Rules, g: &GameState, category: &str) -> Fx {
    overclocked(r, g, category, g.run.day)
}

/// Notes today's [`overclock_factor`] of each overclocked category, as the building pass is about to
/// use it, for [`overclock_factor_played`].
pub fn note_overclocks(r: &Rules, g: &mut GameState) {
    let targets: BTreeSet<&str> = g.run.overclocks.iter().map(|o| o.target.as_str()).collect();
    let noted = targets.into_iter().map(|t| (t.to_string(), overclock_factor(r, g, t))).collect();
    g.run.today.overclocked.0 = noted;
}

/// [`overclock_factor`] as the last played day had it, for a view of that day's flows, whatever
/// was bought since. In a game just loaded, which holds no note, read from the runs: those
/// that ended with the day are still held ([`expire_overclocks`] drops them as the next day starts).
pub fn overclock_factor_played(r: &Rules, g: &GameState, category: &str) -> Fx {
    let noted = g.run.today.overclocked.0.iter().find(|(t, _)| t == category);
    noted.map_or_else(|| overclocked(r, g, category, 0), |(_, f)| *f)
}

/// The overclocks on `category` that last past `day`, multiplied together, up to the cap.
fn overclocked(r: &Rules, g: &GameState, category: &str, day: u64) -> Fx {
    let mut f = Fx::ONE;
    for o in &g.run.overclocks {
        if o.target == category && o.until_day > day {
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
