//! The variables' names in a line: each read as a mark in its place, so the parser takes one
//! wherever a value goes, then put back; the words of the grammar typed in capitals; and
//! `NAME = value` (docs/rules/programs-variables.md). Split from `program_text.rs` (494).

use super::*;

/// The words the text form itself reads, any case: never what a mistake is about when typed in
/// capitals (`parse_line`'s reasons).
pub(super) const KEYWORDS: [&str; 40] = [
    "not",
    "researched",
    "complete",
    "completed",
    "if",
    "else",
    "while",
    "until",
    "done",
    "and",
    "or",
    "set",
    "speed",
    "pads",
    "load",
    "launch",
    "talents",
    "into",
    "this",
    "build",
    "buy",
    "land",
    "up",
    "to",
    "rank",
    "fund",
    "focus",
    "pick",
    "send",
    "science",
    "run",
    "assign",
    "processors",
    "research",
    "retire",
    "continue",
    "break",
    "breakpoint",
    "idle",
    "max",
];

/// (494) The grammar's words past [`KEYWORDS`], for a reason alone: a lowercase one before `=` is
/// still a variable's name to write in capitals.
pub(super) const GRAMMAR: [&str; 18] = [
    "mass",
    "driver",
    "pay",
    "atlas",
    "cheapest",
    "per",
    "day",
    "year",
    "years",
    "owned",
    "demand",
    "speculators",
    "countdown",
    "alert",
    "level",
    "free",
    "tech",
    "simulations",
];

/// An error read with marks, each mark written as its name again.
pub(super) fn named(e: &str, names: &[String]) -> String {
    names.iter().enumerate().rev().fold(e.to_string(), |e, (k, n)| e.replace(&(MARK + k as u32).to_string(), n))
}

/// The capital names in `line` that could be variables, each once, in order.
pub(super) fn caps_names(line: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let stem = match w.strip_suffix('x') {
            Some(s) if crate::modules::programs::variables::well_formed(s) => s,
            _ => w,
        };
        if crate::modules::programs::variables::well_formed(stem)
            && crate::modules::programs::variables::not_a_game_word(stem)
            && !out.iter().any(|o| o == stem)
        {
            out.push(stem.to_string());
        }
    }
    out
}

/// The first ALL-CAPS word in `line` that is a game name (a content row's id or name).
pub(super) fn game_name_in_caps(line: &str) -> Option<String> {
    use crate::modules::programs::variables::{names_content, well_formed};
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .find(|w| well_formed(w) && names_content(w))
        .map(str::to_string)
}

/// (472) Whether the capital word `n` starts the thing a yes-or-no or `completed` clause names
/// (`if AEGIS completed < 3`): a name written as shown there, not a try at a variable.
pub(super) fn names_a_done_thing(line: &str, n: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    let is = |w: &str, of: &[&str]| of.iter().any(|x| w.eq_ignore_ascii_case(x));
    words.split(|w| is(w, &["and", "or"])).any(|clause| {
        let after = clause.iter().skip_while(|w| **w != n).skip(1);
        let mut name = after.take_while(|w| w.chars().any(char::is_alphanumeric));
        name.any(|w| is(w, &["researched", "complete", "completed"]))
    })
}

/// Each of the capital names `only` in `line` as its mark, `MARK + k`; `NAMEx` (a repeat
/// count) keeps its `x`.
pub(super) fn mark_names(line: &str, only: &[&str]) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut names: Vec<String> = Vec::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String, names: &mut Vec<String>| {
        let (stem, x) = match word.strip_suffix('x') {
            Some(s) if crate::modules::programs::variables::well_formed(s) => (s.to_string(), "x"),
            _ => (word.clone(), ""),
        };
        if only.contains(&stem.as_str()) {
            let k = names.iter().position(|n| *n == stem).unwrap_or_else(|| {
                names.push(stem.clone());
                names.len() - 1
            });
            out.push_str(&(MARK + k as u32).to_string());
            out.push_str(x);
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for ch in line.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            flush(&mut word, &mut out, &mut names);
            out.push(ch);
        }
    }
    flush(&mut word, &mut out, &mut names);
    (out, names)
}

/// (487) A mark standing as a thing's id becomes its variable's name.
fn unmark_id(id: &mut String, names: &[String]) {
    if let Some(name) = id.parse::<u32>().ok().and_then(|n| marked(n, names)) {
        *id = name;
    }
}

/// [`unmark_id`] on what a reading names.
fn unmark_reading(w: &mut Reading, names: &[String]) {
    if let Reading::Variable { name } = w {
        unmark_id(name, names);
    } else if let Some(t) = w.thing_mut() {
        unmark_id(t, names);
    }
}

/// A line read with its names marked, the names put back: in a condition's clauses, (487) a
/// target, and the line's own number (`Entry.var`, held as 1 in the instruction).
pub(super) fn unmark(mut op: Op, names: &[String]) -> Result<(Op, Option<String>), String> {
    let mut var = None;
    let left = |op: &Op| format!("{} doesn't read with a variable there", op_text(op));
    op.things_mut().into_iter().for_each(|t| unmark_id(t, names));
    match &mut op {
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
            for c in std::iter::once(&mut when.first).chain(when.rest.as_mut().map(|j| &mut j.clause)) {
                unmark_reading(&mut c.reading, names);
                if let Some(v) = c.modulo.and_then(|m| marked(m, names)) {
                    c.modulo_var = Some(v);
                    c.modulo = Some(1);
                }
                if c.value.floor_int() >= i64::from(MARK) && c.value == Fx::from_int(c.value.floor_int()) {
                    if let Some(v) = u32::try_from(c.value.floor_int()).ok().and_then(|n| marked(n, names)) {
                        c.var = Some(v);
                        c.value = Fx::ZERO;
                    }
                }
            }
        }
        Op::Command { count, .. } => {
            if let Some(v) = marked(*count, names) {
                var = Some(v);
                *count = 1;
            }
        }
        Op::Build { up_to: Some(n), .. } | Op::BuyLand { up_to: Some(n) } => {
            if let Some(v) = marked(*n, names) {
                var = Some(v);
                *n = 1;
            }
        }
        Op::Act { verb, amount, up_to, .. } => {
            if let Some(Amount::N(n)) = amount {
                if let Some(v) = marked(*n, names) {
                    var = Some(v);
                    // A stand-in `set_program` takes: `send science` steps from 0.
                    *n = if *verb == Verb::SendScience { 0 } else { 1 };
                }
            }
            // 466: a `fund` line's `up to` names its own.
            if let Some(UpTo::N(n)) = up_to {
                if let Some(v) = marked(*n, names) {
                    *up_to = Some(UpTo::Var(v));
                }
            }
        }
        _ => {}
    }
    // A mark left anywhere else: the name stood where no number goes.
    let text = op_text(&op);
    if names.iter().enumerate().any(|(k, _)| text.contains(&(MARK + k as u32).to_string())) {
        // (329) Every name's mark, not the first's alone: `named` would put a later one back.
        return Err((0..names.len()).fold(left(&op), |e, k| e.replace(&(MARK + k as u32).to_string(), "?")));
    }
    Ok((op, var))
}

/// (328, 487) `<NAME> = <number | reading | name | NAME + N | NAME - N>`; `None` for a line of
/// another form (no `=`, or more than a word before it: `if day = 3`).
pub(super) fn assign_line(line: &str) -> Result<Option<(Op, Option<String>)>, String> {
    use programs::variables::{not_a_game_word, well_formed};
    let Some((left, right)) = line.trim().split_once('=') else {
        return Ok(None);
    };
    let (var, right) = (left.trim(), right.trim());
    let game_name = |n: &str| format!("{n} is a name in the game, so it can't be a variable");
    if let Some((first, name)) = var.split_once(char::is_whitespace) {
        let name = name.trim();
        // No `SET` any more: the line without it.
        return if first.eq_ignore_ascii_case("set") && !name.contains(char::is_whitespace) {
            Err(format!("no SET: write {} = {right}", name.to_uppercase()))
        } else {
            Ok(None)
        };
    }
    if !well_formed(var) {
        // A lowercase name is a mistake.
        let word = var.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !word || !var.chars().any(|c| c.is_ascii_lowercase()) || KEYWORDS.contains(&var.to_lowercase().as_str()) {
            return Ok(None);
        }
        let upper = var.to_uppercase();
        // (329) Suggest the capitals only where they make a name (`x` to `X` doesn't).
        return Err(if !well_formed(&upper) {
            format!(
                "{var:?}: a variable's name is capital letters, digits and underscores, starting with a letter, \
                 at least two characters"
            )
        } else if !not_a_game_word(&upper) {
            game_name(var)
        } else {
            format!("{var:?}: a variable's name is in capitals ({upper})")
        });
    }
    if !not_a_game_word(var) {
        return Err(game_name(var));
    }
    let set = |value: SetValue, step: Option<&str>| {
        Ok(Some((Op::Set { var: var.to_string(), value }, step.map(str::to_string))))
    };
    if right.is_empty() {
        return Err(format!("{var} = what? (a number, a reading, a name, or {var} + N)"));
    }
    if let Ok(v) = Fx::parse(right) {
        return set(SetValue::Number(v), None);
    }
    // `NAME + N`, `NAME - N`: only the variable itself (no general expressions); N a number
    // or a variable (the line's own number, `Entry.var`).
    if let Some(tail) = right.strip_prefix(var).filter(|t| t.trim_start().starts_with(['+', '-'])) {
        let t = tail.trim_start();
        let operand = t[1..].trim();
        let step = Some(operand).filter(|n| well_formed(n));
        if step.is_some_and(|n| !not_a_game_word(n)) {
            return Err(game_name(operand));
        }
        let n = match step {
            Some(_) => Fx::ZERO,
            None => Fx::parse(operand).map_err(|_| format!("{var} {} what? (a number or a variable)", &t[..1]))?,
        };
        return set(if t.starts_with('+') { SetValue::Add(n) } else { SetValue::Sub(n) }, step);
    }
    if well_formed(right) && not_a_game_word(right) {
        return set(SetValue::Reading(Reading::Variable { name: right.to_string() }), None);
    }
    assigned(right).map_or_else(
        |why| {
            let sum = right.contains(['+', '*', '/']) || right.contains(" - ");
            Err(if sum {
                format!("{var} takes a number, a reading, a name, or {var} + N / {var} - N: no other sums")
            } else {
                why
            })
        },
        |value| set(value, None),
    )
}

/// (487) An `X = value` line's right side past a number, a sum and a variable alone: a reading (a
/// resource alone its amount: the variable's type says what it means), one of a variable's thing
/// (`GOOD demand`), or an ideology's or project's name.
fn assigned(right: &str) -> Result<SetValue, String> {
    let read = |text: &str| {
        let words = words_of(text).join(" ");
        match words.strip_suffix('%') {
            Some(words) => reading_of(words.trim(), true),
            None => reading_of(&words, false),
        }
    };
    let plain = match read(right) {
        Ok(reading) => return Ok(SetValue::Reading(reading)),
        Err(why) => why,
    };
    // 493: every capital word marked, then each alone (`GOOD DEMAND`): these name one thing.
    let caps = caps_names(right);
    let caps: Vec<&str> = caps.iter().map(String::as_str).collect();
    for only in std::iter::once(&caps[..]).chain(caps.chunks(1)).filter(|m| !m.is_empty()) {
        let (text, names) = mark_names(right, only);
        if let Ok(mut reading) = read(&text) {
            unmark_reading(&mut reading, &names);
            return Ok(SetValue::Reading(reading));
        }
    }
    if let Some(id) = axis_named(right).or_else(|| project(right)) {
        return Ok(SetValue::Name(id));
    }
    let words = words_of(right).join(" ");
    let kind = words.ends_with('%') || named_reading(&words).is_some();
    Err(if kind { plain } else { format!("no reading or name {right:?}") })
}
