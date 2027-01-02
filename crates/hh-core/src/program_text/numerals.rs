//! A program line's numbers (663, Matt): plain, or short with `k`, `M` or `B` after them (`250k`, `1.5M`;
//! either case). Every number a line takes is read by [`numeral`] or [`whole_number`], and written by [`written`].

use crate::fx::Fx;

/// The short form's letters, the largest first, and how many zeros each stands for.
const SHORT: &[(char, usize)] = &[('B', 9), ('M', 6), ('k', 3)];

/// Why a percent takes no short form.
pub(crate) const SHORT_PERCENT: &str = "a percent is written out: k, M, and B don't go with %";

/// `s` without the short form's letter at its end, and the zeros that stands for (none: 0).
fn split_short(s: &str) -> (&str, usize) {
    let s = s.trim();
    let hit = SHORT
        .iter()
        .find_map(|(c, zeros)| Some((s.strip_suffix([*c, c.to_ascii_lowercase(), c.to_ascii_uppercase()])?, *zeros)));
    hit.unwrap_or((s, 0))
}

/// `digits` (`1.25`) times ten to the `zeros`, its point moved, so nothing is rounded.
fn shifted(digits: &str, zeros: usize) -> Option<String> {
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let all_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let body = whole.strip_prefix('-').unwrap_or(whole);
    if body.is_empty() || !all_digits(body) || !all_digits(part) || digits.ends_with('.') {
        return None;
    }
    let over = part.get(zeros..).unwrap_or("").trim_end_matches('0');
    let moved = format!("{whole}{:0<zeros$}", &part[..part.len().min(zeros)]);
    Some(if over.is_empty() { moved } else { format!("{moved}.{over}") })
}

/// `s` as a number, plain or short; `Err` says why it is none.
pub fn numeral(s: &str) -> Result<Fx, String> {
    let not = || format!("{s:?} isn't a number");
    let (digits, zeros) = split_short(s);
    let plain = if zeros == 0 { digits.to_string() } else { shifted(digits, zeros).ok_or_else(not)? };
    Fx::parse(&plain).map_err(|why| if why.ends_with("out of range") { too_large(s) } else { not() })
}

/// `s` as a whole number of things, from 0; `Err` says why it is none.
pub fn whole_number(s: &str) -> Result<u32, String> {
    let (digits, zeros) = split_short(s);
    // A plain one is digits alone: `3.0` is no count.
    let read = if zeros == 0 && digits.contains('.') { Err(String::new()) } else { numeral(s) };
    match read {
        Ok(v) if v.is_whole() && v >= Fx::ZERO => u32::try_from(v.floor_int()).map_err(|_| too_large(s)),
        Err(why) if why == too_large(s) => Err(why),
        _ => Err(format!("{s:?} isn't a whole number")),
    }
}

/// Whether `s` is written as a short number (`1k`, not `1000`).
pub(crate) fn is_short(s: &str) -> bool {
    split_short(s).1 > 0 && numeral(s).is_ok()
}

/// How the reason for a number past the range ends.
pub(super) const TOO_LARGE: &str = "is larger than a line's number can be";

fn too_large(s: &str) -> String {
    format!("{s:?} {TOO_LARGE}")
}

/// Why `s`, written as a number, is no count (`1.5`, `9B`); `None` for a count and for other words.
pub(crate) fn bad_count(s: &str) -> Option<String> {
    shifted(split_short(s).0, 0)?;
    whole_number(s).err()
}

/// A number as written: no trailing zeros ("20", "0.5", "-3").
pub fn number(v: Fx) -> String {
    let s = v.to_string();
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// A line's number as it is written: the shorter of its plain and its short form, plain on a tie, and never
/// rounded.
pub fn written(v: Fx) -> String {
    let plain = number(v);
    let (sign, digits) = plain.strip_prefix('-').map_or(("", plain.as_str()), |d| ("-", d));
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let mut best = plain.clone();
    for &(letter, zeros) in SHORT {
        if whole.len() <= zeros {
            continue;
        }
        let (head, tail) = whole.split_at(whole.len() - zeros);
        let tail = format!("{tail}{part}");
        let tail = tail.trim_end_matches('0');
        let point = if tail.is_empty() { "" } else { "." };
        let short = format!("{sign}{head}{point}{tail}{letter}");
        if short.len() < best.len() {
            best = short;
        }
    }
    best
}

/// [`written`] for a count.
pub fn written_count(n: u32) -> String {
    written(Fx::from_int(i64::from(n)))
}
