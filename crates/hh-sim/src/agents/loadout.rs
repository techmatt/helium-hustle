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
//! The file's own parts are the `seat:` line, the `[N]` tab headers and `#` comments.
//! Each program line, (524) a tab's `var` lines at its top among them, is read by the game's text
//! form, `hh_core::program_text::parse_line`
//! (the text editor's), its nesting by indent through `program_text::Levels`: the
//! verbs, conditions and readings it takes are docs/rules/programs-text.md's and
//! docs/rules/programs-readings.md's, not listed here. A line it can't read is an
//! error, never a silent skip.

use hh_core::modules::programs::lists::Lists;
use hh_core::modules::programs::variables;
use hh_core::state::{Amount, Entry, Op, VarType, VarValue};
use hh_core::Fx;

/// A parsed loadout: the reset's processor seats and each tab's lines
/// (tabs 0-based, in file order).
#[derive(Debug, Clone, PartialEq)]
pub struct Loadout {
    pub seat: Vec<(usize, Amount)>,
    pub programs: Vec<(usize, Vec<Entry>)>,
}

/// (524) Every `var` line of `entries` that declares `name` made to give another value (`--vars`, a
/// `var_<name>` knob), which `to` makes for the variable's type; whether there is one.
pub fn redeclare(
    entries: &mut [Entry],
    name: &str,
    to: impl Fn(VarType) -> Result<VarValue, String>,
) -> Result<bool, String> {
    let mut hit = false;
    for e in entries {
        if let Op::Var { name: n, value, .. } = &mut e.op {
            if n == name {
                *value = to(value.kind())?;
                hit = true;
            }
        }
    }
    Ok(hit)
}

/// (524) Why a program's `var` lines don't stand as the game reads them: one below another
/// instruction.
pub fn misplaced_var(entries: &[Entry]) -> Option<String> {
    let read = variables::var_lines(entries);
    entries.iter().enumerate().find_map(|(i, e)| match &e.op {
        Op::Var { name, .. } if read.iter().all(|v| v.line != i) => {
            Some(format!("var {name} stands below another instruction"))
        }
        _ => None,
    })
}

/// A value of type `kind` as `--vars` writes it.
pub fn value(kind: VarType, text: &str) -> Result<VarValue, String> {
    if kind == VarType::Number {
        return Fx::parse(text).map(VarValue::Number);
    }
    let id = hh_core::program_text::thing_named(text).filter(|id| variables::kind_of(id) == Some(kind));
    id.and_then(|id| VarValue::named(kind, &id)).ok_or_else(|| format!("no {} {text:?}", kind.word()))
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
    Ok(Entry { var, ..Entry::at(op, depth) })
}

/// Reads a loadout file; an error names the line.
pub fn parse(text: &str) -> Result<Loadout, String> {
    let mut l = Loadout { seat: Vec::new(), programs: Vec::new() };
    // The file line of each tab's entries, for an error found once the tab is whole.
    let mut from: Vec<Vec<usize>> = Vec::new();
    let mut levels = hh_core::program_text::Levels::default();
    for (n, raw) in text.lines().enumerate() {
        let at = |e: String| format!("line {}: {e}", n + 1);
        let t = raw.split('#').next().unwrap_or("").trim_end();
        if t.trim().is_empty() {
            continue;
        }
        if let Some(s) = t.strip_prefix("seat:") {
            for kv in s.split_whitespace() {
                let (k, v) = kv.split_once('=').ok_or_else(|| at(format!("seat wants tab=N, got {kv:?}")))?;
                l.seat.push((tab(k).map_err(at)?, amount(v).map_err(at)?));
            }
        } else if t.starts_with('[') {
            from.push(Vec::new());
            let t = tab(t.trim_matches(|c| c == '[' || c == ']')).map_err(at)?;
            if l.programs.iter().any(|(x, _)| *x == t) {
                return Err(at(format!("tab {} twice", t + 1)));
            }
            l.programs.push((t, Vec::new()));
            levels = Default::default();
        } else {
            let p = l.programs.last_mut().ok_or_else(|| at("a line before any [tab]".to_string()))?;
            p.1.push(line(&mut levels, t).map_err(at)?);
            from.last_mut().expect("a tab's lines").push(n + 1);
        }
    }
    // 496: a list is checked against its whole tab.
    for ((t, entries), from) in l.programs.iter().zip(&from) {
        if let Some((i, why)) = Lists::of(entries).first_error(entries) {
            return Err(format!("line {}: {why}", from[i]));
        }
        if let Some(why) = misplaced_var(entries) {
            return Err(format!("tab {}: {why}", t + 1));
        }
    }
    Ok(l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hh_core::state::{Cmp, Join, Op, Reading};

    #[test]
    fn a_list_is_read_in_its_own_tab_only() {
        let list = "[1]\nvar GOAL = 0\nGOAL = NUMS[run number]\n\nNUMS = [1, 2]\n";
        assert_eq!(parse(list).unwrap().programs[0].1.len(), 3);
        let other = parse(&format!("{list}[2]\n# a note\nGOAL = NUMS[1]\n")).unwrap_err();
        assert!(other.starts_with("line 8: ") && other.contains("NUMS"), "{other}");
        let file = |text: &str| crate::handsfree::parse_program("p", text);
        assert!(file("NUMS = [1, 2]\nGOAL = NUMS[1]\n").is_ok());
        let other = file("# a note\nidle\nGOAL = NUMS[1]\n").err().unwrap();
        assert!(other.starts_with("p line 3: "), "{other}");
    }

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
        assert_eq!(e[8].op, Op::command("dream", None, 5));
    }

    /// (524) A tab's `var` lines at its top, and a variable where a number goes.
    #[test]
    fn it_reads_variables() {
        let l = parse(
            "[1]\nvar RESERVE = 3000 # kept\nvar GOOD = helium-3\nwhile credits < RESERVE\n  BATCH x cloud_compute\n\
             [2]\nvar BATCH = 4\n",
        )
        .unwrap();
        let (_, e) = &l.programs[0];
        let var = |name: &str, value| Op::Var { name: name.into(), value, life: Default::default() };
        assert_eq!(e[0].op, var("RESERVE", VarValue::Number(Fx::from_int(3000))));
        assert_eq!(e[1].op, var("GOOD", VarValue::named(VarType::Resource, "he3").unwrap()));
        assert_eq!(l.programs[1].1[0].op, var("BATCH", VarValue::Number(Fx::from_int(4))));
        match &e[2].op {
            Op::While { when } => assert_eq!(when.first.var.as_deref(), Some("RESERVE")),
            o => panic!("{o:?}"),
        }
        assert_eq!(e[3].var.as_deref(), Some("BATCH"));
        for bad in ["[1]\nvar x = 3", "[1]\nidle\nvar GOOD = 3", "var RESERVE = 3\n[1]", "[1]\n@var RESERVE = 3"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_loadout_files_parse() {
        // The hands-off loadout and 060's write-up loadouts (docs/rules-changes.md:
        // a changed line form edits them).
        let root = "../..";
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
