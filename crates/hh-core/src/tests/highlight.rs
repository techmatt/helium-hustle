//! (387) The Text mode's colors (`program_highlight`): each kind found, offsets in UTF-16
//! units, the instruction panel's shapes cut alike.

use crate::program_highlight::tokens;

/// Each colored span of the one-line `line` as (its text, kind, resource).
fn spans(line: &str) -> Vec<(String, &'static str, Option<String>)> {
    let units: Vec<u16> = line.encode_utf16().collect();
    tokens(line)
        .remove(0)
        .into_iter()
        .map(|t| (String::from_utf16_lossy(&units[t.from..t.to]), t.kind, t.resource))
        .collect()
}

fn kinds(line: &str) -> Vec<(String, &'static str)> {
    spans(line).into_iter().map(|(s, k, _)| (s, k)).collect()
}

fn pairs(want: &[(&str, &'static str)]) -> Vec<(String, &'static str)> {
    want.iter().map(|(s, k)| (s.to_string(), *k)).collect()
}

#[test]
fn every_kind_has_its_color() {
    assert_eq!(kinds("# seat the processors"), pairs(&[("# seat the processors", "comment")]));
    assert_eq!(kinds("RESERVE = 3000"), pairs(&[("RESERVE", "variable"), ("3000", "number")]));
    assert_eq!(
        kinds("if credits > RESERVE and energy < 20%"),
        pairs(&[
            ("if", "control"),
            ("credits", "thing"),
            ("RESERVE", "variable"),
            ("and", "control"),
            ("energy", "thing"),
            ("20%", "number")
        ])
    );
    assert_eq!(
        kinds("  build solar panel up to 6"),
        pairs(&[("build", "verb"), ("solar panel", "thing"), ("6", "number")])
    );
    assert_eq!(kinds("4x sell cloud compute"), pairs(&[("4x", "number"), ("sell cloud compute", "verb")]));
    // 607: a sum's signs stand apart, spaced or not; a count's `*` is its own still.
    let sum = pairs(&[("COUNT", "variable"), ("COUNT", "variable"), ("3", "number")]);
    for line in ["COUNT = COUNT / 3", "COUNT=COUNT/3", "COUNT = COUNT * 3", "COUNT=COUNT*3"] {
        assert_eq!(kinds(line), sum, "{line}");
    }
    // 618: a minus too, right after the variable itself; a name's or a number's own stays with it.
    for line in ["COUNT=COUNT-3", "COUNT=COUNT\u{2212}3"] {
        assert_eq!(kinds(line), sum, "{line}");
    }
    assert_eq!(kinds("COUNT=COUNT-STEP"), pairs(&[("COUNT", "variable"), ("COUNT", "variable"), ("STEP", "variable")]));
    assert_eq!(kinds("COUNT=-3"), pairs(&[("COUNT", "variable"), ("-3", "number")]));
    assert_eq!(kinds("GOOD=helium-3"), pairs(&[("GOOD", "variable"), ("helium-3", "thing")]));
    assert_eq!(kinds("4* idle"), pairs(&[("4*", "number"), ("idle", "verb")]));
    assert_eq!(kinds("BATCH x sell cloud compute"), pairs(&[("BATCH", "variable"), ("sell cloud compute", "verb")]));
    assert_eq!(
        kinds("fund foundation grant 2"),
        pairs(&[("fund", "verb"), ("foundation grant", "thing"), ("2", "number")])
    );
    assert_eq!(kinds("research Basic Blueprints"), pairs(&[("research", "verb"), ("Basic Blueprints", "thing")]));
    // 492: a block line's colon with it.
    assert_eq!(kinds("until done:"), pairs(&[("until done", "control"), (":", "control")]));
    assert_eq!(
        kinds("  while credits < 5: "),
        pairs(&[("while", "control"), ("credits", "thing"), ("5", "number"), (":", "control")])
    );
    assert_eq!(kinds("idle:"), pairs(&[]));
    assert_eq!(kinds("else"), pairs(&[("else", "control")]));
    // 438: `else if`, its condition colored as an `if`'s.
    assert_eq!(kinds("else if credits > 5")[0], pairs(&[("else if", "control")])[0]);
    assert_eq!(kinds("else if credits > 5 and energy < 2")[1..], kinds("if credits > 5 and energy < 2")[1..]);
    // A quoted saved program's name is never matched: 616: any quoted text has its own color.
    assert_eq!(kinds("load \"solar panel\" into B"), pairs(&[("load", "verb"), ("\"solar panel\"", "text")]));
    assert_eq!(
        kinds("  if GOAL = “max IDEOLOGY, 5”:"),
        pairs(&[("if", "control"), ("GOAL", "variable"), ("“max IDEOLOGY, 5”", "text"), (":", "control")])
    );
    assert_eq!(
        kinds("GOALS = [\"a, 3\", \"b\"]"),
        pairs(&[("GOALS", "variable"), ("\"a, 3\"", "text"), ("\"b\"", "text")])
    );
    assert_eq!(kinds("load NEXT into B"), pairs(&[("load", "verb"), ("NEXT", "variable")]));
    // 410: inline code, each line in the braces colored as its own.
    assert_eq!(
        kinds("load {2x introspect; build solar panel up to 6} into B"),
        pairs(&[
            ("load", "verb"),
            ("2x", "number"),
            ("introspect", "verb"),
            ("build", "verb"),
            ("solar panel", "thing"),
            ("6", "number")
        ])
    );
    // 503: a variable there too.
    assert_eq!(
        kinds("load {BATCH x idle; MODE = 2} into B"),
        pairs(&[("load", "verb"), ("BATCH", "variable"), ("idle", "verb"), ("MODE", "variable"), ("2", "number")])
    );
}

#[test]
fn a_resource_carries_its_id() {
    let s = spans("if Helium-3 per day > 2");
    assert_eq!(s[1], ("Helium-3".to_string(), "thing", Some("he3".to_string())));
    assert_eq!(spans("build solar panel")[1].2, None);
}

#[test]
fn offsets_are_utf16_units() {
    // `≥` is one UTF-16 unit, an emoji two.
    let t = tokens("# 🚀\nif credits ≥ 5");
    assert_eq!((t[0][0].from, t[0][0].to), (0, 4));
    assert_eq!(t[1].iter().map(|x| (x.from, x.to)).collect::<Vec<_>>(), vec![(0, 2), (3, 10), (13, 14)]);
}

#[test]
fn a_name_with_a_percent_is_one_name() {
    // 478: a name holding "+50%" is one name, not the resource it starts with.
    for (line, name) in
        [("research dream relief +50%", "dream relief +50%"), ("if dream relief +50% researched", "dream relief +50%")]
    {
        let t = tokens(line).remove(0);
        let at = line.find(name).unwrap();
        assert!(
            t.iter().any(|t| (t.from, t.to) == (at, at + name.len()) && t.kind == "thing" && t.resource.is_none()),
            "{line}: {t:?}"
        );
    }
}

#[test]
fn shapes_color_as_their_lines() {
    assert_eq!(
        kinds("build <building> [up to N]"),
        pairs(&[("build", "verb"), ("<building>", "thing"), ("N", "number")])
    );
    assert_eq!(
        kinds("assign processors <tab> <N | all>"),
        pairs(&[("assign processors", "verb"), ("<tab>", "thing"), ("<N | all>", "number")])
    );
    assert_eq!(
        kinds("assign processors <tab> N, <tab> all"),
        pairs(&[("assign processors", "verb"), ("<tab>", "thing"), ("N", "number"), ("<tab>", "thing")])
    );
    assert_eq!(kinds("send science N%"), pairs(&[("send science", "verb"), ("N%", "number")]));
    assert_eq!(
        kinds("if <reading> <comparison> N"),
        pairs(&[("if", "control"), ("<reading>", "thing"), ("N", "number")])
    );
}

/// (493) A name written against its percent sign, and a capital repeat count.
#[test]
fn a_names_percent_sign_stands_apart() {
    let want = pairs(&[("if", "control"), ("energy", "thing"), ("LOW", "variable"), ("%", "number")]);
    assert_eq!(kinds("if energy < LOW%"), want);
    assert_eq!(kinds("LOW = energy%"), pairs(&[("LOW", "variable"), ("energy", "thing"), ("%", "number")]));
    assert_eq!(kinds("2X idle"), pairs(&[("2X", "number"), ("idle", "verb")]));
    assert_eq!(kinds("BOX = 5"), pairs(&[("BOX", "variable"), ("5", "number")]));
    assert_eq!(kinds("NX = 5"), pairs(&[("NX", "variable"), ("5", "number")]));
}

/// (420) `focus` names several tracks, a comma or `+` between: each colors as a thing.
#[test]
fn a_focus_lines_tracks_each_color() {
    let want = pairs(&[("focus", "verb"), ("industry", "thing"), ("society", "thing")]);
    assert_eq!(kinds("focus industry, society"), want);
    assert_eq!(kinds("focus industry,society"), want);
    assert_eq!(kinds("focus industry + society"), want);
}
