//! What is worked out from no points or no numbers is a blank, not NaN
//! (VALUES-1.2), and a fit follows a repeat of points as it grows.

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn p(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// A fit through a repeat whose count follows a value: a blank through no
/// points, and the line once there are some (#5462, #5464).
#[test]
fn a_fit_through_a_repeat_follows_how_many_there_are() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="0"/><graph><repeatForSequence name="r" length="$n" valueName="v"><point>($v, $v^2)</point></repeatForSequence><bestFitLine name="l" data="$r"/><bestFitLine name="m" data="(0,5) $r"/></graph><p name="p">$l.equation|$l.slope|$l.yIntercept|$m.equation</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "＿|＿|＿|y = 5");
    let n = doc.resolve_path("n").unwrap();
    for (typed, shown) in [
        ("2", "y = 3 x - 2|3|-2|y = -0.5 x + 3.83"),
        ("0", "＿|＿|＿|y = 5"),
    ] {
        let h = doc.parse_math(typed).unwrap();
        doc.act(n, "updateImmediateValue", &[h]);
        doc.act(n, "updateValue", &[]);
        assert_eq!(p(&doc), shown);
    }
}

/// A fit with no `data` is an error at the tag (DIAGNOSTICS-2.1).
#[test]
fn a_fit_needs_data() {
    let doc = load(r#"<graph><bestFitLine name="l"/></graph><p name="p">$l.slope</p>"#).unwrap();
    assert_eq!(p(&doc), "＿");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-missing-attribute")
    );
}

/// The statistics of no numbers are blanks, but the count and the sum
/// (#5706, #5981).
#[test]
fn the_statistics_of_no_numbers_are_blanks() {
    let doc = load(
        r#"<summaryStatistics name="s">x</summaryStatistics><p name="p">$s.count|$s.mean|$s.stdev|$s.range|$s.sum</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "0|＿|＿|＿|0");
}

/// A prefill in LaTeX may be an inequality, and one that is no set is an
/// error, as one in text (#5742).
#[test]
fn a_subset_input_reads_an_inequality_in_latex() {
    let doc = load(
        r#"<subsetOfRealsInput name="a" format="latex" prefill="x \ge 1"/><subsetOfRealsInput name="b" format="latex" prefill="0 < t \le 1" variable="t" xLabel="t" width="400px"/><subsetOfRealsInput name="c" format="latex" prefill="foo"/><p name="p">$a|$b|$c|$a.width $b.width $b.height $b.xLabel</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "[1, ∞)|(0, 1]|∅|800px 400px 300px t");
    let refused = |d: &&cells_core::Diagnostic| d.attribute.as_deref() == Some("prefill");
    assert_eq!(doc.diagnostics().iter().filter(refused).count(), 1);
}

/// A fit whose points a reader or a button can take down to none has an
/// info at `data`, and one that keeps a written point has none.
#[test]
fn a_fit_that_may_have_no_points_says_so() {
    for (rest, data, infos) in [
        (
            r#"<number name="n">0</number><updateValue target="$n" newValue="2"/><graph><repeatForSequence name="r" length="$n" valueName="v"><point>($v, $v)</point></repeatForSequence></graph>"#,
            "$r",
            1,
        ),
        (
            r#"<graph name="g"/><collect name="c" componentType="point" from="$g"/><callAction target="$g" actionName="addChildren"><point>(1,1)</point></callAction>"#,
            "$c",
            1,
        ),
        (
            r#"<graph name="g"><point>(1,2)</point></graph><collect name="c" componentType="point" from="$g"/><callAction target="$g" actionName="addChildren"><point>(1,1)</point></callAction>"#,
            "$c",
            0,
        ),
    ] {
        let doc = load(&format!(
            r#"{rest}<graph><bestFitLine data="{data}"/></graph>"#
        ))
        .unwrap();
        let said = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "cells-items-may-be-none");
        assert_eq!(said.count(), infos, "{rest}");
    }
}
