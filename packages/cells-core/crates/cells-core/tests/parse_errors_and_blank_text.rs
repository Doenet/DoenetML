//! ADR 0096: what the parser marked as an error, a warning or an info is in
//! the diagnostics, an error standing as an `_error` (and boxing each
//! ancestor that cannot show it, as the current core does); and the
//! whitespace among an element's children is kept where the current core
//! keeps it.

use cells_core::components::ComponentType;
use cells_core::testing::test_utils::load;
use cells_core::{CompIdx, DiagnosticKind, Document};

fn rendered(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn codes(doc: &Document, kind: DiagnosticKind) -> Vec<&'static str> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == kind)
        .map(|d| d.code)
        .collect()
}

fn boxes(doc: &Document) -> usize {
    CompIdx::below(doc.n_components())
        .filter(|&c| doc.component_type(c) == ComponentType::Error)
        .count()
}

#[test]
fn a_newline_between_inline_items_is_kept_as_written() {
    let doc = load(
        "<p name=\"p\"><text>a</text>\n  <text>b</text></p>\n\
         <p name=\"q\">\n<number>1</number>\n</p>",
    )
    .unwrap();
    assert_eq!(rendered(&doc, "p"), "a\n  b");
    // The whitespace before the first item and after the last is kept too.
    assert_eq!(rendered(&doc, "q"), "\n1\n");
}

#[test]
fn a_repeat_trims_its_template_and_a_graph_takes_no_blank_text() {
    let doc = load(
        "<p name=\"p\"><repeatForSequence from=\"1\" to=\"2\" valueName=\"v\">\n  \
         <number>$v</number>\n</repeatForSequence></p>\n\
         <graph name=\"g\"><shortDescription>g</shortDescription>\n  <group name=\"gr\">\n    <point/>\n    <point/>\n  </group>\n</graph>\n\
         <p><group name=\"gp\">\n  <text>a</text>\n  <text>b</text>\n</group></p>",
    )
    .unwrap();
    assert_eq!(rendered(&doc, "p"), "1, 2");
    // The group in the graph keeps none of its blank text: the graph,
    // which it stands in, keeps none.
    let group = doc.resolve_path("gr").unwrap();
    assert_eq!(doc.children(group).count(), 2);
    assert!(
        doc.children(group)
            .all(|ch| matches!(ch, cells_core::Child::Component(_))),
    );
    // A group in a paragraph keeps its own.
    let group = doc.resolve_path("gp").unwrap();
    assert_eq!(doc.children(group).count(), 5);
}

#[test]
fn a_parser_error_is_reported_and_stands_as_an_error() {
    let doc = load("<p name=\"p\">hi <math>x</p>").unwrap();
    // The `<math>` that holds the parser's error cannot show it, so it is
    // boxed; the paragraph can, and holds it.
    let errors = codes(&doc, DiagnosticKind::Error);
    assert!(!errors.is_empty(), "{:?}", doc.diagnostics());
    assert!(
        errors.iter().all(|c| c.starts_with("doenet-e")),
        "{errors:?}"
    );
    assert!(boxes(&doc) >= 1);
    assert_eq!(
        doc.component_type(doc.resolve_path("p").unwrap()),
        ComponentType::P
    );
}

#[test]
fn a_mismatched_closing_tag_boxes_the_element_that_cannot_show_it() {
    let doc = load("<math name=\"good\">x+y</math>\n<math name=\"bad\">a+b</number>").unwrap();
    assert_eq!(codes(&doc, DiagnosticKind::Error).len(), 2);
    assert_eq!(
        doc.component_type(doc.resolve_path("bad").unwrap()),
        ComponentType::Error
    );
    assert_ne!(
        doc.component_type(doc.resolve_path("good").unwrap()),
        ComponentType::Error
    );
}

#[test]
fn an_unknown_tag_holding_a_parser_error_is_reported_too() {
    let doc = load("<bad>").unwrap();
    let errors = codes(&doc, DiagnosticKind::Error);
    assert!(errors.contains(&"doenet-e0002"), "{errors:?}");
    assert_eq!(errors.len(), 2, "{:?}", doc.diagnostics());
}

#[test]
fn a_deprecation_is_a_coded_warning_and_leaves_nothing_behind() {
    let doc = load("<selectFromSequence from=\"1\" to=\"3\" sortResults=\"true\" />").unwrap();
    let warnings: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Warning)
        .collect();
    assert_eq!(warnings.len(), 1, "{:?}", doc.diagnostics());
    assert!(warnings[0].code.starts_with("doenet-w"));
    assert!(!warnings[0].args.is_empty());
    assert_eq!(boxes(&doc), 0);
}

#[test]
fn a_blank_short_description_or_label_counts_for_nothing() {
    let doc = load(
        "<graph><shortDescription>   </shortDescription></graph>\n\
         <graph><shortDescription>ok</shortDescription></graph>\n\
         <mathInput><label><m>  </m></label></mathInput>\n\
         <mathInput><label><m>x</m></label></mathInput>\n\
         <mathInput labelIsName/>\n\
         <mathInput name=\"named\" labelIsName/>\n\
         <mathInput name=\"off\" labelIsName=\"false\"/>",
    )
    .unwrap();
    let found = codes(&doc, DiagnosticKind::Accessibility);
    assert_eq!(
        found,
        [
            "doenet-a0001",
            "doenet-a0003",
            "doenet-a0003",
            "doenet-a0003"
        ],
        "{:?}",
        doc.diagnostics()
    );
}
