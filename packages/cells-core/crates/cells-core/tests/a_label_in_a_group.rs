//! A label in a group is the label of what the group is in: a group is its
//! children, in its place (PLACEMENT-1.2, #5853).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn codes(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.contains("-a"))
        .collect()
}

#[test]
fn a_label_in_a_group_is_its_parents() {
    let doc = load(
        r#"<graph><point name="P"><group><label>A</label></group>(1,2)</point><point name="Q"><group><label name="k">B $m</label></group></point><line name="l"><group><group><label>C</label></group></group></line></graph>
        <math name="m">x</math><p name="p">$P.label $P.x, $Q.label, $k, $l.label</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "A 1, B x, B x, C");
    assert_eq!(codes(&doc), Vec::<&str>::new());
}

/// Beside a function, which the parser wraps with the group in another.
#[test]
fn one_beside_a_fields_function_leaves_the_function() {
    let doc = load(
        r#"<graph><vectorField><group><label>A</label></group><function>(x,y)</function></vectorField></graph>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), Vec::<&str>::new());
    let doc = load(
        r#"<graph><slopeField><group><label>A</label></group><function>(x,y)</function></slopeField></graph>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), ["doenet-w0122"]);
}
