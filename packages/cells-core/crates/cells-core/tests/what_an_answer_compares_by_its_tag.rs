//! What is written beside an answer's awards and input (ANSWERS-1.3): a tag
//! with a value is compared, and one with none is left out, with a warning
//! at it, and the rest of the answer graded all the same.

use cells_core::Document;
use cells_core::testing::test_utils::load;

mod common;
use common::{text, type_into};

fn answer(inside: &str) -> Document {
    load(&format!(
        r#"<line name="l" equation="y=2x+1"/><answer name="a"><mathInput name="mi"/>{inside}</answer><p name="p">$a.creditAchieved</p>"#
    ))
    .unwrap()
}

fn earned(doc: &mut Document, entered: &str) -> String {
    type_into(doc, "mi", entered);
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    text(doc, "p")
}

fn codes(doc: &Document) -> Vec<&str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn a_tag_with_no_value_is_left_out() {
    for stray in [
        "<slider/>",
        "<title>T</title>",
        "<video/>",
        "<image/>",
        "<codeEditor/>",
        "<paginator/>",
        "<br/>",
        "<em>hi</em>",
        "<graph/>",
        "<answer>y</answer>",
        r#"<chart type="bar">1 2</chart>"#,
    ] {
        for awards in ["<award>x</award>", "x"] {
            let mut doc = answer(&format!("{awards}{stray}"));
            assert_eq!(codes(&doc), ["doenet-w0107"], "{awards}{stray}");
            assert_eq!(earned(&mut doc, "y"), "0", "{awards}{stray}");
            assert_eq!(earned(&mut doc, "x"), "1", "{awards}{stray}");
        }
    }
}

#[test]
fn a_list_or_a_function_beside_an_award_is_compared() {
    for (content, entered) in [
        ("<list>2 3</list>", "2,3"),
        (r#"<sequence from="2" to="3"/>"#, "2,3"),
        ("<function>x^2</function>", "x^2"),
    ] {
        let mut doc = load(&format!(
            r#"<answer name="a"><mathInput name="mi" list="true"/><award>x</award>{content}</answer><p name="p">$a.creditAchieved</p>"#
        ))
        .unwrap();
        assert_eq!(earned(&mut doc, entered), "1", "{content}");
        assert_eq!(earned(&mut doc, "x"), "1", "{content}");
        assert_eq!(earned(&mut doc, "z"), "0", "{content}");
    }
}

/// A line is its equation where an answer compares it, as in a math
/// (REFERENCES-2.2).
#[test]
fn a_line_is_compared_by_its_equation() {
    for content in [
        "$l",
        "<award>$l</award>",
        "<award><math>$l</math></award>",
        r#"<line equation="y=2x+1"/>"#,
        r#"<award><line equation="y=2x+1"/></award>"#,
        r#"<award>x</award><line equation="y=2x+1"/>"#,
    ] {
        let mut doc = answer(content);
        assert!(codes(&doc).is_empty(), "{content}: {:?}", codes(&doc));
        assert_eq!(earned(&mut doc, "y=2x+1"), "1", "{content}");
        assert_eq!(earned(&mut doc, "y=2x"), "0", "{content}");
    }
}
