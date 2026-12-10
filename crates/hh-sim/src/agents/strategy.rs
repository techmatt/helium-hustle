//! Strategies (197; docs/strategies.md): what the expert plays, found offline by
//! `hh-sim strategy search` and stored in `configs/sim/strategies.json`. A strategy is a
//! run's choices at the level of lines and timing; the planner's model
//! (`planner/under.rs`) still works out every purchase. The player runs no rollouts.
//!
//! The ids a strategy names (commands, a good) are data the search found from content:
//! no code here or in the player names one.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The committed strategies, built in (the wasm autoplayer reads no files).
pub const PATH: &str = "configs/sim/strategies.json";
const BUILT_IN: &str = include_str!("../../../../configs/sim/strategies.json");

/// The start a career's own strategies are stored under: a new game, run by run.
pub const CAREER: &str = "career";

/// The start a career committed to ideology axis `axis` (1 Nationalist, 2 Humanist, 3
/// Rationalist) is stored under: [`CAREER`] for the first axis (and for no axis), else
/// `career_<axis>`. An axis pays its rank and holds boredom with other tools, so each has
/// its own strategies.
pub fn career_key(axis: Option<usize>) -> String {
    match axis.filter(|a| *a > 1).and_then(|a| hh_core::content::AXES.get(a - 1)) {
        Some(name) => format!("{CAREER}_{name}"),
        None => CAREER.to_string(),
    }
}

/// Whether a start's key is a career's (a new game), not a checkpoint's.
pub fn is_career(key: &str) -> bool {
    key == CAREER || key.strip_prefix(CAREER).is_some_and(|rest| rest.starts_with('_'))
}

/// One run's strategy.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strategy {
    /// The credit commands the spare processor steps may run (the best that can run is
    /// run; a command that spends nothing is always allowed). Unset: any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earn: Option<Vec<String>>,
    /// A good sold from the pads as a line of its own, promoted: its pad, its maker and
    /// the research that opens its Promote go on the critical path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub export: Option<String>,
    /// The export line comes before the goal's own payments, not after.
    #[serde(default)]
    pub export_first: bool,
    /// A goal that fits the run is hurried: a chain that only cuts the days it takes
    /// (more of what pays it in) is bought. Off: only what the goal can't move without,
    /// and the run's income pays the goal in.
    #[serde(default = "yes")]
    pub shortcuts: bool,
    /// While nothing is being bought and no goal still owes credits, the spare steps
    /// leave a command that adds boredom for the best that adds none: the run lasts
    /// longer on what its buildings make.
    #[serde(default)]
    pub rest: bool,
    /// A free research slot buys research something of this run showed (an event's
    /// research) that no run of the career has bought yet: bought once, it shows in every
    /// later run from the start (200; worth it only by what the runs after do with it,
    /// which the search's career score reads).
    #[serde(default, skip_serializing_if = "is_false")]
    pub learn: bool,
    /// The axis's boredom tool is used.
    #[serde(default = "yes")]
    pub tool: bool,
    /// Percent of the run's expected days before which nothing is paid into a project:
    /// everything goes to growth and research first.
    #[serde(default)]
    pub pay_from: u32,
    /// Growth patience: a purchase is made when the days to afford it plus the days it
    /// takes to pay back fit this percent of the run's days left.
    #[serde(default = "fit")]
    pub fit: u32,
    /// And when what it adds over the run's days left is at least this percent over its
    /// cost (0: anything that nets a credit).
    #[serde(default)]
    pub margin: u32,
    /// Processors bought ahead for the earning line: each try of the line asks for up to
    /// this many more.
    #[serde(default = "one")]
    pub procs: u32,
    /// Percent of the run's expected days from which, against a goal out of the run's
    /// reach, growth buys the chain that most raises the goal's least-paid cost by the
    /// run's end (199; 100: never, growth weighs credits alone).
    #[serde(default = "never", skip_serializing_if = "is_never")]
    pub goal_from: u32,
}

fn never() -> u32 {
    100
}

fn is_never(x: &u32) -> bool {
    *x >= 100
}

fn is_false(x: &bool) -> bool {
    !*x
}

fn yes() -> bool {
    true
}

fn one_axis() -> usize {
    1
}

fn fit() -> u32 {
    70
}

fn one() -> u32 {
    1
}

impl Default for Strategy {
    fn default() -> Self {
        Strategy {
            earn: None,
            export: None,
            export_first: false,
            shortcuts: yes(),
            rest: false,
            learn: false,
            tool: yes(),
            pay_from: 0,
            fit: fit(),
            margin: 0,
            procs: one(),
            goal_from: never(),
        }
    }
}

impl Strategy {
    /// The strategy as a line of play advice.
    pub fn label(&self) -> String {
        let earn = match &self.earn {
            None => "spare steps on the best credit command open".to_string(),
            Some(e) if e.is_empty() => "spare steps idle".to_string(),
            Some(e) => format!("spare steps only on {}", e.join(" or ")),
        };
        let export = match &self.export {
            Some(g) => {
                format!("; sell {g} promoted{}", if self.export_first { ", before paying the goal" } else { "" })
            }
            None => String::new(),
        };
        format!(
            "{earn}{}{export}{}; {}; {}; pay the goal from {}% of the run; buy what pays back within {}% of the days left and nets {}% over its cost; up to {} extra processor(s) a line{}",
            if self.rest { ", and on one that adds no boredom once credits have no use" } else { "" },
            if self.learn { "; buy research this run showed that no run has bought, for the runs after" } else { "" },
            if self.shortcuts { "hurry a goal that fits the run" } else { "buy nothing just to hurry the goal" },
            if self.tool { "boredom tool on" } else { "no boredom tool" },
            self.pay_from,
            self.fit,
            self.margin,
            self.procs,
            if self.goal_from < 100 { format!("; against a goal out of reach, buy what raises its least-paid cost from {}% of the run", self.goal_from) } else { String::new() }
        )
    }
}

/// What a search found for one start.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Found {
    /// The rules revision, and the config and content hashes, the search ran on: only
    /// another rules revision is stale (the hashes are a record).
    pub rules_revision: u32,
    pub config: String,
    /// What the start is, in words.
    pub start: String,
    /// The ideology axis the searched player was committed to (1: the Nationalist).
    #[serde(default = "one_axis")]
    pub axis: usize,
    /// The strategy by run number (a run without one plays the nearest earlier run's,
    /// else the first).
    pub runs: BTreeMap<u32, Strategy>,
    /// The search: its seeds, what it cost, and per run the best strategy of each line
    /// combination it tried (the ten best combinations) with its score on those seeds,
    /// best first: a balance read.
    #[serde(default)]
    pub seeds: Vec<u64>,
    #[serde(default)]
    pub evals: u64,
    #[serde(default)]
    pub seconds: u64,
    #[serde(default)]
    pub tried: BTreeMap<u32, Vec<Tried>>,
    /// Per run, what the found strategies researched and built on the search's seeds
    /// (each id with its count of seeds; 200).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub did: BTreeMap<u32, String>,
    /// The held-out guard's read when it was stored (206): the arc it reached on the
    /// guard's seeds beside the entry it replaced.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub held_out: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tried {
    pub strategy: String,
    pub score: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct File {
    #[serde(default)]
    pub note: String,
    pub starts: BTreeMap<String, Found>,
}

impl File {
    /// The error names no file: the caller knows which it read (204: a `--file F` that
    /// failed read "F: configs/sim/strategies.json: ...").
    pub fn parse(text: &str) -> Result<File, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }

    pub fn built_in() -> File {
        File::parse(BUILT_IN).expect("the built-in strategies parse")
    }

    /// The file on disk (native; one that does not parse is an error), else the built-in
    /// copy. A farm run reads its tree's copy (files.rs), as every worker does.
    pub fn read() -> Result<File, String> {
        if crate::files::current().is_some() {
            let text = crate::files::read(PATH)?;
            return File::parse(&text).map_err(|e| format!("{PATH}: {e}"));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(PATH);
            if let Ok(text) = std::fs::read_to_string(path) {
                return File::parse(&text).map_err(|e| format!("{PATH}: {e}"));
            }
        }
        Ok(File::built_in())
    }

    /// The expert's strategies for a career committed to `axis` (`agents::expert`): those
    /// stored for the axis ([`career_key`]), else the first axis's ([`CAREER`]), else none.
    pub fn career_runs(&self, axis: Option<usize>) -> BTreeMap<u32, Strategy> {
        self.starts
            .get(&career_key(axis))
            .or_else(|| self.starts.get(CAREER))
            .map(|f| f.runs.clone())
            .unwrap_or_default()
    }

    pub fn to_text(&self) -> String {
        let mut t = serde_json::to_string_pretty(self).expect("strategies serialize");
        t.push('\n');
        t
    }
}

/// The strategy for run `run` among `runs`: its own, else the nearest earlier run's, else
/// the first.
pub fn for_run(runs: &BTreeMap<u32, Strategy>, run: u32) -> Option<&Strategy> {
    runs.range(..=run).next_back().or_else(|| runs.iter().next()).map(|x| x.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_file_parses_and_a_run_finds_its_strategy() {
        let f = File::built_in();
        assert_eq!(File::parse(&f.to_text()).expect("round trip"), f);
        let mut runs = BTreeMap::new();
        runs.insert(2, Strategy { fit: 50, ..Strategy::default() });
        runs.insert(3, Strategy { fit: 90, ..Strategy::default() });
        assert_eq!(for_run(&runs, 1).map(|s| s.fit), Some(50));
        assert_eq!(for_run(&runs, 2).map(|s| s.fit), Some(50));
        assert_eq!(for_run(&runs, 7).map(|s| s.fit), Some(90));
        assert!(for_run(&BTreeMap::new(), 1).is_none());
    }
}
