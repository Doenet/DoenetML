//! A coordinate written as a symbol, `(2x, 2)` or `x="2x"`, is state as one
//! written as a number is: it takes what is written to it, a copy has its
//! own, and it is saved.
mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// What `t` shows before and after `3y` is typed into `mi`, bound to `$to`,
/// and after a reload.
fn typed(src: &str, to: &str) -> [String; 3] {
    let src = format!(r#"{src}<mathInput name="mi" bindValueTo="{to}"/>"#);
    let mut doc = load(&src).unwrap();
    let before = text(&doc, "t");
    assert!(type_into(&mut doc, "mi", "3y").dropped.is_empty());
    let mut again = load(&src).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    [before, text(&doc, "t"), text(&again, "t")]
}

#[test]
fn it_takes_what_is_typed() {
    for point in [
        r#"<point name="Q">(2x,2)</point>"#,
        r#"<point name="Q" x="2x" y="2"/>"#,
        r#"<point name="Q" xs="2x 2"/>"#,
        r#"<point name="Q" coords="(2x,2)"/>"#,
        r#"<math name="m">2x</math><point name="Q" x="$m" y="2"/>"#,
        r#"<math name="m">2x</math><point name="Q" xs="$m 2"/>"#,
    ] {
        let src = format!(r#"{point}<p name="t">$Q $Q.x.latex</p>"#);
        assert_eq!(
            typed(&src, "$Q.x"),
            ["(2 x, 2) 2 x", "(3 y, 2) 3 y", "(3 y, 2) 3 y"],
            "{point}"
        );
    }
}

#[test]
fn two_written_alike_and_a_copy_are_apart_and_an_extend_is_not() {
    let after = |r: &str| {
        let src = format!(r#"<point name="Q">(2x,2)</point>{r}<p name="t">$Q|$R</p>"#);
        let [before, after, again] = typed(&src, "$R.x");
        assert_eq!(before, "(2 x, 2)|(2 x, 2)", "{r}");
        assert_eq!(after, again, "{r}");
        after
    };
    for apart in [
        r#"<point name="R">(2x,2)</point>"#,
        r#"<point name="R" copy="$Q"/>"#,
        r#"<point name="R" copyWithState="$Q"/>"#,
    ] {
        assert_eq!(after(apart), "(2 x, 2)|(3 y, 2)", "{apart}");
    }
    assert_eq!(
        after(r#"<point name="R" extend="$Q" styleNumber="2"/>"#),
        "(3 y, 2)|(3 y, 2)"
    );
}

#[test]
fn a_drag_gives_it_a_number() {
    let mut doc =
        load(r#"<graph><point name="Q">(a,2)</point></graph><p name="t">$Q</p>"#).unwrap();
    move_point(&mut doc, "Q", 4.0, 5.0);
    assert_eq!(text(&doc, "t"), "(4, 5)");
}

/// A coordinate of math with references shows its math where what it reads
/// is math that gives no number, however the point is written, and takes a
/// number through what it reads.
#[test]
fn math_reading_a_symbol_is_its_math() {
    for written in [
        r#"<point name="P" x="2$m" y="2"/>"#,
        r#"<point name="P" xs="2$m 2"/>"#,
        r#"<point name="P">(2$m,2)</point>"#,
        r#"<point name="P" coords="(2$m,2)"/>"#,
        r#"<polygon name="g" vertices="(2$m,2) (1,2) (3,4)"/><point name="P" extend="$g.vertices[1]"/>"#,
    ] {
        let mut doc = load(&format!(
            r#"<math name="m">b</math><graph>{written}</graph>
            <mathInput name="mi" bindValueTo="$P.x"/><p name="t">$P|$P.x</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "t"), "(2 b, 2)|2 b", "{written}");
        let to = req(&doc, "mi", "value", 5.0);
        assert!(doc.request(&[to]).dropped.is_empty(), "{written}");
        assert_eq!(text(&doc, "t"), "(5, 2)|5", "{written}");
        assert_eq!(v(&doc, "m", "value"), 2.5, "{written}");
    }
}

/// With a symbol of its own too, and a text read as the math it writes.
#[test]
fn math_with_its_own_symbol_is_its_math() {
    let doc = load(
        r#"<mathInput name="m" prefill="3"/><text name="s">b</text><mathInput name="none"/>
        <graph><point name="P">(2$m+c,2)</point><point name="Q">(2$s,2)</point><point name="R">($none+1,2)</point></graph>
        <p name="t">$P|$Q|$R</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "(c + 6, 2)|(2 b, 2)|(＿ + 1, 2)");
}

/// A number typed in an input takes back every inverse arithmetic has.
#[test]
fn a_typed_number_keeps_its_inverses() {
    for (written, m) in [
        ("5-$m", 0.0),
        ("sqrt($m)", 25.0),
        ("$m*$k", 1.25),
        ("1/$m", 0.2),
        ("abs($m)", 5.0),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="m" prefill="3"/><number name="k" fixed>4</number>
            <graph><point name="P">({written},2)</point></graph><mathInput name="mi" bindValueTo="$P.x"/>"#
        ))
        .unwrap();
        let to = req(&doc, "mi", "value", 5.0);
        assert!(doc.request(&[to]).dropped.is_empty(), "{written}");
        assert_eq!(v(&doc, "m", "value"), m, "{written}");
    }
}

/// A number typed as `1/3` reaches what the coordinate reads as a fraction
/// (ADR 0141).
#[test]
fn an_exact_number_typed_stays_exact() {
    let mut doc = load(
        r#"<mathInput name="f" prefill="1"/><graph><point name="P" x="2$f" y="1"/></graph>
        <mathInput name="i" bindValueTo="$P.x"/><p name="t">$f</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "i", "1/3");
    assert_eq!(text(&doc, "t"), "1/6");
}

/// A coordinate computed from a blank holds it as a part, shown and
/// written into a text, as any math does (VALUES-2.3, #4478); a number
/// computed from one is a blank, and typing gives it back its number.
#[test]
fn math_reading_a_blank_holds_it() {
    let mut doc = load(
        r#"<mathInput name="mi"/>
        <graph><point name="D">(1,$mi+2)</point><vector name="v" displacement="($mi+1,2)"/><vector name="w" displacement="(1,$mi)"/>
        <lineSegment name="s" endpoints="$D (3,4)"/></graph>
        <p name="t">$D|$D.y|<text>y is $D.y</text>|$v|$v.head|$w|$w.head</p>
        <p name="n"><number>$D.y</number>|<number>$D.y+1</number>|$s.length|$s.slope|$v.magnitude|<isBlank>$D.y</isBlank></p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "t"),
        "(1, ＿ + 2)|＿ + 2|y is ＿ + 2|(＿ + 1, 2)|(0 + ＿ + 1, 2)|(1, ＿)|(1, ＿)"
    );
    assert_eq!(text(&doc, "n"), "＿|＿|＿|＿|＿|false");
    type_into(&mut doc, "mi", "2");
    assert_eq!(
        text(&doc, "t"),
        "(1, 4)|4|y is 4|(3, 2)|(3, 2)|(1, 2)|(1, 2)"
    );
    assert_eq!(text(&doc, "n"), "4|5|2|0|3.61|false");
}

/// A text holds a coordinate that is no number as the math it is.
#[test]
fn a_text_holds_a_symbolic_coordinate() {
    let doc = load(
        r#"<point name="P">(a,2)</point><p name="t"><text>x is $P.x</text>|<text>$P.x</text>|<text>$P.xs</text></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "x is a|a|a, 2");
}

/// So does one of a list's entry, a vector or a circle's center; a
/// `<number>` of one is no number. A text input over the text writes the
/// coordinate, a symbol included.
#[test]
fn a_text_of_a_part_shows_its_math_and_writes_it() {
    let doc = load(
        r#"<setup><point name="P">(a,2)</point><number name="k">$P.x</number><point name="Q" displayDigits="2">(1.2345,1E-17)</point><list name="l">$P.x 3</list><vector name="v">(c,1.23456)</vector><circle name="c" center="(d,3)" radius="1.23456"/></setup><p name="t"><text>$k</text>|<text>$Q.x $Q.y</text>|<text>$l</text>|<text>$l[1]</text>|<text>$v.x $v.y</text>|<text>$c.center.x $c.radius</text></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "NaN|1.2 E - 17|a, 3|a|c 1.23|d 1.23");
    let mut doc = load(
        r#"<graph><point name="P">(1,2)</point></graph><text name="t">$P.x</text><textInput name="ti" bindValueTo="$t"/><p name="p">$t|$P</p>"#,
    )
    .unwrap();
    for (typed, shown) in [("5", "5|(5, 2)"), ("b", "b|(b, 2)"), ("7", "7|(7, 2)")] {
        let id = doc.typed_text(typed);
        assert!(set(&mut doc, "ti", "value", id).dropped.is_empty());
        assert_eq!(text(&doc, "p"), shown);
    }
}
