//! An input bound to a value the DoenetML generates never writes it: a
//! warning at load where the change is undone (INTERACTION-1.1,
//! INHERITANCE-2.3, #3178).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn warned(source: &str) -> usize {
    let doc = load(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "cells-request-lands-nowhere")
        .count()
}

#[test]
fn an_input_on_a_generated_value_is_warned_of() {
    let math = r#"<mathInput name="i" bindValueTo="$REF"/>"#;
    let text = r#"<textInput name="i">$REF</textInput>"#;
    let slider = r#"<slider name="i" from="0" to="9" bindValueTo="$REF"/>"#;
    for (before, reference, input) in [
        (r#"<sequence name="s" to="3"/>"#, "s[2]", math),
        (r#"<sequence name="s" to="3"/>"#, "s[2]", slider),
        (r#"<sequence name="s" to="$n"/>"#, "s[2]", math),
        (r#"<sequence name="s" to="$n"/>"#, "s[9]", math),
        (r#"<sequence name="s" to="$n"/>"#, "s[2]", slider),
        (
            r#"<sequence name="t" to="3"/><sequence name="s" extend="$t"/>"#,
            "s[2]",
            math,
        ),
        (
            r#"<sequence name="t" to="3"/><math name="s">$t[2]</math>"#,
            "s",
            math,
        ),
        (
            r#"<sequence name="s" type="letters" from="a" to="c"/>"#,
            "s[2]",
            text,
        ),
        (
            r#"<sequence name="s" type="letters" from="a" length="$n"/>"#,
            "s[2]",
            text,
        ),
        (
            r#"<sequence name="s" type="math" from="x" step="y" length="$n"/>"#,
            "s[2]",
            math,
        ),
        (
            r#"<selectFromSequence name="s" to="9" numToSelect="2"/>"#,
            "s[2]",
            math,
        ),
        (
            r#"<repeatForSequence name="s" to="3" valueName="v"><number>$v</number></repeatForSequence>"#,
            "s[2]",
            math,
        ),
        (
            r#"<repeatForSequence name="s" to="3" valueName="v" indexName="k"><number>$v</number></repeatForSequence>"#,
            "s[2].k",
            math,
        ),
        (
            r#"<repeatForSequence name="s" to="$n" valueName="v"><number>$v</number></repeatForSequence>"#,
            "s[2]",
            math,
        ),
    ] {
        let source = format!(
            r#"<mathInput name="n" prefill="3"/>{before}{}"#,
            input.replace("REF", reference)
        );
        assert_eq!(warned(&source), 1, "{source}");
    }
}

#[test]
fn an_input_on_what_takes_a_change_is_not() {
    for source in [
        r#"<sequence name="s" to="3" fixed="false"/><mathInput name="i">$s[2]</mathInput>"#,
        r#"<repeatForSequence name="r" to="3"><number>7</number></repeatForSequence><mathInput name="i">$r[2]</mathInput>"#,
        r#"<repeat name="r" for="4 5" valueName="v"><number>$v</number></repeat><mathInput name="i">$r[2]</mathInput>"#,
        // The sequence decides where the slider ends, not what it is on.
        r#"<sequence name="s" to="9"/><number name="k">4</number><slider name="i" from="0" to="$s[9]" bindValueTo="$k"/>"#,
        // Past the end: it names nothing, said where it is written.
        r#"<sequence name="s" to="3"/><mathInput name="i">$s[5]</mathInput>"#,
        r#"<repeatForSequence name="r" to="3" valueName="v"><number>$v</number></repeatForSequence><mathInput name="i">$r[4]</mathInput>"#,
    ] {
        assert_eq!(warned(source), 0, "{source}");
    }
    let mut doc = load(
        r#"<sequence name="s" to="$n"/><mathInput name="n" prefill="3"/><mathInput name="i">$s[2]</mathInput><p name="p">$s</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "i", "7");
    assert_eq!(
        (text(&doc, "i"), text(&doc, "p")),
        ("2".into(), "1, 2, 3".into())
    );
}
