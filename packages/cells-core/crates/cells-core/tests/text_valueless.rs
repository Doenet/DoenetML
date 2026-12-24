//! In a `<text>`'s content, a component with no value to show (a `<line>`)
//! is a blank with a warning at the reference (`doenet-w0203`,
//! REFERENCES-2.2), not an error.

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::text as shown;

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

/// A list of points (`$rect.vertices`) in a text: the text is blank,
/// with a warning, and the document loads (it failed with
/// `cells-arity-mismatch`).
#[test]
fn a_list_of_points_or_coordinates_in_a_text_loads_with_a_warning() {
    let src = r#"<rectangle vertices="(-3,-4) (5,6)" name="rect"/><p name="q"><text>v = $rect.vertices</text></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(shown(&doc, "q"), "v = ");
    assert_eq!(codes(&doc), ["cells-unsupported"]);
}

/// A point's coordinates read whole in a text (`$p.xs`, `$v.head.xs`)
/// are their texts joined with commas, and an indexed one its own (#2989).
#[test]
fn a_points_coordinates_in_a_text_are_joined() {
    for (src, name, shows) in [
        (
            r#"<point name="p">(1,2)</point><p name="q"><text>xs = $p.xs</text></p>"#,
            "q",
            "xs = 1, 2",
        ),
        (
            r#"<point name="p">(1,2)</point><p name="q">xs = $p.xs</p><p name="r"><text>[$q.text]</text></p>"#,
            "r",
            "[xs = 1, 2]",
        ),
        (
            r#"<vector name="v" tail="(1,1)" head="(4,5)"/><p name="q">$v.xs[1].text|$v.head.xs|$v.xs</p>"#,
            "q",
            "3|4, 5|3, 4",
        ),
    ] {
        let doc = load(src).unwrap();
        assert_eq!(shown(&doc, name), shows, "{src}");
        assert!(codes(&doc).is_empty(), "{src}: {:?}", codes(&doc));
    }
}
