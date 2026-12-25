//! Content another document gave (`copy="doenet:…"`, NAMES-1.6): the
//! parser's external expansion inlines it as the children of the element
//! that wrote the reference, each marked with the source document it came
//! from. Its names are sealed from the document around it, and the
//! document's from it; a reference reaches in by naming each document's
//! root in turn, each part of the path crossing at most one document's
//! edge, and a local name beats an external one.
//!
//! The documents are built as the expansion writes them (`source_doc` on
//! each element it inlined), so no URI is fetched.

use cells_core::Document;
use cells_core::testing::dast::{Element, document, el, load, mac, text};
use cells_core::testing::prop_value;

/// A `<number>` named `name` holding `value`.
fn number(name: &str, value: &str) -> Element {
    el("number").name(name).text(value)
}

/// A `<number>` named `name` whose content is the reference `path`.
fn reads(name: &str, path: &str) -> Element {
    el("number").name(name).child(mac(path))
}

/// Whether the document reports an error or a warning about a name.
fn unresolved(doc: &Document) -> bool {
    doc.diagnostics()
        .iter()
        .any(|d| d.kind != cells_core::DiagnosticKind::Accessibility)
}

#[test]
fn a_document_reaches_external_content_only_through_its_edge() {
    // `<section name="s" copy="doenet:…"/>` with `<number name="x">7</number>`
    // inside the content it loaded.
    let dast = document([
        el("section")
            .name("s")
            .child(number("x", "7").source_doc(1)),
        reads("through", "s.x"),
    ]);
    let doc = load(dast).unwrap();
    assert_eq!(prop_value(&doc, "through.value"), 7.0);
}

#[test]
fn external_names_are_sealed_from_the_document() {
    let dast = document([
        el("section")
            .name("s")
            .child(number("x", "7").source_doc(1)),
        reads("bare", "x"),
    ]);
    let doc = load(dast).unwrap();
    assert!(unresolved(&doc), "`$x` names nothing outside the content");
}

#[test]
fn the_documents_names_are_sealed_from_external_content() {
    let dast = document([
        number("n", "5"),
        el("section")
            .name("s")
            .child(reads("inside", "n").source_doc(1)),
    ]);
    let doc = load(dast).unwrap();
    let v = prop_value(&doc, "s.inside.value");
    assert!(
        unresolved(&doc),
        "`$n` names nothing inside the content: {v}, {:?}",
        doc.diagnostics()
    );
}

#[test]
fn external_content_sees_its_own_names() {
    let dast = document([el("section").name("s").child(
        el("group")
            .child(number("m", "3"))
            .child(reads("inside", "m"))
            .source_doc(1),
    )]);
    let doc = load(dast).unwrap();
    assert!(!unresolved(&doc), "{:?}", doc.diagnostics());
    assert_eq!(prop_value(&doc, "s.inside.value"), 3.0);
}

#[test]
fn a_local_name_beats_an_external_one() {
    let dast = document([
        el("section")
            .name("s")
            .child(number("x", "2").source_doc(1))
            .child(number("x2", "0")),
        el("section")
            .name("t")
            .child(number("y", "2").source_doc(1))
            .child(number("y", "1")),
        reads("local", "t.y"),
    ]);
    let doc = load(dast).unwrap();
    assert_eq!(prop_value(&doc, "local.value"), 1.0);
}

#[test]
fn each_part_of_a_path_crosses_at_most_one_edge() {
    // `s` loads a document holding `s1`, which loads another holding `p3`.
    let inner = el("section")
        .name("s1")
        .source_doc(1)
        .child(number("p3", "9").source_doc(2));
    let dast = document([
        el("section").name("s").child(inner),
        reads("path", "s.s1.p3"),
        reads("skip", "s.p3"),
    ]);
    let doc = load(dast).unwrap();
    assert_eq!(prop_value(&doc, "path.value"), 9.0);
    assert!(unresolved(&doc), "`$s.p3` crosses two edges");
}

#[test]
fn the_wire_formats_carry_the_source_document() {
    let dast = document([el("section")
        .name("s")
        .child(number("x", "7").source_doc(1))]);
    let bytes = dast.to_binary();
    let back = cells_core::dast::Dast::from_binary(&bytes).unwrap();
    assert_eq!(back.source_docs(), dast.source_docs());
    assert_eq!(dast.source_docs().len(), 1);
    // A document of one source writes no section for them.
    let plain = document([el("section").name("s").child(number("x", "7"))]);
    let plain_bytes = plain.to_binary();
    assert!(
        !cells_core::dast::Dast::from_binary(&plain_bytes)
            .unwrap()
            .has_source_docs()
    );
    assert!(bytes.len() > plain_bytes.len());
    let _ = text("");
}

#[test]
fn an_extend_of_the_edge_reaches_the_content_through_itself() {
    let dast = document([
        el("section")
            .name("s")
            .child(number("x", "7").source_doc(1)),
        el("section").name("t").attr("extend", mac("s")),
        el("section").name("u").attr("copy", mac("s")),
        reads("via_t", "t.x"),
        reads("via_u", "u.x"),
    ]);
    let doc = load(dast).unwrap();
    assert!(!unresolved(&doc), "{:?}", doc.diagnostics());
    assert_eq!(prop_value(&doc, "via_t.value"), 7.0);
    assert_eq!(prop_value(&doc, "via_u.value"), 7.0);
}

#[test]
fn a_copy_of_the_edge_keeps_the_content_sealed() {
    let dast = document([
        el("section")
            .name("s")
            .child(number("x", "7").source_doc(1)),
        el("section").name("t").attr("copy", mac("s")),
        reads("bare", "x"),
    ]);
    let doc = load(dast).unwrap();
    assert!(unresolved(&doc), "`$x` names nothing outside the content");
}

#[test]
fn a_repeat_in_external_content_reads_its_own_names() {
    // `<sequence name="q" from="1" to="2"/><p name="p"><repeat for="$q"
    // valueName="v"><number>$v</number></repeat></p>` inside the content
    // `s` loaded: the repeat, its sequence and its value name are all the
    // content's.
    let repeat = el("repeat")
        .attr("for", mac("q"))
        .attr("valueName", "v")
        .child(el("number").child(mac("v")));
    let dast = document([el("section")
        .name("s")
        .child(
            el("sequence")
                .name("q")
                .attr("from", "1")
                .attr("to", "2")
                .source_doc(1),
        )
        .child(el("p").name("p").child(repeat).source_doc(1))]);
    let doc = load(dast).unwrap();
    assert!(!unresolved(&doc), "{:?}", doc.diagnostics());
}

#[test]
fn the_json_loader_reads_the_source_document() {
    // What the parser's expansion writes: `source_doc` on what it inlined.
    let json = r#"{"type":"root","children":[{"type":"element","name":"document","attributes":{},"children":[
        {"type":"element","name":"section","attributes":{"name":{"type":"attribute","name":"name","children":[{"type":"text","value":"s"}]}},"children":[
            {"type":"element","name":"number","source_doc":1,"attributes":{"name":{"type":"attribute","name":"name","children":[{"type":"text","value":"x"}],"source_doc":1}},"children":[{"type":"text","value":"7","source_doc":1}]}
        ]},
        {"type":"element","name":"number","attributes":{"name":{"type":"attribute","name":"name","children":[{"type":"text","value":"y"}]}},"children":[{"type":"macro","path":[{"type":"pathPart","name":"x","index":[]}]}]}
    ]}]}"#;
    let dast = cells_core::dast::Dast::from_json(json).unwrap();
    assert_eq!(dast.source_docs().len(), 1);
    let doc = load(dast).unwrap();
    assert!(unresolved(&doc), "`$x` names nothing outside the content");
}

#[test]
fn a_component_reports_the_document_it_came_from() {
    let dast = document([el("section")
        .name("s")
        .child(number("x", "7").source_doc(2))]);
    let doc = load(dast).unwrap();
    let docs: Vec<Option<u32>> = (0..doc.components.dast_node.len())
        .map(|i| doc.source_doc(cells_core::CompIdx::from_index(i)))
        .collect();
    assert_eq!(doc.source_doc(doc.root), None, "the document's own content");
    assert_eq!(
        docs.iter().filter(|d| **d == Some(2)).count(),
        1,
        "{docs:?}"
    );
}

/// A `<module copy="doenet:m" name="c" function="$f"/>` whose module
/// declares the attribute, as the parser's external expansion writes it
/// (`expandExternalReferencesSync`, positions left out): the module's
/// children marked as the loaded document's, its name there kept as
/// `source-1:name`, and `source:sequence` (CORE-REQUESTS row 214).
const MODULE_COPY: &str = r#"{"type":"root","children":[{"type":"element","name":"document","attributes":{},"children":[{"type":"element","name":"function","attributes":{"name":{"type":"attribute","name":"name","children":[{"type":"text","value":"f"}]}},"children":[{"type":"text","value":"x(4-x)"}]},{"type":"element","name":"module","attributes":{"source-1:name":{"type":"attribute","name":"source-1:name","children":[{"type":"text","value":"t","source_doc":1}],"source_doc":1},"name":{"type":"attribute","name":"name","children":[{"type":"text","value":"c"}]},"function":{"type":"attribute","name":"function","children":[{"type":"macro","path":[{"type":"pathPart","name":"f","index":[]}]}]},"source:sequence":{"type":"attribute","name":"source:sequence","children":[{"type":"text","value":"0"},{"type":"text","value":"1"}]}},"children":[{"type":"element","name":"moduleAttributes","attributes":{},"children":[{"type":"element","name":"function","attributes":{"name":{"type":"attribute","name":"name","children":[{"type":"text","value":"function","source_doc":1}],"source_doc":1}},"children":[{"type":"text","value":"x","source_doc":1}],"source_doc":1}],"source_doc":1},{"type":"element","name":"number","attributes":{"name":{"type":"attribute","name":"name","children":[{"type":"text","value":"q","source_doc":1}],"source_doc":1}},"children":[{"type":"function","path":[{"type":"pathPart","name":"function","index":[],"source_doc":1}],"input":[[{"type":"text","value":"1","source_doc":1}]],"source_doc":1}],"source_doc":1}]}]}],"sources":["<function name=\"f\">x(4-x)</function><module copy=\"doenet:m\" name=\"c\" function=\"$f\"/>","<module name=\"t\"><moduleAttributes><function name=\"function\">x</function></moduleAttributes><number name=\"q\">$$function(1)</number></module>"]}"#;

#[test]
fn an_external_module_reads_the_attributes_its_copy_gives_it() {
    // ADR 0117 across a document's edge (NAMES-1.6): the copy's `$f` is
    // read where it is written, the module's `$$function(1)` among the
    // loaded document's names, and the parser's bookkeeping attributes
    // are no attributes of the module.
    let dast = cells_core::dast::Dast::from_json(MODULE_COPY).unwrap();
    let doc = load(dast).unwrap();
    assert!(!unresolved(&doc), "{:?}", doc.diagnostics());
    assert_eq!(prop_value(&doc, "c.q.value"), 3.0);
}

#[test]
fn an_external_module_attribute_is_read_in_the_document_that_writes_it() {
    // The builder's form of the same: `function="$f"` on the module, its
    // `<moduleAttributes>` the loaded document's.
    let module = el("module")
        .name("c")
        .attr("function", mac("f"))
        .attr("source-1:name", "t")
        .child(
            el("moduleAttributes")
                .child(el("function").name("function").text("x"))
                .source_doc(1),
        )
        .child(
            el("evaluate")
                .name("q")
                .attr("function", mac("function"))
                .attr("input", "1")
                .source_doc(1),
        );
    let dast = document([el("function").name("f").text("x(4-x)"), module]);
    let doc = load(dast).unwrap();
    assert!(!unresolved(&doc), "{:?}", doc.diagnostics());
    assert_eq!(prop_value(&doc, "c.q.value"), 3.0);
}

#[test]
fn a_conditional_in_external_content_holds_its_own_names() {
    // `<group name="ca"><boolean name="ic">true</boolean></group>
    // <conditionalContent name="cc" condition="true"><p><answer name="ic">
    // <award><when>$ca.ic</when></award></answer></p>
    // </conditionalContent>`, and a case of two numbers, inside the content `s` loaded: the case's names
    // are the content's, seen in the case, through the conditional and from
    // outside through the edge. `$ca.ic` is the boolean, though the case
    // holds an answer of the name.
    let answer = el("answer")
        .name("ic")
        .child(el("award").child(el("when").child(mac("ca.ic"))));
    let choice = el("conditionalContent")
        .name("cc")
        .attr("condition", "true")
        .child(el("p").child(answer));
    let numbers = el("conditionalContent")
        .name("two")
        .attr("condition", "true")
        .child(number("a", "4"))
        .child(reads("b", "a"));
    let dast = document([
        el("section")
            .name("s")
            .child(
                el("group")
                    .name("ca")
                    .child(el("boolean").name("ic").text("true"))
                    .source_doc(1),
            )
            .child(choice.source_doc(1))
            .child(numbers.source_doc(1))
            .child(reads("q", "two.b").source_doc(1)),
        reads("through", "s.two.b"),
        reads("bare", "s.q"),
    ]);
    let doc = load(dast).unwrap();
    assert!(!unresolved(&doc), "{:?}", doc.diagnostics());
    assert_eq!(prop_value(&doc, "through.value"), 4.0);
    assert_eq!(prop_value(&doc, "bare.value"), 4.0);
}

#[test]
fn a_name_in_a_case_of_external_content_is_sealed_from_the_document_around_it() {
    // The case `<conditionalContent condition="true"><number
    // name="n">1</number><number name="b">$n</number></conditionalContent>`
    // of the content `s` loaded, beside the document's own `n`: each
    // reference names its own document's, and the content's is reached
    // through the edge alone, the choice standing between or not.
    let case = || {
        el("conditionalContent")
            .name("cc")
            .attr("condition", "true")
            .child(number("n", "1"))
            .child(reads("b", "n"))
            .source_doc(1)
    };
    let edge = || el("section").name("s").child(case());
    let doc = load(document([
        number("n", "9"),
        edge(),
        reads("own", "n"),
        reads("through", "s.n"),
        reads("inside", "s.cc.b"),
    ]))
    .unwrap();
    assert!(!unresolved(&doc), "{:?}", doc.diagnostics());
    assert_eq!(prop_value(&doc, "own.value"), 9.0);
    assert_eq!(prop_value(&doc, "through.value"), 1.0);
    assert_eq!(prop_value(&doc, "inside.value"), 1.0);
    let doc = load(document([edge(), reads("own", "n")])).unwrap();
    assert!(unresolved(&doc), "`$n` names nothing outside the content");
    // The content sees none of the document's.
    let doc = load(document([
        number("k", "9"),
        el("section").name("s").child(
            el("conditionalContent")
                .attr("condition", "true")
                .child(reads("b", "k"))
                .source_doc(1),
        ),
    ]))
    .unwrap();
    assert!(unresolved(&doc), "`$k` names nothing inside the content");
}
