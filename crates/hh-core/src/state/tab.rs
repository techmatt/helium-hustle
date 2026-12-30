//! A program tab: its lines, where its pointer stands and what each line last did
//! (docs/rules/programs.md). The lines themselves: `state/program.rs`. Re-exported from `state`.

use super::*;

/// A program tab: a command queue, the processors assigned to it and its
/// instruction pointer (`entry`, and `step` days done on that entry, a repeated command
/// line's): it moves at most one costed line a day, which runs once per processor (430).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    #[serde(deserialize_with = "stored")]
    pub entries: Vec<Entry>,
    pub processors: u32,
    pub entry: u32,
    pub step: u32,
    /// Display only: per repeated command line (count over 1), its current or
    /// last pass, so the gutter shows each day of it. Cleared when the lines are set or
    /// loaded; an edit keeps the pass of a line the pointer stays on.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub repeats: BTreeMap<u32, Repeat>,
    /// (374) The `until done` lines whose current pass has had a line not done (failed,
    /// skipped, or its goal still unmet, one skipped by an `if` too: 456): at the body's end
    /// they go round again. Set
    /// afresh when the pointer reaches the block line and each time it goes round.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub unfinished: BTreeSet<u32>,
    /// (438) The `else if` line a false branch just sent the pointer to: reached with this
    /// naming it, the line is checked (its day); reached any other way it is passed free
    /// with its body. Every line the pointer visits takes it, so it never outlives the
    /// move that set it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub else_if: Option<u32>,
    /// (395) How the lines stand against the Library: a program's `load ... into` this tab
    /// never replaces unsaved lines ([`Program::unsaved`]).
    #[serde(default, skip_serializing_if = "is_default")]
    pub saved: Saved,
    /// (398) The page holds a Text draft of this tab not applied yet (`SetProgramDraft`):
    /// the engine never sees its lines, but the tab counts as unsaved while it stands.
    #[serde(default, skip_serializing_if = "is_default")]
    pub draft: bool,
    /// (402) The Library program the tab's lines came from or were last saved to: set by a
    /// Load (manual, startup or a program's `load`), Save and Save-as; cleared with its slot.
    /// The view labels the tab with it and Ctrl+S saves over it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<u32>,
    /// (410) The tab's lines came from an inline `load {...} into` line: no Library source
    /// (the label reads "Program B (inline)"); a Library load, Save or Save-as clears it.
    #[serde(default, skip_serializing_if = "is_default")]
    pub inline: bool,
    /// (443) The tab's clears that can still be undone (`UndoClear`), oldest first; a load
    /// that puts lines in the tab drops them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cleared: Vec<Cleared>,
    /// (549) Display only: the startup program did not load over this tab's unsaved edits at the
    /// run's start (`programs::load_startup`), so its light is yellow and says why while it has
    /// them. Gone once it has none ([`Program::settle_startup`]).
    #[serde(default, skip_serializing_if = "is_default")]
    pub startup_held: bool,
    /// (413) Display only, never saved and never compared: each line's last result this
    /// pass ([`LineResults`]).
    #[serde(skip)]
    pub results: LineResults,
}

/// (443) What an edit that emptied a tab took from it, for `UndoClear` to put back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cleared {
    #[serde(deserialize_with = "stored")]
    pub entries: Vec<Entry>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub saved: Saved,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<u32>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub inline: bool,
    /// (524) A key saves held up to rules revision 222, so those still load: read and dropped.
    #[serde(default, skip_serializing, deserialize_with = "dropped")]
    pub variables: (),
}

/// (413) A line's result this pass, in the editor's grip tint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultKind {
    /// It did its job (an `up to` line at its target included; a `pick` or `fund` waiting).
    Success,
    /// Some of its runs this pass did something and some failed or were skipped (a repeated
    /// command line's days, or 430 one day's runs on several processors).
    Partial,
    /// Neither done nor failed, as the tab's light counts it: an output would pass its cap,
    /// a pad line with no pad ready or short of energy or propellant (561), a `load` held back by unsaved edits.
    Skipped,
    /// Failed: unaffordable, locked, refused.
    Failed,
}

/// (413) One line's last result this pass: its kind, the outcome it came from, what it was
/// short of (a failure, or 561 a skipped pad line, that noted one) and why it is locked (a locked line passed over).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineResult {
    pub kind: ResultKind,
    pub outcome: LineOutcome,
    pub short: Option<Short>,
    pub locked: Option<String>,
    /// (468) Why its last failed run failed, as the player reads it, where the engine has a
    /// reason besides `short`; for a `load` held back (442), the tab whose edits held it; for a
    /// one-resource `fund` line that is done (470), that an `up to N` had ended the funding;
    /// for a `set pads` line that did what it could (569), why its good is short of N.
    pub why: Option<String>,
    /// (430) Its runs this pass ([`Runs`]): a line runs once per processor each day it is lit.
    pub runs: Runs,
}

/// (430) A line's runs this pass, over every day the pointer stood on it (a line runs once
/// per processor running on its program that day): how many it had and how each went.
/// Display only, as [`LineResults`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Runs {
    /// Runs it had (a line done at its target stops the day's runs there).
    pub runs: u32,
    /// Of those, the ones in full: ran, or done (`full` included).
    pub ok: u32,
    pub failed: u32,
    /// Neither: an output past its cap, no pad ready, a `load` held back.
    pub skipped: u32,
    /// (417) Of `ok`, a `buy`'s with its resource already full: done, nothing bought.
    pub full: u32,
    /// (561) Of `ok`, a `load pads ... above` line's at its reserve: done, nothing loaded.
    pub met: u32,
    /// The runs of its last day (the processors that ran it).
    pub per_day: u32,
}

impl Runs {
    /// Runs that did something: in full, and not a `buy` found full or a load at its reserve.
    pub fn did(&self) -> u32 {
        self.ok - self.full - self.met
    }

    /// The line's result from its runs: all in full, success (417: a `buy` that bought some
    /// and then found its resource full is partial, one that bought none a success); some
    /// that did something and some that failed or were skipped, partial; none that did,
    /// failed with any failure, else skipped.
    pub fn kind(&self) -> ResultKind {
        if self.failed == 0 && self.skipped == 0 {
            if self.full > 0 && self.did() > 0 {
                ResultKind::Partial
            } else {
                ResultKind::Success
            }
        } else if self.did() > 0 {
            ResultKind::Partial
        } else if self.failed > 0 {
            ResultKind::Failed
        } else {
            ResultKind::Skipped
        }
    }
}

/// (413) Display only: per line, its last result since the pointer last wrapped to the top
/// (`None`: not run this pass; block lines never have one, but 468 their last check in `passed`). The wrap marks them `stale` and
/// the next pass's first day clears them, so a finished pass shows whole while the pointer
/// waits at the top; setting, loading or restarting the lines clears them at once. Never
/// saved (`Program`'s `serde(skip)`) and equal to any other, so play, saves and
/// fingerprints never see it.
#[derive(Debug, Clone, Default)]
pub struct LineResults {
    pub lines: Vec<Option<LineResult>>,
    /// (468) Per line, what else the pass did at it, for the row's hover: a block line's last
    /// check, or [`LineOutcome::Jumped`] for a line passed over and not checked.
    pub passed: Vec<Option<LineOutcome>>,
    /// (543) Per line, the trouble of its last run (failed, partial, or skipped as its output
    /// would pass its cap or a `pick` or `fund` waits): the note shown beside it. Unlike
    /// `lines` it outlives the pass: only the line running again or passed over locked
    /// ([`LineResults::keep`]), an edit to it or fresh `LineResults` take it away.
    pub kept: Vec<Option<LineResult>>,
    pub stale: bool,
}

impl PartialEq for LineResults {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for LineResults {}

impl LineResults {
    /// Line `line`'s result now.
    pub fn get(&self, line: usize) -> Option<&LineResult> {
        self.lines.get(line).and_then(Option::as_ref)
    }

    pub fn set(&mut self, line: usize, result: LineResult) {
        if self.lines.len() <= line {
            self.lines.resize(line + 1, None);
        }
        self.lines[line] = Some(result);
    }

    /// (543) Line `line`'s kept trouble is now `result`.
    pub fn keep(&mut self, line: usize, result: Option<LineResult>) {
        if self.kept.len() <= line {
            self.kept.resize(line + 1, None);
        }
        self.kept[line] = result;
    }

    /// (468) Notes a block line's check, or a jump over a line (never over a check it had).
    pub fn pass(&mut self, line: usize, outcome: LineOutcome) {
        if self.passed.len() <= line {
            self.passed.resize(line + 1, None);
        }
        if outcome != LineOutcome::Jumped || self.passed[line].is_none() {
            self.passed[line] = Some(outcome);
        }
    }

    /// The pass is over: nothing has run in the next one yet. What is `kept` stays.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.passed.clear();
        self.stale = false;
    }
}

/// (416) Program lines a pointer passed today, (program, line), in the order passed (a line
/// passed again, again): `Today.breakpoints`, `held_loads` and (446) `failed_loads`,
/// `speeds` and `replaced`, which the page stops on (wasm `advance_run`). Display only, as [`LineResults`]: never saved (`Today`'s
/// `serde(skip)`) and equal to any other.
#[derive(Debug, Clone, Default)]
pub struct LinesPassed<T = (u32, u32)>(pub Vec<T>);

impl<T> PartialEq for LinesPassed<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> Eq for LinesPassed<T> {}

/// (395) A tab's lines against what was last loaded into it or saved from it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Saved {
    /// Nothing was ever loaded into the tab or saved from it: any lines are unsaved.
    #[default]
    Never,
    /// The lines are the ones last loaded or saved.
    Same,
    /// The lines were edited since; these are the ones last loaded or saved.
    Was(#[serde(deserialize_with = "stored")] Vec<Entry>),
}

/// (524) The first line past a program's `var` lines, which stand at its top with notes among them:
/// where its pointer starts, and comes back to past the last line. The program's length when it
/// has no other line: nothing runs.
pub fn top_of(entries: &[Entry]) -> usize {
    let head = entries.iter().take_while(|e| matches!(e.op, Op::Var { .. }) || e.op.is_text());
    head.enumerate().filter(|(_, e)| matches!(e.op, Op::Var { .. })).last().map_or(0, |(i, _)| i + 1)
}

impl Program {
    /// (524) [`top_of`] its lines.
    pub fn top(&self) -> usize {
        top_of(&self.entries)
    }

    /// Line `line`, or the top when it is past the last.
    pub fn wrap(&self, line: usize) -> usize {
        if line < self.entries.len() {
            line
        } else {
            self.top()
        }
    }

    /// (395) The tab holds unsaved edits: lines, and not the ones last loaded into it or
    /// saved from it (an empty tab never does; lines written from scratch and never saved do).
    /// (398) A Text draft not applied yet counts too, an empty tab's included, until the page
    /// says it was applied or discarded.
    pub fn unsaved(&self) -> bool {
        self.draft
            || !self.entries.is_empty()
                && match &self.saved {
                    Saved::Never => true,
                    Saved::Same => false,
                    Saved::Was(base) => *base != self.entries,
                }
    }

    /// (395) The lines are about to be edited (not loaded): keeps the ones last loaded or
    /// saved to compare with. (443) An empty tab (an empty program loaded) has nothing loaded.
    pub fn editing(&mut self) {
        if self.entries.is_empty() {
            self.unload();
        } else if self.saved == Saved::Same {
            self.saved = Saved::Was(self.entries.clone());
        }
    }

    /// (443) Nothing was ever loaded into the tab or saved from it.
    fn unload(&mut self) {
        self.saved = Saved::Never;
        self.source = None;
        self.inline = false;
    }

    /// (443) An edit took the tab's last lines (`cleared`: what it took, if it did): the tab
    /// is as if nothing was ever loaded, and the clear can be undone.
    pub fn clear(&mut self, cleared: Option<Cleared>) {
        if let Some(c) = cleared {
            self.unload();
            self.cleared.push(c);
        }
        self.settle_startup();
    }

    /// (549) After an edit, an undo or a draft's end: a tab with no unsaved edits left no longer
    /// holds the startup program back.
    pub fn settle_startup(&mut self) {
        self.startup_held &= self.unsaved();
    }

    /// The tab's source and its undoable clears' (443), to follow the Library's slots.
    pub fn sources(&mut self) -> impl Iterator<Item = &mut Option<u32>> {
        std::iter::once(&mut self.source).chain(self.cleared.iter_mut().map(|c| &mut c.source))
    }

    /// (395) The lines now are the ones last loaded or saved.
    pub fn mark_saved(&mut self) {
        self.saved = Saved::Same;
        self.startup_held = false;
    }

    /// Back to the top with nothing done and no line's result: Restart (377), (549) a new
    /// run's start, and new lines put in. The lines and how they stand against the Library stay.
    pub fn rewind(&mut self) {
        self.entry = self.top() as u32;
        self.step = 0;
        self.repeats.clear();
        self.unfinished.clear();
        self.else_if = None;
        // (413) A fresh pass: no line has a result.
        self.results = LineResults::default();
    }
}

/// A repeated line's pass, by day (430: its count is days on the line, each day one run
/// per processor): days done of it, how many failed (no run did anything and one failed), and which of
/// the first eight (bit k: day k) failed; likewise the days skipped at their cap
/// (left out of a pass's state when none, so a pass without one reads as before).
/// (417) `full`: of the days skipped at their cap, those whose every run was a `buy` found
/// full (done, nothing bought: Titanium full); they count in `skipped` and `first_skips` too, which the gutter draws.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repeat {
    pub done: u32,
    pub failed: u32,
    pub first_fails: u8,
    #[serde(default, skip_serializing_if = "is_default")]
    pub skipped: u32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub first_skips: u8,
    #[serde(default, skip_serializing_if = "is_default")]
    pub full: u32,
    /// (430) Days on which some of the line's runs did something and some failed or were
    /// skipped (several processors), and bit k: day k (of the first 8) was one.
    #[serde(default, skip_serializing_if = "is_default")]
    pub partial: u32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub first_partials: u8,
}
