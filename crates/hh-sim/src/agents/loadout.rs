//! A loadout file: program tabs written as text, one line a program line, so a
//! sim player's programs are data, not strategy code (the `handsoff` player
//! loads `configs/sim/handsoff_loadout.txt`). The form (060's harness form):
//!
//! ```text
//! # a comment (anywhere after `#`)
//! seat: 1=all          # processors at a reset: tab=N or tab=all (`max` reads too), in order
//! [1]                  # Program 1's lines follow
//! if energy < 60% and credits > 20
//!   build solar_panel  # indented: in the body of the `if` above
//! 10x cloud_compute
//! ```
//!
//! The file's own parts are the `seat:` line, the `[N]` tab headers, `#` comments and
//! (328) variable lines, `RESERVE = 3000`: a program variable and its initial value, set
//! before the tabs load (anywhere in the file; a program line never has that form).
//! Each program line is read by the game's text form, `hh_core::program_text::parse_line`
//! (the text editor's), its nesting by indent through `program_text::Levels`: the
//! verbs, conditions and readings it takes are docs/rules/programs-text.md's and
//! docs/rules/programs-readings.md's, not listed here. A line it can't read is an
//! error, never a silent skip.

use hh_core::state::{Amount, Entry};

/// A parsed loadout: the reset's processor seats and each tab's lines
/// (tabs 0-based, in file order).
#[derive(Debug, Clone, PartialEq)]
pub struct Loadout {
    pub seat: Vec<(usize, Amount)>,
    pub programs: Vec<(usize, Vec<Entry>)>,
    /// (328) The program variables and their initial values, in file order.
    pub variables: Vec<(String, hh_core::Fx)>,
}

fn amount(s: &str) -> Result<Amount, String> {
    // (406) `max` reads too, `fund`'s word since 405; `all` is `assign processors`' word.
    if s == "max" || s == "all" {
        Ok(Amount::All)
    } else {
        s.parse::<u32>().map(Amount::N).map_err(|_| format!("bad amount {s:?}"))
    }
}

/// A 1-based tab number as a 0-based index.
fn tab(s: &str) -> Result<usize, String> {
    match s.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(n - 1),
        _ => Err(format!("bad tab {s:?}")),
    }
}

/// One line, read by the game's text form (`hh_core::program_text`, the text
/// editor's), so a loadout file reads as the editor would.
fn line(levels: &mut hh_core::program_text::Levels, text: &str) -> Result<Entry, String> {
    let (op, var) = hh_core::program_text::parse_line(text.trim())?;
    let depth = levels.depth(text).min(u8::MAX as usize) as u8;
    Ok(Entry { op, depth, var })
}

/// Reads a loadout file; an error names the line.
pub fn parse(text: &str) -> Result<Loadout, String> {
    let mut l = Loadout { seat: Vec::new(), programs: Vec::new(), variables: Vec::new() };
    let mut levels = hh_core::program_text::Levels::default();
    for (n, raw) in text.lines().enumerate() {
        let at = |e: String| format!("line {}: {e}", n + 1);
        let t = raw.split('#').next().unwrap_or("").trim_end();
        if t.trim().is_empty() {
            continue;
        }
        if let Some((name, v)) = hh_core::program_text::header(t) {
            match l.variables.iter_mut().find(|(n, _)| *n == name) {
                Some(x) => x.1 = v,
                None => l.variables.push((name, v)),
            }
        } else if let Some(s) = t.strip_prefix("seat:") {
            for kv in s.split_whitespace() {
                let (k, v) = kv.split_once('=').ok_or_else(|| at(format!("seat wants tab=N, got {kv:?}")))?;
                l.seat.push((tab(k).map_err(at)?, amount(v).map_err(at)?));
            }
        } else if t.starts_with('[') {
            let t = tab(t.trim_matches(|c| c == '[' || c == ']')).map_err(at)?;
            if l.programs.iter().any(|(x, _)| *x == t) {
                return Err(at(format!("tab {} twice", t + 1)));
            }
            l.programs.push((t, Vec::new()));
            levels = Default::default();
        } else {
            let p = l.programs.last_mut().ok_or_else(|| at("a line before any [tab]".to_string()))?;
            p.1.push(line(&mut levels, t).map_err(at)?);
        }
    }
    Ok(l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hh_core::state::{Cmp, Join, Op, Reading};

    #[test]
    fn it_reads_every_form() {
        let l = parse(
            "seat: 1=all 2=1 # c\n[2]\nif he3 > 10% or credits < 20\n  load pads\nlaunch pads he3\n\
             set pads he3 up to 1\nbuild smelter up to 2\nbuy land\nassign processors 3 all\nfund foundation_grant 3\n5x dream\nretire\n",
        )
        .unwrap();
        assert_eq!(l.seat, vec![(0, Amount::All), (1, Amount::N(1))]);
        let (t, e) = &l.programs[0];
        assert_eq!(*t, 1);
        assert_eq!(e.len(), 10);
        assert!(e[1].indented() && !e[2].indented());
        match &e[0].op {
            Op::If { when } => {
                assert_eq!(when.first.reading, Reading::Percent { resource: "he3".into() });
                let r = when.rest.as_ref().unwrap();
                assert_eq!((r.join, r.clause.cmp), (Join::Or, Cmp::Lt));
                assert_eq!(r.clause.reading, Reading::Amount { resource: "credits".into() });
            }
            o => panic!("{o:?}"),
        }
        assert_eq!(e[8].op, Op::Command { command: "dream".into(), target: None, count: 5, up_to_rank: None });
    }

    /// (328) Variable lines, and a variable where a number goes.
    #[test]
    fn it_reads_variables() {
        let l = parse("RESERVE = 3000\n[1]\nwhile credits < RESERVE\n  BATCH x cloud_compute\nBATCH = 4\n").unwrap();
        assert_eq!(
            l.variables,
            vec![("RESERVE".into(), hh_core::Fx::from_int(3000)), ("BATCH".into(), hh_core::Fx::from_int(4))]
        );
        let (_, e) = &l.programs[0];
        match &e[0].op {
            Op::While { when } => assert_eq!(when.first.var.as_deref(), Some("RESERVE")),
            o => panic!("{o:?}"),
        }
        assert_eq!(e[1].var.as_deref(), Some("BATCH"));
    }

    #[test]
    fn the_loadout_files_parse() {
        // The hands-off loadout and 060's write-up loadouts (README, *Rules
        // changes*: a grammar change converts them).
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let mut files = vec![format!("{root}/configs/sim/handsoff_loadout.txt")];
        for f in ["L1_compute_floor", "L2_short_chain", "L3_one_tab", "L4_two_tabs", "L5_dream_tab"] {
            files.push(format!("{root}/experiments/results/060_loadout_exploration/loadouts/{f}.txt"));
        }
        let mut n = 0;
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            let l = parse(&text).unwrap_or_else(|e| panic!("{f}: {e}"));
            n += l.programs.iter().map(|(_, e)| e.len()).sum::<usize>();
        }
        assert!(n > 100);
    }

    #[test]
    fn it_refuses_what_it_cannot_read() {
        for bad in [
            "build x",
            "[1]\nif energy 50%",
            "[1]\nbuild a up to many",
            "[0]",
            "[1]\n[1]",
            "seat: 1",
            "[1]\nif > 5",
            "[1]\nif energy per day < 0%",
            "[1]\nif energy above 5",
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }
}
