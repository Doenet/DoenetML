//! `assumptions` on an interval and a matrix (#2866): a full simplify of
//! the value assumes them; the prop reads back what is written, else the
//! blank. The tags that compute with maths don't take it, nor
//! `functionSymbols` (`removed-in-0.8.md`, #5898).

use cells_core::testing::test_utils::load;

fn shown(src: &str, names: &[&str]) -> (Vec<String>, Vec<String>) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    let texts = names
        .iter()
        .map(|n| doc.rendered_text(doc.resolve_path(n).expect("the element")))
        .collect();
    (texts, codes)
}

/// Each of these is an error at the attribute, which changes nothing, and
/// a reference to the property names nothing: the cases of DIAGNOSTICS for
/// what 0.8 drops, on the tags they don't name.
#[test]
fn what_0_8_drops_is_an_unknown_attribute_and_property() {
    let (texts, codes) = shown(
        r#"<sum name="s" simplify assumptions="x>0">sqrt(x^2) 1</sum>
        <product name="h" functionSymbols="h">h(x)</product>
        <math name="m" functionSymbols="h"><sum>h(x) 1</sum></math>
        <extractMath name="e" type="operand" operandNumber="1" functionSymbols="h">h(x)</extractMath>
        <p name="p">$s.assumptions|$s.functionSymbols</p>"#,
        &["s", "h", "m", "e", "p"],
    );
    assert_eq!(texts, ["1 + sqrt(x²)", "h x", "h(x) + 1", "h", "＿|＿"]);
    assert_eq!(
        codes,
        [
            "doenet-e0004",
            "doenet-e0004",
            "doenet-e0004",
            "doenet-e0106",
            "doenet-e0106"
        ]
    );
    let (_, codes) = shown(
        r#"<wrapNumberPeriodic name="w" format="latex">3</wrapNumberPeriodic>
        <periodicSet name="s" offsets="1" period="5" simplify/>
        <conditionalContent><case condition="true" styleNumber="2">a</case><else styleNumber="2">b</else></conditionalContent>
        <graph><shortDescription>a</shortDescription><piecewiseFunction throughSlopes="1"><function domain="(0,1)">x</function></piecewiseFunction></graph>
        <p>$w.format $s.simplify</p>"#,
        &[],
    );
    assert_eq!(
        codes.iter().filter(|c| *c == "doenet-e0004").count(),
        5,
        "{codes:?}"
    );
    assert_eq!(
        codes.iter().filter(|c| *c == "doenet-e0106").count(),
        2,
        "{codes:?}"
    );
}

#[test]
fn an_interval_and_a_matrix_simplified_fully_assume_what_they_are_given() {
    let (texts, codes) = shown(
        r#"<interval name="i" simplify assumptions="x>0">(sqrt(x^2), x+x]</interval>
        <interval name="i2" simplify>(sqrt(x^2), x+x]</interval>
        <interval name="i3" assumptions="x>0">(sqrt(x^2), 2]</interval>
        <matrix name="m" simplify assumptions="x>0"><row>sqrt(x^2) 1</row><row>x 2</row></matrix>
        <matrix name="m2" simplify><row>sqrt(x^2) 1</row><row>x 2</row></matrix>
        <p name="a">$i.assumptions $m.assumptions $m.numRows</p>
        <p name="b">$i2.assumptions $m2.assumptions</p>"#,
        &["i", "i2", "i3", "m", "m2", "a", "b"],
    );
    assert_eq!(
        texts,
        [
            "(x, 2 x]",
            "(sqrt(x²), 2 x]",
            "(sqrt(x²), 2]",
            "[[x, 1], [x, 2]]",
            "[[sqrt(x²), 1], [x, 2]]",
            "x > 0 x > 0 2",
            "＿ ＿"
        ]
    );
    assert!(codes.is_empty(), "{codes:?}");
}
