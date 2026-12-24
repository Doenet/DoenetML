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
