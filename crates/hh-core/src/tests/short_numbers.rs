//! (663) Short numbers on program lines: `k`, `M` and `B`.

use super::support::{everything_open, lines, red, var, Rand};
use super::{all_lines_open, f, rules};
use crate::program_highlight::tokens;
use crate::program_text::{numeral, parse, to_text, whole_number, written};
use crate::Fx;

#[test]
fn every_short_form_reads() {
    for (typed, n) in [
        ("1k", "1000"),
        ("1K", "1000"),
        ("1.5k", "1500"),
        ("250k", "250000"),
        ("1M", "1000000"),
        ("1m", "1000000"),
        ("0.5M", "500000"),
        ("1.25m", "1250000"),
        ("2B", "2000000000"),
        ("2b", "2000000000"),
        ("-3k", "-3000"),
        ("0k", "0"),
        ("0.0005k", "0.5"),
        ("1.123456789k", "1123.456789"),
        ("500", "500"),
        ("-2.5", "-2.5"),
    ] {
        assert_eq!(numeral(typed), Ok(f(n)), "{typed}");
    }
    for typed in ["k", "1kk", "1kM", "1.k", ".5k", "1e3", "1e3k", "1,000", "1 0k", "--1k", "1%", "", "K1", "1T"] {
        assert!(numeral(typed).is_err(), "{typed}");
    }
    for (typed, why) in [("9000000B", "larger"), ("99999999999999999999", "larger")] {
        assert!(numeral(typed).unwrap_err().contains(why), "{typed}");
    }
    assert_eq!(whole_number("1.5k"), Ok(1_500));
    for typed in ["1.5", "1.0001k", "-1k", "0.5"] {
        assert!(whole_number(typed).unwrap_err().contains("isn't a whole number"), "{typed}");
    }
    assert!(whole_number("9B").unwrap_err().contains("larger"));
}

/// The shorter of the two, plain on a tie, never rounded.
#[test]
fn a_number_is_written_the_shorter_way() {
    for (n, text) in [
        ("1000000", "1M"),
        ("1000", "1k"),
        ("1500", "1500"),
        ("1250", "1250"),
        ("10000", "10k"),
        ("15000", "15k"),
        ("15500", "15500"),
        ("250000", "250k"),
        ("1250000", "1.25M"),
        ("1234567", "1234567"),
        ("2000000000", "2B"),
        ("1500000000", "1.5B"),
        ("-1000", "-1k"),
        ("-1500", "-1500"),
        ("999", "999"),
        ("0", "0"),
        ("0.5", "0.5"),
        ("1000.5", "1000.5"),
        ("100", "100"),
    ] {
        assert_eq!(written(f(n)), text, "{n}");
    }
}

/// Bar 4: what is written reads back as the same number, and is never longer than the plain form.
#[test]
fn a_written_number_reads_back() {
    let mut rng = Rand(663);
    for i in 0..20_000u64 {
        let digits = rng.below(13) as u32;
        let mut n = rng.below(10u64.pow(digits) + 1) as i64;
        // Round ones, where the short forms are.
        let zeros = 10i64.pow(rng.below(8) as u32);
        n = n / zeros * zeros;
        let part = if i % 3 == 0 { rng.below(1_000_000) as i64 } else { 0 };
        let sign = if rng.below(4) == 0 { -1 } else { 1 };
        let v = Fx::from_int(sign * n) + Fx::EPSILON.mul_int(sign * part);
        let text = written(v);
        assert_eq!(numeral(&text), Ok(v), "{v}: {text}");
        assert!(text.len() <= crate::program_text::number(v).len(), "{v}: {text}");
    }
}

/// Every place a line takes a plain number, read short and written back by the rule; then read again.
#[test]
fn every_lines_number_takes_one() {
    let r = rules();
    let mut g = everything_open(&r, &[]);
    for id in ["cutter", "foundation_grant"] {
        g.career.unlocked.projects.insert(id.into());
    }
    var(&r, &mut g, "FLOOR", f("5"));
    for (typed, text) in [
        ("if credits < 1000000:\n  idle", "if credits < 1M:\n  idle"),
        ("if credits < 1M:\n  idle", "if credits < 1M:\n  idle"),
        ("while credits per day > -2k:\n  idle", "while credits per day > -2k:\n  idle"),
        ("if run day % 1k = 0:\n  idle", "if run day % 1k = 0:\n  idle"),
        ("if credits < FLOOR and science > 1.5K:\n  idle", "if credits < FLOOR and science > 1500:\n  idle"),
        ("fund foundation grant 250k", "fund foundation grant 250k"),
        ("fund cutter up to 1k", "fund cutter up to 1k"),
        ("reserve credits 1.5M", "reserve credits 1.5M"),
        ("build solar panel up to 1000", "build solar panel up to 1k"),
        ("buy land up to 2K", "buy land up to 2k"),
        ("run data center 1k", "run data center 1k"),
        ("set pads titanium 1k", "set pads titanium 1k"),
        ("research cheapest below 10k", "research cheapest below 10k"),
        ("1000x idle", "1kx idle"),
        ("1.5k x idle", "1500x idle"),
        ("FLOOR = 50k", "FLOOR = 50k"),
        ("FLOOR = FLOOR * 2k", "FLOOR = FLOOR * 2k"),
        ("FLOOR = FLOOR - 1m", "FLOOR = FLOOR - 1M"),
        ("var START = 20k", "var START = 20k"),
        ("SIZES = [1k, 2500, 3M]", "SIZES = [1k, 2500, 3M]"),
        ("fund humanists up to rank -1000", "fund humanists up to rank -1k"),
    ] {
        let p = parse(&r, &g, typed);
        let back = to_text(&p.entries);
        assert_eq!(back.trim_end(), text, "{:?}", p.lines);
        assert!(red(&r, &g, typed).is_none(), "{typed}: {:?}", p.lines);
        assert_eq!(parse(&r, &g, &back).entries, lines(&r, &g, text), "{typed}");
    }
    // Not with `%`, and a count is whole.
    for (typed, says) in [
        ("if energy < 1k%:\n  idle", "a percent is written out"),
        ("send science 1k%", "a percent is written out"),
        ("build solar panel up to 1.5", "whole number"),
        ("2.5x idle", "no command or verb"),
        ("if credits < 1e6:\n  idle", "1e6"),
        ("if credits < 99999999B:\n  idle", "larger"),
    ] {
        let why = red(&r, &g, typed).unwrap_or_else(|| panic!("{typed} reads"));
        assert!(why.contains(says), "{typed}: {why}");
    }
}

/// Text's colors take the letter into the number.
#[test]
fn a_short_number_is_colored_whole() {
    for (line, number) in [("if credits < 1.5M:", "1.5M"), ("reserve credits 50k", "50k"), ("1kx idle", "1kx")] {
        let spans = &tokens(line)[0];
        let at = line.find(number).unwrap();
        let hit = spans.iter().find(|t| t.from <= at && t.to > at).unwrap_or_else(|| panic!("{line}: {spans:?}"));
        assert!(hit.to >= at + number.trim_end_matches('x').len(), "{line}: {hit:?}");
    }
}

/// A variable's start value is written by the rule too, and a 0 reserve of nothing stays plain.
#[test]
fn a_variables_line_writes_short() {
    let r = rules();
    let g = all_lines_open(&r);
    let p = parse(&r, &g, "var BIG = 1000000\nif credits > BIG:\n  BIG = BIG + 0.5k");
    assert_eq!(to_text(&p.entries).trim_end(), "var BIG = 1M\nif credits > BIG:\n  BIG = BIG + 500");
}
