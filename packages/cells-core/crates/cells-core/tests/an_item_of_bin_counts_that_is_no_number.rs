//! A `<binCounts>` counts a text as the number it writes, and an item that
//! is no number is in no bin, with a warning at it, or at the tag for plain
//! text, the others counted (binCounts.not-a-number, #5704). Every count
//! was 0 beside a text, and nothing said where.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_text_is_its_number_and_what_is_none_is_in_no_bin() {
    let doc = load(
        r#"<p name="a"><binCounts bins="0 1 2"><text>0.5</text> <number>1.5</number></binCounts></p>
<p name="b"><binCounts bins="0 1 2"><number>x</number> <number>1.5</number></binCounts></p>
<p name="c"><binCounts bins="0 1 2"><text>apple</text> <number>1.5</number></binCounts></p>
<p name="d"><binCounts bins="0 1 2"><math/> <number>1.5</number></binCounts></p>
<p name="e"><binCounts bins="0 1 2">z 1.5</binCounts></p>"#,
    )
    .unwrap();
    for (name, shows) in [
        ("a", "1, 1"),
        ("b", "0, 1"),
        ("c", "0, 1"),
        ("d", "0, 1"),
        ("e", "0, 1"),
    ] {
        assert_eq!(shown(&doc, name), shows, "{name}");
    }
    let warnings = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0140")
        .count();
    assert_eq!(warnings, 4);
}
