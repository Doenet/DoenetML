//! A component refused inside a `<text>`, which draws no children, has its
//! error box drawn after the text, where its content would show it
//! (DIAGNOSTICS-1.2, #3898).

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The types of the elements the paragraph named `p` holds, in order.
fn kinds(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.flat_dast(&doc)).unwrap();
    let id = view.id_of(doc.resolve_path("p").unwrap()).unwrap();
    let p = &root["elements"][id.to_string()];
    (p["children"].as_array().unwrap().iter())
        .filter_map(|c| c["id"].as_u64())
        .map(|k| {
            let el = &root["elements"][k.to_string()];
            match el["type"].as_str() {
                Some("element") => el["name"].as_str().unwrap_or("").to_string(),
                other => other.unwrap_or("").to_string(),
            }
        })
        .collect()
}

#[test]
fn a_select_in_error_in_a_text_has_its_box_after_the_text() {
    let select = r#"<select><option selectForVariants="apple">apple</option><option selectForVariants="cherry">cherry</option></select>"#;
    let head = r#"<variantControl variantNames="apple banana cherry" numVariants="3"/>"#;
    let in_text = kinds(&format!(
        r#"{head}<p name="p">We have a <text>{select}</text>!</p>"#
    ));
    let in_p = kinds(&format!(r#"{head}<p name="p">We have a {select}!</p>"#));
    assert_eq!(in_p.iter().filter(|k| *k == "error").count(), 1, "{in_p:?}");
    assert_eq!(
        in_text.iter().filter(|k| *k == "error").count(),
        1,
        "{in_text:?}"
    );
    let at = in_text.iter().position(|k| k == "error").unwrap();
    assert_eq!(in_text[..at], ["text"], "{in_text:?}");
}

/// A text with no error inside draws no box.
#[test]
fn a_text_with_no_error_draws_no_box() {
    let shown = kinds(r#"<p name="p">We have <text><number>1</number> apple</text>!</p>"#);
    assert!(!shown.iter().any(|k| k == "error"), "{shown:?}");
}
