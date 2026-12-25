//! What a math input's `text` writes, and what a text of the input shows
//! (mathInput.display, #3603).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// Its `text` writes scripts with `_` and `^`; a text, a paragraph or a label
/// of the input itself shows them raised and lowered, as of any math.
#[test]
fn its_text_is_plain_and_a_text_of_it_is_not() {
    let mut doc = load(
        r#"<mathInput name="mi"/>
<p name="p">$mi.text|<text>$mi.text</text>|$mi.latex</p>
<p name="q"><text>$mi</text>|<text>a $mi</text>|<text>$mi.value</text>|<text>$mi.immediateValue</text></p>
<p name="r">$q.text|$l.text</p><p><label name="l">w $mi</label></p>"#,
    )
    .unwrap();
    for (typed, plain, shown) in [
        ("x^2+y_1", "x^2 + y_1", "x² + y₁"),
        ("0.0000000007", "7 * 10^(-10)", "7 * 10⁻¹⁰"),
    ] {
        let mi = doc.resolve_path("mi").unwrap();
        let value = doc.parse_math_for(mi, typed).unwrap();
        doc.act(mi, "updateImmediateValue", &[value]);
        doc.act(mi, "updateValue", &[]);
        let p = text(&doc, "p");
        assert!(p.starts_with(&format!("{plain}|{plain}|")), "{p}");
        let q = format!("{shown}|a {shown}|{shown}|{shown}");
        assert_eq!(text(&doc, "q"), q);
        assert_eq!(text(&doc, "r"), format!("{q}|w {shown}"));
    }
}

/// A text of one that rounds is rounded as its `text` is.
#[test]
fn a_text_of_it_keeps_its_rounding() {
    let doc = load(
        r#"<mathInput name="mi" displayDigits="3" prefill="1.23456x^2"/>
<p name="p">$mi.text|<text>$mi</text>|<text>a $mi</text></p><p name="r">$l.text</p><p><label name="l">w $mi</label></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1.23 x^2|1.23 x²|a 1.23 x²");
    assert_eq!(text(&doc, "r"), "w 1.23 x²");
}
