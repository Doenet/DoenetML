//! A display setting written as an expression (`displayDigits="$n+1"`,
//! `padZeros="$n=4"`) is recomputed as any attribute is (ATTRIBUTES-1.3),
//! on a value, on an extend of one, and on what is shown as its text.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shown(source: &str) -> String {
    text(&load(source).unwrap(), "p")
}

#[test]
fn a_number_of_digits_may_be_computed() {
    for (tag, content) in [
        ("number", "1.23456"),
        ("math", "1.23456"),
        ("list type=\"number\"", "1.23456"),
    ] {
        let end = tag.split(' ').next().unwrap();
        let source = format!(
            r#"<number name="n">3</number><{tag} name="e" displayDigits="$n+1">{content}</{end}><p name="p">$e</p>"#
        );
        assert_eq!(shown(&source), "1.235", "{tag}");
    }
}

#[test]
fn a_flag_may_be_a_condition() {
    for (is, want) in [(4, "2.50"), (3, "2.5")] {
        for tag in ["number", "math", "sum"] {
            let source = format!(
                r#"<number name="n">{is}</number><{tag} name="e" padZeros="$n=4">2.5</{tag}><p name="p">$e</p>"#
            );
            assert_eq!(shown(&source), want, "{tag}");
        }
    }
}

#[test]
fn an_extend_of_a_math_computes_its_own_settings_and_still_writes_through() {
    let source = |attr: &str| {
        format!(
            r#"<number name="n">4</number><math name="o">1.23456</math><math name="e" extend="$o" {attr}/>
               <p name="p">$e</p><p name="q">$o</p><mathInput name="mi" bindValueTo="$e"/>"#
        )
    };
    assert_eq!(shown(&source(r#"displayDigits="$n+1""#)), "1.2346");
    let mut doc = load(&source(r#"hide="$n=4""#)).unwrap();
    assert_eq!(text(&doc, "p"), "");
    let input = doc.resolve_path("mi").unwrap();
    let h = doc.parse_math_latex_for(input, "x").unwrap();
    let r = common::req(&doc, "mi", "expr", h);
    doc.request(&[r]);
    assert_eq!(text(&doc, "q"), "x");
}

#[test]
fn a_small_number_is_zero_only_below_a_number() {
    for (set, want) in [("$b", "0.5"), ("$n=4", "0.5"), ("$n", "0")] {
        let source = format!(
            r#"<number name="n">4</number><boolean name="b">true</boolean><number name="e" displaySmallAsZero="{set}">0.5</number><p name="p">$e</p>"#
        );
        assert_eq!(shown(&source), want, "{set}");
    }
}
