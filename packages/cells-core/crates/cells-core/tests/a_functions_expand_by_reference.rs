//! A function's `expand` may be a reference, followed as the document runs
//! (ATTRIBUTES-1.2, #3010), as its `simplify` is (#5710).

mod common;

use cells_core::Request;
use cells_core::testing::test_utils::load;

#[test]
fn a_functions_expand_follows_its_reference() {
    for simplify in ["", r#"simplify="none""#, r#"simplify="$level""#] {
        let mut doc = load(&format!(
            r#"<booleanInput name="on"/><text name="level">none</text>
               <function name="f" {simplify} expand="$on">(x+1)(x+2)</function>
               <function name="plain" {simplify}>(x+1)(x+2)</function>
               <function name="expanded" {simplify} expand>(x+1)(x+2)</function>
               <text name="p">$$f(y)</text><text name="off">$$plain(y)</text>
               <text name="full">$$expanded(y)</text><text name="says">$f.expand</text>"#
        ))
        .unwrap();
        let texts =
            |doc: &cells_core::Document| ["p", "off", "full", "says"].map(|n| common::text(doc, n));
        let [p, off, full, says] = texts(&doc);
        assert_eq!((&p, says.as_str()), (&off, "false"), "{simplify}");
        assert_ne!(off, full, "{simplify}");
        let on = doc.resolve_path("on").unwrap();
        let cell = doc.prop_cells(on, "value").unwrap()[0];
        doc.request(&[Request { cell, value: 1.0 }]);
        let [p, _, full, says] = texts(&doc);
        assert_eq!((p, says.as_str()), (full, "true"), "{simplify}");
    }
}
