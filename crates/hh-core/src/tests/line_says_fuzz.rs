//! (584) What the lines of random programs say of themselves as they run and are edited between
//! days: every sentence whole, the light, the row and the note giving one reason, and none that the
//! line above it can't have given (docs/rules/programs-results.md, *The reason*).

use super::support::{assign, own, put, Rand};
use super::{act_2_lines_open, rules, set};
use crate::program_text::{parse, to_text};
use crate::said::{Fill, Said};
use crate::state::{Entry, GameState, Op, ResultKind};
use crate::{Action, Rules};

const LINES: &[&str] = &[
    "idle",
    "2x idle",
    "sell cloud compute",
    "3x sell cloud compute",
    "buy ice",
    "3x buy ice",
    "5x buy regolith",
    "buy titanium",
    "3x promote helium-3",
    "build solar panel",
    "build solar panel up to 3",
    "build storage depot",
    "buy land",
    "buy land up to 60",
    "load pads",
    "2x load pads",
    "load pads titanium",
    "reserve credits 50",
    "reserve titanium 25%",
    "reserve off",
    "reserve on",
    "launch pads",
    "set pads titanium 3",
    "set pads all 2",
    "prioritize titanium",
    "run data center 1",
    "assign processors A 1, B 2",
    "assign processors B 3",
    "research cheapest",
    "fund cutter",
    "fund humanists",
    "2x dream",
    "overclock mining",
    "overclock factories",
    "set speed 3x",
    "load \"none\" into B",
    "load NEXT into B",
    "GOAL = \"max ideology\"",
    "COUNT = COUNT + 1",
    "COUNT = COUNT / 2",
    "continue",
    "breakpoint",
    "# a note",
    NONSENSE,
];
/// The one line that doesn't read.
const NONSENSE: &str = "nonsense here";
/// What every program declares first: a text, a saved program's name and a number.
const VARS: [&str; 3] = ["var GOAL = \"build ships\"", "var NEXT = \"none\"", "var COUNT = 1"];
const IFS: &[&str] = &[
    "credits > 50",
    "credits < 50",
    "run > 0",
    "energy > 1000",
    "ice > 10 and credits > 20",
    "GOAL = \"Build Ships\"",
    "COUNT > 2",
];

fn block(rng: &mut Rand, depth: usize, looped: bool, out: &mut Vec<String>) {
    let pad = "  ".repeat(depth);
    let pick = |rng: &mut Rand, list: &[&str]| list[rng.below(list.len() as u64) as usize].to_string();
    for _ in 0..1 + rng.below(3) {
        if depth < 3 && rng.below(5) < 2 {
            let kind = rng.below(4);
            let when = pick(rng, IFS);
            match kind {
                0 => out.push(format!("{pad}while {when}:")),
                1 => out.push(format!("{pad}until done:")),
                _ => out.push(format!("{pad}if {when}:")),
            }
            block(rng, depth + 1, looped || kind < 2, out);
            if kind > 1 {
                if rng.below(2) == 0 {
                    out.push(format!("{pad}else if {}:", pick(rng, IFS)));
                    block(rng, depth + 1, looped, out);
                }
                if rng.below(2) == 0 {
                    out.push(format!("{pad}else:"));
                    block(rng, depth + 1, looped, out);
                }
            }
        } else if looped && rng.below(9) == 0 {
            out.push(format!("{pad}break"));
        } else {
            out.push(format!("{pad}{}", pick(rng, LINES)));
        }
    }
}

/// Every row in `s`, itself included, with what fills it.
fn each(s: &Said, f: &mut impl FnMut(&Said)) {
    f(s);
    for v in s.vars.values() {
        if let Fill::Said(s) = v {
            each(s, f);
        }
    }
}

fn words(said: &[Said]) -> String {
    said.iter().map(Said::plain).collect::<Vec<_>>().join(". ")
}

/// One change to the lines, as the editors make it: a line gone, moved, new, or another in its place.
fn changed(r: &Rules, g: &GameState, rng: &mut Rand) -> (Vec<Entry>, Vec<Option<u32>>) {
    let old = &g.run.programs[0].entries;
    let mut lines: Vec<(Entry, Option<u32>)> =
        old.iter().enumerate().map(|(i, e)| (e.clone(), Some(i as u32))).collect();
    let k = rng.below(lines.len() as u64) as usize;
    let text = match rng.below(3) {
        0 => LINES[rng.below(LINES.len() as u64) as usize].to_string(),
        1 => format!("while {}:", IFS[rng.below(IFS.len() as u64) as usize]),
        _ => format!("if {}:", IFS[rng.below(IFS.len() as u64) as usize]),
    };
    let mut fresh = parse(r, g, &text).entries.remove(0);
    fresh.depth = lines[k].0.depth;
    match rng.below(4) {
        0 if lines.len() > 1 => {
            lines.remove(k);
        }
        1 => lines.insert(k, (fresh, None)),
        // Another line in its place: a picker in Blocks, or the line retyped in Text.
        2 => lines[k].0 = fresh,
        _ => {
            let x = lines.remove(k);
            let to = rng.below(lines.len() as u64 + 1) as usize;
            lines.insert(to, x);
        }
    }
    lines.into_iter().unzip()
}

fn check(r: &Rules, g: &GameState, what: &dyn Fn() -> String, bad: &mut Vec<String>) {
    let mut expect = |ok: bool, said: String| {
        if !ok && bad.len() < 40 {
            bad.push(said);
        }
    };
    let v = r.view(g);
    for (i, p) in v.programs.iter().enumerate() {
        let light = p.status.as_ref().map(|s| s.words()).unwrap_or_default();
        for (l, says) in p.says.iter().enumerate() {
            let at = || format!("program {i} line {}, {}", l + 1, what());
            let Some(says) = says else {
                expect(matches!(p.entries[l].op, Op::Note { .. }), format!("says nothing: {}", at()));
                continue;
            };
            let pass = words(&says.pass);
            let texts = says
                .pass
                .iter()
                .chain(says.note.iter().map(|n| &n.text))
                .chain(says.note.iter().flat_map(|n| &n.short));
            for s in texts {
                let plain = s.plain();
                expect(
                    !plain.contains('{') && !plain.contains("  ") && !plain.contains("()"),
                    format!("{plain:?}: {}", at()),
                );
                each(s, &mut |s| {
                    for (k, v) in &s.vars {
                        expect(
                            !matches!(v, Fill::Text(t) if t.is_empty()),
                            format!("{} has no {k} ({plain}): {}", s.row, at()),
                        );
                    }
                    // A line passed over names a block line that is there and could have done it.
                    let (Some(Fill::Text(word)), Some(Fill::Amount(n))) = (s.vars.get("word"), s.vars.get("n")) else {
                        return;
                    };
                    let by = &p.entries[n.floor_int() as usize - 1].op;
                    let named = match by {
                        Op::If { .. } => "if",
                        Op::ElseIf { .. } => "else if",
                        Op::Else {} => "else",
                        Op::While { .. } => "while",
                        Op::UntilDone {} => "until done",
                        Op::Continue {} => "continue",
                        Op::Break {} => "break",
                        _ => "",
                    };
                    let could: &[&str] = match s.row {
                        "line.jump_false" => &["if", "else if", "while"],
                        "line.jump_taken" => &["else", "else if"],
                        "line.jump_loop" => &["continue", "break"],
                        _ => &["if", "else if", "else", "while", "until done"],
                    };
                    expect(word == named && could.contains(&word.as_str()), format!("{plain}: {}", at()));
                });
            }
            // A result in trouble or in part says why, past naming the kind.
            if let (Some(res), None) = (&p.results[l], &p.locked[l]) {
                if matches!(res.kind, ResultKind::Failed | ResultKind::Partial) {
                    expect(pass.contains(": "), format!("no reason: {pass}: {}", at()));
                }
                // The note is the last run's trouble in the row's words.
                if let Some(n) = says.note.as_ref().filter(|_| p.kept[l].as_ref().is_some_and(|k| k.kind == res.kind)) {
                    let why = n.text.plain();
                    let why = why.split_once(": ").map_or(why.as_str(), |x| x.1).to_string();
                    expect(pass.contains(&why), format!("the row {pass:?}, its note {why:?}: {}", at()));
                }
            }
        }
        // The light names a line by its own words, and never one an `if`, a `while`, a `continue` or a
        // `break` passed over (587).
        expect(!light.contains(" was false") && !light.contains("passed over it"), format!("the light {light:?}"));
        if let Some((_, why)) =
            light.rsplit_once(": ").filter(|_| !light.contains("doesn't read") && !light.contains("looping"))
        {
            let said = p.says.iter().flatten().any(|s| words(&s.pass).contains(why));
            expect(said, format!("the light {light:?} says what no line does: {}", what()));
        }
    }
}

fn play(seeds: std::ops::Range<u64>) {
    let r = rules();
    let mut bad = Vec::new();
    for seed in seeds {
        let mut rng = Rand(seed * 6151 + 584);
        let mut text = VARS.map(String::from).to_vec();
        block(&mut rng, 0, false, &mut text);
        let mut g = act_2_lines_open(&r);
        own(&mut g, "data_center", 5);
        own(&mut g, "launch_pad", 2);
        let entries = parse(&r, &g, &text.join("\n")).entries;
        if entries.len() > 60 {
            continue;
        }
        put(&r, &mut g, entries).unwrap();
        assign(&r, &mut g, 0, 1 + rng.below(3) as u32);
        for day in 0..30 {
            set(&mut g, "credits", ["5", "30", "60", "300"][rng.below(4) as usize]);
            set(&mut g, "energy", ["1", "20", "60"][rng.below(3) as usize]);
            r.advance(&mut g, 1);
            let what = |g: &GameState, how: &str| {
                format!("seed {seed} day {day} {how}:\n{}", to_text(&g.run.programs[0].entries))
            };
            check(&r, &g, &|| what(&g, "played"), &mut bad);
            if rng.below(3) == 0 {
                let (entries, from) = changed(&r, &g, &mut rng);
                let was = to_text(&g.run.programs[0].entries);
                if r.apply(&mut g, &Action::EditProgram { program: 0, entries, from }).is_ok() {
                    // The text gives the same lines back.
                    let now = &g.run.programs[0].entries;
                    assert_eq!(&parse(&r, &g, &to_text(now)).entries, now, "seed {seed} day {day}");
                    check(&r, &g, &|| format!("{}\n--- was\n{was}", what(&g, "edited")), &mut bad);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} (at most 40 kept):\n{}", bad.len(), bad.join("\n\n"));
}

/// A line that stopped reading would leave its verb untested.
#[test]
fn every_line_but_one_reads() {
    let ifs = IFS.iter().map(|when| format!("if {when}:"));
    // (A comment is read by the editor's own path, not as an instruction.)
    let lines = LINES.iter().filter(|x| !x.starts_with('#')).map(|x| x.to_string());
    for line in lines.chain(VARS.map(String::from)).chain(ifs) {
        let read = crate::program_text::parse_line(&line);
        assert_eq!(read.is_ok(), line != NONSENSE, "{line}: {:?}", read.err());
    }
}

#[test]
fn random_programs_say_one_whole_reason() {
    play(0..15);
}

#[test]
#[ignore = "slow lane: random programs 15-399 of 400 (~30 s)"]
fn random_programs_say_one_whole_reason_2() {
    play(15..400);
}
