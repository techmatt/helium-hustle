//! (458) Random `until done:` programs against a second reading of the rules
//! (docs/rules/programs-blocks.md, *Else if*, *Loops*, *Continue and break*, *Until done*, *Skipped goals*): a model
//! written from the page walks the program as a tree and says which line takes each day; the
//! engine must take the same one. A block that ended early, or went round against the rule,
//! puts the two on different lines.

use super::support::{at, put_ok};
use super::{f, logic_open, open_meta, rules, set};
use crate::modules::programs::locked;
use crate::state::{Clause, Cmp, Condition, Entry, GameState, Join, Joined, LineOutcome as O, Op, Reading, Verb};
use crate::Rules;

/// A small generator (the tests' own: no game stream).
struct Rand(u64);

impl Rand {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// A line of the program by its number, and the blocks as a tree over those numbers.
enum Node {
    Line(usize),
    /// Each branch's line and body, then the `else`'s body, if any.
    Chain(Vec<(usize, Vec<Node>)>, Option<Vec<Node>>),
    While(usize, Vec<Node>),
    Until(usize, Vec<Node>),
}

struct Writer {
    rng: Rand,
    lines: Vec<Entry>,
}

impl Writer {
    fn put(&mut self, op: Op, depth: u8) -> usize {
        let mut e = Entry::new(op);
        e.depth = depth;
        self.lines.push(e);
        self.lines.len() - 1
    }

    fn clause(&mut self) -> Clause {
        let cmp = if self.rng.below(2) == 0 { Cmp::Gt } else { Cmp::Lt };
        match self.rng.below(8) {
            // The run number (1 here) stands still all run; Metaprogramming's.
            0 | 1 => Clause::new(Reading::RunNumber, cmp, f(["0", "1", "2"][self.rng.below(3) as usize])),
            // Never open here: the line is locked.
            2 => Clause::new(Reading::TechLevel { track: "industry".into() }, cmp, f("1")),
            _ => {
                let n = ["1", "3", "5", "7"][self.rng.below(4) as usize];
                Clause::new(Reading::Owned { building: "solar_panel".into() }, cmp, f(n))
            }
        }
    }

    fn condition(&mut self) -> Condition {
        let first = self.clause();
        let rest = (self.rng.below(3) == 0).then(|| {
            let join = if self.rng.below(2) == 0 { Join::And } else { Join::Or };
            Joined { join, clause: self.clause() }
        });
        Condition { first, rest }
    }

    fn body(&mut self, depth: u8) -> Vec<Node> {
        // Well under the most lines a program may hold.
        let n = if self.lines.len() > 60 { 0 } else { self.rng.below(4) };
        (0..n).map(|_| self.node(depth)).collect()
    }

    /// A loop's body: it ends on an `idle`, so no pass ends on a free line (which goes round
    /// the next day, on that day's numbers).
    fn looped(&mut self, depth: u8) -> Vec<Node> {
        let mut v = self.body(depth);
        v.push(Node::Line(self.put(Entry::command("idle", 1).op, depth)));
        v
    }

    fn node(&mut self, depth: u8) -> Node {
        if depth < 4 && self.rng.below(2) == 0 {
            return match self.rng.below(6) {
                0 => {
                    let when = self.condition();
                    let l = self.put(Op::While { when }, depth);
                    Node::While(l, self.looped(depth + 1))
                }
                1 | 2 => {
                    let l = self.put(Op::UntilDone {}, depth);
                    Node::Until(l, self.looped(depth + 1))
                }
                _ => {
                    let mut branches = Vec::new();
                    for i in 0..1 + self.rng.below(3) {
                        let when = self.condition();
                        let l = self.put(if i == 0 { Op::If { when } } else { Op::ElseIf { when } }, depth);
                        let mut b = self.body(depth + 1);
                        // Under an `if` alone, whose check takes a day: no pass is all free lines.
                        if self.rng.below(4) == 0 {
                            let op = if self.rng.below(2) == 0 { Op::Continue {} } else { Op::Break {} };
                            b.push(Node::Line(self.put(op, depth + 1)));
                        }
                        branches.push((l, b));
                    }
                    let last = (self.rng.below(3) == 0).then(|| {
                        self.put(Op::Else {}, depth);
                        self.body(depth + 1)
                    });
                    Node::Chain(branches, last)
                }
            };
        }
        let n = self.rng.below(3) as u32;
        let op = match self.rng.below(9) {
            0 => Entry::command("idle", 1 + n).op,
            1 => Entry::command("cloud_compute", 1 + n).op,
            2 | 3 => Op::Build { building: "solar_panel".into(), up_to: Some(2 + 2 * n) },
            4 => Op::Build { building: "solar_panel".into(), up_to: None },
            // Not open here: locked.
            5 => Op::Build { building: "launch_pad".into(), up_to: Some(1) },
            6 => Op::Breakpoint {},
            7 => Op::Act { verb: Verb::Research, target: Some("basic_blueprints".into()), tab: None, amount: None },
            _ => Op::Note { text: "a note".into() },
        };
        Node::Line(self.put(op, depth))
    }
}

/// Why the walk left a body before its end.
enum Out {
    /// The days asked for are played.
    Over,
    /// The `while` at this line turned false.
    Leave(usize),
    /// A `continue`, or a `break`, for the innermost loop.
    Continue,
    Break,
}

type Walk = Result<(), Out>;

struct Model<'a> {
    r: &'a Rules,
    g: GameState,
    rng: Rand,
    /// Each `while` the walk is in, outermost first.
    whiles: Vec<usize>,
    /// Each `until done` it is in: whether this pass had a line not done.
    passes: Vec<bool>,
    days: u32,
    ends: u32,
    rounds: u32,
    /// `continue` and `break` lines taken.
    jumps: u32,
}

impl Model<'_> {
    fn op(&self, l: usize) -> Op {
        self.g.run.programs[0].entries[l].op.clone()
    }

    fn free(&self, l: usize) -> bool {
        let e = &self.g.run.programs[0].entries[l];
        matches!(e.op, Op::Note { .. } | Op::Breakpoint {}) || locked(self.r, &self.g, e).is_some()
    }

    /// Line `l` takes the day: the engine must play it.
    fn day(&mut self, l: usize) -> Result<O, Out> {
        if self.days == 0 {
            return Err(Out::Over);
        }
        self.days -= 1;
        // Rich or broke, with energy or without: a line runs, fails or is skipped by turns.
        for (res, much) in [("credits", "1000000"), ("energy", "100"), ("science", "5000")] {
            let v = if self.rng.below(3) == 0 { "0" } else { much };
            set(&mut self.g, res, v);
        }
        set(&mut self.g, "land", "1000");
        self.r.advance(&mut self.g, 1);
        let text = || crate::program_text::to_text(&self.g.run.programs[0].entries);
        match self.g.run.today.lines.get(&0).and_then(|t| t.get(&(l as u32))) {
            Some(o) if *o != O::Jumped => Ok(*o),
            o => panic!(
                "day {}: line {} was due and read {o:?}, the pointer at {}, in\n{}",
                self.g.run.day,
                l + 1,
                at(&self.g) + 1,
                text()
            ),
        }
    }

    fn owned(&self) -> u32 {
        self.g.owned("solar_panel")
    }

    fn clause(&self, c: &Clause) -> bool {
        let v = match &c.reading {
            Reading::RunNumber => 1,
            Reading::Owned { .. } => i64::from(self.owned()),
            other => unreachable!("{other:?} is locked"),
        };
        match c.cmp {
            Cmp::Gt => crate::Fx::from_int(v) > c.value,
            _ => crate::Fx::from_int(v) < c.value,
        }
    }

    fn holds(&self, l: usize) -> bool {
        let (Op::If { when } | Op::ElseIf { when } | Op::While { when }) = self.op(l) else { unreachable!() };
        match &when.rest {
            None => self.clause(&when.first),
            Some(j) if j.join == Join::And => self.clause(&when.first) && self.clause(&j.clause),
            Some(j) => self.clause(&when.first) || self.clause(&j.clause),
        }
    }

    /// "The run and timeline numbers never turn during a run."
    fn may_turn(&self, l: usize) -> bool {
        let (Op::If { when } | Op::ElseIf { when }) = self.op(l) else { unreachable!() };
        let run = |c: &Clause| c.reading == Reading::RunNumber;
        let all: Vec<&Clause> = std::iter::once(&when.first).chain(when.rest.as_ref().map(|j| &j.clause)).collect();
        if all.iter().all(|c| run(c)) {
            return false;
        }
        let or = when.rest.as_ref().is_some_and(|j| j.join == Join::Or);
        or || all.iter().all(|c| !run(c) || self.clause(c))
    }

    /// A goal, read without running the line; none for a line without one.
    fn goal(&self, l: usize) -> Option<bool> {
        match self.op(l) {
            Op::Build { up_to: Some(n), building } => Some(self.g.owned(&building) >= n),
            Op::Act { verb: Verb::Research, target: Some(item), .. } => Some(self.g.run.research.contains(&item)),
            _ => None,
        }
    }

    /// A skipped body has an unmet goal, one a `continue` or `break` wouldn't pass over.
    fn unmet(&self, body: &[Node]) -> bool {
        self.goals(body) == Err(true)
    }

    /// Reads a skipped body: `Err(true)` at an unmet goal, `Err(false)` at a jump out of it.
    fn goals(&self, body: &[Node]) -> Result<(), bool> {
        let found = |unmet: bool| if unmet { Err(true) } else { Ok(()) };
        body.iter().try_for_each(|n| match n {
            Node::Line(l) if matches!(self.op(*l), Op::Continue {} | Op::Break {}) => Err(false),
            Node::Line(l) => found(!self.free(*l) && self.goal(*l) == Some(false)),
            Node::Until(l, b) => found(!self.free(*l) && self.unmet(b)),
            Node::While(l, b) => found(!self.free(*l) && self.holds(*l) && self.unmet(b)),
            Node::Chain(branches, last) => {
                let open = branches.iter().take_while(|(l, _)| !self.free(*l)).count();
                match branches[..open].iter().find(|(l, _)| self.holds(*l)) {
                    Some((_, b)) => self.goals(b),
                    None if open == branches.len() && last.is_some() => self.goals(last.as_ref().unwrap()),
                    None => found(branches[..open].iter().any(|(l, b)| self.may_turn(*l) && self.unmet(b))),
                }
            }
        })
    }

    fn not_done(&mut self) {
        self.passes.iter_mut().for_each(|p| *p = true);
    }

    /// After a day's line each `while` around it is checked, outermost first.
    fn check(&self) -> Walk {
        match self.whiles.iter().find(|&&w| !self.holds(w)) {
            Some(&w) => Err(Out::Leave(w)),
            None => Ok(()),
        }
    }

    fn body(&mut self, body: &[Node]) -> Walk {
        body.iter().try_for_each(|n| self.node(n))
    }

    fn node(&mut self, n: &Node) -> Walk {
        match n {
            Node::Line(l) if self.free(*l) => Ok(()),
            Node::Line(l) if self.op(*l) == Op::Continue {} => Err(Out::Continue),
            Node::Line(l) if self.op(*l) == Op::Break {} => Err(Out::Break),
            Node::Line(l) => {
                let count = if let Op::Command { count, .. } = self.op(*l) { count } else { 1 };
                for _ in 0..count {
                    let o = self.day(*l)?;
                    let failed = o == O::Failed;
                    if matches!(o, O::Failed | O::Skipped) || self.goal(*l) == Some(false) {
                        self.not_done();
                    }
                    self.check()?;
                    // In an `until done` a failure moves on, an `Nx` line's too.
                    if failed && !self.passes.is_empty() {
                        break;
                    }
                }
                Ok(())
            }
            Node::Chain(branches, last) => {
                for (i, (l, b)) in branches.iter().enumerate() {
                    if self.free(*l) {
                        // Locked: the rest of the chain goes with it; the false ones above count.
                        if branches[..i].iter().any(|(l, b)| self.may_turn(*l) && self.unmet(b)) {
                            self.not_done();
                        }
                        return Ok(());
                    }
                    self.day(*l)?;
                    if self.holds(*l) {
                        self.check()?;
                        return self.body(b);
                    }
                    if i + 1 == branches.len()
                        && last.is_none()
                        && branches.iter().any(|(l, b)| self.may_turn(*l) && self.unmet(b))
                    {
                        self.not_done();
                    }
                    self.check()?;
                }
                last.as_ref().map_or(Ok(()), |b| self.body(b))
            }
            Node::While(l, b) => {
                if self.free(*l) {
                    return Ok(());
                }
                self.day(*l)?;
                self.check()?;
                if !self.holds(*l) {
                    return Ok(());
                }
                self.whiles.push(*l);
                let depth = self.passes.len();
                let left = loop {
                    match self.body(b) {
                        Ok(()) => {}
                        Err(Out::Continue) => self.jumps += 1,
                        Err(e) => break e,
                    }
                };
                self.whiles.pop();
                self.passes.truncate(depth);
                match left {
                    Out::Leave(w) if w == *l => Ok(()),
                    Out::Break => {
                        self.jumps += 1;
                        Ok(())
                    }
                    e => Err(e),
                }
            }
            Node::Until(l, b) => {
                if self.free(*l) {
                    return Ok(());
                }
                self.day(*l)?;
                self.check()?;
                self.passes.push(false);
                loop {
                    *self.passes.last_mut().unwrap() = false;
                    match self.body(b) {
                        Ok(()) => {}
                        Err(Out::Continue) => {
                            self.jumps += 1;
                            continue;
                        }
                        Err(Out::Break) => {
                            self.jumps += 1;
                            self.passes.pop();
                            return Ok(());
                        }
                        Err(e) => return Err(e),
                    }
                    if !self.passes.last().unwrap() {
                        break;
                    }
                    self.rounds += 1;
                }
                self.passes.pop();
                self.ends += 1;
                Ok(())
            }
        }
    }
}

/// The fast lane plays the first 150 of the 1,500 seeded programs, the slow lane the rest
/// (459: all of them took ~5 s of the fast lane).
#[test]
fn random_until_done_blocks_go_round_and_end_as_the_rules_say() {
    as_the_rules_say(1..=150);
}

#[test]
#[ignore = "slow lane: random until done programs 151-1500 (~5 s)"]
fn random_until_done_blocks_go_round_and_end_as_the_rules_say_2() {
    as_the_rules_say(151..=1500);
}

fn as_the_rules_say(seeds: std::ops::RangeInclusive<u64>) {
    let r = rules();
    let games = (seeds.end() - seeds.start() + 1) as u32;
    let (mut ends, mut rounds, mut jumps) = (0, 0, 0);
    for seed in seeds {
        let mut w = Writer { rng: Rand(seed), lines: Vec::new() };
        let block = w.put(Op::UntilDone {}, 0);
        let mut tree = vec![Node::Until(block, w.looped(1))];
        tree.push(Node::Line(w.put(Entry::command("idle", 1).op, 0)));
        let mut g = logic_open(&r);
        if seed % 3 > 0 {
            open_meta(&mut g);
        }
        g.run.events.insert("research_lab_built".into(), 0);
        put_ok(&r, &mut g, w.lines);
        let rng = Rand(seed ^ 77);
        let mut m = Model { r: &r, g, rng, whiles: vec![], passes: vec![], days: 60, ends: 0, rounds: 0, jumps: 0 };
        while m.body(&tree).is_ok() {}
        ends += m.ends;
        rounds += m.rounds;
        jumps += m.jumps;
    }
    // Both ways are met often enough to mean something.
    assert!(3 * ends > 4 * games && 3 * rounds > 4 * games, "{ends} ends, {rounds} rounds in {games} games");
    assert!(3 * jumps > games, "{jumps} jumps in {games} games");
}
