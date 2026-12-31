//! Children written inside an extend of a group come after the group's, once,
//! where a reference shows the repeat, the conditional or the select they are
//! in again (REFERENCES-1.2, REFERENCES-1.6, #5513).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn they_are_there_once_by_reference() {
    for (holder, named, shown) in [
        (
            r#"<repeat name="r" for="1"><group name="h" extend="$g"><math name="m">5</math></group></repeat>"#,
            "$r|$r[1].h|$r[1].h.m",
            "1 5|1 5|5",
        ),
        (
            r#"<repeat name="r" for="1 2" valueName="v"><group extend="$g">a $v</group></repeat>"#,
            "$r",
            "1a 1, 1a 2",
        ),
        (
            r#"<conditionalContent name="r"><case condition="true"><group extend="$g"><math>5</math></group></case></conditionalContent>"#,
            "$r",
            "1 5",
        ),
        (
            r#"<select name="r"><option><group extend="$g"><math>5</math></group></option></select>"#,
            "$r",
            "1 5",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup><group name="g"><math>1</math></group>{holder}</setup><p name="p">{named}</p>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).all(|d| d.code.starts_with("doenet-a")),
            "{holder}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(
            common::text(&doc, "p").replace(' ', ""),
            shown.replace(' ', ""),
            "{holder}"
        );
    }
}
