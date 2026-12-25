//! A coordinate that is one reference to a text, a drawn letter, or an
//! entry of a list is the math it writes, as `<math>$t</math>` of it is
//! (REFERENCES-2.2), however the point is written; a drag writes a number
//! back through it.
mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// The points whose first coordinate is `r`, each named `P`.
fn points(r: &str) -> [String; 8] {
    [
        format!(r#"<point name="P">({r},1)</point>"#),
        format!(r#"<point name="P" x="{r}" y="1"/>"#),
        format!(r#"<point name="P" xs="{r} 1"/>"#),
        format!(r#"<point name="P" coords="({r},1)"/>"#),
        format!(r#"<vector name="P">({r},1)</vector>"#),
        format!(r#"<vector name="P" head="({r},1)"/>"#),
        format!(r#"<circle name="c" center="({r},1)"/><point name="P" extend="$c.center"/>"#),
        format!(
            r#"<polygon name="g" vertices="({r},1) (2,3) (4,5)"/><point name="P" extend="$g.vertices[1]"/>"#
        ),
    ]
}

fn shows(given: &str, r: &str, want: &str) {
    for point in points(r) {
        let doc = load(&format!(
            r#"{given}<graph>{point}</graph><p name="p">$P</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), want, "{given} {point}");
    }
}

#[test]
fn it_is_the_math_the_text_writes() {
    shows(r#"<text name="t">b</text>"#, "$t", "(b, 1)");
    shows(r#"<text name="t">3</text>"#, "$t", "(3, 1)");
    // The fraction it writes, but for a circle's center, which is numbers.
    for point in points("$t") {
        let doc = load(&format!(
            r#"<text name="t">1/2</text><graph>{point}</graph><p name="p">$P</p>"#
        ))
        .unwrap();
        let want = match point.contains("<circle") {
            true => "(0.5, 1)",
            false => "(1/2, 1)",
        };
        assert_eq!(text(&doc, "p"), want, "{point}");
    }
    shows(r#"<text name="t"></text>"#, "$t", "(＿, 1)");
    shows(
        r#"<text name="t" isLatex>\frac{b}{2}</text>"#,
        "$t",
        "(b/2, 1)",
    );
    shows(r#"<textInput name="t" prefill="b"/>"#, "$t", "(b, 1)");
    shows(r#"<select name="t" type="text">b</select>"#, "$t", "(b, 1)");
    shows(
        r#"<conditionalContent name="t"><text>b</text></conditionalContent>"#,
        "$t",
        "(b, 1)",
    );
}

#[test]
fn a_drawn_letter_and_a_list_entry_are_too() {
    shows(
        r#"<selectFromSequence name="s" type="letters" from="b" to="b"/>"#,
        "$s",
        "(b, 1)",
    );
    shows(r#"<textList name="l">b c</textList>"#, "$l[1]", "(b, 1)");
    shows(r#"<mathList name="l">b c</mathList>"#, "$l[1]", "(b, 1)");
    shows(r#"<list name="l">b 3</list>"#, "$l[1]", "(b, 1)");
    shows(r#"<list name="l">b 3</list>"#, "$l[2]", "(3, 1)");
}

#[test]
fn a_drag_writes_the_text() {
    for given in [
        r#"<text name="t">b</text>"#,
        r#"<text name="t">3</text>"#,
        r#"<text name="t" isLatex>\frac{b}{2}</text>"#,
        r#"<textInput name="t" prefill="b"/>"#,
        r#"<conditionalContent name="t"><text>b</text></conditionalContent>"#,
        r#"<conditionalContent name="t"><math>b</math></conditionalContent>"#,
        r#"<conditionalContent name="t"><case condition="1=1"><math>b</math></case><else><math>c</math></else></conditionalContent>"#,
    ] {
        for point in &points("$t")[..4] {
            let mut doc = load(&format!(
                r#"{given}<graph>{point}</graph><p name="p">$P $t</p>"#
            ))
            .unwrap();
            move_point(&mut doc, "P", 4.0, 5.0);
            assert_eq!(text(&doc, "p"), "(4, 5) 4", "{given} {point}");
        }
    }
}

#[test]
fn a_conditional_s_math_is_the_case_shown() {
    for cases in [
        "<math>b</math>",
        r#"<case condition="1=1"><math>b</math></case><else><math>c</math></else>"#,
        r#"<case condition="1=1"><math>b</math></case><else><number>3</number></else>"#,
    ] {
        shows(
            &format!(r#"<conditionalContent name="t">{cases}</conditionalContent>"#),
            "$t",
            "(b, 1)",
        );
    }
}

/// Wherever a tag takes points, a text's coordinate is its math, never the
/// text's place in the table of texts.
#[test]
fn every_tag_that_takes_points_reads_it() {
    let read = [
        (
            r#"<polyline name="g" vertices="($t,1) (2,5) (4,5)"/>"#,
            "$g.vertices[1]",
        ),
        (
            r#"<triangle name="g" vertices="($t,1) (2,5) (4,5)"/>"#,
            "$g.vertices[1]",
        ),
        (r#"<line name="g" through="($t,1) (2,5)"/>"#, "$g.points[1]"),
        (
            r#"<lineSegment name="g" endpoints="($t,1) (2,5)"/>"#,
            "$g.endpoints[1]",
        ),
        (
            r#"<ray name="g" endpoint="($t,1)" through="(2,5)"/>"#,
            "$g.endpoint",
        ),
        (
            r#"<circle name="g" through="($t,1) (2,5)"/>"#,
            "$g.throughPoints[1]",
        ),
        (
            r#"<curve name="g" through="($t,1) (2,5) (4,5)"/>"#,
            "$g.throughPoints[1]",
        ),
    ];
    let digits = r#"<text name="t">3</text>"#;
    let letters = r#"<text name="t">b</text>"#;
    let drawn = r#"<selectFromSequence name="t" type="letters" from="b" to="b"/>"#;
    let shown = |given: &str, object: &str, prop: &str| {
        let doc = load(&format!(
            r#"{given}<graph>{object}</graph><p name="p">{prop}</p>"#
        ))
        .unwrap();
        text(&doc, "p")
    };
    for (given, at) in [(digits, "(3, 1)"), (letters, "(b, 1)"), (drawn, "(b, 1)")] {
        for (object, prop) in read {
            assert_eq!(shown(given, object, prop), at, "{given} {object}");
        }
        // A control vector has no prop to read: it loads.
        shown(
            given,
            r#"<curve name="g" through="(1,1) (2,5) (4,5)"><bezierControls><controlVectors pointNum="1">($t,1) (1,2)</controlVectors></bezierControls></curve>"#,
            "$g.numThroughPoints",
        );
    }
    // A point with no number is no data.
    let fit = r#"<bestFitLine name="g" data="($t,0) (1,5) (2,6)"/>"#;
    assert_eq!(shown(digits, fit, "$g.slope"), "-2.5");
    assert_eq!(shown(letters, fit, "$g.slope"), "1");
    assert_eq!(shown(drawn, fit, "$g.slope"), "1");
}
