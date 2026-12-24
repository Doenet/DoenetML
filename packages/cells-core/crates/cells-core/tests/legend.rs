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
