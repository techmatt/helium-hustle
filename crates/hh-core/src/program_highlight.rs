//! (387) The Programs view's Text-mode colors: each line of a program's text cut into
//! colored spans by kind. Display only: nothing here reads or runs a line (that is
//! [`crate::program_text`]'s), and the words are matched by look, not by parse; the editor
//! leaves a line the parser can't read in the plain color. The same cut colors the "All
//! instructions" list's shapes (`build <building> [up to N]`), so the list is the legend.
//!
//! Kinds: `control` (`if`, `else`, `while`, `until done:`, `continue`, `break`, `breakpoint`, a condition's `and` / `or`),
//! `verb` (a line's leading verb or command: `build`, `fund`, `sell cloud compute`, 524's `var`),
//! `thing` (a building, research, project, resource, ideology, Earth Tech track or part by name or id,
//! a shape's `<slot>`, 442's `this` where a line names a tab; a resource's carries its id for its own color), `number` (`3000`,
//! `20%`, `4x`, a shape's `N`), `variable` (an ALL-CAPS name a variable may take), `text` (616: words in
//! double quotes, a text or a saved program's name, the quotes too) and
//! `comment` (a `#` line). Anything else (`up to`, `>=`) is plain.

use serde::Serialize;

use crate::content::content;
use crate::modules::programs::variables::{count_stem, not_a_game_word, well_formed};
use crate::program_text::{inline_spans, is_short, norm, QUOTES};

/// One colored span of a line, in UTF-16 code units (a JS string's indexes) from the
/// line's start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Token {
    pub from: usize,
    pub to: usize,
    pub kind: &'static str,
    /// A `thing` that is a resource: its id (the client's color for it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
}

/// The verbs a line can start with, beside the commands' names (`program_text::parse_plain`).
const VERBS: [&str; 21] = [
    "build",
    "buy land",
    "launch",
    "set pads",
    "prioritize",
    "reserve",
    "run",
    "set mass driver",
    "focus",
    "pick",
    "send science",
    "pay atlas",
    "pay cipher",
    "research",
    "load",
    "load talents",
    "assign processors",
    "retire",
    "set speed",
    "fund",
    // 393: the list's one entry for the Overclock commands, `overclock <mining | factories>`.
    "overclock",
];

/// The block lines' words (438: `else if` as one; 492: their colon apart, [`line_tokens`])
/// and (416, 463) `continue`, `break` and `breakpoint`.
const CONTROL: [&str; 8] = ["if", "else if", "else", "while", "until done", "continue", "break", "breakpoint"];

/// A thing's name or id (lowercase, one space apart) and, for a resource, its id.
struct Name {
    words: String,
    resource: Option<String>,
}

/// Every phrase matched by look but the control words ([`CONTROL`]), verbs first.
struct Vocab {
    verbs: Vec<String>,
    things: Vec<Name>,
    /// The most words a phrase holds.
    longest: usize,
}

fn vocab() -> Vocab {
    let c = content();
    let mut verbs: Vec<String> = VERBS.iter().map(|v| v.to_string()).collect();
    for x in &c.commands {
        verbs.push(norm(&x.name));
        verbs.push(norm(&x.id));
    }
    for g in &c.command_groups {
        verbs.push(norm(&g.name));
        verbs.push(norm(&g.id));
    }
    let mut things: Vec<Name> = Vec::new();
    let mut add = |id: &str, name: &str, resource: bool| {
        for w in [norm(name), norm(id)] {
            things.push(Name { words: w, resource: resource.then(|| id.to_string()) });
        }
    };
    for x in &c.resources {
        add(&x.id, &x.name, true);
    }
    for x in &c.buildings {
        add(&x.id, &x.name, false);
    }
    for x in &c.research {
        add(&x.id, &x.name, false);
    }
    for x in &c.projects {
        add(&x.id, &x.name, false);
    }
    for x in &c.earth_tech_tracks {
        add(&x.id, &x.name, false);
    }
    for x in crate::content::AXES {
        add(x, &format!("{x}s"), false);
    }
    for (id, name) in crate::program_text::parts() {
        add(id, name, false);
    }
    for x in &c.chorus_tech {
        add(&x.id, &x.name, false);
    }
    things.retain(|n| !n.words.is_empty());
    let count = |s: &str| s.split(' ').count();
    let longest = verbs.iter().map(|v| count(v)).chain(things.iter().map(|n| count(&n.words))).max().unwrap_or(1);
    Vocab { verbs, things, longest }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lex {
    Word,
    /// A quoted text, saved program or talent setup: one color, its words never matched.
    Quoted,
    /// A shape's slot, `<building>`.
    Slot,
    /// A comparison or sum sign, a bracket.
    Sign,
}

struct Word {
    from: usize,
    to: usize,
    raw: String,
    /// Lowercase, a typed minus sign as `-`.
    low: String,
    lex: Lex,
}

/// The characters that end a word and stand alone.
/// (420) A comma too: `focus industry, society` names each track.
const SIGNS: [char; 10] = ['<', '>', '=', '≥', '≤', '+', '[', ']', '|', ','];

/// (607) On an `X = ...` line alone, `*` and `/` too: elsewhere a `*` ends a repeat count (`4*`).
const PRODUCT_SIGNS: [char; 2] = ['*', '/'];

fn lex(line: &str) -> Vec<Word> {
    let set = line.split_once('=').map(|(x, _)| x.trim()).filter(|x| well_formed(x));
    let sign = |c: char| SIGNS.contains(&c) || (set.is_some() && PRODUCT_SIGNS.contains(&c));
    // (618) A minus is a sign only right after the line's own variable (`X=X-3`): elsewhere it may be
    // part of a name (`helium-3`) or a number (`X = -3`).
    let minus = |c: char| matches!(c, '-' | '\u{2212}');
    let mut at = 0usize;
    let cs: Vec<(usize, char)> = line
        .chars()
        .map(|c| {
            let p = at;
            at += c.len_utf16();
            (p, c)
        })
        .collect();
    let end = at;
    let pos = |k: usize| cs.get(k).map_or(end, |x| x.0);
    let ch = |k: usize| cs.get(k).map(|x| x.1);
    let mut out: Vec<Word> = Vec::new();
    let mut k = 0;
    while let Some(c) = ch(k) {
        if c.is_whitespace() {
            k += 1;
            continue;
        }
        let start = k;

        // A slot: `<` then letters, spaces and `|` up to its `>` (`<N | all>`).
        let slot = (c == '<' && ch(k + 1).is_some_and(|x| x.is_ascii_alphabetic()))
            .then(|| {
                let mut j = k + 1;
                while let Some(x) = ch(j) {
                    if x == '>' {
                        return Some(j);
                    }
                    if !(x.is_ascii_alphabetic() || matches!(x, ' ' | '|' | '_' | '%')) {
                        return None;
                    }
                    j += 1;
                }
                None
            })
            .flatten();
        let lex = if QUOTES.contains(&c) {
            k += 1;
            while ch(k).is_some_and(|x| !QUOTES.contains(&x)) {
                k += 1;
            }
            k = (k + 1).min(cs.len());
            Lex::Quoted
        } else if let Some(j) = slot {
            k = j + 1;
            Lex::Slot
        } else if c == '+'
            && ch(k + 1).is_some_and(|x| x.is_ascii_digit())
            && (k == 0 || ch(k - 1).is_some_and(char::is_whitespace))
        {
            // Part of a name: "Ice Extractors +25%".
            k += 1;
            while ch(k).is_some_and(|x| x.is_ascii_digit() || x == '.' || x == '%') {
                k += 1;
            }
            // 663: `X = X +5k`.
            if ch(k).is_some_and(|x| matches!(x.to_ascii_lowercase(), 'k' | 'm' | 'b'))
                && !ch(k + 1).is_some_and(|x| x.is_alphanumeric())
            {
                k += 1;
            }
            Lex::Word
        } else if minus(c) && out.last().is_some_and(|w| w.to == pos(k) && Some(w.raw.as_str()) == set) {
            k += 1;
            Lex::Sign
        } else if sign(c) {
            k += 1;
            if matches!(c, '<' | '>' | '=') && ch(k) == Some('=') {
                k += 1;
            }
            Lex::Sign
        } else {
            let named = |k: usize| set.is_some_and(|x| cs[start..k].iter().map(|c| c.1).eq(x.chars()));
            while ch(k)
                .is_some_and(|x| !x.is_whitespace() && !sign(x) && !QUOTES.contains(&x) && !(minus(x) && named(k)))
            {
                k += 1;
            }
            // (493) A name's own percent sign apart (`LOW%`, `energy%`), but not a shape's `N%`.
            if c.is_ascii_alphabetic() && k > start + 1 && ch(k - 1) == Some('%') && (c != 'N' || k > start + 2) {
                k -= 1;
            }
            Lex::Word
        };
        let raw: String = cs[start..k].iter().map(|x| x.1).collect();
        out.push(Word { from: pos(start), to: pos(k), low: raw.replace('\u{2212}', "-").to_lowercase(), raw, lex });
    }
    out
}

/// A number as a line writes one: `3000`, `0.5`, `-3`, `20%`, a repeat count `4x`, (663) short `1.5M`, or a
/// shape's `N` (`N%`, `Nx`; `NX` is a variable's name).
fn is_number(raw: &str) -> bool {
    if raw == "NX" {
        return false;
    }
    let s = raw.strip_suffix(['%', 'x', 'X', '×', '*']).unwrap_or(raw);
    if s == "N" || raw == "%" {
        return true;
    }
    let s = s.strip_prefix(['-', '\u{2212}', '+']).unwrap_or(s);
    if !raw.ends_with('%') && is_short(s) {
        return true;
    }
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.') && s.chars().any(|c| c.is_ascii_digit())
}

/// An ALL-CAPS name a variable may take, a repeat count's `x` after it allowed (`BATCHx`).
fn is_variable(raw: &str) -> bool {
    let stem = count_stem(raw);
    well_formed(stem) && not_a_game_word(stem)
}

/// The words `ws[i..i + n]` as one phrase, or `None` when one of them isn't a plain word.
fn phrase(ws: &[Word], i: usize, n: usize) -> Option<String> {
    let part = ws.get(i..i + n)?;
    part.iter().all(|w| w.lex == Lex::Word).then(|| part.iter().map(|w| w.low.as_str()).collect::<Vec<_>>().join(" "))
}

/// The longest phrase from `i` that `hit` takes: its word count and what `hit` gave.
fn longest<T>(v: &Vocab, ws: &[Word], i: usize, hit: impl Fn(&str) -> Option<T>) -> Option<(usize, T)> {
    (1..=v.longest.min(ws.len().saturating_sub(i)))
        .rev()
        .find_map(|n| phrase(ws, i, n).and_then(|p| hit(&p)).map(|t| (n, t)))
}

/// (442) `ws[i]` is `this` where a line names a tab: the last word of a `load ... into this`,
/// or right after `assign processors` or (509) a comma on its line (the parser's `tab this` too).
fn names_this_tab(ws: &[Word], i: usize) -> bool {
    let low = |k: usize| ws.get(k).filter(|w| w.lex == Lex::Word).map(|w| w.low.as_str());
    if i == 0 || low(i) != Some(crate::state::THIS_TAB) {
        return false;
    }
    let before = if i > 1 && matches!(low(i - 1), Some("tab")) { i - 2 } else { i - 1 };
    match (low(0), low(before)) {
        (Some("load"), Some("into")) => i + 1 == ws.len(),
        (Some("assign"), Some("processors")) => true,
        (Some("assign"), None) => low(1) == Some("processors") && ws[before].raw == ",",
        _ => false,
    }
}

fn line_tokens(v: &Vocab, line: &str) -> Vec<Token> {
    let tok = |from, to, kind, resource| Token { from, to, kind, resource };
    let lead: usize = line.chars().take_while(|c| c.is_whitespace()).map(char::len_utf16).sum();
    if line.trim_start().starts_with('#') {
        let len: usize = line.trim_end().chars().map(char::len_utf16).sum();
        return vec![tok(lead, len, "comment", None)];
    }
    if let Some(t) = inline_tokens(v, line) {
        return t;
    }
    // (492) A block line's colon, as its first word.
    if let Some(body) = line.trim_end().strip_suffix(':') {
        let first = body.split_whitespace().next().unwrap_or("").to_lowercase();
        if matches!(first.as_str(), "if" | "else" | "while" | "until") {
            let mut out = line_tokens(v, body);
            let at: usize = body.chars().map(char::len_utf16).sum();
            out.push(tok(at, at + 1, "control", None));
            return out;
        }
    }
    let ws = lex(line);
    let mut out = Vec::new();
    // A repeat count before a command (`4x`, `4 x`, `BATCH x`, `BATCHx`): the verb after it.
    let mut start = 0;
    if let Some(w) = ws.first().filter(|w| w.lex == Lex::Word && (is_number(&w.raw) || is_variable(&w.raw))) {
        let spaced = ws.get(1).is_some_and(|x| x.lex == Lex::Word && matches!(x.raw.as_str(), "x" | "X" | "×" | "*"));
        let counted =
            w.raw.len() > 1 && (w.raw.ends_with(['x', '×', '*']) || w.raw.ends_with('X') && is_number(&w.raw));
        if spaced {
            start = 2;
        } else if counted {
            start = 1;
        }
    }
    // 438: an `else if` line's condition too.
    let condition = ws.first().is_some_and(|w| w.low == "if" || w.low == "while")
        || phrase(&ws, 0, 2).is_some_and(|p| p == "else if");
    let mut i = 0;
    // 524: a `var` line's first word, (527) `timeline` or `forever` with it, but not a variable named
    // so (`VAR = 3`, `VAR x idle`).
    if let Some((life, _)) = crate::program_text::var_parts(line) {
        i = 1 + usize::from(life != crate::state::VarLife::Run);
        out.extend(ws[..i].iter().map(|w| tok(w.from, w.to, "verb", None)));
    }
    while let Some(w) = ws.get(i) {
        match w.lex {
            Lex::Quoted => {
                out.push(tok(w.from, w.to, "text", None));
                i += 1;
                continue;
            }
            Lex::Sign => {
                i += 1;
                continue;
            }
            Lex::Slot => {
                // `<comparison>` stands for a sign: plain, as the signs are.
                let inner = w.raw.trim_start_matches('<').trim_start();
                if inner != "comparison>" {
                    let n = inner.starts_with('N') && !inner[1..].starts_with(|c: char| c.is_ascii_alphabetic());
                    out.push(tok(w.from, w.to, if n { "number" } else { "thing" }, None));
                }
                i += 1;
                continue;
            }
            Lex::Word => {}
        }
        // 663: `RESERVE = 3000` sets a variable, whatever line its name would start.
        let sets = i == 0 && is_variable(&w.raw) && ws.get(1).is_some_and(|x| x.raw == "=");
        if i == start && !sets {
            let head = |p: &str| {
                (CONTROL.contains(&p) || v.verbs.iter().any(|x| x == p)).then(|| {
                    if CONTROL.contains(&p) {
                        "control"
                    } else {
                        "verb"
                    }
                })
            };
            if let Some((n, kind)) = longest(v, &ws, i, head) {
                out.push(tok(w.from, ws[i + n - 1].to, kind, None));
                i += n;
                continue;
            }
        }
        if condition && (w.low == "and" || w.low == "or") {
            out.push(tok(w.from, w.to, "control", None));
            i += 1;
            continue;
        }
        if names_this_tab(&ws, i) {
            out.push(tok(w.from, w.to, "thing", None));
            i += 1;
            continue;
        }
        if let Some((n, name)) = longest(v, &ws, i, |p| v.things.iter().find(|t| t.words == p)) {
            out.push(tok(w.from, ws[i + n - 1].to, "thing", name.resource.clone()));
            i += n;
            continue;
        }
        if is_number(&w.raw) {
            out.push(tok(w.from, w.to, "number", None));
        } else if is_variable(&w.raw) {
            out.push(tok(w.from, w.to, "variable", None));
        }
        i += 1;
    }
    out
}

/// (410) `load {<line>; <line>} into B`: `load` a verb and each line in the braces colored
/// as a line of its own (split at `;` outside quotes), a `this` after them as a tab (442); `None` for a line of another look.
fn inline_tokens(v: &Vocab, line: &str) -> Option<Vec<Token>> {
    let lead = line.len() - line.trim_start().len();
    let body = &line[lead..];
    body.get(..4).filter(|w| w.eq_ignore_ascii_case("load"))?;
    let open = lead + 4 + (body[4..].len() - body[4..].trim_start().len());
    if !line[open..].starts_with('{') {
        return None;
    }
    let close = line.rfind('}').filter(|&c| c > open).unwrap_or(line.len());
    let at = |b: usize| -> usize { line[..b].chars().map(char::len_utf16).sum() };
    let mut out = vec![Token { from: at(lead), to: at(lead + 4), kind: "verb", resource: None }];
    let piece = |from: usize, to: usize, out: &mut Vec<Token>| {
        let shift = at(from);
        out.extend(line_tokens(v, &line[from..to]).into_iter().map(|t| Token {
            from: t.from + shift,
            to: t.to + shift,
            ..t
        }));
    };
    for s in inline_spans(&line[open + 1..close]) {
        piece(open + 1 + s.start, open + 1 + s.end, &mut out);
    }
    let tail = lex(line.get(close + 1..).unwrap_or(""));
    if let [into, .., this] = tail.as_slice() {
        let word = tail.len() == 2 || (tail.len() == 3 && tail[1].low == "tab");
        // The list's shape too: its `<tab>` slot.
        if into.low == "into" && word && (this.low == crate::state::THIS_TAB || this.lex == Lex::Slot) {
            let shift = at(close + 1);
            out.push(Token { from: this.from + shift, to: this.to + shift, kind: "thing", resource: None });
        }
    }
    Some(out)
}

/// Each line of `text` (split at `\n`) as its colored spans, in order.
pub fn tokens(text: &str) -> Vec<Vec<Token>> {
    let v = vocab();
    text.split('\n').map(|l| line_tokens(&v, l)).collect()
}
