//! What an `<updateValue>` can never write is an error at load, boxing it
//! (ACTIONS-1.4, #4106, #4108, #4120); a list of points takes a new value
//! through to each point.

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// The codes and messages of the errors and warnings of `source`.
fn told(source: &str) -> Vec<(String, String)> {
    load(source)
        .unwrap()
        .diagnostics()
        .iter()
        // A position read from an input is an info of its own
        // (DIAGNOSTICS-2.9), not the action's.
        .filter(|d| !d.code.starts_with("doenet-a") && d.code != "cells-position-from-input")
        .map(|d| (d.code.to_string(), d.message.clone()))
        .collect()
}

#[test]
fn a_target_that_never_takes_a_write_is_an_error_naming_it() {
    let base = r#"<sequence name="s" from="1" to="3"/><sequence name="one" from="5" to="5"/><sequence name="free" from="5" to="5" fixed="false"/>
        <group name="g"><math>1</math><math>2</math></group><collect name="c" componentType="math" from="$g"/>
        <math name="a">1</math><math name="b" fixed>2</math><booleanInput name="bi"/>
        <list name="held">$a $b</list><list name="seq">$a $one</list><list name="lit">1 $b</list>
        <list name="live" fixed="$bi">3 4</list><list name="taken">$a $free</list>
        <graph><point name="P">(1,2)</point><point name="Q" fixLocation>(3,4)</point></graph>
        <list name="points" type="point">$P $Q</list>"#;
    for (target, new_value, error) in [
        ("$s", "7 8 9", true),
        ("$s[2]", "7", true),
        ("$c", "7 8", true),
        ("$held", "8 9", true),
        ("$seq", "8 9", true),
        ("$lit", "8 9", true),
        ("$points", "(8,8) (9,9)", true),
        // What a value holds, or what is written to take one, is not.
        ("$live", "8 9", false),
        ("$taken", "8 9", false),
        ("$c[1]", "7", false),
        ("$a", "7", false),
    ] {
        let mut told = told(&format!(
            r#"{base}<updateValue name="u" target="{target}" newValue="{new_value}"/>"#
        ));
        // A target a value holds is an info at load: the click changes
        // nothing while it holds (#5179).
        if target == "$live" {
            assert_eq!(told.len(), 1, "{target}: {told:?}");
            assert_eq!(told[0].0, "doenet-w0223", "{target}");
            told.clear();
        }
        assert_eq!(told.len(), usize::from(error), "{target}: {told:?}");
        for (code, message) in told {
            assert_eq!(code, "cells-action-never-acts", "{target}");
            assert!(
                message.contains(&format!("`{target}")),
                "{target}: {message}"
            );
        }
    }
}

#[test]
fn a_list_of_points_writes_each_through() {
    let mut doc = load(
        r#"<point name="P">(1,2)</point><point name="Q">(3,4)</point>
        <list name="l" type="point">$P $Q (7,7)</list><list name="x" extend="$l"/>
        <list name="from" type="point">(5,5) (6,6) (9,9)</list>
        <updateValue name="u1" target="$x" newValue="(1,1) (2,2) (3,3)"/>
        <updateValue name="u2" target="$l" newValue="$from"/>
        <updateValue name="u3" target="$l" newValue="$from[2] $from[1] (0,$P.x)"/>
        <updateValue name="u4" target="$l" newValue="a b c"/>
        <p name="p">$P|$Q|$x</p>"#,
    )
    .unwrap();
    for (action, shown) in [
        ("u1", "(1, 1)|(2, 2)|(1, 1), (2, 2), (3, 3)"),
        ("u2", "(5, 5)|(6, 6)|(5, 5), (6, 6), (9, 9)"),
        ("u3", "(6, 6)|(5, 5)|(6, 6), (5, 5), (0, 5)"),
        // No points: nothing changes, and the click says so.
        ("u4", "(6, 6)|(5, 5)|(6, 6), (5, 5), (0, 5)"),
    ] {
        let u = doc.resolve_path(action).unwrap();
        let out = doc.act(u, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), shown, "{action}");
        assert_eq!(out.refusals.len(), usize::from(action == "u4"), "{action}");
    }
}

#[test]
fn a_list_of_points_is_no_point_but_one_of_it_is() {
    let source = |value: &str| {
        format!(
            r#"<point name="P">(1,2)</point><point name="Q">(8,9)</point><list name="l" type="point">(1,2) (4,5) $Q</list>
            <updateValue name="u" target="$P" newValue="{value}"/><p name="p">$P</p>"#
        )
    };
    let codes: Vec<String> = told(&source("$l")).into_iter().map(|(c, _)| c).collect();
    assert_eq!(codes, ["doenet-w0203", "cells-action-never-acts"]);
    for points in ["(1,2)", "(1,2,3)", "(1,2,3) (4,5,6)"] {
        let told = told(&format!(
            r#"<point name="P">(1,2)</point><list name="l" type="point">{points}</list><updateValue name="u" target="$P" newValue="$l"/>"#
        ));
        let codes: Vec<String> = told.into_iter().map(|(c, _)| c).collect();
        assert_eq!(
            codes,
            ["doenet-w0203", "cells-action-never-acts"],
            "{points}"
        );
    }
    for (value, shown) in [("$l[2]", "(4, 5)"), ("$l[3]", "(8, 9)"), ("$Q", "(8, 9)")] {
        let mut doc = load(&source(value)).unwrap();
        assert_eq!(told(&source(value)), [], "{value}");
        let u = doc.resolve_path("u").unwrap();
        doc.act(u, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), shown, "{value}");
    }
}

/// A point a value holds in place refuses the whole write, and once it
/// doesn't, every point takes its own.
#[test]
fn a_list_with_a_held_point_takes_all_of_a_write_or_none() {
    let mut doc = load(
        r#"<booleanInput name="bi" prefill="true"/><point name="Q" fixLocation="$bi">(1,2)</point>
        <list name="l" type="point">(3,4) $Q</list><updateValue name="u" target="$l" newValue="(5,6) (7,8)"/>
        <updateValue name="odd" target="$l" newValue="(5,6) (1,2,3)"/><p name="p">$l</p>"#,
    )
    .unwrap();
    let u = doc.resolve_path("u").unwrap();
    let out = doc.act(u, "updateValue", &[]);
    assert_eq!(text(&doc, "p"), "(3, 4), (1, 2)");
    assert_eq!(out.refusals.len(), 1);
    doc.request(&[req(&doc, "bi", "value", 0.0)]);
    let odd = doc.resolve_path("odd").unwrap();
    doc.act(odd, "updateValue", &[]);
    assert_eq!(text(&doc, "p"), "(3, 4), (1, 2)");
    doc.act(u, "updateValue", &[]);
    assert_eq!(text(&doc, "p"), "(5, 6), (7, 8)");
}

/// A list of points from elsewhere keeps each entry's dimension: a new
/// value whose entry has another, both written, is an error at load naming
/// the first such entry (#4120, INTERACTION-1.6). Where a reader decides
/// the entry's dimension, or the new value's, it is an info at load naming
/// the entry the click may not change (#5179): a point an input gives that
/// has another dimension at load than the new value's entry, or a new
/// value a math input gives; else nothing.
#[test]
fn a_list_from_elsewhere_set_to_an_entry_of_another_dimension() {
    let base = r#"<graph><point name="P">(1,2)</point><point name="Pc" coords="$P"/>
        <point name="Pe" extend="$P"/><point name="Q">(1,2,3)</point><point name="Q3">(5,6,7)</point></graph>
        <mathInput name="mi">(1,2)</mathInput><point name="Pmi" coords="$mi"/>
        <mathInput name="mi2">(3,4)</mathInput><point name="Pmi2" coords="$mi2"/>
        <mathInput list name="nvl">(1,2,3),(5,6,7)</mathInput>"#;
    for (list, new_value, entry) in [
        ("$Pmi $P", "(1,2,3) (5,6,7)", Some(2)),
        ("$Pmi $Pc", "(1,2,3) (5,6,7)", Some(2)),
        ("$Pmi $Pe", "(1,2,3) (5,6,7)", Some(2)),
        ("$P $Pc", "$Q $Q3", Some(1)),
        ("$Pmi $Pmi2", "(1,2,3) (5,6,7)", Some(-1)),
        ("$P $Pc", "$nvl", Some(-1)),
        ("$Pmi $P", "(1,2,3) (5,6)", Some(-1)),
        ("$P (3,4)", "(1,2,3) (5,6)", Some(1)),
        ("$P (3,4)", "(5,6) (1,2,3)", Some(2)),
        (
            "<point>(1,2)</point><point>(3,4)</point>",
            "(5,6) (1,2,3)",
            Some(2),
        ),
        ("$P.coords $P", "(1,2,3) (5,6)", Some(1)),
        ("$P $P", "(7,8) (5,6)", None),
    ] {
        let told = told(&format!(
            r#"{base}<list name="l" type="point">{list}</list><updateValue name="u" target="$l" newValue="{new_value}"/>"#
        ));
        // A negative entry: an info at load naming entry 1 (#5179).
        match entry {
            Some(k) if k < 0 => {
                assert_eq!(told.len(), 1, "{list}: {told:?}");
                assert_eq!(told[0].0, "doenet-w0223", "{list}");
                assert!(told[0].1.contains("entry 1"), "{list}: {told:?}");
            }
            Some(k) => {
                assert_eq!(told.len(), 1, "{list}: {told:?}");
                assert_eq!(told[0].0, "cells-action-never-acts", "{list}");
                assert!(
                    told[0].1.contains(&format!("entry {k}")),
                    "{list}: {told:?}"
                );
            }
            None => assert!(told.is_empty(), "{list}: {told:?}"),
        }
    }
}

/// A point given by another one keeps that one's dimension (#4120).
#[test]
fn a_point_given_by_another_one_keeps_its_dimension() {
    let base = r#"<graph><point name="P">(1,2)</point><vector name="V">(1,2)</vector>
        <point name="Pc" coords="$P"/><point name="Pe" extend="$P"/><vector name="W" displacement="$V"/></graph>
        <mathInput name="mi">(1,2)</mathInput><point name="Pmi" coords="$mi"/>
        <math name="m">(1,2)</math><point name="Pm" coords="$m"/>"#;
    // A math given as coordinates is a value, which decides them: an
    // info at load, as the click changes nothing while the dimension
    // differs (#5179).
    for (target, error) in [
        ("$Pc", true),
        ("$Pe", true),
        ("$W", true),
        ("$Pmi", false),
        ("$Pm", false),
    ] {
        let told = told(&format!(
            r#"{base}<updateValue name="u" target="{target}" newValue="(4,5,6)"/>"#
        ));
        assert_eq!(told.len(), 1, "{target}: {told:?}");
        let code = if error {
            "cells-action-never-acts"
        } else {
            "doenet-w0223"
        };
        assert_eq!(told[0].0, code, "{target}: {told:?}");
    }
}

/// The head of an entry of a list of vectors keeps that entry's dimension,
/// the entry written as a reference or as text (#4120).
#[test]
fn the_head_of_an_entry_of_a_list_keeps_its_dimension() {
    let base = r#"<vector name="V">(1,2)</vector>
        <p><list name="vl" type="vector">$V (3,4,5) (6,7)</list></p>"#;
    for (target, value, error) in [
        ("$vl[1].head", "(1,2,3)", true),
        ("$vl[1].head", "(4,4)", false),
        ("$vl[2].head", "(1,1)", true),
        ("$vl[2].head", "(1,1,1)", false),
        ("$vl[3].head", "(1,1,1)", true),
    ] {
        let told = told(&format!(
            r#"{base}<updateValue name="u" target="{target}" newValue="{value}"/>"#
        ));
        assert_eq!(told.len(), usize::from(error), "{target} {value}: {told:?}");
    }
}

/// A list of point tags of different dimensions keeps each one's (#2989):
/// shown as written, and a write of another dimension to one of them, or
/// of another count to the list, can never act. Its own text is its own.
#[test]
fn a_list_of_point_tags_of_different_dimensions_keeps_each_ones() {
    let tags = r#"<graph><list name="l"><point>(7,8,9)</point><point>(1,1)</point><point>2</point></list></graph><p name="p">$l | $l[2] | $l[3]</p>"#;
    let own = r#"<graph><list name="l" type="point">(7,8,9) (1,1) 2</list></graph><p name="p">$l | $l[2] | $l[3]</p>"#;
    for (base, target, value, error) in [
        (tags, "$l[2]", "(1,1,1)", true),
        (tags, "$l[2]", "(1,3)", false),
        (tags, "$l", "(1,1) (2,2,2) 3", true),
        (tags, "$l", "(1,2) (3,4,5)", true),
        (tags, "$l", "(1,2,3) (3,4) 5", false),
        (own, "$l", "(1,2) (3,4,5)", false),
        (own, "$l[2]", "(1,1,1)", true),
    ] {
        let told = told(&format!(
            r#"{base}<updateValue name="u" target="{target}" newValue="{value}"/>"#
        ));
        assert_eq!(told.len(), usize::from(error), "{target} {value}: {told:?}");
    }
    let d = load(tags).unwrap();
    assert_eq!(text(&d, "p"), "(7, 8, 9), (1, 1), 2 | (1, 1) | 2");
}

/// A click whose list write an entry of another dimension refuses, where a
/// value decides that entry's (an input gives its coordinates), is an info
/// naming the entry (INTERACTION-1.6, #4120).
#[test]
fn a_click_refused_by_an_entry_of_another_dimension_names_it() {
    let mut doc = load(
        r#"<point name="Q">(3,4)</point><mathInput name="mPmi">(1,2)</mathInput><point name="Pmi" coords="$mPmi"/>
        <p name="p"><list name="l4" type="point">$Pmi $Q</list></p>
        <updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>"#,
    )
    .unwrap();
    let uv = doc.resolve_path("a4").unwrap();
    let out = doc.trigger(uv);
    let said: Vec<_> = out.refusals.iter().map(|w| w.message.as_str()).collect();
    assert!(matches!(said[..], [m] if m.contains("entry 1")), "{said:?}");
    assert_eq!(text(&doc, "p"), "(1, 2), (3, 4)");
}
