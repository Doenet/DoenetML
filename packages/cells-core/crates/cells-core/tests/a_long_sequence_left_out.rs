//! A selection leaves out as many values as its `exclude` gives, a sequence
//! of more than an operator reads too (CHOICES-2.4, #5447).

use cells_core::testing::test_utils::load_with_seed;

#[test]
fn a_long_sequence_leaves_out_every_value() {
    let shown = |doc: &str, seed: u64| -> (Vec<f64>, Vec<&'static str>) {
        let doc = load_with_seed(doc, seed).unwrap();
        let shown = doc.rendered_text(doc.resolve_path("p").unwrap());
        let errors = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        (
            shown.split(", ").filter_map(|x| x.parse().ok()).collect(),
            errors,
        )
    };
    for seed in 0..12 {
        // Only 1 and the even numbers are left: coprime with 1 alone.
        let (n, errors) = shown(
            r#"<setup><sequence name="odds" from="3" to="1999" step="2"/></setup><p name="p"><selectFromSequence to="2000" exclude="$odds" numToSelect="2" coprime/></p>"#,
            seed,
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert!(n.len() == 2 && n.contains(&1.0), "{n:?}");
        // One value, beside a number left out of its own; any even one.
        let (n, errors) = shown(
            r#"<setup><sequence name="odds" from="1" to="1999" step="2"/></setup><p name="p"><selectFromSequence to="2000" exclude="$odds 2"/></p>"#,
            seed,
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert!(n.len() == 1 && n[0] % 2.0 == 0.0 && n[0] > 2.0, "{n:?}");
        // As many as are left, and one more, an error.
        let left = |n: u32| {
            format!(
                r#"<setup><sequence name="most" from="4" to="500"/></setup><p name="p"><selectFromSequence to="500" exclude="$most" numToSelect="{n}" sort/></p>"#
            )
        };
        assert_eq!(shown(&left(3), seed), (vec![1.0, 2.0, 3.0], vec![]));
        assert_eq!(shown(&left(4), seed).1, ["doenet-e0073"]);
    }
}
