//! A reference to a region in another graph is a region there, as the
//! current core's (#4960): the region types are copyable, as a half-plane
//! is, and the copy draws what the region draws.

use cells_core::testing::test_utils::{load, load_unpruned};

#[test]
fn a_region_referred_to_in_another_graph_is_a_region_there() {
    for src in [
        r#"<graph><function name="f">x</function><regionBetweenCurveXAxis name="r" function="$f" boundaryValues="1 3"/></graph><graph>$r</graph>"#,
        r#"<graph><function name="f1">x</function><function name="f2">0</function><regionBetweenCurves name="r" boundaryValues="1 3">$f1 $f2</regionBetweenCurves></graph><graph>$r</graph>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind == cells_core::DiagnosticKind::Accessibility),
            "{src}: {:?}",
            doc.diagnostics()
        );
        let full = load_unpruned(src).unwrap();
        assert_eq!(
            cells_core::testing::views_agree(&full, &doc),
            Ok(()),
            "{src}"
        );
    }
}
