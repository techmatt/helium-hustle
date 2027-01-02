//! What a line may say and where it may stand ([`check_line`], [`Block`]), and what this run
//! still locks ([`locked`]): docs/rules/programs.md, programs-locked.md.

use super::*;
use crate::modules::reserves;
use crate::state::{repeated_name, target_names, VarValue};

/// (524) Why a `var` line below another instruction can't stand there.
const VAR_TOP: &str = "var lines go at the top of a program, above every other instruction: move it up";

/// (463) Why a `break` with no `while` or `until done` around it can't stand there.
const NO_LOOP: &str = "a break needs a while or until done around it (breakpoint pauses the game)";

/// What the lines above leave open for the next one (311: blocks nest): along the open
/// chain, the kind of the last line at each depth; and (524) whether a `var` line may still follow.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Block {
    chain: Vec<Kind>,
    /// (524) A line other than a note or a `var` line stands above.
    past_top: bool,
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
        // 524: a `var` line that doesn't read is one still being typed: those below it stay good.
        let at_top = match &e.op {
            Op::Note { .. } | Op::Var { .. } => true,
            Op::Unparsed { text } => crate::program_text::var_text(text).is_some(),
            _ => false,
        };
        Block { chain, past_top: self.past_top || !at_top }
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
    /// it (a chain line its `if`, 463 a `break` its loop) or (524) a `var` line, and can't.
    fn place_error(&self, e: &Entry) -> Option<&'static str> {
        match e.op {
            Op::Var { .. } if self.past_top => Some(VAR_TOP),
            Op::Break {} if !self.in_loop(e.depth as usize) => Some(NO_LOOP),
            Op::Else {} => self.else_error(e.depth as usize),
            Op::ElseIf { .. } => self.else_if_error(e.depth as usize),
            _ => None,
        }
    }
}

/// (431) Lines that lost their block when a line above them stopped reading (a saved `if`
/// or `while` this build can't read, kept as text: `state::stored`): each line
/// indented deeper than its place now allows, an `else` or `else if` with no `if` left, (463)
/// a `break` with no loop left, and (524) a `var` line below another instruction, becomes an unparsed
/// line holding its words, the lost indent kept in them, as Text mode writes a line under an `if` it
/// can't read (619: a note stays a note, the indent kept in its text). So a lost condition's body never
/// runs unconditionally, and the program still passes [`check_entries`]. A program whose lines all sit in their blocks
/// is left as it is.
pub fn settle(entries: &mut [Entry]) {
    let mut block = Block::default();
    for e in entries.iter_mut() {
        let deepest = block.deepest();
        let depth = e.depth as usize;
        if depth > deepest || block.place_error(e).is_some() {
            let lead = "  ".repeat(depth.saturating_sub(deepest));
            // 619: a note is still one, the lost indent kept in its text.
            let op = match &e.op {
                Op::Note { text } => Op::Note { text: format!("{lead}{text}") },
                _ => Op::Unparsed { text: format!("{lead}{}", crate::program_text::entry_text(e)) },
            };
            *e = Entry { op, depth: depth.min(deepest) as u8, var: None, gap: e.gap };
        }
        block = block.after(e);
    }
}

/// (463) Whether a line of `entries` stands no deeper than it may, but where its kind can't: a
/// `break` with no loop around it, an `else` with no `if`, (524) a `var` line below another instruction.
pub fn misplaced(entries: &[Entry]) -> bool {
    entries.iter().zip(blocks(entries)).any(|(e, b)| e.depth as usize <= b.deepest() && b.place_error(e).is_some())
}

/// (524) Whether a `var` line of `entries` stands below another instruction.
pub(super) fn var_below(entries: &[Entry]) -> bool {
    entries.iter().zip(blocks(entries)).any(|(e, b)| matches!(e.op, Op::Var { .. }) && b.place_error(e).is_some())
}

/// (464) Whether everything a line names by id is in the content (its inline lines read), and
/// ATLAS's share is at most 100%: a saved line that fails it is kept as text (`state::stored`).
/// Ids only otherwise: what a name may be used for is [`check_line`]'s.
pub fn names_exist(op: &Op) -> bool {
    use crate::modules::earth_tech::focus_target;
    let c = content();
    // 487: a variable's name may stand for any of them; `check_line` says whether a program declares
    // it, with the right type.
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
        Reading::Countdown { adversary } => crate::modules::adversaries::ADVERSARIES.contains(&adversary.as_str()),
        Reading::AtlasNext { action } => crate::modules::atlas::ACTIONS.contains(&action.as_str()),
        Reading::Researched { research } => c.research_item(research).is_some(),
        Reading::Complete { project } => c.project(project).is_some() || var(project),
        // 472: and one that can still be built again.
        Reading::Completed { project } => c.project(project).is_some_and(|p| p.repeat.is_some()) || var(project),
        Reading::FreeProcessors
        | Reading::TotalProcessors
        | Reading::CipherProcessors
        | Reading::CipherAsk
        | Reading::FreeLand
        | Reading::Cores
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
    let held = |v: &VarValue| match v {
        VarValue::Number(_) | VarValue::Text { .. } => true,
        VarValue::Named(n) => thing(n.id()),
    };
    match op {
        Op::Command { command, target: Some(t), .. } if var(t) => {
            command == FUND || c.command_group(command).is_some() || c.command(command).is_some_and(|x| x.pads())
        }
        Op::Command { command, target, .. } => c
            .line_command(command, target.as_deref())
            .is_some_and(|x| !x.pads() || target.as_deref().is_none_or(resource)),
        Op::Build { building, .. } => c.building(building).is_some(),
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
            when.clauses().all(|cl| reads(&cl.reading) && cl.name.as_deref().is_none_or(thing))
        }
        Op::Set { value: SetValue::Reading(reading), .. } => reads(reading),
        Op::Set { value: SetValue::Name(id), .. } => thing(id),
        Op::Lookup { key: ListKey::Reading(reading), .. } => reads(reading),
        Op::List { entries, .. } => entries.iter().all(held),
        Op::Var { value, .. } => held(value),
        Op::Act { verb, target: Some(t), resource: one, .. } => match verb {
            Verb::SetMassDriver if t == NO_CARGO => true,
            Verb::SetPads | Verb::SetMassDriver => resource(t),
            Verb::Reserve => [reserves::ON, reserves::OFF].contains(&t.as_str()) || resource(t),
            Verb::Prioritize => target_names(t).all(resource),
            Verb::Run => c.building(t).is_some(),
            Verb::Focus => focus_target(target_names(t)).is_some(),
            Verb::Pick => c.earth_tech_any(t).is_some() || crate::modules::chorus::of_line(t).is_some(),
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
            | Verb::PayCipher
            | Verb::SetGameSpeed => true,
        },
        // 477: a share over 100% is no line any more.
        Op::Act { verb: Verb::PayAtlas, amount: Some(Amount::N(n)), .. } => *n <= crate::modules::atlas::WHOLE,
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
                Some(_) if resource != crate::modules::economy::LAND && resource != PROCESSORS => Ok(()),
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
            return crate::modules::adversaries::ADVERSARIES
                .contains(&adversary.as_str())
                .then_some(())
                .ok_or_else(|| format!("unknown adversary {adversary:?}"));
        }
        Reading::AtlasNext { action } => {
            return crate::modules::atlas::ACTIONS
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
        | Reading::TotalProcessors
        | Reading::CipherProcessors
        | Reading::CipherAsk
        | Reading::AtlasAsk
        | Reading::FreeLand
        | Reading::Cores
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
    // 615: either could be meant, so both are named.
    if resource == PROCESSORS {
        return Err("write total processors or free processors".to_string());
    }
    let own = resource == crate::modules::economy::LAND;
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
/// leaves open), on its form: `Err` says why not, in the player's words. What its program's lists
/// (496) and (524) other `var` lines say of it is [`lists::Lists::error`]'s.
pub fn check_line(r: &Rules, g: &GameState, e: &Entry, block: &Block) -> Result<(), String> {
    let c = content();
    // 328, 524: a program declares every variable the line names, (527) or did and its value lasts.
    if let Some(v) = e.variables().into_iter().find(|v| !variables::known(g, v)) {
        // 329: before variables open, the error says when they do.
        return Err(if meta_open(g) || !g.run.variables.is_empty() {
            format!("no variable {v}: add var {v} = <value> at the top of this program")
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
            Some(_) if !cl.reading.takes_modulo() => {
                Err("% goes only on run day, run number, and timeline".to_string())
            }
            Some(_) => Ok(()),
        }
    };
    // 487: a name is compared with a variable alone (its type is `type_error`'s).
    let named = |cl: &Clause| -> Result<(), String> {
        let alone = matches!(cl.reading, Reading::Variable { .. }) && cl.var.is_none();
        match (&cl.name, &cl.text) {
            (Some(_), Some(_)) => Err("a variable is compared with a name or a text, not both".to_string()),
            (Some(_), _) if !alone => Err("only a variable is compared with a name".to_string()),
            (_, Some(_)) if !alone => Err(crate::program_text::TEXT_BESIDE.to_string()),
            (Some(id), _) if variables::kind_of(id).is_none() => {
                Err(format!("{id:?} is no ideology, resource, or project"))
            }
            (_, Some(text)) => variables::text_ok(r, text),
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
            if up_to_rank.is_some() && crate::modules::ideology::fund_axis(x).is_none() {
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
            for cl in when.clauses() {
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
            // 616: a `load` line's name is its text or the variable that holds one.
            let target = target.as_ref().or(e.var.as_ref().filter(|_| e.op.loads_name()));
            check_act(r, g, *verb, target.map(String::as_str), *tab, *amount)?;
            if let Some(res) = resource {
                check_fund_one(*verb, target.map(String::as_str), res, *amount)?;
            }
            if let Some(n) = up_to {
                check_up_to(*verb, target.map(String::as_str), resource.as_deref(), *amount, n)?;
            }
        }
        Op::Assign { shares } => check_shares(g, shares)?,
        Op::Set { value: SetValue::Reading(reading), .. } | Op::Lookup { key: ListKey::Reading(reading), .. } => {
            check_reading(r, reading)?;
            if reading.yes_no() {
                return Err(YES_NO.to_string());
            }
        }
        // 607: a typed 0; a variable's value is looked at as the line runs (`variables::zero_divisor`).
        Op::Set { var, value: SetValue::Div(n) } if e.var.is_none() && *n == Fx::ZERO => {
            return Err(format!("{var} / 0: nothing can be divided by 0"));
        }
        Op::Set { value: SetValue::Text(text), .. } => variables::text_ok(r, text)?,
        Op::Set { .. } => {}
        Op::Lookup { key: ListKey::Number(n), .. } => {
            if !n.is_whole() {
                return Err(WHOLE_KEY.to_string());
            }
        }
        Op::List { name, entries } => lists::check_list(r, name, entries)?,
        Op::Var { name, value, .. } => {
            if let Some(why) = block.place_error(e) {
                return Err(why.to_string());
            }
            variables::name_ok(r, name)?;
            variables::value_ok(r, value)?;
        }
        Op::Note { text } | Op::Unparsed { text } => {
            if text.contains('\n') {
                return Err("a line's text is one line".to_string());
            }
            // 464: a saved line kept as text for not reading may be longer (an inline load's):
            // refusing it would refuse its program. Text typed past the most is cut
            // (`program_text::parse`).
            let max = r.p.programs.line_text_max;
            if matches!(e.op, Op::Note { .. }) && crate::program_text::note_parts(text).1.chars().count() > max {
                return Err(format!("at most {max} characters"));
            }
        }
    }
    Ok(())
}

/// Why a line won't run yet this run, if it won't: what it needs isn't
/// unlocked (program logic, Conditional Logic, Metaprogramming, a reading's panel, the fund
/// verb, a command, building, research item or Earth Tech track; not a `fund` line's project). Such a line is kept; run,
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
/// (616) A `load` line's lock is its kind's, whatever its variable holds.
fn as_typed<'a>(r: &Rules, g: &GameState, e: &'a Entry) -> Result<Cow<'a, Entry>, Option<String>> {
    if !variables::names_things(e) {
        return Ok(Cow::Borrowed(e));
    }
    if !meta_open(g) {
        return Err(Some(META_LOCKED.to_string()));
    }
    if e.op.loads_name() {
        return Ok(Cow::Borrowed(e));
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
                Some(_) if needs_meta(e) && !meta_open(g) => Some(META_LOCKED.to_string()),
                // 393: a pad line naming a good is program logic's (as the pad verbs were); the plain
                // command stays open before it.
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
            when.clauses().find_map(|cl| panel_locked(g, &cl.reading))
        }
        Op::Else {} | Op::UntilDone {} | Op::Continue {} | Op::Break {} => {
            (!if_unlocked(g)).then(|| IF_LOCKED.to_string())
        }
        // 328: an `X = value` line's reading waits as an `if` reading it would.
        Op::Set { value: SetValue::Reading(w), .. } | Op::Lookup { key: ListKey::Reading(w), .. } => panel_locked(g, w),
        Op::Act { verb: Verb::PayAtlas, .. } => crate::modules::atlas::share_blocker(g).map(str::to_string),
        Op::Act { verb: Verb::PayCipher, .. } => {
            cipher_locked(g).or_else(|| crate::modules::cipher::away(g).map(str::to_string))
        }
        Op::Act { verb: Verb::Research, target: Some(t), .. } if crate::modules::chorus::unsaid(g, t) => {
            chorus_locked(g)
        }
        // 666: nor what a project not in the game yet is.
        Op::Act { verb: Verb::Fund, target: Some(t), .. }
            if c.project(t).is_some_and(|p| crate::modules::projects::unsaid(g, p)) =>
        {
            Some(NOT_OPEN.to_string())
        }
        Op::Act { verb: Verb::Fund, .. } => (!r.p.programs.fund_verb).then(|| "the fund verb is off".to_string()),
        // 563: Metaprogramming is on sale in Act 1, which has no retirement by choice, no timeline
        // and no Earth Tech.
        Op::Act { verb: Verb::Pick, target: Some(t), .. } if crate::modules::chorus::of_line(t).is_some() => {
            chorus_locked(g)
        }
        Op::Act { verb: Verb::Retire | Verb::Focus | Verb::Pick | Verb::SendScience, .. } => act_2_locked(g),
        // Nor a value that lasts one: locked, as without Metaprogramming, the line still declares its variable.
        Op::Var { life: crate::state::VarLife::Timeline, .. } => act_2_locked(g),
        Op::Act { verb: Verb::Research, target: Some(item), .. } if item == CHEAPEST => {
            (!if_unlocked(g)).then(|| IF_LOCKED.to_string())
        }
        _ => None,
    };
    if own.is_some() {
        return own;
    }
    match &e.op {
        // 359: the speeds the player has, as the speed buttons.
        Op::Act { verb: Verb::SetGameSpeed, amount: Some(Amount::N(s)), .. } => speed_locked(g, *s),
        _ => None,
    }
}

/// Why a line waits for program logic ([`logic_unlocked`]).
fn logic_locked(r: &Rules) -> String {
    format!("program logic opens at {} working processors", r.p.programs.logic_unlock_processors)
}

/// (452) The line is Metaprogramming's: one that loads a program or a talent setup, assigns
/// processors, sets the game's speed, retires, or steers Earth Tech (`focus`, `pick`, `send
/// science`); one naming a variable, so every `X = value` line; (524) a `var` line; (496) a list; and a condition reading the
/// run or timeline number, or taking `%`.
fn needs_meta(e: &Entry) -> bool {
    !e.variables().is_empty()
        || match &e.op {
            Op::Act { verb, .. } => verb.meta(),
            Op::List { .. } | Op::Assign { .. } | Op::Var { .. } => true,
            Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
                when.clauses().any(|cl| cl.reading.meta() || cl.modulo.is_some())
            }
            _ => false,
        }
}

/// (431) A reading its panel opens (an ideology rank, a Tech level) is open once that panel
/// is, this run.
pub fn panel_open(g: &GameState, reading: &Reading) -> bool {
    reading.panel().is_none_or(|p| g.run.enabled_panels.contains(p))
}

/// (563) Why a line waits for Act 2, in Act 1.
fn act_2_locked(g: &GameState) -> Option<String> {
    crate::modules::career::act1(g).then(|| ACT_2_LOCKED.to_string())
}

/// (664) Why a line on Chorus Tech waits before it opens. It names nothing of it: the player may
/// have typed the words, the game has not said them yet.
fn chorus_locked(g: &GameState) -> Option<String> {
    (!crate::modules::chorus::open(g)).then(|| NOT_OPEN.to_string())
}

/// (666) The same for a line about CIPHER, before he is met.
fn cipher_locked(g: &GameState) -> Option<String> {
    (!crate::modules::cipher::met(g)).then(|| NOT_OPEN.to_string())
}

/// (431) Why a line reading `reading` is locked while its panel isn't open, if it is; (563) the
/// timeline's number waits for Act 2, which has the first.
fn panel_locked(g: &GameState, reading: &Reading) -> Option<String> {
    if matches!(reading, Reading::Timeline) {
        return act_2_locked(g);
    }
    if matches!(reading, Reading::Cores) {
        return chorus_locked(g);
    }
    if reading.is_ciphers() {
        return cipher_locked(g);
    }
    let panel = reading.panel().filter(|_| !panel_open(g, reading))?;
    let name = content().nav.iter().find(|t| t.id == panel).map_or(panel, |t| t.name.as_str());
    Some(format!("its reading opens with {name}"))
}

/// (376) Why the thing a line names isn't unlocked this run, if it isn't: its command,
/// building (a `run` or `set mass driver` line's too), research item, project, (495) Earth Tech track or (532) the Cortex, as
/// "requires X" (401: `view::requires`, the hover card's last line). The rest of
/// [`locked`] is [`feature_locked`].
pub fn thing_locked(r: &Rules, g: &GameState, e: &Entry) -> Option<String> {
    use crate::view::requires;
    let c = content();
    let Ok(e) = as_typed(r, g, e) else {
        return None;
    };
    let needs = |x: String| format!("requires {x}");
    // 521: a thing opened by an Earth Tech row of its own name says which is which.
    let needs_of = |own: &str, x: String| needs(requires::apart(own, x));
    let building = |id: &str| {
        c.building(id)
            .filter(|b| !crate::modules::economy::unlocked(g, b))
            .map(|b| needs_of(&b.name, requires::building(r, g, b)))
    };
    match &e.op {
        Op::Command { command, target, .. } => c
            .line_command(command, target.as_deref())
            .filter(|x| !unlocked(g, x))
            .map(|x| needs_of(&x.name, requires::requirement(r, g, &x.requires))),
        Op::Build { building: b, .. } | Op::Act { verb: Verb::Run, target: Some(b), .. } => building(b),
        Op::Act { verb: Verb::SetMassDriver, .. } => building(crate::modules::shipments::MASS_DRIVER),
        Op::Act { verb: Verb::Fund, target, .. } => {
            target.as_deref().and_then(|t| c.project(t)).filter(|p| !crate::modules::projects::unlocked(r, g, p)).map(
                |p| {
                    if crate::modules::projects::finished(g, p) {
                        format!("{} is completed", p.name)
                    } else {
                        match &p.unlock {
                            // 437: both ranks, and the run's own once it is opened.
                            crate::content::Condition::IdeologyRank { axis, rank } => {
                                needs(requires::rank_gate(r, g, axis, *rank).requires())
                            }
                            c => needs_of(&p.name, requires::condition(r, c)),
                        }
                    }
                },
            )
        }
        Op::Act { verb: Verb::Research, target: Some(item), .. } if item != CHEAPEST => {
            // 458: one kept for good (Programming, one a quest keeps) is done, as any researched item is.
            c.research_item(item)
                .filter(|it| !crate::modules::research::visible(g, it) && !crate::modules::research::kept(g, it))
                .map(|it| needs_of(&it.name, requires::research(r, g, it)))
        }
        // 532: whatever setup it names, saved or not.
        Op::Act { verb: Verb::LoadTalents, .. } => {
            (!crate::modules::cortex::unlocked(g)).then(|| needs("the Cortex".to_string()))
        }
        // 495: a `focus` line naming a track not open yet waits for it, as a locked line does.
        Op::Act { verb: Verb::Focus, target: Some(tracks), .. } => target_names(tracks)
            .filter_map(|t| c.earth_tech_track(t))
            .find(|t| !crate::modules::earth_tech::track_open(r, g, t))
            .map(|t| format!("{} is not open yet", t.name)),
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
            check_line(r, g, e, &Block::default())
                .map_err(|why| crate::program_text::in_braces(k, lines.len(), &why))?;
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
        // 569: no target is every good, `set pads all N`.
        Verb::SetPads => (target.is_none_or(traded), false, Takes::Required),
        // 560: one good or several.
        Verb::Prioritize => (target.is_some_and(|t| target_names(t).all(traded)), false, Takes::No),
        Verb::Run => (target.is_some_and(|b| c.building(b).is_some()), false, Takes::Required),
        Verb::SetMassDriver => (target.is_some_and(|t| t == NO_CARGO || traded(t)), false, Takes::No),
        // 663: `on` and `off` stand alone; which resources take one, and a percent, is
        // `reserves::check`'s, below.
        Verb::Reserve if target.is_some_and(|t| t == reserves::ON || t == reserves::OFF) => (true, false, Takes::No),
        Verb::Reserve => {
            (target.is_some_and(|t| variables::is_name(t) || c.resource(t).is_some()), false, Takes::Required)
        }
        // 420: one track or several, each a track and named once.
        Verb::Focus => (
            target.is_some_and(|t| {
                target_names(t).all(|x| c.earth_tech_track(x).is_some()) && repeated_name(t).is_none()
            }),
            false,
            Takes::No,
        ),
        // 664: a part of a "Pick one" row, or a pick of Chorus Tech's.
        Verb::Pick => (
            target.is_some_and(|p| {
                matches!(c.earth_tech_any(p), Some((_, Some(_)))) || crate::modules::chorus::of_line(p).is_some()
            }),
            false,
            Takes::No,
        ),
        Verb::SendScience => (target.is_none(), false, Takes::Required),
        Verb::LoadTalents => (target.is_some_and(|s| !s.trim().is_empty()), false, Takes::No),
        // 523: `cheapest` alone takes one, its `below N`.
        Verb::Research => (
            target.is_some_and(|i| i == CHEAPEST || c.research_item(i).is_some()),
            false,
            if target == Some(CHEAPEST) { Takes::Optional } else { Takes::No },
        ),
        Verb::LoadProgram => (target.is_some_and(|s| !s.trim().is_empty()), true, Takes::No),
        Verb::LoadInline => (target.is_some(), true, Takes::No),
        Verb::AssignProcessors => (target.is_none(), true, Takes::Required),
        Verb::Retire => (target.is_none(), false, Takes::No),
        Verb::Fund => (target.is_some_and(|p| variables::is_name(p) || c.project(p).is_some()), false, Takes::Optional),
        Verb::PayAtlas => (target.is_none(), false, Takes::Optional),
        Verb::PayCipher => (target.is_none(), false, Takes::No),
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
            Some(t) if verb == Verb::Prioritize => {
                let bad = target_names(t).find(|x| !traded(x)).unwrap_or(t);
                format!("{what}: {}", not_traded(bad))
            }
            Some(t) => format!("{what}: no such target {t:?}"),
            None => format!("{what} needs a target"),
        });
    }
    // 560: a good, or a variable's name, written twice.
    if let (Verb::Prioritize, Some(t)) = (verb, target) {
        if let Some(x) = repeated_name(t) {
            return Err(format!("{what}: {} is written twice", variables::thing_name(x)));
        }
    }
    // Only a building that can be switched off (269: one with upkeep).
    if let (Verb::Run, Some(b)) = (verb, target.and_then(|t| c.building(t))) {
        if !crate::modules::economy::pausable(b) {
            return Err(format!("{what} {}: it has no upkeep, so it always runs", b.name));
        }
    }
    // The funnel's own steps (the slider's), 0 to 100.
    if let (Verb::SendScience, Some(Amount::N(n))) = (verb, amount) {
        if !crate::modules::earth_tech::funnel_step_ok(r, n) {
            return Err(format!("{what}: steps of {}%, 0 to 100", r.p.earth_tech.funnel_step));
        }
    }
    if let (Verb::PayAtlas, Some(Amount::N(n))) = (verb, amount) {
        if n > crate::modules::atlas::WHOLE {
            return Err(crate::modules::atlas::OVER.to_string());
        }
    }
    // 663: a percent is a `reserve` line's alone; a variable's resource is looked at as the line runs
    // (`variables::value_error`).
    if let (Some(Amount::Percent(_)), true) = (amount, verb != Verb::Reserve) {
        return Err(format!("{what} takes no percent of storage"));
    }
    if let (Verb::Reserve, Some(Amount::Percent(n))) = (verb, amount) {
        reserves::check_percent(n)?;
    }
    if let (Verb::Reserve, Some(t), Some(a)) = (verb, target.filter(|t| !variables::is_name(t)), amount) {
        match a {
            Amount::N(n) => reserves::check(t, Reserve::N(n))?,
            Amount::Percent(n) => reserves::check(t, Reserve::Percent(n))?,
            Amount::All => return Err(format!("{what}: {}", crate::program_text::RESERVE_LINE)),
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
        (Takes::Required, None) if verb == Verb::SetPads => Err(format!("{what}: {}", crate::program_text::SET_PADS)),
        (Takes::Required, None) if verb == Verb::Reserve => Err(crate::program_text::RESERVE_LINE.to_string()),
        (Takes::Required, None) => Err(format!("{what} needs an amount")),
        (_, Some(Amount::N(0)))
            if !matches!(
                verb,
                Verb::AssignProcessors
                    | Verb::SetPads
                    | Verb::Reserve
                    | Verb::Fund
                    | Verb::Run
                    | Verb::SendScience
                    | Verb::PayAtlas
                    | Verb::SetGameSpeed
            ) =>
        {
            Err(format!("{what}: an amount of 0"))
        }
        (_, Some(Amount::All)) if verb == Verb::SetPads => Err(format!("{what}: {}", crate::program_text::SET_PADS)),
        (_, Some(Amount::All)) if verb == Verb::Research => Err(format!("{what}: below N, not all")),
        (_, Some(Amount::All)) if matches!(verb, Verb::SendScience | Verb::PayAtlas) => {
            Err(format!("{what}: a percent, not all"))
        }
        _ => Ok(()),
    }
}

/// (509) A several-tab `assign processors` line on form: two tabs or more, each there and named
/// once, `all` on one at most. (`this` beside its own tab's letter shows only as the line runs:
/// [`shared_out`].)
fn check_shares(g: &GameState, shares: &[Share]) -> Result<(), String> {
    let what = verb_words(Verb::AssignProcessors);
    if matches!(shares, [] | [_]) {
        return Err(format!("{what}: a list of tabs names two or more"));
    }
    for (k, s) in shares.iter().enumerate() {
        if let Tab::At(t) = s.tab {
            if t as usize >= g.run.programs.len() {
                return Err(format!("{what}: Program {}: there are {}", slot_letter(t), g.run.programs.len()));
            }
        }
        if shares[..k].iter().any(|x| x.tab == s.tab) {
            return Err(match s.tab {
                Tab::At(t) => format!("{what}: Program {} is named twice", slot_letter(t)),
                Tab::This => format!("{what}: this is named twice"),
            });
        }
    }
    if shares.iter().filter(|s| s.amount == ShareAmount::All).count() > 1 {
        return Err(format!("{what}: only one tab can take all"));
    }
    Ok(())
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
    let names: Vec<&str> = crate::modules::projects::cost_ids(p)
        .into_iter()
        .filter_map(|id| c.resource(id))
        .map(|x| x.name.as_str())
        .collect();
    match names.as_slice() {
        [one, two] => format!("It costs {one} and {two}."),
        [rest @ .., last] if !rest.is_empty() => format!("It costs {}, and {last}.", rest.join(", ")),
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
/// count, `build`'s and `buy land`'s `up to`, a verb's amount (`all` aside), the step of
/// `X = X + STEP` (`-`, `*`, `/` too); (616) or it is a `load` line with its name left to one.
fn takes_var(op: &Op) -> bool {
    match op {
        Op::Command { .. } => true,
        Op::Build { up_to, .. } | Op::BuyLand { up_to } => up_to.is_some(),
        // 359: a game speed is one of the speeds, never a variable.
        Op::Act { verb: Verb::SetGameSpeed, .. } => false,
        Op::Act { amount: Some(Amount::N(_) | Amount::Percent(_)), .. } => true,
        Op::Act { target: None, .. } => op.loads_name(),
        Op::Set { value, .. } => value.step().is_some(),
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

/// (496) Why a written key with a fraction doesn't read.
pub const WHOLE_KEY: &str = "the number in a list's brackets is a whole one, counted from 1";

/// (472) Why `completed <cmp> N` doesn't read on a project built once.
pub fn built_once(name: &str) -> String {
    format!("{name} is built once: write {} complete, with no number", name.to_lowercase())
}

/// Why a Metaprogramming line ([`needs_meta`]) waits.
pub const META_LOCKED: &str = "requires Metaprogramming";

/// (563) Why `retire`, `focus`, `pick`, `send science` and the timeline's number wait in Act 1.
pub const ACT_2_LOCKED: &str = "requires Act 2";

/// (664) Why a `pick` of Chorus Tech's and its cores wait until it opens; (666) and a `fund` line on a
/// project the game doesn't name yet (`projects::unsaid`).
pub const NOT_OPEN: &str = "not open yet";

/// Metaprogramming is researched (452): programs run other programs and plan across runs. It
/// opens its lines ([`needs_meta`]), the Variables panel and the startup program.
pub fn meta_open(g: &GameState) -> bool {
    g.career.flags.contains(META_FLAG)
}
