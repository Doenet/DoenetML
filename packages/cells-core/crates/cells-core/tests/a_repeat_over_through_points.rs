//! A repeat over the points a circle, a curve or a parabola goes through
//! has an iteration for each (REPEATS-2.1), as one over a polygon's vertices
//! does: it was an internal error.

mod common;

use cells_core::testing::test_utils::load;

const ITEMS: &str =
    r#"<repeat for="$c.throughPoints" valueName="v" indexName="i">$i:$v$v.x;</repeat>"#;

#[test]
fn each_is_an_item() {
    for tag in ["circle", "curve", "parabola"] {
        for through in ["(1,1) (2,4)", "$P (2,4)", "$P $Q"] {
            let doc = load(&format!(
                r#"<point name="P">(1,1)</point><point name="Q">(2,4)</point><graph decorative><{tag} name="c" through="{through}"/></graph><p name="p">{ITEMS}</p>"#
            ))
            .unwrap();
            let p = doc.resolve_path("p").unwrap();
            let shown = doc.rendered_text(p);
            assert_eq!(shown, "1:(1, 1)1;, 2:(2, 4)2;", "{tag} through {through}");
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        }
    }
}

/// As many as are there now, of a repeat whose count a reader enters.
#[test]
fn they_follow_a_live_count() {
    for tag in ["circle", "curve"] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="2"/><graph decorative><repeatForSequence name="r" length="$n" valueName="v"><point>($v,$v^2)</point></repeatForSequence><{tag} name="c" through="$r"/></graph><p name="p">{ITEMS}</p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "1:(1, 1)1;, 2:(2, 4)2;", "{tag}");
        common::type_into(&mut doc, "n", "3");
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(
            doc.rendered_text(p),
            "1:(1, 1)1;, 2:(2, 4)2;, 3:(3, 9)3;",
            "{tag}"
        );
    }
}
