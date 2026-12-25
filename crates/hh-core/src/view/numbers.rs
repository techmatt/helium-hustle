//! Numbers as player-facing text (345: one home for the engine's display formatting; the
//! modifier labels and the effect sentences share it). Display only: no rule reads these.
//! A program line's number (`program_text::number`) is apart: it must parse back, so it
//! carries no separators.

use crate::fx::Fx;

/// An id as a label, its first letter capital ("nationalist" → "Nationalist").
pub(crate) fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// `x` with its trailing zeros trimmed ("1.5", "2", "0.002": every digit kept).
pub(crate) fn trimmed(x: Fx) -> String {
    let s = x.to_string();
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// `x` rounded to at most two decimals ("1.5", "0.33").
pub(crate) fn hundredths(x: Fx) -> String {
    trimmed(x.round_to(Fx::ONE.mul_ratio(1, 100)))
}

/// A whole number with thousands separators, "1,106" (a label's count).
pub(crate) fn grouped(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// A number in a sentence: its size, grouped, decimals trimmed ("2,000", "0.2"; the sign is
/// the sentence's words).
pub(crate) fn size_words(x: Fx) -> String {
    let s = x.to_string();
    let s = s.trim_start_matches('-');
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    let frac = frac.trim_end_matches('0');
    let whole = grouped(whole.parse().unwrap_or(0));
    if frac.is_empty() {
        whole
    } else {
        format!("{whole}.{frac}")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_label_count_is_grouped_by_thousands() {
        let g = super::grouped;
        assert_eq!(
            [g(0), g(12), g(999), g(1106), g(1_234_567), g(-4200)],
            ["0", "12", "999", "1,106", "1,234,567", "-4,200"]
        );
    }
}
