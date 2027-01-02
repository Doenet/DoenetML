//! A number written out takes a change, whatever it is before: infinite, or
//! no number (INTERACTION-1.2, #5997).

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::text;

/// Types `7` in input `i`.
fn types_seven(doc: &mut Document) {
    let input = doc.resolve_path("i").unwrap();
    let h = doc.parse_math_latex_for(input, "7").unwrap();
    doc.act(input, "updateImmediateValue", &[h]);
    doc.act(input, "updateValue", &[]);
}

#[test]
fn whatever_it_holds() {
    for (held, shown) in [
        ("1/0", "∞"),
        ("-1/0", "-∞"),
        ("0/0", "NaN"),
        ("sqrt(-1)", "NaN"),
        ("x", "NaN"),
        ("2x+1", "NaN"),
        ("1+i", "NaN"),
        ("1/2", "0.5"),
    ] {
        let made = || {
            let doc = load(&format!(
                r#"<p name="p"><number name="n">{held}</number>, <number>$n+1</number></p><mathInput name="i">$n</mathInput><updateValue name="u" target="$n" newValue="7"/>"#
            ))
            .unwrap();
            let now = text(&doc, "p");
            assert!(now.starts_with(&format!("{shown}, ")), "{held}: {now}");
            doc
        };
        let mut doc = made();
        types_seven(&mut doc);
        assert_eq!(text(&doc, "p"), "7, 8", "{held} typed");
        let mut doc = made();
        let button = doc.resolve_path("u").unwrap();
        doc.act(button, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), "7, 8", "{held} clicked");
    }
}

/// One that says it is fixed still is, and so is one computed from others.
#[test]
fn not_one_that_is_fixed() {
    for number in [
        r#"<number name="n" fixed>1/0</number>"#,
        r#"<number name="n"><number fixed>1</number>/0</number>"#,
    ] {
        let mut doc = load(&format!(
            r#"<p name="p">{number}</p><mathInput name="i">$n</mathInput>"#
        ))
        .unwrap();
        types_seven(&mut doc);
        assert_eq!(text(&doc, "p"), "∞", "{number}");
    }
}
