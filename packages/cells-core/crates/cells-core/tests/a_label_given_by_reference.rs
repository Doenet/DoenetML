//! A reference to a `<label>` in a shape is the shape's label, as one
//! written there is and as on the current core; it was silently none.

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn a_shape_takes_it() {
    for shape in [
        r#"<circle name="s">$l</circle>"#,
        r#"<polygon name="s" vertices="(1,2) (3,4) (5,1)">$l</polygon>"#,
        r#"<triangle name="s">$l</triangle>"#,
        r#"<rectangle name="s">$l</rectangle>"#,
        r#"<regularPolygon name="s">$l</regularPolygon>"#,
        r#"<polyline name="s" vertices="(1,2) (3,4)">$l</polyline>"#,
        r#"<lineSegment name="s">$l</lineSegment>"#,
        r#"<ray name="s">$l</ray>"#,
        r#"<parabola name="s">$l</parabola>"#,
        r#"<bestFitLine name="s" data="(1,2) (3,4)">$l</bestFitLine>"#,
        r#"<curve name="s" through="(1,2) (3,4)">$l</curve>"#,
        // A later one replaces it, as it does one written.
        r#"<circle name="s"><label>own</label>$l</circle>"#,
    ] {
        let mut doc = load(&format!(
            r#"<numberInput name="n" value="2"/><setup><label name="l">A$n</label></setup><graph>{shape}</graph><p name="p">$s.label</p>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).all(|d| d.code != "doenet-w0203"),
            "{shape}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(text(&doc, "p"), "A2", "{shape}");
        set(&mut doc, "n", "value", 3.0);
        assert_eq!(text(&doc, "p"), "A3", "{shape}");
    }
}

/// What reads its content reads the reference as that.
#[test]
fn what_reads_its_content_says_it_cannot_read_one() {
    for shape in [
        "<point>$l</point>",
        "<curve>$l</curve>",
        "<vector>$l</vector>",
    ] {
        let doc = load(&format!(
            r#"<setup><label name="l">A</label></setup><graph>{shape}</graph>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.code == "doenet-w0203"),
            "{shape}"
        );
    }
}

/// The diagnostics made from the source alone are those of a load.
#[test]
fn a_shape_with_one_is_told_of_alike() {
    for source in [
        r#"<setup><label name="l">A</label></setup><graph><circle>$l</circle></graph>"#,
        r#"<setup><shortDescription name="d">A</shortDescription></setup><graph>$d</graph>"#,
    ] {
        let doc = load(source).unwrap();
        let json = cells_core::testing::test_utils::dast_json(source);
        let dast = cells_core::dast::load(json.as_bytes()).unwrap();
        let codes = |list: &[cells_core::Diagnostic]| -> Vec<String> {
            list.iter().map(|d| d.code.to_string()).collect()
        };
        assert_eq!(
            codes(&cells_core::diagnose(&dast)),
            codes(doc.diagnostics()),
            "{source}"
        );
    }
}
