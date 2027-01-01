//! A matching whose every premise is hidden for good is a warning at it, and
//! one whose premises a value a reader can change hides an info at load
//! (matching.diagnostics, DIAGNOSTICS-2.9, #5869).

use cells_core::testing::test_utils::load;

const HIDDEN: &str = "doenet-w0241";
const MAY_HIDE: &str = "cells-matching-premises-may-hide";

/// The diagnostics on hidden premises of a matching of `premises`, after
/// `before`.
fn said(before: &str, premises: &str) -> Vec<&'static str> {
    let doc = load(&format!(
        r#"{before}<matching><label>x</label><shortDescription>s</shortDescription>{premises}<response>1</response></matching>"#
    ))
    .unwrap();
    (doc.diagnostics().iter())
        .filter_map(|d| [HIDDEN, MAY_HIDE].into_iter().find(|&c| d.code == c))
        .collect()
}

#[test]
fn hidden_for_good_is_a_warning() {
    for (before, premises) in [
        ("", "<premise hide>a</premise>"),
        (
            "",
            r#"<premise hide="true">a</premise><premise hide>b</premise>"#,
        ),
        (
            "",
            "<match><premise hide>a</premise><response>2</response></match>",
        ),
        (
            r#"<boolean name="t">true</boolean>"#,
            r#"<premise hide="$t">a</premise>"#,
        ),
        (
            r#"<setup><premise name="e" hide>a</premise></setup>"#,
            r#"<premise extend="$e"/>"#,
        ),
    ] {
        assert_eq!(said(before, premises), [HIDDEN], "{before}{premises}");
    }
}

#[test]
fn hidden_by_what_can_change_is_an_info() {
    let input = r#"<booleanInput name="b"/>"#;
    let written = r#"<boolean name="b">false</boolean><updateValue target="$b" newValue="true"/>"#;
    let through = r#"<booleanInput name="a"/><boolean name="b">not $a</boolean>"#;
    for before in [input, written, through] {
        for premises in [
            r#"<premise hide="$b">a</premise>"#,
            r#"<premise hide="$b">a</premise><premise hide>b</premise>"#,
            r#"<premise hide="$b">a</premise><premise hide="$b">b</premise>"#,
        ] {
            assert_eq!(said(before, premises), [MAY_HIDE], "{before}{premises}");
        }
    }
}

/// The matching's info or warning for premises of these `hide`s.
fn hides(before: &str, hides: &[&str]) -> Vec<&'static str> {
    let premises: String = (hides.iter())
        .map(|h| format!(r#"<premise hide="{h}">a</premise>"#))
        .collect();
    said(before, &premises)
}

const NUMBER: &str = r#"<numberInput name="n"/>"#;
const TRUTH: &str = r#"<booleanInput name="b"/>"#;
const SLIDER: &str = r#"<slider name="s" from="1" to="3"/>"#;
const POINT: &str = r#"<graph><point name="P">(0,0)</point></graph>"#;
const ANSWER: &str = r#"<p><answer name="a">5</answer></p>"#;
const BUTTON: &str =
    r#"<boolean name="b">false</boolean><updateValue target="$b" newValue="not $b"/>"#;
const COUNT: &str = r#"<number name="n">0</number><updateValue target="$n" newValue="$n+1"/>"#;

/// A reader can reach a state with all of them hidden.
#[test]
fn what_a_reader_can_reach_is_an_info() {
    for (before, of) in [
        (SLIDER, &["$s>2"][..]),
        (SLIDER, &["$s>1", "$s<3"]),
        (NUMBER, &["$n>2"]),
        (NUMBER, &["$n>2", "$n<2.5"]),
        (NUMBER, &["$n.value = 7.25"]),
        (r#"<mathInput name="n"/>"#, &["$n>=2 and $n<=2"]),
        (POINT, &["$P.x>1"]),
        (POINT, &["$P.x>1", "$P.y<-3"]),
        (ANSWER, &["$a.creditAchieved=1"]),
        (ANSWER, &["$a.creditAchieved<1"]),
        (BUTTON, &["$b"]),
        (COUNT, &["$n>2"]),
        (TRUTH, &["$b", "$b or not $b"]),
    ] {
        assert_eq!(hides(before, of), [MAY_HIDE], "{before} {of:?}");
    }
}

/// None can: no info, rather than one that isn't so.
#[test]
fn what_no_reader_can_reach_says_nothing() {
    for (before, of) in [
        (SLIDER, &["$s>5"][..]),
        (SLIDER, &["$s=1.5"]),
        (NUMBER, &["$n>2", "$n<=2"]),
        (NUMBER, &["$n>2 and $n<1"]),
        (POINT, &["$P.x>20"]),
        (POINT, &["$P.x>1", "$P.x<0"]),
        (TRUTH, &["$b", "not $b"]),
        (TRUTH, &["$b", "!$b"]),
        (TRUTH, &["$b", "$b=false"]),
        (
            r#"<booleanInput name="b"/><boolean name="nb">not $b</boolean>"#,
            &["$b", "$nb"],
        ),
        (
            r#"<boolean name="b">false</boolean><updateValue target="$b" newValue="false"/>"#,
            &["$b"],
        ),
        (r#"<number name="n">1</number>"#, &["$n>2"]),
        // Out of a reader's reach.
        (r#"<booleanInput name="b" fixed/>"#, &["$b"]),
        (r#"<booleanInput name="b" hide/>"#, &["$b"]),
        (r#"<setup><booleanInput name="b"/></setup>"#, &["$b"]),
        (
            r#"<section disabled><booleanInput name="b"/></section>"#,
            &["$b"],
        ),
        (
            r#"<graph><point name="P" draggable="false">(0,0)</point></graph>"#,
            &["$P.x>1"],
        ),
        (
            r#"<graph fixed><point name="P">(0,0)</point></graph>"#,
            &["$P.x>1"],
        ),
    ] {
        assert!(hides(before, of).is_empty(), "{before} {of:?}");
    }
}

#[test]
fn what_holds_whatever_a_reader_does_is_a_warning() {
    for (before, of) in [
        (r#"<number name="n">3</number>"#, "$n>2"),
        (
            r#"<number name="k">2</number><number name="n">3</number>"#,
            "$n>$k",
        ),
        (SLIDER, "$s>0"),
        (TRUTH, "$b or not $b"),
    ] {
        assert_eq!(hides(before, &[of]), [HIDDEN], "{before} {of}");
    }
    // A drag writes the number.
    let dragged = r#"<number name="n">3</number><graph><point>($n,1)</point></graph>"#;
    assert!(hides(dragged, &["$n>2"]).is_empty());
    let bound = r#"<boolean name="t">true</boolean><booleanInput bindValueTo="$t"/>"#;
    assert!(hides(bound, &["$t"]).is_empty());
}

#[test]
fn nothing_where_one_always_shows() {
    let input = r#"<booleanInput name="b"/>"#;
    for (before, premises) in [
        ("", "<premise>a</premise><premise hide>b</premise>"),
        ("", r#"<premise hide="false">a</premise>"#),
        (
            r#"<boolean name="t">false</boolean>"#,
            r#"<premise hide="$t">a</premise>"#,
        ),
        (
            input,
            r#"<premise hide="$b">a</premise><premise>b</premise>"#,
        ),
        (
            input,
            r#"<premise hide="$b">a</premise><premise hide="not $b">b</premise>"#,
        ),
        (
            input,
            r#"<premise hide="!($b)">a</premise><premise hide="$b">b</premise>"#,
        ),
    ] {
        assert!(said(before, premises).is_empty(), "{before}{premises}");
    }
}
