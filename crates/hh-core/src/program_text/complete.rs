//! The Text mode's gray completion (461, docs/rules/programs-text-help.md, *Completion*): the rest
//! of the word being typed at the end of a line, or nothing. It offers only what the
//! instruction panel lists ([`instructions`], itself the editor's own lists) and the
//! player's variables, and only where the line would then read, so it holds no list and no
//! grammar of its own.

use std::collections::BTreeSet;

use serde::Serialize;

use super::*;
use crate::modules::programs::variables::{self, well_formed};
use crate::state::VarType;

/// What Tab would take: `show`, the gray text after the caret; `insert` goes in place of the
/// `back` characters before the caret (UTF-16 units, as the page counts), 0 unless the name's own
/// capitals differ from what was typed (a variable, a saved program, a talent setup).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Completion {
    pub show: String,
    pub back: usize,
    pub insert: String,
}

/// One way the line could go on: `full`, the line from its start to where the completion
/// stops, and `sample`, a whole line that starts so (it must read where the line stands).
struct Way {
    full: String,
    sample: String,
}

/// How many ways that match are tried where the line stands: one that doesn't fit there (an
/// `else` with no `if`) gives way to the next, but a line that is wrong anyway stops soon.
const TRIES: usize = 6;

/// The words of an instruction's label before its first slot: `build`, `set pads`.
fn phrase(label: &str) -> &str {
    let cut = label.find(['<', '[', '"', '{']).unwrap_or(label.len());
    label[..cut].trim_end().trim_end_matches(" N%").trim_end_matches(" N").trim_end()
}

/// (461) The completion of text line `line` of `text`, the caret at its end; `None` where
/// nothing is plainly right. The variables are the game's: a tab's draft is [`complete_draft`]'s.
pub fn complete(r: &Rules, g: &GameState, text: &str, line: usize) -> Option<Completion> {
    complete_in(r, g, text, line, None)
}

/// [`complete`] for a draft of tab `program`, standing in place of its lines ([`super::drafted`]).
pub fn complete_draft(r: &Rules, g: &GameState, text: &str, line: usize, program: u32) -> Option<Completion> {
    complete_in(r, &super::drafted(r, g, text, program), text, line, Some(program))
}

fn complete_in(r: &Rules, g: &GameState, text: &str, line: usize, program: Option<u32>) -> Option<Completion> {
    let lines: Vec<&str> = text.split('\n').collect();
    let raw = *lines.get(line)?;
    let body = raw.trim_start();
    // A note, inline code, or nothing typed yet.
    if body.is_empty() || body.starts_with('#') || body.contains(['{', '}']) {
        return None;
    }
    let indent = &raw[..raw.len() - body.len()];
    // The text with `sample` as this line, and whether the line then reads (any but red).
    let read = |sample: &str| -> (Parsed, bool) {
        let new = format!("{indent}{sample}");
        let mut with = lines.clone();
        with[line] = &new;
        let p = read_text(r, g, &with.join("\n"));
        let ok = p.lines.get(line).is_some_and(|l| l.status != "red" && l.status != "blank");
        (p, ok)
    };
    let reads = |sample: &str| read(sample).1;
    let groups = instructions(r, g, "", 0);
    let all: Vec<&Instruction> = groups.iter().flat_map(InstructionGroup::all).collect();
    let items = || all.iter().copied();
    let texts = |name: &str| texts_with(r, g, &outline(text, &parse_line), program).of(g, name);
    if let Some(done) = text_given(g, body, &texts, &reads) {
        return Some(done);
    }
    let load = body.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case("load"));
    if let Some(open) = body.find(['"', '\u{201c}']).filter(|_| load) {
        return saved_name(body, open, items(), &reads);
    }
    if let Some(done) = load.then(|| into_tab(g, body, &reads)).flatten() {
        return Some(done);
    }

    // 496: inside a list's brackets, or a lookup's.
    if let Some(at) = body.find('[') {
        return in_brackets(r, g, body, at, items(), &reads);
    }

    // 487: past `X = ` (a line's, or a condition's): what a variable of its type is given.
    let given = given(r, g, body, items());
    // The typed line, lowercase, one space between words, a last space kept.
    let typed = {
        let end = if body.ends_with(char::is_whitespace) { " " } else { "" };
        format!("{}{end}", norm(body))
    };
    // A repeat count in front (`4x`, `BATCH x`): only a command follows it.
    let (count, rest) = split_count(body, &typed);
    let word = last_word(body);
    let caps = word.is_some_and(well_formed);
    let words = || -> Option<Completion> {
        if let Some((lead, right, values)) = &given {
            let full = values.iter().find(|x| starts(x, right) && reads(&format!("{lead}{x}")))?;
            return shown(full.chars().skip(right.chars().count()).collect());
        }
        if rest.trim().chars().count() < 2 {
            return None;
        }
        let all = ways(items(), rest, body, count.is_some());
        let line = |w: &Way| reads(&format!("{}{}", count.unwrap_or(""), w.sample));
        // A whole one already (`buy`, `build solar panel`) goes on only to its `up to `; (463) a
        // `break` that doesn't read where it stands goes on to `breakpoint`; (472) a repeatable
        // project's `complete` to its `completed`.
        let whole = all.iter().any(|w| norm(&w.full) == rest.trim_end() && (w.full != "break" || line(w)));
        let counts = |w: &Way| rest.ends_with(" complete") && norm(&w.full).strip_suffix('d') == Some(rest);
        let way = all
            .iter()
            .filter(|w| starts(&w.full, rest) && (!whole || w.full.ends_with(' ') || counts(w)))
            .take(TRIES)
            .find(|w| line(w))?;
        shown(way.full.chars().skip(rest.chars().count()).collect())
    };
    let variable = || variable(g, line, body, word?, given.is_some(), &read, items());
    if caps {
        variable().or_else(words).or_else(|| list(g, &lines, body, word?, &reads))
    } else {
        words().or_else(variable)
    }
}

/// (616) The rest of ` into ` after a `load` line's text variable.
fn into_tab(g: &GameState, body: &str, reads: &dyn Fn(&str) -> bool) -> Option<Completion> {
    let typed = body["load".len()..].trim_start();
    let name = typed.split_whitespace().next()?;
    let rest = " into ".strip_prefix(&typed[name.len()..])?;
    let whole = variables::kind(g, name) == Some(VarType::Text) && reads(&format!("load {name} into A"));
    whole.then(|| shown(rest.to_string()))?
}

/// (487) What may follow a variable and an `=`: the body up to there, what is typed past it
/// (lowercase, single spaces) and, by the variable's type, the names it can hold (as the Variables
/// panel offers them) or, for a number an `X = value` line sets, the readings (`items`: the `if`
/// entry's). (524) After a `var` line's `=`, every name a variable can hold. `None` anywhere else.
fn given<'a>(
    r: &Rules,
    g: &GameState,
    body: &'a str,
    items: impl Iterator<Item = &'a Instruction>,
) -> Option<(&'a str, String, Vec<String>)> {
    let at = body.rfind('=')?;
    let var = body[..at].split_whitespace().next_back().filter(|n| well_formed(n))?;
    let declares = var_text(body).is_some();
    let kind = variables::kind(g, var);
    let after = &body[at + 1..];
    let typed = after.trim_start();
    if typed.is_empty() {
        return None;
    }
    let lead = &body[..body.len() - typed.len()];
    let line = body[..at].trim() == var;
    // (493) Past an `and` or `or` the condition goes on with another clause.
    if !line && after.split_whitespace().any(|w| w.eq_ignore_ascii_case("and") || w.eq_ignore_ascii_case("or")) {
        return None;
    }
    let of = |k: VarType| variables::choices(r, g, k).into_iter().map(|(id, _)| name_of(&id));
    let values: Vec<String> = match kind {
        _ if declares => VarType::ALL.iter().flat_map(|k| of(*k)).collect(),
        Some(VarType::Number) if line => readings(items, body),
        None | Some(VarType::Number) => return None,
        Some(k) => of(k).collect(),
    };
    let end = if typed.ends_with(char::is_whitespace) { " " } else { "" };
    Some((lead, format!("{}{end}", norm(typed)), values))
}

/// (616) Past a text variable and an `=`, the first text it could hold (`texts`) that goes on from what is
/// typed, if anything, its opening quote or not, any capitals, with its closing quote. `None` after a `var` line's
/// `=`, whose text is the player's to make.
fn text_given(
    g: &GameState,
    body: &str,
    texts: &dyn Fn(&str) -> BTreeSet<String>,
    reads: &dyn Fn(&str) -> bool,
) -> Option<Completion> {
    let at = unquoted(body).filter(|(_, c)| *c == '=').last()?.0;
    let var = body[..at].split_whitespace().next_back().filter(|n| well_formed(n))?;
    if variables::kind(g, var) != Some(VarType::Text) || var_text(body).is_some() {
        return None;
    }
    let typed = body[at + 1..].trim_start();
    let lead = &body[..body.len() - typed.len()];
    let (open, words) = match typed.strip_prefix(QUOTES) {
        Some(words) => (true, words),
        None => (false, typed),
    };
    // Closed already, no space after the `=`, or a variable's name being typed.
    if (words.is_empty() && !open && !lead.ends_with(' '))
        || words.contains(QUOTES)
        || (!open && words.starts_with(|c: char| c.is_ascii_uppercase()))
    {
        return None;
    }
    let n = words.chars().count();
    let same = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase());
    let begins = |x: &str| x.chars().count() >= n.max(1) && x.chars().zip(words.chars()).all(|(a, b)| same(a, b));
    let text = texts(var).into_iter().find(|x| begins(x) && reads(&format!("{lead}{}", quoted(x))))?;
    let show = format!("{}\"", text.chars().skip(n).collect::<String>());
    // As the programs write it: its own capitals, and the opening quote where none was typed.
    Some(if open && text.starts_with(words) {
        Completion { insert: show.clone(), show, back: 0 }
    } else {
        let insert = if open { format!("{text}\"") } else { quoted(&text) };
        Completion { show, back: words.encode_utf16().count(), insert }
    })
}

/// (487) Whether `body` already holds, in its capitals, each variable `words` names: until then the
/// variable is what completes ([`variable`]).
fn typed_as(words: &str, body: &str) -> bool {
    words.split(' ').filter(|w| well_formed(w)).all(|w| body.split_whitespace().any(|b| b == w))
}

/// (496) Past a bracket at byte `at` of `body`, not closed yet: in `NAME = [` a list's entry, of
/// the type its first one has (any a variable may name, before it), one it holds already last; in
/// `X = LIST[` a reading or a number variable, with the closing bracket.
fn in_brackets<'a>(
    r: &Rules,
    g: &GameState,
    body: &str,
    at: usize,
    items: impl Iterator<Item = &'a Instruction>,
    reads: &dyn Fn(&str) -> bool,
) -> Option<Completion> {
    let inner = &body[at + 1..];
    let entry = list_name(body).is_some();
    if inner.contains(']') || !body[..at].contains('=') {
        return None;
    }
    let raw = if entry { inner.rsplit(',').next()? } else { inner }.trim_start();
    // Names are ASCII; other letters may change their length in capitals.
    if raw.is_empty() || !raw.is_ascii() {
        return None;
    }
    let lead = &body[..body.len() - raw.len()];
    let end = if raw.ends_with(char::is_whitespace) { " " } else { "" };
    let typed = format!("{}{end}", norm(raw));
    let of = |k: VarType| variables::choices(r, g, k).into_iter().map(|(id, _)| name_of(&id));
    let names: Vec<String> = if entry {
        let had: Vec<String> =
            inner[..inner.len() - raw.len()].split(',').map(norm).filter(|x| !x.is_empty()).collect();
        let kind = had.first().and_then(|x| thing_named(x)).and_then(|id| variables::kind_of(&id));
        let all = VarType::ALL.iter().filter(|k| kind.is_none_or(|x| x == **k)).flat_map(|k| of(*k));
        let (old, new): (Vec<String>, Vec<String>) = all.partition(|n| had.contains(n));
        new.into_iter().chain(old).collect()
    } else {
        // A variable is typed in capitals, or is written over in its own.
        let up = raw.to_uppercase();
        let named = |n: &&String| n.starts_with(&up) && variables::kind(g, n) == Some(VarType::Number);
        if let Some(n) = g.run.variables.keys().find(named).filter(|n| reads(&format!("{lead}{n}]"))) {
            let whole = format!("{n}]");
            let show = whole[raw.len()..].to_string();
            return Some(if raw == up {
                Completion { insert: show.clone(), show, back: 0 }
            } else {
                Completion { show, back: raw.len(), insert: whole }
            });
        }
        readings(items, body).into_iter().map(|x| format!("{x}]")).collect()
    };
    let close = if entry { "]" } else { "" };
    let full = names.iter().find(|x| starts(x, &typed) && reads(&format!("{lead}{x}{close}")))?;
    shown(full.chars().skip(typed.chars().count()).collect())
}

/// (496) Past `X = `, the first of the program's lists that `word` starts and that X can take an
/// entry of, with its opening bracket.
fn list(g: &GameState, lines: &[&str], body: &str, word: &str, reads: &dyn Fn(&str) -> bool) -> Option<Completion> {
    let lead = &body[..body.len() - word.len()];
    let var = lead.trim_end().strip_suffix('=')?.trim();
    variables::kind(g, var)?;
    let names = lines.iter().filter_map(|l| list_name(l));
    let name = names.filter(|n| n.starts_with(word)).find(|n| reads(&format!("{lead}{n}[1]")))?;
    shown(format!("{}[", &name[word.len()..]))
}

/// The readings a condition or an `X = value` line can name, from the `if` entry's choices, but
/// those of a variable `body` doesn't name yet.
fn readings<'a>(items: impl Iterator<Item = &'a Instruction>, body: &str) -> Vec<String> {
    items
        .filter(|i| i.label.starts_with("if "))
        .flat_map(|i| &i.choices)
        .filter_map(|c| c.text.strip_prefix("if ")?.split_once(" > "))
        .map(|(reading, _)| reading.to_string())
        .filter(|x| typed_as(x, body))
        .collect()
}

/// A completion that adds `rest` after the caret; none for a space alone, which would not show.
fn shown(rest: String) -> Option<Completion> {
    (!rest.trim().is_empty()).then(|| Completion { insert: rest.clone(), show: rest, back: 0 })
}

/// Whether `full` goes on from `typed` (lowercase, single spaces).
fn starts(full: &str, typed: &str) -> bool {
    let full: String = full.replace('\u{2212}', "-").to_lowercase();
    full.len() > typed.len() && full.starts_with(typed)
}

/// A leading repeat count of `body` (its text, to put before a sample) and what `typed` holds
/// after it.
fn split_count<'a>(body: &'a str, typed: &'a str) -> (Option<&'a str>, &'a str) {
    let is_count = |w: &str| w.parse::<u32>().is_ok() || well_formed(w);
    let sign = |c: char| matches!(c, 'x' | 'X' | '×' | '*');
    let mut words = body.split_whitespace();
    let (Some(a), b) = (words.next(), words.next()) else {
        return (None, typed);
    };
    // How many words the count takes: `4x`, or `4 x`.
    let n = if a.strip_suffix(sign).is_some_and(|w| w.parse::<u32>().is_ok()) {
        1
    } else if is_count(a) && b.is_some_and(|b| b.chars().count() == 1 && b.chars().all(sign)) {
        2
    } else {
        return (None, typed);
    };
    // The byte after the count's last word and one space.
    let after = |s: &str| {
        let mut at = 0;
        for _ in 0..n {
            at += s[at..].len() - s[at..].trim_start().len();
            at += s[at..].find(char::is_whitespace).unwrap_or(s.len() - at);
        }
        at
    };
    let at = after(body);
    let head = &body[..at + body[at..].chars().next().map_or(0, char::len_utf8)];
    (Some(head), typed.get(after(typed) + 1..).unwrap_or(""))
}

/// Every way the panel's entries let a line that starts as `typed` go on, in the panel's
/// order: each entry's own words, then (once those and a letter are typed) each thing it can
/// name, then `up to ` after a thing whose line takes it. `body`: the line as it was typed
/// (a condition's variables read only in capitals). `counted`: commands alone.
fn ways<'a>(items: impl Iterator<Item = &'a Instruction> + Clone, typed: &str, body: &str, counted: bool) -> Vec<Way> {
    let mut out: Vec<Way> = Vec::new();
    let way = |full: &str, sample: &str| Way { full: full.to_string(), sample: sample.to_string() };
    // The readings a condition can name, from the `if` entry's choices, each with what makes a
    // clause of it: a comparison, or (472) nothing for plain words, with their `not` form too.
    let mut readings: Vec<(String, &str)> = Vec::new();
    for c in items.clone().filter(|i| i.label.starts_with("if ")).flat_map(|i| &i.choices) {
        let clause = c.text.strip_prefix("if ").map(|x| x.trim_end_matches(':'));
        let Some(clause) = clause.filter(|x| typed_as(x, body) && !x.contains(" = ")) else {
            continue;
        };
        if let Some((reading, _)) = clause.split_once(" > ") {
            readings.push((reading.to_string(), " > 0"));
        } else if let Some((name, word)) = clause.rsplit_once(' ') {
            readings.push((clause.to_string(), ""));
            readings.push((format!("{name} not {word}"), ""));
        }
    }
    for i in items {
        let head = phrase(&i.label);
        if head.starts_with('#') || (counted && !is_command(&i.text)) {
            continue;
        }
        // 523: `research cheapest` goes on to its `below ` as a thing does to its `up to `.
        if let Some(lead) = head.strip_suffix(" below") {
            if typed.strip_prefix(lead).is_some_and(|t| t.starts_with(' ')) {
                out.push(way(&format!("{head} "), &i.text));
            }
            continue;
        }
        if head == "if" {
            // The panel lists these three (492: an `else` with its colon) only where they fit; here the line itself says where.
            out.push(way("else:", "else:"));
            out.push(way("else if", &format!("else {}", i.text)));
            out.push(way("break", "break"));
        }
        out.push(way(head, &i.text));
        let heads: &[&str] = match head {
            "if" => &["if ", "else if "],
            "while" => &["while "],
            _ => &[],
        };
        for h in heads {
            let Some(after) = typed.strip_prefix(h) else { continue };
            // The clause being typed: the first, or the one past `and` or `or`.
            let from =
                [" and ", " or "].iter().filter_map(|j| after.rfind(j).map(|at| at + j.len())).max().unwrap_or(0);
            if !after[from..].trim().is_empty() {
                let lead = &typed[..h.len() + from];
                let words: Vec<&str> = body.split_whitespace().take(lead.split_whitespace().count()).collect();
                let kept = words.join(" ");
                out.extend(readings.iter().map(|(x, tail)| way(&format!("{lead}{x}"), &format!("{kept} {x}{tail}"))));
            }
        }
        // A thing after its verb: from its first letter.
        let named = typed.strip_prefix(head).and_then(|t| t.strip_prefix(' ')).unwrap_or("");
        if !heads.is_empty() || head == "load" || head == "load talents" {
            continue;
        }
        let up_to = ["up to rank K", "up to N"].into_iter().find(|t| i.label.contains(t));
        // 561: `load pads` goes on to its `above`, a good named or not.
        let reserve = i.label.contains("[above ");
        let tail = up_to
            .map(|t| format!(" {} ", t.trim_end_matches([' ', 'N', 'K'])))
            .or_else(|| reserve.then(|| " above ".to_string()));
        let mut whole: Vec<String> = Vec::new();
        if i.choices.is_empty() || reserve {
            whole.push(head.to_string());
        }
        for c in &i.choices {
            // The numbers the panel fills in are the player's to type.
            let full = [" up to rank 2", " up to 2", " 2", " max"]
                .iter()
                .find_map(|t| c.text.strip_suffix(t))
                .unwrap_or(&c.text);
            let name = full.strip_prefix(head).map_or("", str::trim_start);
            // So are a speed and a share (`3x`, `40%`), but not a name that starts with a number.
            let number = name.starts_with(|x: char| x.is_ascii_digit()) && !name.contains(' ');
            if named.trim().is_empty() || name.is_empty() || number {
                continue;
            }
            // `focus` and (560) `prioritize` name several, a comma between: the last one, not one
            // named already.
            match typed.rfind(',').filter(|_| matches!(head, "focus" | "prioritize")) {
                Some(at) => {
                    let (lead, last) = (&typed[..=at], &typed[at + 1..]);
                    let had = lead[head.len()..].split(',').any(|x| x.trim() == name);
                    if !had && !last.trim().is_empty() {
                        let space = if last.starts_with(' ') { " " } else { "" };
                        // The sample as typed: a variable before it (560) reads only in capitals.
                        let kept = body.rsplit_once(',').map_or("", |(x, _)| x);
                        out.push(way(&format!("{lead}{space}{name}"), &format!("{kept}, {name}")));
                    }
                }
                None => out.push(way(full, &c.text)),
            }
            whole.push(full.to_string());
        }
        if let Some(tail) = tail {
            for full in whole.iter().filter(|f| starts(typed, &format!("{f} ")) || typed == format!("{f} ")) {
                out.push(way(&format!("{full}{tail}"), &format!("{full}{tail}1")));
            }
            // 466: a `fund` line's amount may stand between the name and `up to`.
            // 470: and after a one-resource line's.
            for f in whole.iter().filter(|_| i.label.contains("N | max")) {
                let Some((amount, _)) = typed.strip_prefix(&format!("{f} ")).and_then(|t| t.split_once(' ')) else {
                    continue;
                };
                if super::ALL_WORDS.contains(&amount)
                    || amount.parse::<u32>().is_ok()
                    || last_amount(body, f).is_some_and(well_formed)
                {
                    let words: Vec<&str> = body.split_whitespace().take(f.split(' ').count() + 1).collect();
                    out.push(way(&format!("{f} {amount}{tail}"), &format!("{}{tail}1", words.join(" "))));
                }
            }
        }
    }
    out
}

/// The word of `body` after the words of `lead`, as typed.
fn last_amount<'a>(body: &'a str, lead: &str) -> Option<&'a str> {
    body.split_whitespace().nth(lead.split(' ').count())
}

/// Whether a line is a command's, which a repeat count may lead.
fn is_command(text: &str) -> bool {
    matches!(parse_plain(text), Ok(Op::Command { .. }))
}

/// The word at the end of `body` that could be a variable's start: a letter first, nothing
/// but a space, a comma or a sign before it.
fn last_word(body: &str) -> Option<&str> {
    let at = body
        .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map_or(0, |i| i + body[i..].chars().next().map_or(0, char::len_utf8));
    let before = body[..at].chars().next_back();
    let open =
        before.is_none_or(|c| c.is_whitespace() || matches!(c, ',' | '<' | '>' | '=' | '%' | '+' | '-' | '*' | '/'));
    (open && body[at..].starts_with(|c: char| c.is_ascii_alphabetic())).then(|| &body[at..])
}

/// The first of the player's variables that `word` starts and that can stand there: the line then
/// reads, naming it, so its type fits. `given`: past an `X = `.
fn variable<'a>(
    g: &GameState,
    line: usize,
    body: &str,
    word: &str,
    given: bool,
    read: &dyn Fn(&str) -> (Parsed, bool),
    mut items: impl Iterator<Item = &'a Instruction>,
) -> Option<Completion> {
    let lead = &body[..body.len() - word.len()];
    // At a line's start from the second letter; past an `X = ` a lowercase word is a value's.
    if (lead.is_empty() && word.len() < 2) || (given && !word.starts_with(|c: char| c.is_ascii_uppercase())) {
        return None;
    }
    let names = &g.run.variables;
    let up = word.to_uppercase();
    if names.contains_key(&up) {
        return None;
    }
    let command = items.find(|i| is_command(&i.text)).map_or(String::new(), |i| format!(" x {}", i.text));
    // The least that makes a whole line of it: nothing (a number's place, a target), a comparison or
    // an `=` with itself (its own type), a comparison with a number, plain words, a verb's number, a
    // command to repeat; (616) a `load` line's tab.
    let stands = |n: &str| {
        let own = format!(" = {n}");
        let tails = ["", own.as_str(), " > 0", " complete", " up to 1", " 1", command.as_str(), " into A"];
        tails.iter().any(|t| {
            let (p, ok) = read(&format!("{lead}{n}{t}"));
            let entry = p.lines.get(line).and_then(|l| l.entry).and_then(|e| p.entries.get(e));
            ok && entry.is_some_and(|e| e.variables().contains(&n))
        })
    };
    let name = names.keys().filter(|n| n.starts_with(&up)).find(|n| stands(n))?;
    let show = name[word.len()..].to_string();
    // Typed in small letters, the word is written again in capitals: only those read.
    Some(if word == up {
        Completion { insert: show.clone(), show, back: 0 }
    } else {
        Completion { show, back: word.len(), insert: name.clone() }
    })
}

/// A saved program's or talent setup's name being typed after its opening quote (at byte
/// `open`), its closing quote, and for a program ` into `.
fn saved_name<'a>(
    body: &str,
    open: usize,
    mut items: impl Iterator<Item = &'a Instruction>,
    reads: &dyn Fn(&str) -> bool,
) -> Option<Completion> {
    let quote = body[open..].chars().next()?;
    let close = if quote == '"' { '"' } else { '\u{201d}' };
    let (head, typed) = (norm(&body[..open]), &body[open + quote.len_utf8()..]);
    if !["load", "load talents"].contains(&head.as_str()) || typed.trim().is_empty() {
        return None;
    }
    let program = head == "load";
    let end = if program { " into " } else { "" };
    let label = if program { "load \"" } else { "load talents \"" };
    let item = items.find(|i| i.label.starts_with(label))?;
    let names = item.choices.iter().map(|c| c.name.as_str());
    let mut names = names.filter(|n| ![programs::NO_SAVED_PROGRAMS, programs::NO_SAVED_TALENTS].contains(n));
    let lead = &body[..open + quote.len_utf8()];
    let sample = |n: &str| format!("{lead}{n}{close}{}", if program { " into A" } else { "" });
    // Past the closing quote: the rest of ` into `.
    if let Some((name, after)) = typed.rsplit_once(close) {
        let known = names.any(|n| n == name);
        return (known && end.starts_with(after) && reads(&sample(name)))
            .then(|| shown(end[after.len()..].to_string()))?;
    }
    let same = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase());
    let n = typed.chars().count();
    let begins = |x: &str| x.chars().count() >= n && x.chars().zip(typed.chars()).all(|(a, b)| same(a, b));
    let name = names.find(|x| begins(x)).filter(|x| reads(&sample(x)))?;
    let show = format!("{}{close}{end}", name.chars().skip(n).collect::<String>());
    // A saved name is matched as it is written: its own capitals replace the ones typed.
    Some(if name.starts_with(typed) {
        Completion { insert: show.clone(), show, back: 0 }
    } else {
        Completion { show, back: typed.encode_utf16().count(), insert: format!("{name}{close}{end}") }
    })
}
