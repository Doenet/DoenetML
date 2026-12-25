//! A `<legend>`'s label, as the current core's graphical components find
//! one: its last `<label>` (each of a legend's is an entry, none
//! superseded), else its name with `labelIsName`, else empty.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn a_legends_label_is_its_last_label() {
    for (legend, want) in [
        (
            r#"<legend name="l"><label>first</label><label>second</label></legend>"#,
            "[second]",
        ),
        (r#"<legend name="l"/>"#, "[]"),
        (
            r#"<legend name="l" labelIsName><label>z</label></legend>"#,
            "[z]",
        ),
        (r#"<legend name="l" labelIsName/>"#, "[l]"),
    ] {
        let d = load(&format!(
            r#"<graph><point name="A"/><point name="B" styleNumber="2"/>{legend}</graph>
               <p name="p">[$l.label]</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&d, "p"), want, "{legend}");
    }
}

#[test]
fn an_objects_label_is_still_its_last_label() {
    let d = load(
        r#"<graph><point name="A"><label>one</label><label>two</label></point></graph>
           <p name="p">$A.label</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "two");
}

/// A label with no style left to take is a warning at it
/// (legend.unpaired-labels), only where the DoenetML alone says what the
/// graph draws.
#[test]
fn a_label_that_pairs_with_nothing_is_a_warning() {
    const TWO: &str = "<legend><label>a</label><label>b</label></legend>";
    for (graphs, want) in [
        (format!(r#"<graph><line/>{TWO}</graph>"#), 1),
        (format!(r#"<graph>{TWO}</graph>"#), 2),
        // One style for lines, another for points; a closed shape is a line's.
        (format!(r#"<graph><line/><point/>{TWO}</graph>"#), 0),
        (format!(r#"<graph><line/><circle/>{TWO}</graph>"#), 1),
        (
            format!(
                r#"<graph><line/><circle/>{}</graph>"#,
                TWO.replace("<legend>", "<legend displayClosedSwatches>")
            ),
            0,
        ),
        // Two groups' styles, and an object in the style around it.
        (
            format!(
                r#"<graph><group styleNumber="2"><line/></group><line/>{TWO}</graph>"#
            ),
            0,
        ),
        // Every iteration in one style.
        (
            format!(
                r#"<graph><repeatForSequence length="3"><line/></repeatForSequence>{TWO}</graph>"#
            ),
            1,
        ),
        // What only a value says: nothing is told.
        (
            format!(
                r#"<graph><repeatForSequence length="3" valueName="v"><line styleNumber="$v"/></repeatForSequence>{TWO}</graph>"#
            ),
            0,
        ),
        (
            format!(r#"<graph><line name="l"/><line extend="$l" styleNumber="2"/>{TWO}</graph>"#),
            0,
        ),
        // An object shown again in another graph is for its label there.
        (
            r#"<graph><point name="p"/></graph><graph>$p<legend><label forObject="$p">p</label></legend></graph>"#.to_string(),
            0,
        ),
        // The one named takes its style, whatever the order.
        (
            r#"<graph><line name="l"/><point/><legend><label>a</label><label>b</label><label forObject="$l">l</label></legend></graph>"#.to_string(),
            1,
        ),
        (
            r#"<graph><point name="p"/></graph><graph><point/><legend><label forObject="$p">p</label></legend></graph>"#.to_string(),
            1,
        ),
    ] {
        let doc = load(&graphs).unwrap();
        let found = (doc.diagnostics().iter())
            .filter(|d| d.code == "cells-legend-label-unpaired")
            .count();
        assert_eq!(found, want, "{graphs}");
    }
}
