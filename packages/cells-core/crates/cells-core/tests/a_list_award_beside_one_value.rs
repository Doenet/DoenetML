//! One value compared with a list (LISTS-1.7's table, ANSWERS-1.8, #3311):
//! what is said at the list, or at an award whose content is one beside a
//! plain input, by what the list holds.

use cells_core::DiagnosticKind::{self, Error, Info, Warning};
use cells_core::testing::test_utils::load;

/// What is said of each comparison with a list, in order.
fn said(content: &str) -> Vec<DiagnosticKind> {
    let doc = load(&format!(
        r#"<mathInput name="i"/><mathInput name="n" prefill="2"/>
           <setup><sequence name="live" length="$n"/><sequence name="two" from="$n" length="2"/>
           <list name="more">1 2 <sequence length="$n"/></list><list name="one">1</list></setup>{content}"#
    ))
    .unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.code.starts_with("cells-list-") || d.code == "doenet-w0221")
        .map(|d| d.kind)
        .collect()
}

/// An answer of `awards`, each a condition, with `matchPartial`.
fn partial(conditions: &[&str]) -> Vec<DiagnosticKind> {
    let awards: String = (conditions.iter())
        .map(|c| format!("<award><when matchPartial>{c}</when></award>"))
        .collect();
    said(&format!("<answer>{awards}</answer>"))
}

#[test]
fn part_of_the_credit_is_a_warning_and_beside_all_of_it_an_info() {
    let several = "$i = <list>1 2</list>";
    assert_eq!(partial(&[several]), [Warning]);
    assert_eq!(partial(&[several, several]), [Warning, Warning]);
    assert_eq!(partial(&[several, "$i = 7"]), [Info]);
    assert_eq!(partial(&[several, "$i = $one"]), [Info]);
    // Never all of it, whatever else is written.
    let and = format!("{several} and $i = 1");
    assert_eq!(partial(&[&and]), [Warning]);
    assert_eq!(partial(&[&and, &and]), [Warning, Warning]);
    assert_eq!(partial(&[&format!("{several} or $i = 7")]), [Info]);
    let or = format!("{several} or {several}");
    assert_eq!(partial(&[&or]), [Warning, Warning]);
    // Nothing under `not`, nor with `!=`.
    assert_eq!(partial(&[&format!("not ({several})")]), []);
    assert_eq!(partial(&["$i != <list>1 2</list>"]), []);
    // An empty list, and an ordering, earn none.
    assert_eq!(partial(&["$i = <list/>", "$i = 7"]), [Error]);
    assert_eq!(partial(&["$i < <list>1 2</list>", "$i = 7"]), [Error]);
}

#[test]
fn another_award_of_less_credit_gives_no_info() {
    for (credit, kind) in [
        ("0.5", Warning),
        ("1/2", Warning),
        ("1", Info),
        ("$n", Info),
    ] {
        let answer = format!(
            r#"<answer><award><when matchPartial>$i = <list>1 2</list></when></award><award credit="{credit}"><when>$i = 7</when></award></answer>"#
        );
        assert_eq!(said(&answer), [kind], "{credit}");
    }
}

#[test]
fn a_count_that_can_change_is_an_info_where_it_may_be_one() {
    for (list, kind) in [("$live", Info), ("$two", Error), ("$more", Error)] {
        for op in ["=", "&lt;"] {
            let compared = format!("<boolean>$i {op} {list}</boolean>");
            assert_eq!(said(&compared), [kind], "{compared}");
        }
    }
    assert_eq!(said("<boolean>$i = $one</boolean>"), []);
    // What a choice input of one choice has chosen is one or none.
    let chosen = r#"<choiceInput name="ci"><choice>x</choice><choice>y</choice></choiceInput><boolean>$ci.selectedIndices = 1</boolean>"#;
    assert_eq!(said(chosen), []);
}

#[test]
fn a_list_award_beside_a_plain_input_says_the_same_at_the_award() {
    for (award, kinds) in [
        ("<award><list>4</list></award>", vec![]),
        ("<award>$one</award>", vec![]),
        ("<award>$live</award>", vec![Info]),
        ("<award>1, 2</award>", vec![Error]),
        ("<award><list/></award>", vec![Error]),
        ("<award matchPartial>1, 2</award>", vec![Warning]),
        (
            "<award matchPartial>1, 2</award><award>7</award>",
            vec![Info],
        ),
        (
            "<award matchPartial>1, 2</award><award>3, 4</award>",
            vec![Warning, Error],
        ),
    ] {
        let answer = format!("<answer><mathInput/>{award}</answer>");
        assert_eq!(said(&answer), kinds, "{award}");
    }
}
