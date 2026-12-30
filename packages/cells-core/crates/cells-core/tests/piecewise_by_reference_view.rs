//! A reference to a `<piecewiseFunction>` in a graph sends its pieces, as
//! the function itself does, not one piece holding them: the PreFigure
//! converter the export shares draws no piecewise piece of a piecewise
//! one, and the current core sends a copy's pieces (pretextParity,
//! piecewiseFunction.mdx).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// The `fDefinitions` of each piecewise function the graph draws.
fn definitions(src: &str) -> Vec<Value> {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    root.elements
        .values()
        .filter_map(|e| match e {
            Element::Component { properties, .. }
                if properties.get("componentType") == Some(&Value::from("piecewiseFunction")) =>
            {
                properties.get("fDefinitions").cloned()
            }
            _ => None,
        })
        .collect()
}

const PIECES: &str = r#"<piecewiseFunction name="H">
    <function domain="(-infinity,0)">0</function>
    <function domain="[0,0]">1/2</function>
    <function domain="(0,infinity)">1</function>
</piecewiseFunction>"#;

#[test]
fn a_reference_to_a_piecewise_function_sends_its_pieces() {
    let own = definitions(&format!("<graph>{PIECES}</graph>"));
    let referenced = definitions(&format!("<setup>{PIECES}</setup><graph>$H</graph>"));
    assert_eq!(own.len(), 1);
    assert_eq!(referenced.len(), 1);
    let pieces = &referenced[0][0]["fDefinitionsOfChildren"];
    assert_eq!(pieces.as_array().map(Vec::len), Some(3), "{referenced:?}");
    assert_eq!(referenced, own);
}
