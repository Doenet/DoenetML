//! A curve drawing a function that a reference names, or a point held to
//! one, looks at the function's formula for whether it returns a pair. The
//! references in the formula are read where it is written (NAMES-1.6), not
//! from the curve or the point, whose names may be others.

use cells_core::testing::dast::{document, el, load as load_dast, mac, text};
use cells_core::testing::test_utils::load;
use cells_core::{DiagnosticKind, Document};

fn reported(doc: &Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind != DiagnosticKind::Accessibility)
        .map(|d| d.message.to_string())
        .collect()
}

/// A module of another document, given a function of this one: its curve
/// can't see the function's name, and draws it (the cobweb tutorial).
#[test]
fn a_function_given_to_another_documents_module() {
    let declared = el("function").name("function").text("x(4-x)");
    let curve = el("curve").name("c").child(mac("function"));
    let on = el("point")
        .name("P")
        .child(text("(3,5)"))
        .child(el("constrainTo").child(mac("function")));
    let doc = load_dast(document([
        el("function").name("f").text("2x"),
        el("module")
            .name("m")
            .attr("function", mac("f"))
            .child(el("moduleAttributes").child(declared).source_doc(1))
            .child(el("graph").child(curve).child(on).source_doc(1)),
    ]))
    .unwrap();
    assert_eq!(reported(&doc), Vec::<String>::new());
    assert_eq!(doc.value("m.P", "y"), Some(6.0));
}

/// In one document, where the names the formula uses are ambiguous at the
/// curve and the point.
#[test]
fn a_formula_whose_names_are_ambiguous_outside() {
    const BODIES: [&str; 5] = [
        r#"<graph><curve name="c">$s.g</curve></graph>"#,
        r#"<graph><point name="P">(3,5)<constrainTo>$s.g</constrainTo></point></graph>"#,
        r#"<repeatForSequence name="q" length="1"><graph><curve>$s.g</curve></graph></repeatForSequence>"#,
        r#"<repeatForSequence name="q" length="1"><graph><point>(3,5)<constrainTo>$s.g</constrainTo></point></graph></repeatForSequence>"#,
        r#"<section name="u"><function name="w">$s.g</function><graph><curve name="k">$w</curve></graph></section>
           <function name="w">x</function>
           <graph><point name="P">(3,5)<constrainTo>$u.k</constrainTo></point></graph>"#,
    ];
    for formula in ["$h", "$n x", "2x"] {
        for body in BODIES {
            for through in ["$s.g", "$e"] {
                let doc = load(&format!(
                    r#"<section name="s"><function name="h">2x</function><number name="n">2</number><function name="g">{formula}</function></section>
                       <section name="r"><function name="h">x^3</function><number name="n">3</number></section>
                       <function name="e" extend="$s.g"/>{}"#,
                    body.replace("$s.g", through)
                ))
                .unwrap();
                assert_eq!(reported(&doc), Vec::<String>::new(), "{formula} {body}");
                if body.contains(r#"name="P""#) {
                    assert_eq!(doc.value("P", "y"), Some(6.0), "{formula} {body}");
                }
            }
        }
    }
}
