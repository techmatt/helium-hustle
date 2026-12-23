//! (446) Random block programs, checked against what must hold whatever the lines: an
//! `else if` chain plays as the `if` nested under an `else` it stands for, text gives the same
//! lines back, and a game reloaded from its JSON, or edited to the lines it already has, goes on
//! as it would have.

use super::support::{own, put};
use super::{f, logic_open, rules, set};
use crate::program_text::{parse, to_text};
use crate::state::{Clause, Cmp, Condition, Entry, GameState, LineOutcome as O, Op, Reading};
use crate::{Action, Rules};

/// A small generator (the tests' own: no game stream).
struct Rand(u64);

impl Rand {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// A program as a tree, written flat (`else if`) or nested (`else` / `if`).
enum Node {
    Line(Op),
    /// Branches with their conditions, then the `else`'s body, if any.
    Chain(Vec<(Condition, Vec<Node>)>, Option<Vec<Node>>),
    Loop(Op, Vec<Node>),
}

fn condition(rng: &mut Rand) -> Condition {
    let cmp = if rng.below(2) == 0 { Cmp::Gt } else { Cmp::Lt };
    // Now and then a reading not open yet (Metaprogramming's): the line is locked.
    let first = if rng.below(12) == 0 {
        Clause::new(Reading::RunNumber, cmp, f("0"))
    } else {
        Clause::new(Reading::Amount { resource: "credits".into() }, cmp, f(["20", "50", "80"][rng.below(3) as usize]))
    };
    Condition { first, rest: None }
}

/// `looped`: a loop is around it, so a `break` may stand there.
fn body(rng: &mut Rand, depth: u32, looped: bool) -> Vec<Node> {
    let n = rng.below(if depth == 0 { 4 } else { 3 }) + u64::from(depth == 0);
    (0..n).map(|_| node(rng, depth, looped)).collect()
}

fn node(rng: &mut Rand, depth: u32, looped: bool) -> Node {
    if depth < 3 && rng.below(5) < 2 {
        return match rng.below(5) {
            0 => Node::Loop(Op::While { when: condition(rng) }, body(rng, depth + 1, true)),
            1 => Node::Loop(Op::UntilDone {}, body(rng, depth + 1, true)),
            _ => {
                let n = 1 + rng.below(3);
                let branches = (0..n).map(|_| (condition(rng), body(rng, depth + 1, looped))).collect();
                Node::Chain(branches, (rng.below(2) == 0).then(|| body(rng, depth + 1, looped)))
            }
        };
    }
    let command = |c: &str, count: u64| Entry::command(c, count as u32).op;
    Node::Line(match rng.below(10) {
        0 => command("idle", 1 + rng.below(3)),
        1 => command("cloud_compute", 1 + rng.below(3)),
        // Past its cap or short of credits, by turns: done, partial and failed runs.
        2 => command("buy_ice", 1 + rng.below(2)),
        3 => Op::Build { building: "solar_panel".into(), up_to: Some(1 + rng.below(3) as u32) },
        4 => Op::Build { building: "solar_panel".into(), up_to: None },
        5 => Op::Note { text: "a note".into() },
        6 => Op::Breakpoint {},
        7 => Op::Continue {},
        8 if looped => Op::Break {},
        _ => Op::BuyLand { up_to: None },
    })
}

fn at(op: Op, depth: u8) -> Entry {
    let mut e = Entry::new(op);
    e.depth = depth;
    e
}

fn write(nodes: &[Node], depth: u8, nested: bool, out: &mut Vec<Entry>) {
    for n in nodes {
        match n {
            Node::Line(op) => out.push(at(op.clone(), depth)),
            Node::Loop(op, inner) => {
                out.push(at(op.clone(), depth));
                write(inner, depth + 1, nested, out);
            }
            Node::Chain(branches, last) => {
                let mut d = depth;
                for (i, (when, inner)) in branches.iter().enumerate() {
                    let when = when.clone();
                    if i == 0 {
                        out.push(at(Op::If { when }, d));
                    } else if nested {
                        out.push(at(Op::Else {}, d));
                        d += 1;
                        out.push(at(Op::If { when }, d));
                    } else {
                        out.push(at(Op::ElseIf { when }, d));
                    }
                    write(inner, d + 1, nested, out);
                }
                if let Some(inner) = last {
                    out.push(at(Op::Else {}, d));
                    write(inner, d + 1, nested, out);
                }
            }
        }
    }
}

/// Program 0's lines that took a day or failed locked today, by their place among the lines
/// both forms have (no `else`), an `else if` read as the `if` it stands for.
fn played(g: &GameState) -> Vec<(usize, O)> {
    let lines = super::outcomes(g);
    let of = g.run.programs[0].entries.iter().zip(lines).filter(|(e, _)| !matches!(e.op, Op::Else {}));
    of.enumerate().filter_map(|(i, (_, o))| o.filter(|o| *o != O::Jumped).map(|o| (i, o))).collect()
}

fn game(r: &Rules, processors: u32, lines: &[Entry]) -> GameState {
    let mut g = logic_open(r);
    own(&mut g, "data_center", processors);
    put(r, &mut g, lines.to_vec()).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors }).unwrap();
    g
}

/// The fast lane plays the first 40 of the 400 seeded programs, the slow lane the rest in
/// three parts that run side by side (459: all 400 took ~15 s of the fast lane).
#[test]
fn random_block_programs_play_alike_in_every_form() {
    play_alike(0..40);
}

#[test]
#[ignore = "slow lane: random block programs 40-159 of 400 (~4 s)"]
fn random_block_programs_play_alike_in_every_form_2() {
    play_alike(40..160);
}

#[test]
#[ignore = "slow lane: random block programs 160-279 of 400 (~4 s)"]
fn random_block_programs_play_alike_in_every_form_3() {
    play_alike(160..280);
}

#[test]
#[ignore = "slow lane: random block programs 280-399 of 400 (~4 s)"]
fn random_block_programs_play_alike_in_every_form_4() {
    play_alike(280..400);
}

fn play_alike(seeds: std::ops::Range<u64>) {
    let r = rules();
    for seed in seeds {
        let mut rng = Rand(seed * 7919 + 1);
        let tree = body(&mut rng, 0, false);
        let (mut flat, mut nested) = (Vec::new(), Vec::new());
        write(&tree, 0, false, &mut flat);
        write(&tree, 0, true, &mut nested);
        if flat.is_empty() || nested.len() > 128 {
            continue;
        }
        let processors = 1 + rng.below(3) as u32;
        let what = || format!("seed {seed}, {processors} processors:\n{}", to_text(&flat));

        // Text gives the same lines back.
        let mut a = game(&r, processors, &flat);
        let back = parse(&r, &a, &to_text(&flat)).entries;
        assert_eq!(back, flat, "{}", what());

        let mut b = game(&r, processors, &nested);
        // One reloaded every day, one edited every day to the lines it has.
        let mut reloaded = game(&r, processors, &flat);
        let mut edited = game(&r, processors, &flat);
        for day in 0..24 {
            let credits = ["5", "30", "60", "300"][rng.below(4) as usize];
            for g in [&mut a, &mut b, &mut reloaded, &mut edited] {
                set(g, "credits", credits);
                set(g, "energy", "60");
            }
            reloaded = GameState::from_json(&reloaded.to_json()).unwrap();
            let from = (0..flat.len() as u32).map(Some).collect();
            r.apply(&mut edited, &Action::EditProgram { program: 0, entries: flat.clone(), from }).unwrap();
            for g in [&mut a, &mut b, &mut reloaded, &mut edited] {
                r.advance(g, 1);
            }
            assert_eq!(played(&a), played(&b), "the nested form, day {day}, {}", what());
            assert_eq!(a.run.resources, b.run.resources, "the nested form, day {day}, {}", what());
            assert_eq!(a.fingerprint(), reloaded.fingerprint(), "reloaded, day {day}, {}", what());
            assert_eq!(played(&a), played(&edited), "edited, day {day}, {}", what());
            assert_eq!(a.run.programs[0].entry, edited.run.programs[0].entry, "edited, day {day}, {}", what());
        }
    }
}
