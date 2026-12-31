//! The variables' names in a line: each read as a mark in its place, so the parser takes one
//! wherever a value goes, then put back; the words of the grammar typed in capitals; and
//! `NAME = value` (docs/rules/programs-variables.md). Split from `program_text.rs` (494).

use super::*;
use crate::state::VarLife;

/// The words the text form itself reads, any case: never what a mistake is about when typed in
/// capitals (`parse_line`'s reasons).
pub(super) const KEYWORDS: [&str; 41] = [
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
    "prioritize",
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
pub(super) const GRAMMAR: [&str; 21] = [
    "above",
    "mass",
    "driver",
    "pay",
    "atlas",
    "cheapest",
    "below",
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
    "total",
    "tech",
    "simulations",
];

/// (616) The double quotes a text or a saved name stands between: straight or curly.
pub(crate) const QUOTES: [char; 3] = ['"', '\u{201c}', '\u{201d}'];

/// (616) Why a quoted text beside anything but a variable doesn't read.
pub(crate) const TEXT_BESIDE: &str = "only a text variable is compared with a text in quotes";

/// (616) Why a text with one quote doesn't read.
const UNCLOSED: &str = "a text needs its closing quote";

/// (616) `right`, a value, as a quoted text: the words between its quotes as they are typed. `None` for
/// one that starts with no quote.
pub(crate) fn quoted_text(right: &str) -> Option<Result<String, String>> {
    let text = right.trim().strip_prefix(QUOTES)?;
    let Some((text, after)) = text.split_once(QUOTES) else {
        return Some(Err(UNCLOSED.to_string()));
    };
    Some(if after.is_empty() {
        Ok(text.to_string())
    } else {
        Err("nothing goes after a text's closing quote: texts aren't joined".to_string())
    })
}

/// (616) What stands for a condition's k-th quoted text while the rest of the line is read: a sign no
/// line is typed with, so nothing in the quotes reads as a word, a sign or a name.
fn text_sign(k: usize) -> String {
    format!("⟦{k}⟧")
}

/// (616) `words` are one quoted text's stand-in ([`lift_texts`]).
pub(super) fn is_text_sign(words: &str) -> bool {
    let inner = words.strip_prefix('⟦').and_then(|x| x.strip_suffix('⟧'));
    inner.is_some_and(|x| x.parse::<usize>().is_ok())
}

/// (616) An `if`, `else if` or `while` line with each quoted text as its stand-in, and those texts;
/// `None` for another line, or one with no quote.
pub(super) fn lift_texts(line: &str) -> Result<Option<(String, Vec<String>)>, String> {
    // `IF_GOAL = "a"` is a variable's line.
    let apart = |c: char| !c.is_alphanumeric() && c != '_';
    let mut words = line.split(apart).filter(|w| !w.is_empty()).map(str::to_lowercase);
    let head = words.next().unwrap_or_default();
    let block = matches!(head.as_str(), "if" | "while") || head == "else" && words.next().as_deref() == Some("if");

    if !block || !line.contains(QUOTES) {
        return Ok(None);
    }
    let (mut out, mut texts) = (String::new(), Vec::new());
    for (k, piece) in line.split(QUOTES).enumerate() {
        if k % 2 == 0 {
            out.push_str(piece);
        } else {
            out.push_str(&format!(" {} ", text_sign(texts.len())));
            texts.push(piece.to_string());
        }
    }
    if line.matches(QUOTES).count() % 2 == 1 {
        return Err(UNCLOSED.to_string());
    }
    Ok(Some((out, texts)))
}

/// (616) A condition read with its texts lifted, the texts put back.
pub(super) fn put_texts(op: &mut Op, texts: &[String]) {
    if let Op::If { when } | Op::ElseIf { when } | Op::While { when } = op {
        for c in std::iter::once(&mut when.first).chain(when.rest.as_mut().map(|j| &mut j.clause)) {
            if let Some(text) = &mut c.text {
                if let Some(k) = (0..texts.len()).find(|&k| text_sign(k) == *text) {
                    text.clone_from(&texts[k]);
                }
            }
        }
    }
}

/// (616) An error read with a condition's texts lifted, each written in its quotes again.
pub(super) fn with_texts(why: &str, texts: &[String]) -> String {
    texts.iter().enumerate().fold(why.to_string(), |why, (k, text)| {
        let sign = text_sign(k);
        why.replace(&quoted(&sign), &quoted(text)).replace(&sign, &quoted(text))
    })
}

/// (616) What stands between a list's brackets, cut at each comma outside quotes.
pub(crate) fn list_pieces(inner: &str) -> Vec<&str> {
    let (mut out, mut from) = (Vec::new(), 0);
    for (at, _) in unquoted(inner).filter(|(_, c)| *c == ',') {
        out.push(&inner[from..at]);
        from = at + 1;
    }
    out.push(&inner[from..]);
    out
}

/// (616) `load <NAME> into <tab>` or `load talents <NAME>`: a text variable in the quoted name's place;
/// `None` for a line of another form.
pub(super) fn load_by(line: &str) -> Result<Option<(Op, Option<String>)>, String> {
    use programs::variables::{not_a_game_word, well_formed};
    let words: Vec<&str> = line.split_whitespace().collect();
    let is = |w: &str, of: &str| w.eq_ignore_ascii_case(of);
    let name = |w: &str| well_formed(w) && not_a_game_word(w);
    Ok(match words.as_slice() {
        [load, talents, v] if is(load, "load") && is(talents, "talents") && name(v) => {
            Some((Op::act(Verb::LoadTalents, None, None, None), Some(v.to_string())))
        }
        [load, v, into, tab @ ..] if is(load, "load") && is(into, "into") && name(v) => {
            let tail = words_of(&tab.join(" "));
            let tail: Vec<&str> = tail.iter().map(String::as_str).collect();
            let (t, used) = tab_words(&tail)?;
            if used != tail.len() {
                return Err("words after the program tab".to_string());
            }
            Some((Op::act(Verb::LoadProgram, None, Some(t), None), Some(v.to_string())))
        }
        _ => None,
    })
}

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

/// (487) The variable's name a mark standing as a thing's id is for.
fn unmarked(id: &str, names: &[String]) -> Option<String> {
    id.parse::<u32>().ok().and_then(|n| marked(n, names))
}

/// A mark standing as a thing's id becomes its variable's name.
fn unmark_id(id: &mut String, names: &[String]) {
    if let Some(name) = unmarked(id, names) {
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
    op.map_things(|t| unmarked(t, names));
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
        Op::Command { count, above, .. } => {
            if let Some(v) = marked(*count, names) {
                var = Some(v);
                *count = 1;
            }
            // 561: a reserve names its own.
            if let Some(x) = above.as_mut().map(Above::number_mut) {
                if let UpTo::N(n) = *x {
                    if let Some(v) = marked(n, names) {
                        *x = UpTo::Var(v);
                    }
                }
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
        // 509: each tab's number names its own.
        Op::Assign { shares } => {
            for s in shares {
                if let ShareAmount::N(n) = s.amount {
                    if let Some(v) = marked(n, names) {
                        s.amount = ShareAmount::Var(v);
                    }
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

/// (496) The name of the list `text` writes or tries to (`NAME = [`...), whatever follows.
pub(crate) fn list_name(text: &str) -> Option<&str> {
    let (name, right) = text.split_once('=')?;
    let name = name.trim();
    (programs::variables::well_formed(name) && right.trim_start().starts_with('[')).then_some(name)
}

/// (524) What follows `var` on a line that starts with it, whatever it is; `None` for any other line,
/// one about a variable named VAR (`VAR = 3`, `VAR x idle`) among them.
pub(crate) fn var_text(text: &str) -> Option<&str> {
    var_parts(text).map(|(_, rest)| rest)
}

/// [`var_text`], and (527) the lifetime the word before `var` gives (`timeline var`, `forever var`).
pub(crate) fn var_parts(text: &str) -> Option<(VarLife, &str)> {
    let cut = |text: &'_ str| text.find(char::is_whitespace).unwrap_or(text.len());
    let text = text.trim();
    let (first, rest) = (&text[..cut(text)], text[cut(text)..].trim_start());
    let word = |w: &&VarLife| **w != VarLife::Run && first.eq_ignore_ascii_case(w.word());
    if let Some(life) = VarLife::ALL.iter().find(word) {
        let (second, rest) = (&rest[..cut(rest)], rest[cut(rest)..].trim_start());
        return second.eq_ignore_ascii_case("var").then_some((*life, rest));
    }
    let count = rest.starts_with(['x', '×', '*']) && !rest.contains('=');
    (first.eq_ignore_ascii_case("var") && !rest.starts_with('=') && !count).then_some((VarLife::Run, rest))
}

/// (524) `var <NAME> = <value>`, (527) `timeline` or `forever` before it: a number, an ideology's, a
/// resource's or a project's name, written out, or (616) a text in quotes; `None` for a line of another form.
pub(super) fn var_line(line: &str) -> Result<Option<Op>, String> {
    use programs::variables::{kind_of, not_a_game_word, thing_name, well_formed};
    let Some((life, rest)) = var_parts(line) else {
        return Ok(None);
    };
    // No `=` yet: the first word is the name.
    let first = rest.split_whitespace().next().unwrap_or("");
    let (name, right) = rest.split_once('=').map_or((first, None), |(n, x)| (n.trim(), Some(x.trim())));
    if name.is_empty() {
        return Err("var <NAME> = <value>: which variable?".to_string());
    }
    if !well_formed(name) {
        let upper = name.to_uppercase();
        return Err(if well_formed(&upper) {
            format!("{name:?}: a variable's name is in capitals ({upper})")
        } else {
            programs::variables::name_form(name, "variable")
        });
    }
    if !not_a_game_word(name) {
        return Err(format!("{name} is a name in the game, so it can't be a variable"));
    }
    let Some(right) = right.filter(|x| !x.is_empty()) else {
        return Err(format!("var {name} = what? (a number, an ideology, resource, or project, or a text in quotes)"));
    };
    if right.starts_with('[') {
        return Err(format!("a list takes no var: {name} = [a, b, c]"));
    }
    let value = if let Some(text) = quoted_text(right) {
        VarValue::Text { text: text? }
    } else if let Ok(v) = Fx::parse(right) {
        VarValue::Number(v)
    } else if let Some(id) = thing_named(right) {
        let named = kind_of(&id).and_then(|k| VarValue::named(k, &id));
        named.ok_or_else(|| format!("a variable can't hold {}", thing_name(&id)))?
    } else {
        return Err(format!(
            "{right:?} isn't a number, or an ideology, resource, or project: a start value is written out, a text in quotes"
        ));
    };
    Ok(Some(Op::Var { name: name.to_string(), value, life }))
}

/// (496) Why a list anywhere but on its own two lines doesn't read.
pub(super) const LIST_LINES: &str =
    "a list is written on a line of its own, NAME = [a, b, c], and read by one, VARIABLE = NAME[key]";

/// (496) Whether a line that doesn't read has a list in it: a bracket, outside any saved name.
pub(super) fn names_a_list(line: &str) -> bool {
    line.contains('[') && !line.contains(['"', '\u{201c}', '{'])
}

/// (496) `[<entry>, <entry>, ...]`: each a number, an ideology's, a resource's or a project's
/// name, written out, or (616) a text in quotes. Whether they are all of one type is
/// `programs::check_line`'s to say.
fn list_line(name: &str, right: &str) -> Result<Op, String> {
    let inner = right
        .strip_prefix('[')
        .and_then(|x| x.strip_suffix(']'))
        .ok_or_else(|| format!("a list ends in its closing bracket: {name} = [a, b, c]"))?;
    if unquoted(inner).any(|(_, c)| matches!(c, '[' | ']')) {
        return Err("a list holds no lists".to_string());
    }
    if inner.trim().is_empty() {
        return Err(format!("{name} needs at least one entry"));
    }
    let entry = |text: &str| -> Result<VarValue, String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("an empty entry: one comma between two entries".to_string());
        }
        if let Some(text) = quoted_text(text) {
            return Ok(VarValue::Text { text: text? });
        }
        if let Ok(v) = Fx::parse(text) {
            return Ok(VarValue::Number(v));
        }
        match thing_named(text) {
            Some(id) => programs::variables::kind_of(&id)
                .and_then(|k| VarValue::named(k, &id))
                .ok_or_else(|| format!("a list can't hold {}", programs::variables::thing_name(&id))),
            None => {
                Err(format!(
                    "{text:?} isn't a number, or an ideology, resource, or project: entries are written out, texts in quotes"
                ))
            }
        }
    };
    let entries = list_pieces(inner).into_iter().map(entry).collect::<Result<_, _>>()?;
    Ok(Op::List { name: name.to_string(), entries })
}

/// (496) `LIST[key]`: the entry variable `var` takes.
fn lookup_line(var: &str, right: &str) -> Result<Op, String> {
    let (list, rest) = right.split_once('[').ok_or(LIST_LINES)?;
    let list = list.trim();
    if !programs::variables::well_formed(list) {
        let word = !list.is_empty() && list.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        let upper = list.to_uppercase();
        return Err(if word && programs::variables::well_formed(&upper) {
            format!("{list:?}: a list's name is in capitals ({upper})")
        } else {
            LIST_LINES.to_string()
        });
    }
    let key = match rest.split_once(']') {
        Some((key, "")) => key.trim(),
        Some((key, _)) if key.contains('[') => return Err("one list's entry can't pick another's".to_string()),
        Some(_) => return Err(format!("nothing goes after the closing bracket: {var} = {list}[key]")),
        None => return Err(format!("no closing bracket: {var} = {list}[key]")),
    };
    if key.is_empty() {
        return Err(format!("{list}[which entry?]: a number from 1, a number variable, or a reading"));
    }
    let key = if let Ok(v) = Fx::parse(key) {
        ListKey::Number(v)
    } else if programs::variables::well_formed(key) && programs::variables::not_a_game_word(key) {
        ListKey::Reading(Reading::Variable { name: key.to_string() })
    } else {
        ListKey::Reading(reading_given(key).map_err(|why| {
            if is_sum(key) {
                "a list's brackets take a number, a number variable, or a reading: no sums".to_string()
            } else {
                why
            }
        })?)
    };
    Ok(Op::Lookup { var: var.to_string(), list: list.to_string(), key })
}

/// A sum (or product) in a place that takes none.
fn is_sum(text: &str) -> bool {
    text.contains(['+', '*', '/']) || text.contains(" - ")
}

/// (328, 487) `<NAME> = <number | reading | name | NAME + N>` (607: `-`, `*`, `/` too), (496) `<NAME> = [a, b, c]`
/// or `<NAME> = <LIST>[key]`; `None` for a line of
/// another form (no `=`, or more than a word before it: `if day = 3`).
pub(super) fn assign_line(line: &str) -> Result<Option<(Op, Option<String>)>, String> {
    use programs::variables::{not_a_game_word, well_formed};
    let Some((left, right)) = line.trim().split_once('=') else {
        return Ok(None);
    };
    let (var, right) = (left.trim(), right.trim());
    let what = if right.starts_with('[') { "list" } else { "variable" };
    let game_name = |n: &str| format!("{n} is a name in the game, so it can't be a {what}");
    // 496: a list's line, or one that reads one, under a name in capitals that isn't one (`L`, `MY LIST`).
    let caps = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == ' ';
    let word = var.split(' ').next().unwrap_or("").to_lowercase();
    let named = !var.is_empty() && var.chars().all(caps) && word != "set" && !KEYWORDS.contains(&word.as_str());
    if named && (names_a_list(right) || right.starts_with('[')) && !well_formed(var) {
        return Err(programs::variables::name_form(var, what));
    }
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
            programs::variables::name_form(var, what)
        } else if !not_a_game_word(&upper) {
            game_name(var)
        } else {
            format!("{var:?}: a {what}'s name is in capitals ({upper})")
        });
    }
    if !not_a_game_word(var) {
        return Err(game_name(var));
    }
    let set = |value: SetValue, step: Option<&str>| {
        Ok(Some((Op::Set { var: var.to_string(), value }, step.map(str::to_string))))
    };
    if right.is_empty() {
        return Err(format!("{var} = what? (a number, a reading, a name, a text in quotes, or {var} + N)"));
    }
    // 616: before anything in the quotes is looked at.
    if let Some(text) = quoted_text(right) {
        return set(SetValue::Text(text?), None);
    }
    if right.starts_with('[') {
        return list_line(var, right).map(|op| Some((op, None)));
    }
    if right.contains(['[', ']']) {
        return lookup_line(var, right).map(|op| Some((op, None)));
    }
    if let Ok(v) = Fx::parse(right) {
        return set(SetValue::Number(v), None);
    }
    // `NAME + N` and the like: only the variable itself (no general expressions); N a number
    // or a variable (the line's own number, `Entry.var`).
    if let Some(tail) = right.strip_prefix(var).filter(|t| t.trim_start().starts_with(['+', '-', '*', '/'])) {
        let t = tail.trim_start();
        let operand = t[1..].trim();
        if operand.starts_with(QUOTES) {
            return Err("texts aren't joined: write each one out".to_string());
        }
        let step = Some(operand).filter(|n| well_formed(n));
        if step.is_some_and(|n| !not_a_game_word(n)) {
            return Err(game_name(operand));
        }
        let n = match step {
            Some(_) => Fx::ZERO,
            None => Fx::parse(operand).map_err(|_| format!("{var} {} what? (a number or a variable)", &t[..1]))?,
        };
        let value = match &t[..1] {
            "+" => SetValue::Add(n),
            "-" => SetValue::Sub(n),
            "*" => SetValue::Mul(n),
            _ => SetValue::Div(n),
        };
        return set(value, step);
    }
    if well_formed(right) && not_a_game_word(right) {
        return set(SetValue::Reading(Reading::Variable { name: right.to_string() }), None);
    }
    assigned(right).map_or_else(
        |why| {
            Err(if is_sum(right) {
                format!("{var} takes a number, a reading, a name, or {var} + N (or -, *, /): no other sums")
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
    let plain = match reading_given(right) {
        Ok(reading) => return Ok(SetValue::Reading(reading)),
        Err(why) => why,
    };
    if let Some(id) = axis_named(right).or_else(|| project(right)) {
        return Ok(SetValue::Name(id));
    }
    let words = words_of(right).join(" ");
    let kind = words.ends_with('%') || named_reading(&words).is_some();
    Err(if kind { plain } else { format!("no reading or name {right:?} (a text goes in quotes)") })
}

/// A reading standing alone (an `X = value` line's right side, 496 a list's key), in small letters
/// or (487) with a variable's name for its thing.
fn reading_given(right: &str) -> Result<Reading, String> {
    let read = |text: &str| {
        let words = words_of(text).join(" ");
        match words.strip_suffix('%') {
            Some(words) => reading_of(words.trim(), true),
            None => reading_of(&words, false),
        }
    };
    let plain = match read(right) {
        Ok(reading) => return Ok(reading),
        Err(why) => why,
    };
    // 493: every capital word marked, then each alone (`GOOD DEMAND`): these name one thing.
    let caps = caps_names(right);
    let caps: Vec<&str> = caps.iter().map(String::as_str).collect();
    for only in std::iter::once(&caps[..]).chain(caps.chunks(1)).filter(|m| !m.is_empty()) {
        let (text, names) = mark_names(right, only);
        if let Ok(mut reading) = read(&text) {
            unmark_reading(&mut reading, &names);
            return Ok(reading);
        }
    }
    Err(plain)
}
