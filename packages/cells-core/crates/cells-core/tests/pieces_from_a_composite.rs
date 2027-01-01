//! The pieces a repeat, a conditional or a select gives a
//! `<piecewiseFunction>` are each in its place, one in a case not shown
//! not there (PLACEMENT-1.1, PLACEMENT-1.2, #5210).

mod common;

use cells_core::testing::test_utils::load;

fn loaded(source: &str) -> cells_core::Document {
    let doc = load(source).unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(!codes.contains(&"cells-unsupported"), "{codes:?}");
    doc
}

#[test]
fn a_repeat_gives_a_piece_or_several_for_each_iteration() {
    let doc = loaded(
        r#"<setup>
        <piecewiseFunction name="f"><repeat for="1 2 3" valueName="v"><function domain="[$v,$v+1)">10$v</function></repeat></piecewiseFunction>
        <piecewiseFunction name="g"><repeat for="1 2" valueName="v"><function domain="[$v,$v+0.5)">$v</function><function domain="[$v+0.5,$v+1)">-$v</function></repeat></piecewiseFunction>
        </setup><p name="p">$$f(1) $$f(2.5) $$f(3) $f.domainMin $f.domainMax</p><p name="q">$$g(1.2) $$g(1.7) $$g(2.7)</p>"#,
    );
    assert_eq!(common::text(&doc, "p"), "10 20 30 1 4");
    assert_eq!(common::text(&doc, "q"), "1 -1 -2");
}

#[test]
fn a_piece_of_a_case_is_there_while_the_case_is_shown() {
    let mut doc = loaded(
        r#"<mathInput name="n" prefill="0"/><setup><piecewiseFunction name="g"><conditionalContent condition="$n=1"><function domain="(0,1)">x+5</function></conditionalContent><function variable="t" domain="[2,4]">t^2</function></piecewiseFunction></setup>
        <p name="p">$$g(3) $g.domainMin $g.variable <math>$g</math></p><p name="q">$$g(0.5)</p>"#,
    );
    assert_eq!(common::text(&doc, "p"), "9 2 t piecewise((t², 2 ≤ t ≤ 4))");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(
        common::text(&doc, "p"),
        "9 0 x piecewise((x + 5, 0 < x < 1), (x², 2 ≤ x ≤ 4))"
    );
    assert_eq!(common::text(&doc, "q"), "5.5");
    common::type_into(&mut doc, "n", "0");
    assert_eq!(common::text(&doc, "q"), "＿");
}

/// Each iteration's rows, several of them, are a matrix's too.
#[test]
fn a_repeat_gives_a_matrix_several_rows_for_each_iteration() {
    let doc = loaded(
        r#"<p name="p"><matrix><repeat for="1 2" valueName="v"><row>$v 1</row><row>2 $v</row></repeat></matrix></p>"#,
    );
    assert_eq!(common::text(&doc, "p"), "[[1, 1], [2, 1], [2, 1], [2, 2]]");
}

/// As many as there are now, and a conditional's in each iteration.
#[test]
fn a_repeat_of_a_length_a_value_gives_has_its_pieces() {
    let mut doc = loaded(
        r#"<mathInput name="n" prefill="2"/><setup><piecewiseFunction name="f"><repeatForSequence length="$n" valueName="v"><conditionalContent condition="$v != 2"><function domain="[$v,$v+1)">10$v</function></conditionalContent></repeatForSequence></piecewiseFunction></setup>
        <p name="p">$$f(1) $$f(2) $$f(3) $$f(12) $f.domainMin $f.domainMax</p>"#,
    );
    assert_eq!(common::text(&doc, "p"), "10 ＿ ＿ ＿ 1 2");
    common::type_into(&mut doc, "n", "3");
    assert_eq!(common::text(&doc, "p"), "10 ＿ 30 ＿ 1 4");
    common::type_into(&mut doc, "n", "12");
    assert_eq!(common::text(&doc, "p"), "10 ＿ 30 120 1 13");
    common::type_into(&mut doc, "n", "0");
    assert_eq!(common::text(&doc, "p"), "＿ ＿ ＿ ＿ -∞ ∞");
}

/// With none of its pieces there, a blank at every number, in `x`, as one
/// written with no pieces.
#[test]
fn one_whose_every_piece_is_in_a_case_not_shown_is_a_blank() {
    let mut doc = loaded(
        r#"<mathInput name="n" prefill="0"/><setup><piecewiseFunction name="g"><conditionalContent condition="$n=1"><function variable="t" domain="(0,1)">t+5</function></conditionalContent></piecewiseFunction></setup>
        <p name="p">$$g(0.5) $$g(3) $g.variable $g.numOutputs</p>"#,
    );
    assert_eq!(common::text(&doc, "p"), "＿ ＿ x 1");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(common::text(&doc, "p"), "5.5 ＿ t 1");
}
