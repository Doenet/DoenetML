//! In a copy of a group, a reference in a repeat or a conditional the copy
//! rebuilds from the source's DoenetML reads a name the copy holds as the
//! copy's own (COPIES-1.1), and any other as the source does where it is
//! written, through chains of extends and copies (#4953).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn shows(doc: &cells_core::Document, path: &str) -> String {
    doc.rendered_text(doc.resolve_path(path).unwrap())
}

#[test]
fn a_name_outside_the_copied_group_is_the_source_s() {
    let mut doc = load(
        r#"<section name="A"><number name="n">1</number><booleanInput name="b"/><group name="g"><mathInput name="mi" prefill="x"/><repeat name="r" for="1 2" valueName="v"><p name="p">$v $n $mi</p></repeat><conditionalContent name="cc"><case condition="$b"><p name="p">yes $n $mi</p></case><else><p name="p">no $n $mi</p></else></conditionalContent></group></section>
<section name="B"><number name="n">2</number><group name="g" extend="$A.g"/></section>
<section name="D"><number name="n">4</number><group name="g" copy="$B.g"/></section>
<section name="U"><group name="g" copy="$A.g"/></section>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().all(|d| d.code != "doenet-e0105"));
    assert_eq!(shows(&doc, "D.g.r[2].p"), "2 1 x");
    assert_eq!(shows(&doc, "U.g.cc.p"), "no 1 x");
    type_into(&mut doc, "U.g.mi", "y");
    type_into(&mut doc, "D.g.mi", "z");
    set(&mut doc, "A.b", "value", 1.0);
    assert_eq!(shows(&doc, "A.g.r[2].p"), "2 1 x");
    assert_eq!(shows(&doc, "B.g.cc.p"), "yes 1 x");
    assert_eq!(shows(&doc, "D.g.r[2].p"), "2 1 z");
    assert_eq!(shows(&doc, "D.g.cc.p"), "yes 1 z");
    assert_eq!(shows(&doc, "U.g.r[2].p"), "2 1 y");
    assert_eq!(shows(&doc, "U.g.cc.p"), "yes 1 y");
}
