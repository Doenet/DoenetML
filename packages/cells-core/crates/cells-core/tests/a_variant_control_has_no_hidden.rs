//! A `<variantControl>` shows nothing: `$vc.hide` and `$vc.hidden` name
//! nothing, an error at each reference (DIAGNOSTICS-2.7, #5057).

use cells_core::testing::test_utils::load;

#[test]
fn hide_and_hidden_name_nothing() {
    let doc =
        load(r#"<variantControl name="vc" numVariants="3"/><p>$vc.hide</p><p>$vc.hidden</p>"#)
            .unwrap();
    let n = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-e0106")
        .count();
    assert_eq!(n, 2, "{:?}", doc.diagnostics());
}
