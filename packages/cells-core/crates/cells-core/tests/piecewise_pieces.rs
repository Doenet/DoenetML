//! What a `<piecewiseFunction>` takes as a piece (#4296): every function
//! among its children, written there, in a `<group>` or by a reference,
//! whatever tag makes it; one the core can't take is refused, never left
//! out in silence.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// What `pf` is at 1 and 3, of `pieces`, with `before` written before it.
fn at_1_and_3(before: &str, pieces: &str) -> String {
    let source = format!(
        r#"{before}<piecewiseFunction name="pf">{pieces}<function>4</function></piecewiseFunction><p name="p">$$pf(1) $$pf(3)</p>"#
    );
    text(&load(&source).unwrap(), "p")
}

#[test]
fn a_function_named_is_a_piece() {
    let f = r#"<function name="f" domain="[0,2]">x^2</function>"#;
    assert_eq!(at_1_and_3(f, "$f"), "1 4");
    assert_eq!(
        at_1_and_3(&format!(r#"<group name="g">{f}</group>"#), "$g"),
        "1 4"
    );
    assert_eq!(
        at_1_and_3(
            &format!(r#"<piecewiseFunction name="q">{f}</piecewiseFunction>"#),
            "$q.f"
        ),
        "1 4"
    );
    let points = r#"<function name="f" through="(0,0) (1,1) (2,0)" domain="[0,2]"/>"#;
    assert_eq!(at_1_and_3(points, "$f"), "1 4");
}

#[test]
fn a_function_any_tag_makes_is_a_piece() {
    let f = r#"<function domain="[0,2]">x^2</function>"#;
    for (tag, want) in [
        (format!(r#"<derivative name="d">{f}</derivative>"#), "2 4"),
        (
            format!(r#"<piecewiseFunction name="d">{f}</piecewiseFunction>"#),
            "1 4",
        ),
    ] {
        assert_eq!(at_1_and_3(&tag, "$d"), want, "{tag}");
        assert_eq!(at_1_and_3("", &tag), want, "{tag}");
        assert_eq!(at_1_and_3("", &format!("<group>{tag}</group>")), want);
    }
    let clamp = r#"<clampFunction name="d" lowerValue="0" upperValue="2">$g</clampFunction>"#;
    let g = r#"<function name="g">x^2</function>"#;
    assert_eq!(at_1_and_3(&format!("{g}{clamp}"), "$d"), "1 2");
}

#[test]
fn what_is_no_piece_is_refused_or_left_out() {
    // A repeat of a length a value gives, or one that may hold none (#5210).
    for pieces in [
        r#"<repeatForSequence length="$k" valueName="v"><function domain="[$v,$v+1)">$v</function></repeatForSequence>"#,
        r#"<repeat for="1 2" valueName="v"><conditionalContent condition="$v=2"><function>$v</function></conditionalContent></repeat>"#,
    ] {
        let source = format!(
            r#"<mathInput name="k" prefill="2"/><piecewiseFunction name="pf">{pieces}</piecewiseFunction>"#
        );
        let doc = load(&source).unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.message.contains("'s pieces")),
            "{pieces}"
        );
    }
    assert_eq!(at_1_and_3(r#"<number name="n">3</number>"#, "$n"), "4 4");
}

/// A function operator has no formula, so what it is a piece of has none.
#[test]
fn a_piece_with_no_formula_leaves_none() {
    let doc = load(
        r#"<piecewiseFunction name="pf"><clampFunction>x^2</clampFunction></piecewiseFunction><p name="p"><math>$pf</math> $$pf(3)</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿ 1");
}

/// An extend is the same pieces, so it takes no more (REFERENCES-1.9); a
/// label is none, and a copy takes them.
#[test]
fn an_extend_takes_no_pieces_of_its_own() {
    let doc = |more: &str| {
        load(&format!(
            r#"<function name="f">4</function><piecewiseFunction name="pf"><function domain="[0,2]">x^2</function></piecewiseFunction>{more}<p name="p">$$pg(1) $$pg(3)</p>"#
        ))
        .unwrap()
    };
    for piece in ["<function>4</function>", "$f"] {
        let doc = doc(&format!(
            r#"<piecewiseFunction extend="$pf" name="pg">{piece}</piecewiseFunction>"#
        ));
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert!(codes.contains(&"doenet-e0057"), "{piece}: {codes:?}");
    }
    for same in [
        r#"<piecewiseFunction extend="$pf" name="pg"/>"#,
        r#"<piecewiseFunction extend="$pf" name="pg"><label>g</label></piecewiseFunction>"#,
    ] {
        let doc = doc(same);
        assert!(doc.diagnostics().is_empty(), "{same}");
        assert_eq!(text(&doc, "p"), "1 NaN", "{same}");
    }
}
