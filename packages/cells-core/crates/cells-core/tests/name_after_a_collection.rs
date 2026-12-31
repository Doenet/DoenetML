//! A name an item holds, after a collection, with a property after it, is
//! an error that suggests an index, the rest kept (LISTS-2.3, #5139).

use cells_core::testing::test_utils::load;

#[test]
fn a_name_and_a_property_after_a_collection_suggest_an_index() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><point name="P">($v,3)</point></repeat>
<select name="s" numToSelect="2"><option><point name="P">(1,2)</point></option><option><point name="P">(3,4)</point></option></select>
<p>$r.P.x</p><p>$s.P.x</p>"#,
    )
    .unwrap();
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| (d.code, d.message.clone()))
        .collect();
    assert_eq!(found.len(), 2, "{found:?}");
    for ((code, message), (written, suggested)) in found
        .iter()
        .zip([("$r.P.x", "$r[1].P.x"), ("$s.P.x", "$s[1].P.x")])
    {
        assert_eq!(*code, "doenet-w0200");
        assert!(
            message.contains(&format!("`{written}`"))
                && message.contains(&format!("`{suggested}`")),
            "{message}"
        );
    }
}
