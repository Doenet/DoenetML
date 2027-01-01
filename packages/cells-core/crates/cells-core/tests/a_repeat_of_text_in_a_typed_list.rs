//! A repeat in a typed list or a sort whose iterations each hold text
//! beside a reference (`$v^2` with no tag around it) is an error
//! (list.typed-tags, LISTS-2.11): its text is never left out in silence.

use cells_core::testing::test_utils::load;

#[test]
fn it_is_an_error() {
    let repeat = r#"<repeat name="r" for="1 2" valueName="v">$v^2</repeat>"#;
    for source in [
        format!(r#"<list type="math">{repeat}</list>"#),
        format!(r#"<list type="text">{repeat}</list>"#),
        format!(r#"<list type="number">{repeat}</list>"#),
        format!(r#"<sort>{repeat}</sort>"#),
        format!(r#"{repeat}<list type="math">$r</list>"#),
    ] {
        let doc = load(&source).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"),
            "{source}: {:?}",
            doc.diagnostics()
        );
    }
}

#[test]
fn one_in_a_tag_is_an_item() {
    let doc = load(
        r#"<p name="p"><list type="math"><repeat for="1 2" valueName="v"> <math>$v^2</math> </repeat></list></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "1², 2²"
    );
}
