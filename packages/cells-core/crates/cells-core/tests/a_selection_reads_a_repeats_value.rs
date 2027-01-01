//! A selection's parameter may read a repeat's value, which is checked over
//! the values the repeat goes over, and a number that only a drag of what no
//! graph draws would change (CHOICES-2.1, CHOICES-2.5, #5346).

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{DiagnosticKind, Document};
use common::text;

/// The code of each error of `doc`, and the attribute it is at.
fn errors(doc: &Document) -> Vec<(&str, &str)> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| (d.code, d.attribute.as_deref().unwrap_or_default()))
        .collect()
}

#[test]
fn a_repeats_value_is_read_where_every_one_can_be_selected_from() {
    for (repeat, shows) in [
        (
            r#"<repeat for="2 3" valueName="v">"#.to_string(),
            "2, 3".to_string(),
        ),
        (
            r#"<repeatForSequence from="2" to="3" valueName="v">"#.into(),
            "2, 3".into(),
        ),
        (
            r#"<repeatForSequence from="6" to="2" step="-2" exclude="4" valueName="v">"#.into(),
            "6, 2".into(),
        ),
        // However many an input says there are.
        (
            r#"<repeatForSequence from="2" to="$n" valueName="v">"#.into(),
            "2, 3".into(),
        ),
        (r#"<repeat for="$s" valueName="v">"#.into(), "4, 5".into()),
        (r#"<repeat for="$one" valueName="v">"#.into(), "3".into()),
    ] {
        let close = match repeat.starts_with("<repeat ") {
            true => "</repeat>",
            false => "</repeatForSequence>",
        };
        let source = format!(
            r#"<mathInput name="n" prefill="3"/><setup><sequence name="s" from="4" to="5"/><selectFromSequence name="one" from="3" to="3"/></setup>
            <p name="p">{repeat}<selectFromSequence from="$v" to="$v"/>{close}</p>"#
        );
        let doc = load(&source).unwrap();
        assert_eq!(errors(&doc), [], "{repeat}");
        assert_eq!(text(&doc, "p"), shows, "{repeat}");
    }
}

#[test]
fn a_value_that_leaves_too_few_is_an_error_at_the_selection() {
    for repeat in [
        r#"<repeat for="1 3 5" valueName="v">@</repeat>"#,
        r#"<repeatForSequence from="2" to="5" valueName="v">@</repeatForSequence>"#,
        r#"<repeat for="$a" valueName="v">@</repeat>"#,
    ] {
        let repeat = repeat.replace('@', r#"<selectFromSequence to="$v" numToSelect="3"/>"#);
        let source = format!(
            r#"<setup><selectFromSequence name="a" to="9" numToSelect="2"/></setup><p>{repeat}</p>"#
        );
        let doc = load(&source).unwrap();
        assert_eq!(errors(&doc), [("doenet-e0073", "")], "{repeat}");
    }
    // What a reader changes is still one at the attribute.
    for repeat in [
        r#"<repeatForSequence from="$n" to="4" valueName="v">@</repeatForSequence>"#,
        r#"<repeat for="$n 4" valueName="v">@</repeat>"#,
    ] {
        let repeat = repeat.replace('@', r#"<selectFromSequence to="$v"/>"#);
        let doc = load(&format!(r#"<mathInput name="n" prefill="2"/>{repeat}"#)).unwrap();
        assert_eq!(errors(&doc), [("doenet-e0070", "to")], "{repeat}");
    }
}

#[test]
fn values_of_repeats_are_taken_together() {
    let doc = load(
        r#"<p name="p"><repeat for="5 6" valueName="v"><repeatForSequence from="$v" to="6" valueName="w"><selectFromSequence from="$w" to="$w+$v-5" numToSelect="$v-4"/></repeatForSequence></repeat></p>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc), []);
}

#[test]
fn a_point_no_graph_draws_changes_nothing() {
    let select = r#"<p name="p"><selectFromSequence from="3" to="$j"/>, <selectFromSequence to="3" numToSelect="$j" sort/></p>"#;
    let point = r#"<number name="j">3</number><point name="P">($j, 2)</point>"#;
    let doc = load(&format!("{point}{select}")).unwrap();
    assert_eq!(errors(&doc), []);
    assert_eq!(text(&doc, "p"), "3, 1, 2, 3");
    // Its own coordinates are still no parameter.
    let own = load(&format!(r#"{point}<selectFromSequence to="$P.x"/>"#)).unwrap();
    assert_eq!(errors(&own), [("doenet-e0070", "to")]);
    // One a graph draws, or something else writes, does.
    for changes in [
        "<graph>$P</graph>",
        r#"<graph><point extend="$P"/></graph>"#,
        r#"<graph><line through="$P (0,0)"/></graph>"#,
        r#"<updateValue target="$P.x" newValue="5"/>"#,
        r#"<mathInput bindValueTo="$P.x"/>"#,
        r#"<callAction target="$P" actionName="movePoint"/>"#,
    ] {
        let doc = load(&format!("{point}{changes}{select}")).unwrap();
        let errors = errors(&doc);
        assert!(
            errors.contains(&("doenet-e0070", "to")),
            "{changes}: {errors:?}"
        );
    }
}
