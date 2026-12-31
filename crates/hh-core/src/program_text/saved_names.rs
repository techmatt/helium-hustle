//! (620) The names a program's text loads saved programs and talent setups by, put as others in place: a
//! rename carried into the lines that load the entry (`programs::Rename`), and the click-to-fix of a
//! name nothing is saved under (`fix.rs`). Everything else in the text stays as it is typed.

use super::*;

/// What a name becomes, by its line's verb ([`Verb::LoadProgram`] or [`Verb::LoadTalents`]); `None`: it stays.
pub(crate) type NewName<'a> = &'a dyn Fn(Verb, &str) -> Option<String>;

/// Text line `line` with the quoted name its words load by put as `to` says, those of the `load`s in a
/// `load {...}` line's braces too; `None` where none changes, or the line with the new name in it would read
/// as another.
pub(crate) fn with_names(line: &str, to: NewName) -> Option<String> {
    if !line.contains(QUOTES) {
        return None;
    }
    let body = line.trim();
    let at = line.len() - line.trim_start().len();
    let (op, var) = parse_line(body).ok()?;
    let Op::Act { verb, target: Some(target), .. } = &op else {
        return None;
    };
    let (range, new) = match verb {
        Verb::LoadInline => {
            let range = body.find('{')? + 1..body.rfind('}')?;
            let new = code_with_names(&body[range.clone()], to)?;
            (range, new)
        }
        Verb::LoadProgram | Verb::LoadTalents => {
            let new = to(*verb, target)?;
            let (open, quote) = body.match_indices(QUOTES).next()?;
            (open + quote.len()..body.rfind(QUOTES)?, new)
        }
        _ => return None,
    };
    let renamed = format!("{}{new}{}", &body[..range.start], &body[range.end..]);
    let mut want = op.clone();
    if let (Op::Act { target: Some(t), .. }, false) = (&mut want, *verb == Verb::LoadInline) {
        *t = new;
    }
    let reads = parse_line(&renamed).is_ok_and(|(now, v)| v == var && (*verb == Verb::LoadInline || now == want));
    reads.then(|| format!("{}{renamed}{}", &line[..at], &line[at + body.len()..]))
}

/// [`with_names`] for the code in a `load {...}` line's braces.
pub(crate) fn code_with_names(code: &str, to: NewName) -> Option<String> {
    let mut changed = false;
    let mut put = |piece: &str| match with_names(piece, to) {
        Some(new) => {
            changed = true;
            new
        }
        None => piece.to_string(),
    };
    let new = inline_spans(code).into_iter().map(|s| put(&code[s])).collect::<Vec<_>>().join(";");
    (changed && inline_pieces(&new).len() == inline_pieces(code).len()).then_some(new)
}

/// [`with_names`] on every line of a program: a line kept as text goes by its words.
pub(crate) fn rename_lines(lines: &mut [Entry], to: NewName) {
    for e in lines {
        match &mut e.op {
            Op::Act { verb: verb @ (Verb::LoadProgram | Verb::LoadTalents), target: Some(name), .. } => {
                if let Some(new) = to(*verb, name) {
                    *name = new;
                }
            }
            Op::Act { verb: Verb::LoadInline, target: Some(code), .. } => {
                if let Some(new) = code_with_names(code, to) {
                    *code = new;
                }
            }
            Op::Unparsed { text } => {
                if let Some(new) = with_names(text, to) {
                    *text = new;
                }
            }
            _ => {}
        }
    }
}
