//! The older count names (`numComponents`, `numValues`, `numPoints`,
//! `numVectors`) name nothing on a `<list>`: an error at each that
//! suggests `numItems` (LISTS-2.3, #5256).

use cells_core::testing::test_utils::load;

#[test]
fn older_count_names_name_nothing_on_a_list() {
    for (ty, items) in [
        ("number", "1 2 3"),
        ("point", "(1,2) (3,4)"),
        ("vector", "(1,2)"),
    ] {
        let doc = load(&format!(
            r#"<list name="l" type="{ty}">{items}</list><p>$l.numComponents|$l.numValues|$l.numPoints|$l.numVectors|$l.numItems</p>"#
        ))
        .unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-w0200")
            .collect();
        assert_eq!(errors.len(), 4, "{ty}: {errors:?}");
        assert!(errors.iter().all(|d| d.message.contains("`$l.numItems`")));
    }
}
