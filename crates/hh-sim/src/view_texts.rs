//! `hh-sim view-texts`: the texts the engine's view showed over played careers, a line each, sorted:
//! `scripts/engine_text.py` finds a real example of each sentence template among them. The careers
//! are the skilled player's, one an axis, their view read every [`EVERY`] days, with what the next
//! run would start with and what a program line for each building, research item and project waits
//! on (the view's sentences the page asks for apart). The skilled player researches no program logic
//! and writes no broken line, so every [`TRIED`]th read also plays a day on a copy with all research
//! done and each program of [`PROGRAMS`]. Texts that differ only in their digits are one: the first
//! is kept. After the line [`UNSEEN`]: how the view would word every event's condition, which it
//! shows only where one locks something. Display only.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::content::content;
use hh_core::rules::Rules;
use hh_core::{Action, Cheat, Config, Session};
use serde::Serialize;
use serde_json::Value;

use crate::agents;
use crate::career::{drive, Watch};
use crate::{read, Fail, BASELINE};

/// Days between two views read.
const EVERY: u64 = 40;
/// Reads between two that also try [`PROGRAMS`].
const TRIED: u64 = 10;
/// A line that doesn't read, one the stock is short for, one no cap holds, one that goes round, and
/// readings of what isn't shown.
const PROGRAMS: &[&str] = &[
    "dig a hole",
    "build Fusion Plant",
    "build Launch Pad",
    "while run day >= 0:",
    "if wave target Helium-3 = 1:\n    Idle",
];
/// The timelines each axis's career plays (the Nationalist's meets the arrival twice), and the day
/// it stops at the latest.
const TIMELINES: &[usize] = &[2, 1, 1];
const MAX_TICKS: u64 = 120_000;
const SEED: u64 = 507;

/// What follows it no career showed.
const UNSEEN: &str = "# words for a condition, not shown";

#[derive(Default)]
struct Reader {
    /// A text with its digits as `0`, and the first text that read so.
    texts: BTreeMap<String, String>,
    /// One program line for each thing that can be locked.
    lines: String,
    next: u64,
    reads: u64,
    timelines: usize,
}

impl Reader {
    fn keep(&mut self, v: &Value) {
        match v {
            Value::String(s) => {
                for line in s.lines().map(str::trim).filter(|l| l.contains(' ')) {
                    let shape = line.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
                    self.texts.entry(shape).or_insert_with(|| line.to_string());
                }
            }
            Value::Array(a) => a.iter().for_each(|x| self.keep(x)),
            Value::Object(o) => o.values().for_each(|x| self.keep(x)),
            _ => {}
        }
    }

    fn add(&mut self, x: &impl Serialize) {
        if let Ok(v) = serde_json::to_value(x) {
            self.keep(&v);
        }
    }

    fn try_programs(&mut self, s: &Session) {
        let research = Action::Cheat { cheat: Cheat::CompleteResearch };
        let kept = |id: &str| Action::Cheat { cheat: Cheat::KeptResearch { research: id.to_string() } };
        let logic: Vec<Action> = ["programming", "conditional_logic", "metaprogramming"].map(kept).to_vec();
        for text in PROGRAMS {
            // Once as the run stands (what isn't researched can't be read), once with all of it.
            for with in [logic.clone(), [&logic[..], std::slice::from_ref(&research)].concat()] {
                let mut t = s.fork();
                for a in &with {
                    let _ = t.apply(a);
                }
                let entries = hh_core::program_text::parse(&t.rules, &t.state, text).entries;
                // A copy a fall or a retirement holds takes no program: its view is read all the same.
                let _ = t.apply(&Action::SetProgram { program: 0, entries });
                t.advance(1);
                self.add(&t.rules.view(&t.state));
            }
        }
    }

    fn see(&mut self, s: &Session) {
        if s.state.tick < self.next {
            return;
        }
        self.next = s.state.tick + EVERY;
        self.add(&s.rules.view(&s.state));
        self.add(&hh_core::view::next_start(&s.rules, &s.state));
        let lines = std::mem::take(&mut self.lines);
        self.add(&hh_core::program_text::parse(&s.rules, &s.state, &lines));
        self.lines = lines;
        self.reads += 1;
        if self.reads.is_multiple_of(TRIED) {
            self.try_programs(s);
        }
    }
}

impl Watch for Reader {
    fn looked(&mut self, s: &Session, _applied: u32) {
        self.see(s);
    }
    fn done(&self, s: &Session) -> bool {
        s.state.saga.history.len() >= self.timelines
    }
}

pub fn run() -> Result<String, Fail> {
    let config = Config::from_json(&read(BASELINE)?).map_err(Fail::Input)?;
    let c = content();
    let mut lines = String::new();
    for name in c.buildings.iter().map(|b| format!("build {}", b.name)) {
        let _ = writeln!(lines, "{name}");
    }
    for name in c.research.iter().map(|x| format!("research {}", x.name)) {
        let _ = writeln!(lines, "{name}");
    }
    for name in c.projects.iter().map(|p| format!("fund {}", p.name)) {
        let _ = writeln!(lines, "{name}");
    }
    let mut w = Reader::default();
    let play = |axis: usize, timelines: usize| -> Result<Reader, String> {
        let mut s = Session::new(&config, SEED, None)?;
        let mut agent = agents::build(&agents::skilled(Some(axis)), SEED)?;
        let mut w = Reader { lines: lines.clone(), timelines, ..Reader::default() };
        w.see(&s);
        drive(&mut s, agent.as_mut(), MAX_TICKS, &mut w)?;
        Ok(w)
    };
    // A thread a career; joined in order, so the texts kept don't hang on which ends first.
    let played: Vec<Result<Reader, String>> = std::thread::scope(|on| {
        let play = &play;
        let runs: Vec<_> = TIMELINES.iter().enumerate().map(|(i, &n)| on.spawn(move || play(i + 1, n))).collect();
        runs.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("a career panicked".into()))).collect()
    });
    for r in played {
        for (shape, text) in r.map_err(Fail::Check)?.texts {
            w.texts.entry(shape).or_insert(text);
        }
    }
    let rules = Rules::new(&config).map_err(Fail::Check)?;
    let words = c.events.iter().flat_map(|e| hh_core::view::event_words(&rules, e));
    let mut out = String::new();
    for t in w.texts.values().map(String::as_str).chain([UNSEEN]) {
        let _ = writeln!(out, "{t}");
    }
    for t in words {
        let _ = writeln!(out, "{t}");
    }
    Ok(out)
}
