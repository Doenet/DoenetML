//! Capacity limits (#3016): a document past one of the core's caps
//! (`limits.rs`) loads, with a located error that names the limit, and
//! the rest of the document built around it; never a panic.

use cells_core::testing::test_utils::load;
use cells_core::{Diagnostic, DiagnosticKind};

/// The errors of `src`, which loads.
fn errors(src: &str) -> Vec<Diagnostic> {
    let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert_eq!(
        doc.value("after", "value"),
        Some(1.0),
        "the rest of the document is built"
    );
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .cloned()
        .collect()
}

/// `body`, then a number the rest of the document holds.
fn with_after(body: &str) -> String {
    format!(r#"{body}<number name="after">1</number>"#)
}

fn one_error(src: &str, code: &str, says: &str) {
    let errs = errors(&with_after(src));
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert_eq!(errs[0].code, code, "{errs:?}");
    assert!(errs[0].node.is_some(), "located: {errs:?}");
    assert!(errs[0].message.contains(says), "{}", errs[0].message);
}

fn points(n: usize) -> String {
    (0..n)
        .map(|i| format!("({i},{})", i % 7))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn a_polygon_of_more_vertices_than_the_core_holds_is_an_error() {
    one_error(
        &format!(r#"<graph><polygon vertices="{}"/></graph>"#, points(1001)),
        "cells-unsupported",
        "more than 1000 vertices",
    );
}

#[test]
fn a_rigid_polygon_of_more_vertices_than_the_core_moves_is_an_error() {
    one_error(
        &format!(
            r#"<graph><polygon rigid vertices="{}"/></graph>"#,
            points(127)
        ),
        "cells-unsupported",
        "more than 126 vertices",
    );
}

/// As many as it holds, a polyline too:
/// its
/// measures, its center, and what an answer records of it.
#[test]
fn a_polygon_of_as_many_vertices_as_it_holds_is_whole() {
    // Two rows of 500, a unit apart.
    let vs: String = (0..500)
        .map(|i| format!("({i},0) "))
        .chain((0..500).rev().map(|i| format!("({i},1) ")))
        .collect();
    let src = format!(
        r#"<graph><polygon name="p" vertices="{vs}"/><polyline name="l" vertices="{vs}"/></graph>
        <answer><considerAsResponses><polygon name="r" vertices="{vs}"/></considerAsResponses><award><when>$p.area > 1</when></award></answer>"#
    );
    assert_eq!(errors(&with_after(&src)), []);
    let doc = load(&src).unwrap();
    let at = |prop: &str| doc.value("p", prop);
    assert_eq!(at("numVertices"), Some(1000.0));
    assert_eq!(at("perimeter"), Some(1000.0));
    assert_eq!(at("area"), Some(499.0));
    assert_eq!(at("cx"), Some(249.5));
    assert_eq!(doc.value("l", "numVertices"), Some(1000.0));
}

/// Each vertex of one kept in shape follows the drag of another.
#[test]
fn a_rigid_polygon_of_as_many_vertices_as_it_moves_is_whole() {
    let src = format!(
        r#"<graph><polygon name="p" rigid vertices="{}"/></graph>"#,
        points(126)
    );
    assert_eq!(errors(&with_after(&src)), []);
}

#[test]
fn a_choice_input_of_more_choices_than_an_answer_reads_is_an_error() {
    let choices: String = (0..64).map(|i| format!("<choice>c{i}</choice>")).collect();
    one_error(
        &format!("<answer><choiceInput>{choices}</choiceInput></answer>"),
        "cells-unsupported",
        "64 choices",
    );
}

#[test]
fn a_conditional_content_of_more_cases_than_the_core_holds_is_an_error() {
    let cases: String = (0..64)
        .map(|i| format!(r#"<case condition="$n={i}">c{i}</case>"#))
        .collect();
    one_error(
        &format!(r#"<number name="n">1</number><conditionalContent>{cases}</conditionalContent>"#),
        "cells-unsupported",
        "more than 63 cases",
    );
}

#[test]
fn an_element_planned_with_more_ports_than_it_holds_is_an_error() {
    // Each condition is several comparisons, each a value of the
    // conditional's own: past the 4096 an element holds.
    let cases: String = (0..60)
        .map(|i| {
            let clauses: Vec<String> = (0..12)
                .map(|k| format!("$n>{} and $n<{}", i + 100 * k, i + 100 * k + 50))
                .collect();
            format!(
                r#"<case condition="$n={i} or {}">c{i}</case>"#,
                clauses.join(" or ")
            )
        })
        .collect();
    one_error(
        &format!(r#"<number name="n">1</number><conditionalContent>{cases}</conditionalContent>"#),
        "cells-too-large",
        "more than the 4096 one element holds",
    );
}

/// An answer's choice input takes ports per choice, made by the answer or
/// written in it: one of forty choices is planned whole and credits the
/// choice chosen; one past what an element holds is refused at load,
/// wherever it was planned, never read past its last port.
#[test]
fn a_choice_input_of_many_choices_in_an_answer_is_planned_whole_or_refused() {
    let choices = |n: usize| -> String {
        (0..n)
            .map(|i| format!(r#"<choice credit="{}">c{i}</choice>"#, u8::from(i == 7)))
            .collect()
    };
    // Past port 255 every stage tells the ports apart (the share stage's
    // classes, a copy's ports aliasing its referent's): no error at all,
    // no loop of aliases.
    for src in [
        format!(r#"<answer name="a">{}</answer>"#, choices(40)),
        format!(
            r#"<answer name="a"><choiceInput name="ci">{}</choiceInput></answer>"#,
            choices(40)
        ),
        format!(
            r#"<choiceInput name="ci">{}</choiceInput><choiceInput name="c2" copy="$ci"/>"#,
            choices(40)
        ),
    ] {
        let doc = cells_core::testing::test_utils::load(&src).unwrap();
        let errors: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Error)
            .collect();
        assert!(errors.is_empty(), "{src}: {errors:?}");
    }
    for src in [
        format!(r#"<answer name="a">{}</answer>"#, choices(150)),
        format!(
            r#"<answer name="a"><choiceInput name="ci">{}</choiceInput></answer>"#,
            choices(150)
        ),
    ] {
        // Refused: too large, or past the most choices one holds.
        let doc = cells_core::testing::test_utils::load(&src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| matches!(d.code, "cells-too-large" | "cells-unsupported")),
            "{src}"
        );
    }
}

#[test]
fn a_math_of_more_references_than_its_operator_reads_is_an_error() {
    let numbers: String = (0..300)
        .map(|i| format!(r#"<number name="a{i}">{i}</number>"#))
        .collect();
    let sum = (0..300)
        .map(|i| format!("$a{i}"))
        .collect::<Vec<_>>()
        .join("+");
    let errs = errors(&with_after(&format!(
        r#"{numbers}<math name="m">{sum}</math><number name="n">{sum}</number>"#
    )));
    assert_eq!(errs.len(), 2, "{errs:?}");
    for e in errs {
        assert_eq!(e.code, "cells-too-large");
        assert!(
            e.message.contains("more than the 255 one math reads"),
            "{}",
            e.message
        );
    }
}
