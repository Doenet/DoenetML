//! References that were false cycles or reached only part of what they name,
//! and attributes that took their component away.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

/// The codes of the errors of `doc`.
fn errors(doc: &Document) -> Vec<String> {
    (doc.diagnostics().iter())
        .filter(|d| format!("{:?}", d.kind) == "Error")
        .map(|d| d.code.to_string())
        .collect()
}

fn click(doc: &mut Document, name: &str) {
    let u = doc.resolve_path(name).unwrap();
    doc.act(u, "updateValue", &[]);
}

/// The source's entries written as text kept their values (#4973).
#[test]
fn a_write_to_an_extend_of_a_list_with_entries_of_its_own_writes_its_sources() {
    let source = |target: &str, value: &str| {
        format!(
            r#"<updateValue name="u" target="{target}" newValue="{value}"/>
            <p name="p"><list name="l" type="math">1 2</list>|<list name="e" extend="$l">3 4</list>|<list name="f" extend="$e">5</list>|<list name="c" copy="$l">3</list></p>"#
        )
    };
    for (target, value, shows) in [
        ("$e", "5,6,7,8", "5, 6|5, 6, 7, 8|5, 6, 7, 8, 5|1, 2, 3"),
        ("$e[2]", "9", "1, 9|1, 9, 3, 4|1, 9, 3, 4, 5|1, 2, 3"),
        ("$f[1]", "9", "9, 2|9, 2, 3, 4|9, 2, 3, 4, 5|1, 2, 3"),
        ("$c[1]", "9", "1, 2|1, 2, 3, 4|1, 2, 3, 4, 5|9, 2, 3"),
    ] {
        let mut doc = load(&source(target, value)).unwrap();
        assert_eq!(text(&doc, "p"), "1, 2|1, 2, 3, 4|1, 2, 3, 4, 5|1, 2, 3");
        click(&mut doc, "u");
        assert_eq!(text(&doc, "p"), shows, "{target}");
    }
}

/// An index that never changes tells which entry reads which (#5136); one
/// that can is a cycle still.
#[test]
fn an_index_from_a_fixed_number_is_no_cycle() {
    let list = |n: &str| {
        load(&format!(
            r#"{n}<p name="p"><list name="t" type="text">a <text>$t[$n]</text></list></p>"#
        ))
        .unwrap()
    };
    let doc = list(r#"<number name="n">1</number>"#);
    assert_eq!(errors(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "a, a");
    let doc = list(r#"<number name="n">2</number>"#);
    assert_eq!(errors(&doc), ["doenet-e0005"]);
    let doc = list(r#"<mathInput name="n" prefill="1"/>"#);
    assert_eq!(errors(&doc), ["doenet-e0005"]);
}

/// A name read through the conditional in one of its cases is that case's
/// (#5131), where every case has it.
#[test]
fn a_name_through_a_conditional_in_its_own_case_is_that_cases() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">$cc.y</math><math name="y">1</math></case><else><math name="x">2</math><math name="y">$cc.x</math></else></conditionalContent><p name="p">$cc.x, $cc.y</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "2, 2");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1, 1");
    let doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="y">1</math></case><else><math name="x">2</math> $cc.x</else></conditionalContent>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), ["doenet-e0093"]);
}

/// A point's label naming the group the point is alone in (#5517).
#[test]
fn a_points_label_reads_the_group_that_holds_it_alone() {
    let mut doc = load(
        r#"<graph><group name="g"><point name="a">(1,2)<label>$g</label></point></group></graph><p name="p">$a.label</p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), Vec::<String>::new());
    assert_eq!(text(&doc, "p"), "(1, 2)");
    move_point(&mut doc, "a", 3.0, 4.0);
    assert_eq!(text(&doc, "p"), "(3, 4)");
    let doc = load(r#"<group name="g"><p name="a">x $g</p></group>"#).unwrap();
    assert_eq!(errors(&doc), ["doenet-e0005"]);
}

/// Counts written as math (#5085), and errors that leave the component
/// (#4841, #4839).
#[test]
fn a_count_written_as_math_and_a_bad_limit() {
    let doc = load(
        r#"<p name="p"><selectFromSequence name="s" to="3" numToSelect="1+2"/></p><p name="q"><isBetween limits="-1 y">0</isBetween></p>"#,
    )
    .unwrap();
    assert_eq!(doc.value("s", "numItems"), Some(3.0));
    assert_eq!(text(&doc, "q"), "false");
    assert_eq!(errors(&doc).len(), 1);
    let doc = load(r#"<p name="p">a<implies>true true true</implies></p>"#).unwrap();
    assert_eq!(errors(&doc).len(), 1);
}

/// A flag read as the document loads, given by what can change: an error at
/// it, and the component is made without it, where it was taken away
/// (DIAGNOSTICS-2.8).
#[test]
fn a_flag_read_at_the_load_by_a_changing_reference_leaves_the_component() {
    for (source, count) in [
        (r#"<section asList="$b"><p name="p">x</p></section>"#, 1),
        (
            r#"<section disableAfterCorrect="$b"><p name="p">x<answer name="a">2</answer></p></section>"#,
            1,
        ),
        (
            r#"<p name="p">x<answer name="a" disableAfterCorrect="$b" colorInputsSeparately="$b">2</answer></p>"#,
            2,
        ),
        (
            r#"<cascade revealAll="$b" hideFutureSections="$b"><section><p name="p">x</p></section></cascade>"#,
            2,
        ),
        (
            r#"<p name="p">x<sort asList="$b">2 1</sort><searchSorted allowUnsorted="$b" target="1">1 2</searchSorted></p>"#,
            2,
        ),
        (
            r#"<p name="p">x</p><graph><curve flipFunction="$b">x^2</curve></graph><odeSystem number="$b"><rightHandSide>x</rightHandSide></odeSystem><matching disableAfterCorrect="$b" handGraded="$b"><match><premise>A</premise><response>1</response></match></matching>"#,
            4,
        ),
    ] {
        let doc = load(&format!(r#"<booleanInput name="b"/>{source}"#)).unwrap();
        assert_eq!(errors(&doc), vec!["doenet-e0090"; count], "{source}");
        assert!(text(&doc, "p").starts_with('x'), "{source}");
    }
}

/// A math on a cycle in a sort or a shuffle is a blank in its place, where
/// the whole list was lost (#5190, DIAGNOSTICS-2.5).
#[test]
fn a_sort_holding_a_value_on_a_cycle_keeps_the_others() {
    for (list, shows) in [
        (
            r#"<sort name="s"><math>1</math><math>$s[1]</math></sort>"#,
            "1, ＿",
        ),
        (
            r#"<sort><math name="m">$m+1</math><math>1</math></sort>"#,
            "1, ＿",
        ),
        (r#"<shuffle name="t"><math>$t[1]</math></shuffle>"#, "＿"),
        (
            r#"<sort><text name="m">$m a</text><text>b</text></sort>"#,
            "b, ＿",
        ),
    ] {
        let doc = load(&format!(r#"<p name="p">{list}</p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), shows, "{list}");
        assert_eq!(errors(&doc), ["doenet-e0005"], "{list}");
    }
}
