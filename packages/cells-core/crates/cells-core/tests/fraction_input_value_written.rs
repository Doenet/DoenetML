//! `<updateValue target="$fi">` sets a fraction input (ACTIONS-1.2,
//! #4905): its value is the fraction of its boxes, whose change writes
//! each its part; bound, what it is bound to takes the fraction whole.

mod common;

use cells_core::testing::test_utils::load;

fn after_click(source: &str) -> (String, String) {
    let mut doc = load(source).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-") || d.code == "doenet-w0223"),
        "{source}: {:?}",
        doc.diagnostics()
    );
    let before = common::text(&doc, "p");
    let v = doc.resolve_path("v").unwrap();
    doc.act(v, "updateValue", &[]);
    (before, common::text(&doc, "p"))
}

#[test]
fn an_update_value_sets_the_fraction() {
    for (source, before, after) in [
        (
            r#"<fractionInput name="fr" prefillNumerator="2" prefillDenominator="3"/><updateValue name="v" target="$fr" newValue="1/3"/><fractionInput name="c" copy="$fr"/><p name="p">$fr|$c.value|$fr.numerator|$fr.denominator</p>"#,
            "2/3|2/3|2|3",
            "1/3|2/3|1|3",
        ),
        (
            r#"<fractionInput name="fr" prefillNumerator="2" prefillDenominator="3"/><updateValue name="v" target="$fr" newValue="x"/><p name="p">$fr|$fr.numerator|$fr.denominator</p>"#,
            "2/3|2|3",
            "x/1|x|1",
        ),
        (
            r#"<fractionInput name="fr"/><updateValue name="v" target="$fr" newValue="5/x"/><p name="p">$fr|$fr.numerator|$fr.denominator</p>"#,
            "＿|＿|＿",
            "5/x|5|x",
        ),
    ] {
        assert_eq!(
            after_click(source),
            (before.into(), after.into()),
            "{source}"
        );
    }
}

#[test]
fn bound_what_it_is_bound_to_takes_the_fraction() {
    for (source, before, after) in [
        (
            r#"<math name="ab">a/b</math><fractionInput name="fr">$ab</fractionInput><updateValue name="v" target="$fr" newValue="c/d"/><p name="p">$ab|$fr.numerator|$fr.denominator</p>"#,
            "a/b|a|b",
            "c/d|c|d",
        ),
        (
            r#"<math name="five">5</math><fractionInput name="fr">$five</fractionInput><updateValue name="v" target="$fr" newValue="1/3"/><p name="p">$five|$fr.numerator|$fr.denominator</p>"#,
            "5|5|1",
            "1/3|1|3",
        ),
        (
            r#"<number name="five">5</number><fractionInput name="fr">$five</fractionInput><updateValue name="v" target="$fr" newValue="1/4"/><p name="p">$five|$fr.numerator|$fr.denominator</p>"#,
            "5|5|1",
            "0.25|0.25|1",
        ),
    ] {
        assert_eq!(
            after_click(source),
            (before.into(), after.into()),
            "{source}"
        );
    }
}
