//! A cycle through an element made from a reference is an error at that
//! reference, not at the element (DIAGNOSTICS-2.5, #5233); a type error
//! of such an element stays at the element.

use cells_core::dast::{NodeId, NodeKind};
use cells_core::testing::test_utils::{dast_json, load};

/// Each error's code and what it marks: a reference by its text, an
/// element by its tag.
fn marks(src: &str) -> Vec<(&'static str, String)> {
    let doc = load(src).unwrap();
    let d = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
    let lab = |n: NodeId| match d.kind(n) {
        NodeKind::Element => format!("<{}>", d.str(n)),
        k => format!("{k:?}"),
    };
    (doc.diagnostics().iter())
        .filter(|x| x.kind == cells_core::DiagnosticKind::Error)
        .map(|x| (x.code, x.node.map(lab).unwrap_or_default()))
        .collect()
}

#[test]
fn a_cycle_through_an_extend_is_an_error_at_its_reference() {
    let cycle = ("doenet-e0005", "Macro".to_string());
    for (src, n) in [
        (r#"<math name="z" extend="$z"/>"#, 1),
        (
            r#"<math extend="$b1" name="b2"/><math extend="$b2" name="b1"/>"#,
            2,
        ),
        (r#"<text name="v1"><text extend="$v1"/></text>"#, 1),
        (
            r#"<group name="k"><math extend="$l"/></group><group name="l"><math extend="$k"/></group>"#,
            2,
        ),
        (
            r#"<select name="s"><option><math extend="$s"/></option></select>"#,
            1,
        ),
    ] {
        assert_eq!(marks(src), vec![cycle.clone(); n], "{src}");
    }
}

#[test]
fn a_type_error_of_an_extend_stays_at_the_element() {
    assert_eq!(
        marks(r#"<group name="g"><text>a</text><math extend="$g"/></group>"#),
        [("doenet-e0065", "<math>".to_string())]
    );
}
