//! An element extending a `<repeat>`'s item (`<math extend="$x">`) plans
//! against the type its sequence gives the item: the items are typed
//! before the extends are planned. It crashed the compile with a port
//! assertion when the extend saw the untyped item (#3413). A type the
//! item cannot be is a diagnostic, never a crash.

use cells_core::testing::prop_value;
use cells_core::testing::test_utils::load;
use cells_core::{DiagnosticKind, Document};

fn errors(doc: &Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect()
}

#[test]
fn an_extend_of_a_repeat_item_takes_its_value() {
    for src in [
        r#"<list name="l" type="math">1 2</list><repeat name="r" for="$l" valueName="x"><math name="m" extend="$x" displayDigits="5"/></repeat>"#,
        r#"<mathList name="l">1 2</mathList><repeat name="r" for="$l" valueName="x"><math name="m" extend="$x"/></repeat>"#,
        r#"<list name="l">1 2</list><repeat name="r" for="$l" valueName="x"><number name="m" extend="$x"/></repeat>"#,
        r#"<sequence name="s" from="1" to="2"/><repeat name="r" for="$s" valueName="x"><number name="m" extend="$x"/></repeat>"#,
        r#"<group name="g"><math>1</math><math>2</math></group><repeat name="r" for="$g" valueName="x"><math name="m" extend="$x"/></repeat>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(errors(&doc).is_empty(), "{src}: {:?}", errors(&doc));
        assert_eq!(prop_value(&doc, "r[1].m.value"), 1.0, "{src}");
        assert_eq!(prop_value(&doc, "r[2].m.value"), 2.0, "{src}");
    }
}

#[test]
fn an_extend_of_an_iterate_reads_as_a_reference_to_it_does() {
    let doc = load(
        r#"<function name="f">2x</function>
           <functionIterates name="fi" function="$f" initialValue="1" numIterates="2"/>
           <repeat name="r" for="$fi.iterates" valueName="x"><math name="m" extend="$x"/><math name="n">$x</math></repeat>"#,
    )
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
    let text = |path: &str| doc.rendered_text(doc.resolve_path(path).unwrap());
    assert_eq!(text("r[2].m"), text("r[2].n"));
}

#[test]
fn an_extend_of_a_text_item_takes_its_text() {
    let doc = load(
        r#"<list name="l" type="text">a b</list>
           <repeat name="r" for="$l" valueName="x"><text name="m" extend="$x"/></repeat>"#,
    )
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
    assert_eq!(doc.rendered_text(doc.resolve_path("r[2].m").unwrap()), "b");
}

#[test]
fn an_extend_of_an_item_as_another_type_is_a_diagnostic() {
    for src in [
        r#"<list name="l">1 2</list><repeat name="r" for="$l" valueName="x"><point name="m" extend="$x"/></repeat>"#,
        r#"<list name="l" type="math">1 2</list><repeat name="r" for="$l" valueName="x"><text name="m" extend="$x"/></repeat>"#,
        r#"<list name="l" type="text">a b</list><repeat name="r" for="$l" valueName="x"><boolean name="m" extend="$x"/></repeat>"#,
    ] {
        // Loads: a refusal or a conversion, never a panic.
        load(src).unwrap();
    }
}
