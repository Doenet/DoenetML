//! An entry of a list of points has no label (LISTS-1.4, #2984): `.label`
//! of one written as coordinates is the empty text, and of one a
//! reference gives, that point's.

use cells_core::testing::test_utils::load;

#[test]
fn an_entry_of_a_list_has_no_label() {
    for (src, shows) in [
        (
            r#"<graph><line name="l" labelIsName through="(0,0) (1,1)"/><point name="P" copy="$l.points[1]"/><list name="ps" extend="$l.points"/></graph><p name="p">[$P.label] [$ps[1].label]</p>"#,
            "[] []",
        ),
        (
            r#"<graph><point name="A" labelIsName>(1,2)</point><list name="ps" type="point">$A (3,4)</list></graph><p name="p">[$ps[1].label] [$ps[2].label] [$ps[2].x]</p>"#,
            "[A] [] [3]",
        ),
    ] {
        let doc = load(src).unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shows, "{src}");
    }
}

/// Types `s` into the text input `name`, and enters it.
fn type_text(doc: &mut cells_core::Document, name: &str, s: &str) {
    let input = doc.resolve_path(name).unwrap();
    let id = doc.typed_text(s);
    doc.act(input, "updateImmediateValue", &[id]);
    doc.act(input, "updateValue", &[]);
}

/// An extend of an entry, and an entry of a list of the list, have the
/// label of the point written there, and what a reader types for it is
/// that point's (LISTS-1.4, #5312). A label an extend writes is its own.
#[test]
fn a_label_through_an_entry_is_the_points() {
    let mut doc = load(
        r#"<list name="pl" type="point"><point name="R"><label>A</label>(1,2)</point> <point><label>B</label>(3,4)</point></list>
        <list name="pl2" type="point">$pl</list><list name="pl3" extend="$pl2"/>
        <graph><point name="X" extend="$pl[2]"/><point name="W" extend="$pl[1]"><label>own</label></point></graph>
        <graph><point name="Y" extend="$X"/></graph>
        <p name="p">$R.label $pl[2].label $X.label $W.label $Y.label $pl2[1].label $pl3[2].label</p>
        <p><textInput name="t1" bindValueTo="$pl2[1].label"/><textInput name="t2" bindValueTo="$X.label"/></p>"#,
    )
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(shown(&doc), "A B B own B A B");
    type_text(&mut doc, "t1", "hey");
    assert_eq!(shown(&doc), "hey B B own B hey B");
    type_text(&mut doc, "t2", "new");
    assert_eq!(shown(&doc), "hey new new own new hey new");
}
