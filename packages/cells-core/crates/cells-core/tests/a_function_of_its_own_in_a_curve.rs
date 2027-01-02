//! A `<function>` written in a `<curve>` with a name, or that extends
//! another, is the curve's function, and references name it (#5263, #5539).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn quiet(src: &str) -> Document {
    let doc = load(src).unwrap();
    let mut ds = doc.diagnostics().iter();
    let found = ds.find(|d| !d.code.starts_with("doenet-a"));
    assert!(found.is_none(), "{src}: {found:?}");
    doc
}

fn p(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn it_is_named_and_drawn() {
    for (written, shows) in [
        (r#"<function name="f">x^2</function>"#, "9 (2,4)"),
        // In the variable the curve gives.
        (
            r#"<function name="f" variable="t">t^2</function>"#,
            "9 (2,4)",
        ),
    ] {
        let src = format!(
            r#"<graph><curve name="c">{written}</curve><point name="P" x="2" y="7"><constrainTo>$c</constrainTo></point></graph>
            <p name="p">$$f(3)</p>"#
        );
        let doc = quiet(&src);
        assert_eq!(p(&doc), shows.split(' ').next().unwrap(), "{written}");
    }
    let doc = quiet(
        r#"<graph><curve variable="t"><function name="f">t^2+1</function></curve></graph><p name="p">$$f(3)</p>"#,
    );
    assert_eq!(p(&doc), "10");
}

/// Two are a parametric curve, one of its own beside one that isn't too,
/// in the order written, and the curve is as one of two written in place.
#[test]
fn two_are_a_parametric_curve() {
    let curve = |f: &str, g: &str| {
        let src = format!(
            r#"<setup><function name="h">x^2</function></setup>
            <graph><curve name="c" parMin="0" parMax="2">{f}{g}</curve><point name="P" x="3" y="1"><constrainTo>$c</constrainTo></point></graph>
            <p name="p"><round numDecimals="3">$P.x</round> <round numDecimals="3">$P.y</round></p>"#
        );
        p(&quiet(&src))
    };
    let plain = curve("<function>x^2</function>", "<function>x+1</function>");
    for (f, g) in [
        (
            r#"<function extend="$h"/>"#,
            r#"<function name="g">x+1</function>"#,
        ),
        (r#"<function extend="$h"/>"#, "<function>x+1</function>"),
        (
            "<function>$h</function>",
            r#"<function name="g">x+1</function>"#,
        ),
    ] {
        assert_eq!(curve(f, g), plain, "{f}{g}");
    }
}
