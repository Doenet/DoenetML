//! A selection's parameters checked over every value they can take
//! together (CHOICES-2.5, #5395): one that some pick makes no number fails
//! as the selection, not as a form the load can't read; an index with no
//! end is told by how the parameters differ; and a count is held whatever
//! it can be, up to as many as one selection draws.

use cells_core::testing::test_utils::load;
mod common;
use common::{text, type_into};

/// The errors of `src`, each its code and whether it is at an attribute.
fn errors(src: &str) -> Vec<(String, bool)> {
    (load(src).unwrap().diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| (d.code.to_string(), d.attribute.is_some()))
        .collect()
}

/// One error, at the selection and not at an attribute; a fixed sequence
/// that is too short has a code of its own.
fn fails_as_a_whole(src: &str) {
    let errors = errors(src);
    let [(code, false)] = &errors[..] else {
        panic!("{src}: {errors:?}");
    };
    assert!(
        ["doenet-e0073", "doenet-e0036"].contains(&&code[..]),
        "{src}: {code}"
    );
}

fn always_made(src: &str) {
    assert_eq!(errors(src), [], "{src}");
}

const X_OR_1: &str = r#"<select name="b"><option><math>x</math></option><option><number>1</number></option></select>"#;

#[test]
fn a_value_that_some_pick_makes_no_number_fails_the_selection() {
    fails_as_a_whole(&format!(
        r#"{X_OR_1}<selectFromSequence from="$b" to="$b+3"/>"#
    ));
    fails_as_a_whole(&format!(
        r#"{X_OR_1}<selectPrimeNumbers from="0*$b+2" to="20"/>"#
    ));
    fails_as_a_whole(
        r#"<selectFromSequence name="a" to="2"/><number name="m">1/($a-1)</number><selectFromSequence from="$m" to="$m+3"/>"#,
    );
}

/// A form CHOICES-2.6 does not list is still the parameter's error.
#[test]
fn a_form_that_cant_be_analysed_is_an_error_at_it() {
    let src = r#"<selectFromSequence name="a" to="3"/><math name="m">$a^2</math><selectFromSequence to="$m"/>"#;
    assert_eq!(errors(src), [("doenet-e0074".to_string(), true)]);
}

#[test]
fn a_math_of_a_pick_is_read() {
    let math = r#"<selectFromSequence name="a" to="3"/><math name="m">$a + 2</math>"#;
    always_made(&format!(
        r#"{math}<selectFromSequence to="6" numToSelect="$m"/>"#
    ));
    fails_as_a_whole(&format!(
        r#"{math}<selectFromSequence to="4" numToSelect="$m"/>"#
    ));
    let max =
        r#"<selectFromSequence name="a" to="3"/><math name="m">max($a, 2) + floor($a/2)</math>"#;
    always_made(&format!(
        r#"{max}<selectFromSequence to="$m" numToSelect="2"/>"#
    ));
    fails_as_a_whole(&format!(
        r#"{max}<selectFromSequence to="$m" numToSelect="3"/>"#
    ));
}

/// A repeat's value, over the values it goes over (#5346).
#[test]
fn a_repeats_value_is_read() {
    always_made(
        r#"<repeatForSequence from="3" to="5" valueName="v"><selectFromSequence to="$v" numToSelect="3"/></repeatForSequence>"#,
    );
    fails_as_a_whole(
        r#"<repeatForSequence from="2" to="5" valueName="v"><selectFromSequence to="$v" numToSelect="3"/></repeatForSequence>"#,
    );
    let over = |n: u32| {
        format!(
            r#"<selectFromSequence name="a" from="2" to="9" numToSelect="2"/><repeat for="$a" valueName="v"><selectFromSequence to="$v" numToSelect="{n}"/></repeat>"#
        )
    };
    always_made(&over(2));
    fails_as_a_whole(&over(3));
    let endless = |n: u32| {
        format!(
            r#"<mathInput name="n" prefill="3"/><repeatForSequence from="2" to="$n" valueName="v"><selectFromSequence to="$v" numToSelect="{n}"/></repeatForSequence>"#
        )
    };
    always_made(&endless(2));
    assert_eq!(errors(&endless(3)).len(), 1);
}

#[test]
fn an_index_with_no_end_is_told_by_how_the_parameters_differ() {
    let in_repeat = |selection: &str| {
        format!(
            r#"<mathInput name="n" prefill="2"/><repeatForSequence to="$n" indexName="i">{selection}</repeatForSequence>"#
        )
    };
    for held in [
        r#"<selectFromSequence from="$i" to="$i+5" numToSelect="6"/>"#,
        r#"<selectFromSequence from="$i" to="2$i" numToSelect="2"/>"#,
        r#"<selectFromSequence to="$i" numToSelect="$i"/>"#,
        r#"<selectFromSequence from="-$i" to="$i" numToSelect="2$i" exclude="0"/>"#,
        r#"<selectFromSequence from="$i" to="$i+0.3" step="0.1" numToSelect="4"/>"#,
        r#"<selectFromSequence to="5" numToSelect="$i+4" withReplacement/>"#,
        r#"<selectFromSequence type="math" from="$i" to="$i+3" numToSelect="4"/>"#,
    ] {
        always_made(&in_repeat(held));
    }
    for fails in [
        r#"<selectFromSequence from="$i" to="$i+5" numToSelect="7"/>"#,
        r#"<selectFromSequence from="$i" to="$i+5" numToSelect="6" exclude="1"/>"#,
        r#"<selectFromSequence to="$i" numToSelect="$i+1"/>"#,
        r#"<selectFromSequence from="-$i" to="$i" numToSelect="2$i+1" exclude="0"/>"#,
        r#"<selectFromSequence from="$i" to="100"/>"#,
        r#"<selectFromSequence to="5" numToSelect="$i-2" withReplacement/>"#,
    ] {
        assert_eq!(errors(&in_repeat(fails)).len(), 1, "{fails}");
    }
}

/// Every value drawn is there, past those a selection holds at first, also
/// in an iteration a reader adds.
#[test]
fn a_count_past_those_held_at_first_draws_them_all() {
    let shown = |t: &str| {
        let mut n: Vec<u32> = t.split(", ").map(|x| x.trim().parse().unwrap()).collect();
        n.sort_unstable();
        n
    };
    let doc = load(
        r#"<selectFromSequence name="a" from="39" to="40"/><p name="p"><selectFromSequence to="$a" numToSelect="$a"/></p><p name="q">$a</p>"#,
    )
    .unwrap();
    let n: u32 = text(&doc, "q").trim().parse().unwrap();
    assert_eq!(shown(&text(&doc, "p")), (1..=n).collect::<Vec<_>>());
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><repeatForSequence name="r" to="$n" indexName="i"><p name="p"><selectFromSequence to="$i+33" numToSelect="$i+33"/></p></repeatForSequence>"#,
    )
    .unwrap();
    type_into(&mut doc, "n", "3");
    assert_eq!(shown(&text(&doc, "r[3].p")), (1..=36).collect::<Vec<_>>());
}

/// What only a point no graph draws reads can't change (#5346): no reader
/// drags it. An action that moves the point writes it, and so does a drag
/// of one a graph draws.
#[test]
fn a_point_outside_a_graph_changes_nothing() {
    let read = |rest: &str| {
        format!(
            r#"<number name="j">3</number>{rest}<p name="p"><selectFromSequence from="3" to="$j"/></p>"#
        )
    };
    let undrawn = read(r#"<point name="P">($j, 2)</point>"#);
    always_made(&undrawn);
    let doc = load(&undrawn).unwrap();
    assert_eq!(text(&doc, "p"), "3");
    // Its own coordinate is its own to move, drawn or not.
    let own = r#"<number name="j">3</number><point name="P">($j, 2)</point><p><selectFromSequence from="3" to="$P.x"/></p>"#;
    assert_eq!(errors(own).len(), 1);
    for changes in [
        r#"<graph><point>($j, 2)</point></graph>"#,
        r#"<point name="P">($j, 2)</point><graph>$P</graph>"#,
        r#"<point name="P">($j, 2)</point><updateValue target="$P.x" newValue="5"/>"#,
        r#"<point>($j, 2)</point><mathInput bindValueTo="$j"/>"#,
    ] {
        assert_eq!(
            errors(&read(changes)),
            [("doenet-e0070".to_string(), true)],
            "{changes}"
        );
    }
}

/// An iteration an input adds may ask for more values than one selection
/// draws: the change is refused, never a selection cut short (ADR 0129).
#[test]
fn a_change_to_more_values_than_one_draws_is_refused() {
    for tag in [
        r#"<selectFromSequence from="1" numToSelect="100*$i" withReplacement/>"#,
        r#"<selectFromSequence type="letters" from="a" to="e" numToSelect="100*$i" withReplacement/>"#,
        r#"<selectRandomNumbers numToSelect="100*$i"/>"#,
        r#"<selectPrimeNumbers to="50" numToSelect="100*$i" withReplacement/>"#,
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="1"/><p name="p"><repeatForSequence length="$n" valueName="i">{tag}</repeatForSequence></p>"#
        ))
        .unwrap();
        let shown = |doc: &cells_core::Document| text(doc, "p").split(", ").count();
        assert_eq!(shown(&doc), 100, "{tag}: {:?}", doc.diagnostics());
        type_into(&mut doc, "n", "2");
        assert_eq!(shown(&doc), 300, "{tag}");
        let tick = type_into(&mut doc, "n", "3");
        assert!(tick.refused_rebuild().is_some(), "{tag}: {}", shown(&doc));
        assert_eq!(shown(&doc), 300, "{tag}");
    }
}
