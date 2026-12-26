//! (328, 487) Program variables (docs/rules/programs-variables.md): named values shared by every
//! program tab, each a number or the name of an ideology, resource or project. The career keeps
//! each one's start value (`Career.variables`, the Variables panel's table); every run starts its
//! current values (`Run.variables`) from them; an `X = value` line changes a current value.
//! Opened by Metaprogramming (452, `programs::meta_open`).
//!
//! A line may name a variable where it names a thing: its target then holds the variable's name
//! ([`is_name`]), and [`named`] puts the current value in when the line runs, so the line does
//! what the same line with that name typed in does.

use std::borrow::Cow;
use std::collections::BTreeMap;

use crate::content::{content, AXES};
use crate::fx::Fx;
use crate::modules::{economy, ideology, projects};
use crate::rules::Rules;
use crate::state::{
    Clause, Cmp, Entry, GameState, ListKey, Op, Reading, Saved, SetValue, Slot, VarType, VarValue, Verb, FUND,
};

impl From<Fx> for VarValue {
    fn from(v: Fx) -> VarValue {
        VarValue::Number(v)
    }
}

/// A name a variable may take: ALL CAPS, digits and underscores, a capital first, at least
/// two characters (one capital letter is a program tab's), at most `variable_name_max`.
pub fn name_ok(r: &Rules, name: &str) -> Result<(), String> {
    name_allowed(r, name, "variable")
}

/// [`name_ok`] for a `what` ("variable", 496 "list"): one rule for both.
pub(super) fn name_allowed(r: &Rules, name: &str, what: &str) -> Result<(), String> {
    let max = r.p.programs.variable_name_max;
    if !well_formed(name) {
        return Err(format!(
            "{name:?}: a {what}'s name is capital letters, digits and underscores, starting with a letter, \
             at least two characters"
        ));
    }
    if name.chars().count() > max {
        return Err(format!("{name:?}: a {what}'s name is at most {max} characters"));
    }
    // 446: `max` ends a `fund` line. Refused here alone, so a table that already holds one
    // still reads its lines.
    // 493: so is a grouped command's target word (`buy power`).
    if !not_a_game_word(name) || name == "MAX" || crate::program_text::group_target(name) {
        return Err(format!("{name:?} is already a name in the game"));
    }
    Ok(())
}

/// The form alone (the text form's reader, with no rules at hand): `[A-Z][A-Z0-9_]+`.
pub fn well_formed(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_uppercase())
        && name.len() >= 2
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// (487) What a line's target holds is a variable's name, not a content id (ids are lowercase:
/// a test holds content to it).
pub fn is_name(id: &str) -> bool {
    well_formed(id)
}

/// Neither a content row's name ([`names_content`]) nor a word the text form reads in a
/// number's place: a reading (`DAY`, `YEAR`) or `ALL`. A variable must be one, so a line
/// naming it never reads two ways.
pub fn not_a_game_word(name: &str) -> bool {
    let lower = name.to_lowercase().replace('_', " ");
    !names_content(name) && lower != "all" && !crate::program_text::reads_as_reading(&lower)
}

/// A content row's id or name, any case (`AEGIS`), or an ideology's, its plural too (`fund
/// HUMANISTS`): a variable may not take it, so a line naming the row never reads as a variable.
pub fn names_content(name: &str) -> bool {
    let c = content();
    let lower = name.to_lowercase();
    let hit = |id: &str, n: &str| id.to_lowercase() == lower || n.to_lowercase() == lower;
    c.commands.iter().any(|x| hit(&x.id, &x.name))
        || c.buildings.iter().any(|x| hit(&x.id, &x.name))
        || c.resources.iter().any(|x| hit(&x.id, &x.name))
        || c.research.iter().any(|x| hit(&x.id, &x.name))
        || c.projects.iter().any(|x| hit(&x.id, &x.name))
        || c.earth_tech_tracks.iter().any(|x| hit(&x.id, &x.name))
        || AXES.contains(&lower.strip_suffix('s').unwrap_or(&lower))
}

/// The variable is in the table.
pub fn known(g: &GameState, name: &str) -> bool {
    g.career.variables.contains_key(name)
}

/// (487) A variable's type; `None` for one not in the table.
pub fn kind(g: &GameState, name: &str) -> Option<VarType> {
    g.career.variables.get(name).map(VarValue::kind)
}

/// A number variable's current value (0 for one not in the run's table, or of another type).
pub fn value(g: &GameState, name: &str) -> Fx {
    match g.run.variables.get(name) {
        Some(VarValue::Number(v)) => *v,
        _ => Fx::ZERO,
    }
}

/// (487) The id an ideology, resource or project variable holds now.
pub fn id<'a>(g: &'a GameState, name: &str) -> Option<&'a str> {
    match g.run.variables.get(name) {
        Some(VarValue::Named(n)) => Some(n.id()),
        _ => None,
    }
}

/// A variable's current value as a count: whole, at least 0.
pub fn count(g: &GameState, name: &str) -> u32 {
    u32::try_from(value(g, name).floor_int().max(0)).unwrap_or(u32::MAX)
}

/// (487) A resource a program line can name: every one but land and processors, which have lines
/// and readings of their own.
fn resource_ok(id: &str) -> bool {
    id != economy::LAND && id != super::PROCESSORS && content().resource(id).is_some()
}

/// (487) The type of thing an id names, among those a variable holds. No two of them share an
/// id (a test holds content to it).
pub fn kind_of(id: &str) -> Option<VarType> {
    if AXES.contains(&id) {
        Some(VarType::Ideology)
    } else if resource_ok(id) {
        Some(VarType::Resource)
    } else {
        content().project(id).map(|_| VarType::Project)
    }
}

/// (487) A thing's name as the game writes it (its id for one this build lacks).
pub fn thing_name(id: &str) -> String {
    let c = content();
    if AXES.contains(&id) {
        return crate::view::numbers::capitalize(id);
    }
    let resource = c.resource(id).map(|x| x.name.as_str());
    resource.or_else(|| c.project(id).map(|x| x.name.as_str())).unwrap_or(id).to_string()
}

/// (487) What a variable of `kind` can hold, as the panel offers it: (id, name). Resources and
/// projects are the ones the player has seen this career, so none is given away. Empty for a
/// number.
pub fn choices(r: &Rules, g: &GameState, kind: VarType) -> Vec<(String, String)> {
    let c = content();
    let seen = &g.career.unlocked;
    match kind {
        VarType::Number => Vec::new(),
        VarType::Ideology => AXES.iter().map(|a| (a.to_string(), thing_name(a))).collect(),
        VarType::Resource => c
            .resources
            .iter()
            .filter(|x| resource_ok(&x.id) && (economy::shown(g, x) || seen.resources.contains(&x.id)))
            .map(|x| (x.id.clone(), x.name.clone()))
            .collect(),
        VarType::Project => c
            .projects
            .iter()
            .filter(|p| projects::completed(g, &p.id) || crate::modules::career::project_known(r, g, p))
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect(),
    }
}

/// (487) The start value a variable takes when its type is changed: 0, or the first choice.
fn default_value(r: &Rules, g: &GameState, kind: VarType) -> Result<VarValue, String> {
    if kind == VarType::Number {
        return Ok(VarValue::Number(Fx::ZERO));
    }
    let first = choices(r, g, kind).into_iter().next();
    first.and_then(|(id, _)| VarValue::named(kind, &id)).ok_or_else(|| format!("no {} to hold yet", kind.word()))
}

/// Adds a variable to the table (its type is its value's), or sets its start value (the
/// Variables panel's edit); its current value takes the new start value at once. An existing
/// variable keeps its type ([`set_type`] changes it).
pub fn set_variable(r: &Rules, g: &mut GameState, name: &str, value: &VarValue) -> Result<(), String> {
    if let VarValue::Named(n) = value {
        if kind_of(n.id()) != Some(value.kind()) {
            return Err(format!("no {} {:?}", value.kind().word(), n.id()));
        }
    }
    match kind(g, name) {
        Some(k) if k != value.kind() => return Err(format!("{name} is {}, not {}", k.a(), value.kind().a())),
        Some(_) => {}
        None => {
            name_ok(r, name)?;
            let most = r.p.programs.variable_max;
            if g.career.variables.len() >= most {
                return Err(format!("at most {most} variables"));
            }
            // 496: a name is a list's or a variable's, never both.
            for (i, p) in g.run.programs.iter().enumerate() {
                let list = |e: &Entry| matches!(&e.op, Op::List { name: n, .. } if n == name);
                if let Some(l) = p.entries.iter().position(list) {
                    let tab = crate::state::slot_letter(i as u32);
                    return Err(format!("{name} is a list in Program {tab}, line {}", l + 1));
                }
            }
        }
    }
    put(g, name, value.clone());
    Ok(())
}

/// Gives a variable its start value and, at once, its current one.
fn put(g: &mut GameState, name: &str, value: VarValue) {
    g.career.variables.insert(name.to_string(), value.clone());
    g.run.variables.insert(name.to_string(), value);
}

/// Refused while a program line names the variable, saying which.
fn unused(g: &GameState, name: &str) -> Result<(), String> {
    if !known(g, name) {
        return Err(format!("no variable {name}"));
    }
    for (i, p) in g.run.programs.iter().enumerate() {
        if let Some(n) = p.entries.iter().position(|e| e.variables_within().iter().any(|v| v == name)) {
            return Err(format!("{name} is used by Program {}, line {}", crate::state::slot_letter(i as u32), n + 1));
        }
    }
    Ok(())
}

/// (487) Changes a variable's type: refused while a program line names it, as
/// [`remove_variable`] is. Its start value becomes the new type's default.
pub fn set_type(r: &Rules, g: &mut GameState, name: &str, to: VarType) -> Result<(), String> {
    if kind(g, name) == Some(to) {
        return Ok(());
    }
    unused(g, name)?;
    let value = default_value(r, g, to)?;
    put(g, name, value);
    Ok(())
}

/// Removes a variable from the table: refused while a program line names it.
pub fn remove_variable(g: &mut GameState, name: &str) -> Result<(), String> {
    unused(g, name)?;
    g.career.variables.remove(name);
    g.run.variables.remove(name);
    Ok(())
}

/// A run's start: every current value from its start value.
pub fn start_run(g: &mut GameState) {
    g.run.variables = g.career.variables.clone();
}

/// The start values (so the types) of the variables `entries` name, from the table (a saved
/// program keeps them beside its lines).
pub fn named_in(g: &GameState, entries: &[Entry]) -> BTreeMap<String, VarValue> {
    entries
        .iter()
        .flat_map(Entry::variables_within)
        .filter_map(|n| g.career.variables.get(&n).cloned().map(|v| (n, v)))
        .collect()
}

/// A saved program's variables that the table lacks join it (never overwriting one it
/// has), past the table's size limit too: a loaded program's lines must name known ones.
/// (493) With one added, every tab's red lines are read again, a saved tab staying saved: a line
/// that waited for the variable runs.
pub fn adopt(r: &Rules, g: &mut GameState, variables: &BTreeMap<String, VarValue>) {
    let mut added = false;
    for (n, v) in variables {
        if !known(g, n) {
            put(g, n, v.clone());
            added = true;
        }
    }
    for i in (0..g.run.programs.len()).filter(|_| added) {
        let Cow::Owned(read) = fitted(r, g, &g.run.programs[i].entries) else { continue };
        let p = &mut g.run.programs[i];
        if matches!(&p.saved, Saved::Was(base) if *base == p.entries) {
            p.mark_saved();
        }
        p.entries = read;
    }
}

/// (487) Saved lines as they load here: one naming a variable the table holds with a type that
/// doesn't fit it is kept as text, red with its reason, as a line typed so would be. (493) One
/// saved as text, its variable not in the table then, is read again. (494) One still text keeps all
/// its words: only a typed line is cut to `line_text_max`.
pub fn fitted<'a>(r: &Rules, g: &GameState, entries: &'a [Entry]) -> Cow<'a, [Entry]> {
    let read = entries.iter().any(|e| matches!(e.op, Op::Unparsed { .. })).then(|| {
        let text = crate::program_text::to_text(entries);
        crate::program_text::parse(r, g, &text).entries
    });
    let lines = match read.filter(|now| now.len() == entries.len()) {
        Some(mut now) => {
            for (e, was) in now.iter_mut().zip(entries) {
                if let (Op::Unparsed { text }, Op::Unparsed { text: whole }) = (&mut e.op, &was.op) {
                    if e.depth == was.depth && whole.starts_with(text.as_str()) {
                        text.clone_from(whole);
                    }
                }
            }
            Cow::Owned(now)
        }
        None => Cow::Borrowed(entries),
    };
    let lines = if lines.iter().all(|e| type_error(g, e).is_none()) {
        lines
    } else {
        let mut out = lines.into_owned();
        for e in &mut out {
            if type_error(g, e).is_some() {
                let op = Op::Unparsed { text: crate::program_text::entry_text(e) };
                *e = Entry { gap: e.gap, ..Entry::at(op, e.depth) };
            }
        }
        super::settle(&mut out);
        Cow::Owned(out)
    };
    // 496: then what its lists refuse, a list whose name is a variable's here among them.
    match super::lists::settled(r, g, &lines) {
        Cow::Owned(out) => Cow::Owned(out),
        Cow::Borrowed(_) => lines,
    }
}

/// (487) Why the type of a variable a line names doesn't fit where the line names it, naming the
/// type (`promote AXIS`, `AXIS = 5`); `None` when each fits, or isn't in the table. (503) A line
/// in a `load {...}` line's braces likewise, named.
pub fn type_error(g: &GameState, e: &Entry) -> Option<String> {
    let braced = e.braced();
    let inner = braced.iter().enumerate().find_map(|(k, x)| Some((k, type_error(g, x)?)));
    if let Some((k, why)) = inner {
        return Some(crate::program_text::in_braces(k, braced.len(), &why));
    }
    for (n, slot) in e.uses() {
        let Some(k) = kind(g, n).filter(|k| !slot.takes(*k)) else { continue };
        if let (VarType::Ideology, Op::Act { verb: Verb::Fund, up_to: Some(_), .. }, Slot::Project) = (k, &e.op, slot) {
            return Some(format!("{n} is an ideology, which is funded up to a rank: fund {n} up to rank K"));
        }
        return Some(format!("{n} is {}: {} goes there", k.a(), slot.words()));
    }
    match &e.op {
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => when.clauses().find_map(|c| compare_error(g, c)),
        Op::Set { var, value } => assign_error(g, var, value),
        // 496: a name is a list's or a variable's, never both.
        Op::List { name, .. } if known(g, name) => Some(format!("{name} is a variable: give the list another name")),
        _ => None,
    }
}

/// (487) [`type_error`] for a clause with a variable alone on its left: a number compares with a
/// number, a resource with a number (its stock) or a resource, any other with its own type; names
/// by `=` alone.
fn compare_error(g: &GameState, c: &Clause) -> Option<String> {
    let Reading::Variable { name: a } = &c.reading else {
        return None;
    };
    let ka = kind(g, a)?;
    // The other side: what it is called and its type.
    let (b, kb) = match (&c.name, &c.var) {
        (Some(id), _) => (thing_name(id), kind_of(id)?),
        (None, Some(v)) => (v.clone(), kind(g, v)?),
        (None, None) => (c.value.to_string(), VarType::Number),
    };
    match (ka, kb) {
        (VarType::Number | VarType::Resource, VarType::Number) => None,
        (VarType::Number, _) => Some(format!("{a} is a number, and {b} is {}", kb.a())),
        (_, VarType::Number) if c.var.is_none() => Some(format!("{a} is {}, not a number: {}", ka.a(), instead(a, ka))),
        _ if ka != kb => Some(format!("{a} is {}, and {b} is {}", ka.a(), kb.a())),
        _ if c.cmp != Cmp::Eq => Some(format!("{a} is {}: names compare with = alone", ka.a())),
        _ => None,
    }
}

/// What to write in place of a number beside a variable of type `k`.
fn instead(name: &str, k: VarType) -> String {
    match k {
        VarType::Ideology => format!("{name} = <ideology>, or {name} rank for its rank"),
        VarType::Project => format!("{name} = <project>, or {name} completed for its count"),
        VarType::Number | VarType::Resource => format!("{name} = <{}>", k.word()),
    }
}

/// (487) [`type_error`] for an `X = value` line: the variable's type decides what the right side
/// means, so a resource's name is its amount for a number and itself for a resource.
fn assign_error(g: &GameState, var: &str, value: &SetValue) -> Option<String> {
    let k = kind(g, var)?;
    let needs = || Some(format!("{var} is {}: {var} = <{}>", k.a(), k.word()));
    let mixed = |b: String, kb: VarType| Some(format!("{var} is {}, and {b} is {}", k.a(), kb.a()));
    match value {
        SetValue::Number(_) | SetValue::Add(_) | SetValue::Sub(_) if k != VarType::Number => needs(),
        SetValue::Reading(Reading::Variable { name }) => match kind(g, name)? {
            kb if kb == k || (k, kb) == (VarType::Number, VarType::Resource) => None,
            kb => mixed(name.clone(), kb),
        },
        SetValue::Reading(Reading::Amount { resource }) if k != VarType::Number && !is_name(resource) => {
            match kind_of(resource) {
                Some(VarType::Resource) if k == VarType::Resource => None,
                _ if k == VarType::Resource => Some(format!("{var} can't hold {}", thing_name(resource))),
                _ => mixed(thing_name(resource), VarType::Resource),
            }
        }
        SetValue::Reading(_) if k != VarType::Number => needs(),
        SetValue::Name(id) => match kind_of(id) {
            Some(kb) if kb == k => None,
            Some(kb) => mixed(thing_name(id), kb),
            None => needs(),
        },
        _ => None,
    }
}

/// (487) Whether a line's target names an ideology, resource or project variable: what it runs
/// changes with the variable's value ([`named`]).
pub fn names_things(e: &Entry) -> bool {
    e.op.things().iter().any(|(t, _)| is_name(t))
}

/// (487) The line with each variable its target names replaced by its value now, as if that name
/// were typed in: `fund AXIS` becomes its ideology's Fund command. A number's variable stays
/// ([`super::resolved`] puts it in), and so does one a reading names ([`reading_now`]). A value
/// the line can't take is put in all the same ([`value_error`] says why it fails).
pub fn named<'a>(g: &GameState, e: &'a Entry) -> Cow<'a, Entry> {
    if !names_things(e) {
        return Cow::Borrowed(e);
    }
    let mut out = e.clone();
    // An ideology's Fund line is a command's.
    let funds = match &e.op {
        Op::Command { command, target: Some(t), count, up_to_rank } if command == FUND => {
            Some((t, *count, *up_to_rank))
        }
        Op::Act { verb: Verb::Fund, target: Some(t), .. } if kind(g, t) == Some(VarType::Ideology) => {
            Some((t, 1, None))
        }
        _ => None,
    };
    if let Some((t, count, up_to_rank)) = funds {
        if let Some(c) = id(g, t).and_then(ideology::fund_command) {
            out.op = Op::Command { command: c.id.clone(), target: None, count, up_to_rank };
        }
        return Cow::Owned(out);
    }
    for t in out.op.things_mut() {
        if let Some(id) = id(g, t) {
            *t = id.to_string();
        }
    }
    Cow::Owned(out)
}

/// (487) A reading of a variable's thing as it reads now, the thing in it: `Err`, why the value
/// doesn't fit there (the demand of a resource that isn't traded). `None` for a reading that names
/// no variable, or one alone.
pub fn reading_now(r: &Rules, g: &GameState, w: &Reading) -> Option<Result<Reading, String>> {
    let (name, _) = w.thing().filter(|(t, _)| is_name(t))?;
    let mut now = w.clone();
    *now.thing_mut()? = id(g, name)?.to_string();
    Some(super::check_reading(r, &now).map(|()| now))
}

/// (487) Whether a comparison of names holds (`if GOOD = titanium`, `if AXIS = OTHER`); `None`
/// for any other clause.
pub fn names_match(g: &GameState, c: &Clause) -> Option<bool> {
    let Reading::Variable { name } = &c.reading else {
        return None;
    };
    let left = id(g, name)?;
    let right = match (&c.name, &c.var) {
        (Some(right), _) => right.as_str(),
        (None, Some(v)) => id(g, v)?,
        (None, None) => return None,
    };
    Some(left == right)
}

/// (487) What an `X = value` line gives a variable that holds a name; `None` for a number's, or a
/// right side its type doesn't take (`check_line` refuses those).
pub fn name_given(g: &GameState, var: &str, value: &SetValue) -> Option<VarValue> {
    let k = kind(g, var)?;
    let id = match value {
        SetValue::Name(id) => id,
        SetValue::Reading(Reading::Amount { resource }) => resource,
        SetValue::Reading(Reading::Variable { name }) => id(g, name)?,
        _ => return None,
    };
    (kind_of(id) == Some(k)).then(|| VarValue::named(k, id)).flatten()
}

/// (487) Why a line can't run on its variables' values now, right in type but wrong for the line
/// (`promote GOOD` while GOOD is energy): what the same line with the name typed in is red for.
/// The line fails with it. `None` for a line that can, and for a condition: its clause is false
/// ([`reading_now`]).
pub fn value_error(r: &Rules, g: &GameState, e: &Entry) -> Option<String> {
    if let Op::Set { value: SetValue::Reading(w), .. } | Op::Lookup { key: ListKey::Reading(w), .. } = &e.op {
        return reading_now(r, g, w)?.err();
    }
    let Cow::Owned(mut now) = named(g, e) else {
        return None;
    };
    now.depth = 0;
    // 493: without the verb's or command's name before the reason, which the note gives too.
    let own = match &now.op {
        Op::Act { verb, .. } => super::verb_words(*verb),
        Op::Command { command, target, .. } => {
            content().line_command(command, target.as_deref()).map_or(String::new(), |c| c.name.clone())
        }
        _ => String::new(),
    };
    let why = super::check_line(r, g, &now, &super::Block::default()).err()?;
    match why.split_once(": ") {
        Some((lead, reason)) if lead.eq_ignore_ascii_case(&own) => Some(reason.to_string()),
        _ => Some(why),
    }
}
