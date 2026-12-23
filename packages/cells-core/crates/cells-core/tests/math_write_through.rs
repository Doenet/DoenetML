//! A `<math>` of maths and references, asked for a new value (a math input
//! bound to it), writes each part where it stands: `x + y`, its `y` a
//! `<math>`, set to `x + 2` writes `2` to it, as the current core does
//! (CORE-REQUESTS row 77). A value of another shape, or a number's part
//! that is no number, writes nothing and the input snaps back.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn enter_math(doc: &mut Document, name: &str, s: &str) {
    let h = doc.parse_math(s).unwrap();
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

#[test]
fn a_math_of_a_math_writes_the_part_through() {
    let mut doc = load(
        r#"<p><math name="m2">x + <math name="m3">y</math></math></p>
           <mathInput name="mi" bindValueTo="$m2"/>"#,
    )
    .unwrap();
    enter_math(&mut doc, "mi", "x+2");
    assert_eq!(shown(&doc, "m2"), "x + 2");
    assert_eq!(shown(&doc, "m3"), "2");
    assert_eq!(shown(&doc, "mi"), "x + 2");
    // Another shape writes nothing: the input snaps back.
    enter_math(&mut doc, "mi", "x*3");
    assert_eq!(shown(&doc, "m2"), "x + 2");
    assert_eq!(shown(&doc, "mi"), "x + 2");
}

#[test]
fn a_math_of_a_reference_writes_the_referent() {
    let mut doc = load(
        r#"<number name="n">3</number><math name="m">x + $n</math>
           <mathInput name="mi" bindValueTo="$m"/>"#,
    )
    .unwrap();
    enter_math(&mut doc, "mi", "x+5");
    assert_eq!(shown(&doc, "n"), "5");
    assert_eq!(shown(&doc, "m"), "x + 5");
    // A number's part that is no number writes nothing.
    enter_math(&mut doc, "mi", "x+z");
    assert_eq!(shown(&doc, "n"), "5");
    assert_eq!(shown(&doc, "mi"), "x + 5");
}
