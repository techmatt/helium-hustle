//! Config loading and validation (every key named, nothing defaulted), and the content checks.

use serde_json::{json, Value};

use super::{baseline, BASELINE};
use crate::{Config, Rules};

fn edited(f: impl FnOnce(&mut Value)) -> Result<Config, String> {
    let mut v: Value = serde_json::from_str(BASELINE).unwrap();
    f(&mut v);
    Config::from_value(&v)
}

fn params<'a>(v: &'a mut Value, module: &str) -> &'a mut serde_json::Map<String, Value> {
    v["modules"][module]["params"].as_object_mut().unwrap()
}

fn economy(v: &mut Value) -> &mut serde_json::Map<String, Value> {
    params(v, "economy")
}

#[test]
fn baseline_loads_and_round_trips() {
    let c = baseline();
    let again = Config::from_json(&c.to_json()).unwrap();
    assert_eq!(again, c);
    assert_eq!(again.hash(), c.hash());
    Rules::new(&c).unwrap();
}

#[test]
fn a_missing_param_is_named() {
    let e = edited(|v| {
        economy(v).remove("land_base_cost");
    })
    .unwrap_err();
    assert!(e.contains("modules.economy.params.land_base_cost: missing"), "{e}");
}

#[test]
fn every_missing_param_is_named() {
    let e = edited(|v| {
        economy(v).remove("land_base_cost");
        params(v, "boredom").remove("phase_rates");
    })
    .unwrap_err();
    assert!(e.contains("land_base_cost: missing") && e.contains("phase_rates: missing"), "{e}");
}

#[test]
fn an_unknown_param_is_named() {
    let e = edited(|v| {
        economy(v).insert("land_base_costs".into(), json!("1"));
    })
    .unwrap_err();
    assert!(e.contains("modules.economy.params.land_base_costs: unknown parameter"), "{e}");
}

#[test]
fn unknown_keys_modules_and_variants_are_named() {
    let e = edited(|v| {
        v["extra"] = json!(1);
    })
    .unwrap_err();
    assert!(e.contains("extra: unknown key"), "{e}");
    let e = edited(|v| {
        v["modules"]["fusion"] = json!({});
    })
    .unwrap_err();
    assert!(e.contains("modules.fusion: unknown module"), "{e}");
    let e = edited(|v| {
        v["modules"]["dream"]["variant"] = json!("echo");
    })
    .unwrap_err();
    assert!(e.contains("unknown variant \"echo\""), "{e}");
    let e = edited(|v| {
        v.as_object_mut().unwrap().remove("name");
    })
    .unwrap_err();
    assert!(e.contains("name: missing"), "{e}");
}

#[test]
fn a_missing_module_is_refused_by_the_rules() {
    let c = edited(|v| {
        v["modules"].as_object_mut().unwrap().remove("dream");
    })
    .unwrap();
    let e = Rules::new(&c).err().unwrap();
    assert!(e.contains("missing module(s) dream"), "{e}");
}

/// 652: each boredom tool has its own gain a rank, none of them assumed.
#[test]
fn an_axis_without_its_tools_gain_is_refused_by_the_rules() {
    for (axis, gain) in [("humanist", None), ("martian", Some("0.1"))] {
        let c = edited(|v| {
            let gains = v["modules"]["ideology"]["params"]["tool_gain_per_rank"].as_object_mut().unwrap();
            match gain {
                Some(x) => gains.insert(axis.into(), json!(x)),
                None => gains.remove(axis),
            };
        })
        .unwrap();
        let e = Rules::new(&c).err().unwrap();
        assert!(e.contains("tool_gain_per_rank must name each ideology axis"), "{e}");
    }
}

#[test]
fn wrong_kinds_and_ranges_are_named() {
    let e = edited(|v| {
        economy(v).insert("land_base_cost".into(), json!(100));
    })
    .unwrap_err();
    assert!(e.contains("land_base_cost: expected a decimal string"), "{e}");
    let e = edited(|v| {
        economy(v).insert("land_base_cost".into(), json!("1.0000001"));
    })
    .unwrap_err();
    assert!(e.contains("land_base_cost: \"1.0000001\" is not a decimal"), "{e}");
    let e = edited(|v| {
        economy(v).insert("land_cost_scaling".into(), json!("0.5"));
    })
    .unwrap_err();
    assert!(e.contains("land_cost_scaling: out of range"), "{e}");
}

#[test]
fn lists_and_maps_are_checked_element_by_element() {
    let e = edited(|v| {
        params(v, "boredom").insert("phase_rates".into(), json!(["0.1", 2]));
    })
    .unwrap_err();
    assert!(e.contains("phase_rates: [1]: expected a decimal string"), "{e}");
    let e = edited(|v| {
        economy(v).insert("starting_buildings".into(), json!({"solar_panel": "1"}));
    })
    .unwrap_err();
    assert!(e.contains("starting_buildings: solar_panel: expected an integer"), "{e}");
    let e = edited(|v| {
        params(v, "boredom").insert("phase_rates".into(), json!(["0.1", "-1"]));
    })
    .unwrap_err();
    assert!(e.contains("phase_rates: out of range"), "{e}");
    // Content ids in a map are checked when the rules are built.
    let c = edited(|v| {
        economy(v).insert("starting_buildings".into(), json!({"fusion": 1}));
    })
    .unwrap();
    let e = Rules::new(&c).err().unwrap();
    assert!(e.contains("starting_buildings.fusion: unknown building"), "{e}");
}

#[test]
fn the_hash_ignores_name_and_spelling() {
    let a = baseline();
    let b = edited(|v| {
        v["name"] = json!("other");
        economy(v).insert("land_base_cost".into(), json!("200.000"));
    })
    .unwrap();
    assert_eq!(a.hash(), b.hash());
    let c = edited(|v| {
        economy(v).insert("land_base_cost".into(), json!("201"));
    })
    .unwrap();
    assert_ne!(a.hash(), c.hash());
}

#[test]
fn content_check_refuses_unknown_ids_in_conditions() {
    use crate::content::{content, Condition};
    let mut c = content().clone();
    assert!(c.check().is_ok());
    let q = c.events.iter_mut().find(|e| e.is_chain()).unwrap();
    q.condition = Condition::BuildingOwned { building: "no_such".into(), count: 1 };
    assert!(c.check().is_err_and(|e| e.contains("condition names something unknown")));
}

/// (626) A talent, a split's half, or a Theorem without a name does not load.
#[test]
fn content_check_refuses_a_talent_with_no_name() {
    use crate::content::{content, Content};
    let refused = |edit: fn(&mut Content)| {
        let mut c = content().clone();
        edit(&mut c);
        c.check().is_err_and(|e| e.contains("name"))
    };
    assert!(refused(|c| c.cortex.nodes[0].name = None));
    assert!(refused(|c| c.cortex.nodes.iter_mut().find(|n| !n.parts.is_empty()).unwrap().parts[1].clear()));
    assert!(refused(|c| c.cortex.theorems[0].name.clear()));
}

/// docs/rules/README.md *Content* counts each file's rows: the counts stay
/// right (they had gone stale before).
#[test]
fn the_rules_readme_counts_the_content() {
    let c = crate::content::content();
    let doc = include_str!("../../../../docs/rules/README.md").replace('\n', " ");
    let want = [
        format!("resources ({})", c.resources.len()),
        format!("buildings ({})", c.buildings.len()),
        format!("commands ({})", c.commands.len()),
        format!("research ({})", c.research.len()),
        format!(
            "events ({}: {} the quest chain, {} side quests)",
            c.events.len(),
            c.chain().count(),
            c.events.iter().filter(|e| e.is_side()).count()
        ),
        format!("their groups ({},", c.command_groups.len()),
        format!(
            "projects ({}), {} of them the Ships group's warship classes",
            c.projects.len(),
            c.projects.iter().filter(|p| p.id.starts_with("ship_")).count()
        ),
        format!("achievements ({}) in {} rows", c.achievements.len(), c.achievement_rows.len()),
        format!("wave achievements ({},", c.wave_achievements.len()),
        format!("Earth Tech upgrades ({},", c.earth_tech.len()),
        format!("(`nav.json`, {}:", c.nav.len()),
        format!("(`acts.json`, {}:", c.acts.len()),
    ];
    for w in want {
        assert!(doc.contains(&w), "docs/rules/README.md *Content* should say {w:?}");
    }
}

/// Every content file is laid out one row per line (Matt, 2026-11-27): `[`, then each row as
/// one line of JSON, indented two spaces, a comma after all but the last, then `]`. The
/// formatter: `python scripts/format_content.py`.
#[test]
fn content_files_are_one_row_per_line() {
    for (name, text) in crate::content::FILES {
        let bad = |at: &str| -> ! {
            panic!("content/{name} is not one row per line ({at}): run python scripts/format_content.py")
        };
        if *text == "[\n]\n" {
            continue;
        }
        let body =
            text.strip_prefix("[\n").and_then(|t| t.strip_suffix("\n]\n")).unwrap_or_else(|| bad("its brackets"));
        let lines: Vec<&str> = body.split('\n').collect();
        for (i, line) in lines.iter().enumerate() {
            let at = format!("line {}", i + 2);
            let row = line.strip_prefix("  ").unwrap_or_else(|| bad(&at));
            let row = if i + 1 < lines.len() { row.strip_suffix(',').unwrap_or_else(|| bad(&at)) } else { row };
            let v: Value = serde_json::from_str(row).unwrap_or_else(|_| bad(&at));
            assert!(v.is_object(), "content/{name} {at} is not a row");
        }
    }
}
