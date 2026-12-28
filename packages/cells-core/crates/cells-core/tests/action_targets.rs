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
        .filter(|d| !d.code.starts_with("doenet-a"))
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
        let told = told(&format!(
            r#"{base}<updateValue name="u" target="{target}" newValue="{new_value}"/>"#
        ));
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
        assert_eq!(out.warnings.len(), usize::from(action == "u4"), "{action}");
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
    assert_eq!(out.warnings.len(), 1);
    doc.request(&[req(&doc, "bi", "value", 0.0)]);
    let odd = doc.resolve_path("odd").unwrap();
    doc.act(odd, "updateValue", &[]);
    assert_eq!(text(&doc, "p"), "(3, 4), (1, 2)");
    doc.act(u, "updateValue", &[]);
    assert_eq!(text(&doc, "p"), "(5, 6), (7, 8)");
}
