//! In a `<text>`'s content, a component with no value to show (a `<line>`)
//! is a blank with a warning at the reference (`doenet-w0203`,
//! REFERENCES-2.2), not an error.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn codes(doc: &Document) -> Vec<&str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

/// A line alone, and a line among text: a blank in its place.
#[test]
fn a_line_in_a_text_is_a_blank_with_a_warning() {
    let alone =
        load(r#"<line name="l" through="(0,0) (1,1)"/><p name="p"><text>$l</text></p>"#).unwrap();
    assert_eq!(shown(&alone, "p"), "＿");
    assert_eq!(codes(&alone), ["doenet-w0203"]);
    let among =
        load(r#"<line name="l" through="(0,0) (1,1)"/><p name="p"><text>a $l b</text></p>"#)
            .unwrap();
    assert_eq!(shown(&among, "p"), "a ＿ b");
    assert_eq!(codes(&among), ["doenet-w0203"]);
}

/// A property of the line is a value, shown as before.
#[test]
fn a_property_of_a_line_is_shown() {
    let doc =
        load(r#"<line name="l" through="(0,0) (1,1)"/><p name="p"><text>$l.slope</text></p>"#)
            .unwrap();
    assert_eq!(shown(&doc, "p"), "1");
    assert_eq!(codes(&doc), Vec::<&str>::new());
}
