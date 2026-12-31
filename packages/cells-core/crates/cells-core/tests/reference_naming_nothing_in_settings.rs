//! A reference that names nothing, written in a setting, is one error at
//! it (DIAGNOSTICS-2.7): a math's `simplify` and a paginator's labels
//! (once a debug assertion: a text held as a number), and a selection's
//! parameter, which was an error at the parameter instead (#5398).

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap();
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn a_setting_naming_nothing_is_one_error_at_the_reference() {
    for src in [
        r#"<math simplify="$nothing">x</math>"#,
        // With a paginator to name: controls naming none are an error of
        // their own (#5557).
        r#"<paginator name="p"><p>a</p></paginator><paginatorControls paginator="$p" previousLabel="$nothing"/>"#,
        r#"<p><selectFromSequence to="$nothing"/></p>"#,
        r#"<selectFromSequence name="a" to="3"/><selectFromSequence to="$a+$nothing"/>"#,
        r#"<selectFromSequence length="$nothing"/>"#,
        r#"<selectFromSequence from="1" to="5" exclude="$nothing" numToSelect="4"/>"#,
    ] {
        assert_eq!(codes(src), ["doenet-e0104"], "{src}");
    }
}
