//! What a timeline is for (659, Matt: different timelines have different objectives;
//! docs/generalist-plans.md). A plan names one objective a timeline, and an objective is a few of the
//! player's own knobs: the same player, leaning. Act 1 has no timeline and no objective.

use super::*;

/// One objective: its id, whether it builds the player's own ships, and the knobs it plays in place of the tier's.
pub struct Objective {
    pub id: &'static str,
    pub flies: bool,
    /// (`commit` is its ideology: 1 Nationalist, 2 Humanist, 3 Rationalist.)
    pub knobs: &'static [(&'static str, i64)],
    pub why: &'static str,
}

/// The objectives, in the order the `plan` knob's digits name them, from 1.
pub const OBJECTIVES: &[Objective] = &[
    Objective {
        id: "credits",
        flies: false,
        knobs: &[("commit", 3), ("ships", 0), ("warn", 0), ("alert", 0), ("yards", 0)],
        why: "the credits and Earth Tech records: growth and launches, none of it into ships or Earth's yards; a Rationalist's Earth makes about twice the Earth Tech of it for the same credits",
    },
    Objective {
        id: "insight",
        flies: false,
        knobs: &[
            ("commit", 2),
            ("ships", 0),
            ("warn", 0),
            ("alert", 0),
            ("yards", 0),
            ("insight_procs", 6),
            ("appease", 0),
        ],
        why: "the Insight record: more processors on Introspect, and none of it to ATLAS",
    },
    Objective { id: "fleet", flies: true, knobs: &[("commit", 1)], why: "the win: ships of its own, and Earth warned" },
];

/// The plan with no `plan` knob: Fleet, every timeline.
pub const FLEET: i64 = 3;

/// The objective named `id`.
pub fn objective(id: &str) -> Option<&'static Objective> {
    OBJECTIVES.iter().find(|o| o.id == id)
}

/// The `plan` knob's number for objectives by name, `credits,insight,fleet` (or with `+`, as in a spec): a digit a timeline.
pub fn plan_of(names: &str) -> Result<i64, String> {
    names.split([',', '+']).try_fold(0i64, |n, x| {
        let i = OBJECTIVES.iter().position(|o| o.id == x.trim());
        let known = || OBJECTIVES.iter().map(|o| o.id).collect::<Vec<_>>().join(", ");
        let i = i.ok_or_else(|| format!("no objective {x:?} ({})", known()))?;
        n.checked_mul(10).and_then(|n| n.checked_add(i as i64 + 1)).ok_or_else(|| "a plan that long".to_string())
    })
}

/// The `digits` knob's digit for timeline `number` (from 1); past its end the last one holds.
fn digit(digits: i64, number: u32) -> i64 {
    let all = digits.max(0).to_string();
    let i = (number.max(1) as usize - 1).min(all.len() - 1);
    i64::from(all.as_bytes()[i] - b'0')
}

/// The objective `k`'s plan has for timeline `number`.
pub(super) fn planned(k: &Knobs, number: u32) -> &'static Objective {
    let n = digit(k.get("plan", FLEET), number);
    let at = |n: i64| usize::try_from(n - 1).ok().and_then(|i| OBJECTIVES.get(i));
    at(n).or(at(FLEET)).expect("Fleet is in the table")
}

/// Whether `key` is an objective's own knob, `insight.insight_procs`: a read's arm of one row of the table.
pub(crate) fn row_knob(key: &str) -> bool {
    key.split_once('.').is_some_and(|(o, k)| objective(o).is_some() && KNOBS.contains(&k))
}

/// The tier's knobs with an objective's over them, a read's `--knobs` among those it covers. The ideology stays the
/// tier's with `one_axis` (a player asked to play one: the toolbar's Ideology, `--ideology`), and with no `plan`
/// (a bare `generalist:commit=3`).
pub(super) fn leaning(tier: &Knobs, o: &Objective) -> Knobs {
    let mut k = tier.clone();
    let own = tier.0.iter().filter_map(|(key, n)| Some((key.split_once('.').filter(|x| x.0 == o.id)?.1, *n)));
    let one_axis = tier.get("one_axis", 0) > 0 || !tier.0.contains_key("plan");
    for (key, n) in o.knobs.iter().copied().chain(own) {
        if key == "commit" && one_axis {
            continue;
        }
        k.0.insert(key.to_string(), n);
    }
    k
}

impl Generalist {
    /// Takes up the objective of the timeline it is in: on the first look of a timeline whose objective
    /// is another than the one it plays, the player starts over with that one's knobs (a timeline's start
    /// wipes the run its other state is about).
    pub(super) fn take_up(&mut self, number: Option<u32>) {
        let Some(o) = number.map(|n| planned(&self.tier, n)) else { return };
        if self.objective.map(|x| x.id) != Some(o.id) {
            let (tier, talents) = (self.tier.clone(), self.talents.take());
            *self = Generalist { tier, objective: Some(o), ..Generalist::new(&leaning(&self.tier, o)) };
            self.talents = talents;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knobs(x: &[(&str, i64)]) -> Knobs {
        Knobs(x.iter().map(|(k, n)| (k.to_string(), *n)).collect())
    }

    #[test]
    fn a_plan_names_an_objective_a_timeline_and_its_last_holds() {
        let k = knobs(&[("plan", plan_of("credits, insight,fleet").unwrap())]);
        let ids: Vec<&str> = (1..=5).map(|n| planned(&k, n).id).collect();
        assert_eq!(ids, ["credits", "insight", "fleet", "fleet", "fleet"]);
        assert_eq!(planned(&knobs(&[]), 1).id, "fleet", "no plan: Fleet throughout");
        assert!(plan_of("credits,glory").is_err());
    }

    /// Every row's knobs are the player's, and a row's ideology gives way to one the player was asked to play.
    #[test]
    fn an_objective_leans_on_the_tiers_knobs() {
        for o in OBJECTIVES {
            assert!(o.knobs.iter().all(|(k, _)| KNOBS.contains(k)), "{}", o.id);
            assert_eq!(o.flies, !o.knobs.contains(&("ships", 0)), "{}", o.id);
        }
        let insight = objective("insight").unwrap();
        let k = leaning(&knobs(&[("commit", 3), ("one_axis", 1), ("quay", 0), ("insight.insight_procs", 4)]), insight);
        assert_eq!((k.get("commit", 0), k.get("quay", 9), k.get("insight_procs", 0)), (3, 0, 4));
        assert_eq!(leaning(&knobs(&[("commit", 3), ("plan", 2)]), insight).get("commit", 0), 2);
        assert_eq!(leaning(&knobs(&[("commit", 3)]), insight).get("commit", 0), 3, "no plan: its own");
        assert!(row_knob("insight.insight_procs") && !row_knob("glory.quay") && !row_knob("insight.nope"));
    }
}
