//! A `<functionIterates>` in text is the list of its iterates, one math
//! each (LISTS-1.3, functionIterates.collection; #3436, #3645).

mod common;

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::{Child, Element};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::type_into;

fn doc_of(body: &str) -> Document {
    load(&format!(
        r#"<mathInput name="n" prefill="3"/><setup><function name="f">x/4</function><functionIterates name="fi" function="$f" initialValue="1" numIterates="$n" displayDigits="2"/><function name="g" variables="x y">(x+y, x-y)</function><functionIterates name="gi" function="$g" initialValue="(1,2)" numIterates="2"/></setup><p name="q">{body}</p>"#
    ))
    .unwrap()
}

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

/// The LaTeX of the maths the view draws, in order.
fn maths(doc: &Document) -> Vec<String> {
    let root = View::new(doc, DisplayFlags::default(), HashMap::new()).tree(doc);
    let mut out = Vec::new();
    let top = [Child::Element(root.root)];
    let mut stack: Vec<&Child> = top.iter().collect();
    while let Some(c) = stack.pop() {
        let Child::Element(e) = c else {
            continue;
        };
        if let Element::Component {
            component_type: name,
            children,
            properties: data_props,
            ..
        } = &root.elements[&*e]
        {
            if name == "math" {
                out.push(data_props["latex"].as_str().unwrap().to_string());
            }
            stack.extend(children.iter().rev());
        }
    }
    out
}

#[test]
fn each_iterate_is_a_math_of_its_own_as_the_count_changes() {
    for body in [
        "$fi",
        "$fi.iterates",
        r#"<functionIterates function="$f" initialValue="1" numIterates="$n" displayDigits="2"/>"#,
    ] {
        let mut doc = doc_of(body);
        assert_eq!(shown(&doc), "1/4, 1/16, 1/64", "{body}");
        assert_eq!(
            maths(&doc),
            ["\\frac{1}{4}", "\\frac{1}{16}", "\\frac{1}{64}"],
            "{body}"
        );
        type_into(&mut doc, "n", "1");
        assert_eq!(shown(&doc), "1/4", "{body}");
        type_into(&mut doc, "n", "0");
        assert_eq!(shown(&doc), "", "{body}");
    }
}

#[test]
fn the_initial_value_one_iterate_and_tuples() {
    let doc = doc_of("$fi.allIteratesWithInitial|$fi[2]|$fi.numItems");
    assert_eq!(shown(&doc), "1, 1/4, 1/16, 1/64|1/16|3");
    assert_eq!(maths(&doc).len(), 5);
    let doc = doc_of("$gi|$gi.allIteratesWithInitial|$gi[1]");
    assert_eq!(
        shown(&doc),
        "(3, -1), (2, 4)|(1, 2), (3, -1), (2, 4)|(3, -1)"
    );
}

/// More iterates than a capped list holds are all shown.
#[test]
fn any_number_of_iterates_is_shown() {
    let mut doc = doc_of("$fi.iterates");
    type_into(&mut doc, "n", "50");
    assert_eq!(maths(&doc).len(), 50);
}
