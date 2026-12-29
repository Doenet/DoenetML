//! A curve's control directions, read and written as words
//! (`$c.vectorControlDirections`), and its settings given by a reference.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

/// Types `s` into the text input `name`.
fn type_text(doc: &mut Document, name: &str, s: &str) {
    let id = doc.typed_text(s);
    let t = set(doc, name, "value", id);
    assert!(t.dropped.is_empty(), "dropped {:?}", t.dropped);
}

const CURVE: &str = r#"<textInput name="dir" prefill="previous"/><mathInput name="ten" prefill="0.4"/>
<graph><curve name="c" through="(1,2) (3,4) (-5,6)" splineTension="$ten"><bezierControls>
<controlVectors direction="$dir">(3,1)</controlVectors><controlVectors direction="both">(1,0) (0,1)</controlVectors>
</bezierControls></curve><curve name="d" through="(1,2) (3,4)"/></graph>
<textInput name="w" bindValueTo="$c.vectorControlDirections[2]"/>
<textInput name="w1" bindValueTo="$c.vectorControlDirections[1]"/>
<p name="p">$c.vectorControlDirections</p><p name="q">$c.vectorControlDirections[2]|$d.vectorControlDirections</p>
<p name="t">$c.splineTension $d.splineTension</p><p name="v">$dir</p>"#;

/// Each direction is its word, as the current core shows it.
#[test]
fn a_control_direction_reads_as_its_word() {
    let mut doc = load(CURVE).unwrap();
    assert_eq!(text(&doc, "p"), "previous, both, none");
    assert_eq!(text(&doc, "q"), "both|none, none");
    // A direction by a reference follows it; other text is `symmetric`.
    type_text(&mut doc, "dir", " Next ");
    assert_eq!(text(&doc, "p"), "next, both, none");
    type_text(&mut doc, "dir", "sideways");
    assert_eq!(text(&doc, "p"), "symmetric, both, none");
}

/// A word written to one changes it, or the text its direction is given
/// by; any other text changes nothing.
#[test]
fn a_word_written_is_the_direction() {
    let mut doc = load(CURVE).unwrap();
    type_text(&mut doc, "w", "None");
    assert_eq!(text(&doc, "p"), "previous, none, none");
    let sideways = doc.typed_text("sideways");
    set(&mut doc, "w", "value", sideways);
    assert_eq!(text(&doc, "p"), "previous, none, none");
    type_text(&mut doc, "w1", "both");
    assert_eq!(text(&doc, "p"), "both, none, none");
    assert_eq!(text(&doc, "v"), "both");
}

/// A tension by a reference, held from 0 to 1.
#[test]
fn a_spline_tension_follows_its_reference() {
    let mut doc = load(CURVE).unwrap();
    assert_eq!(text(&doc, "t"), "0.4 0.8");
    type_into(&mut doc, "ten", "3");
    assert_eq!(text(&doc, "t"), "1 0.8");
}

/// The words' own name is the core's alone.
#[test]
fn the_words_have_no_name_of_their_own() {
    let doc = load(
        r#"<graph><curve name="c" through="(1,2) (3,4)"/></graph><p name="p">$c.controlDirectionWords</p>"#,
    );
    assert!(doc.is_err() || !text(&doc.unwrap(), "p").contains("none"));
}
