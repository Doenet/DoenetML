//! A collect gathers what a case holds only while the case is shown
//! (CHOICES-1.3, #3848).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::type_into;

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

const ONE: &str = r#"<mathInput name="n" prefill="2"/><group name="g"><number>10</number><conditionalContent condition="$n > 2"><number>100</number></conditionalContent></group><collect name="c" componentType="number" from="$g"/>"#;

#[test]
fn a_case_is_gathered_from_while_it_is_shown() {
    let mut doc = load(&format!(
        r#"{ONE}<p name="q">$c|<count>$c</count>|<sum>$c</sum>|<max>$c 20</max>|$c[2]</p>"#
    ))
    .unwrap();
    assert_eq!(shown(&doc), "10|1|10|20|\u{ff3f}");
    type_into(&mut doc, "n", "3");
    assert_eq!(shown(&doc), "10, 100|2|110|100|100");
    type_into(&mut doc, "n", "1");
    assert_eq!(shown(&doc), "10|1|10|20|\u{ff3f}");
}

#[test]
fn the_else_is_gathered_in_its_turn() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="3"/><group name="g"><conditionalContent><case condition="$n > 2"><number>1</number><number>2</number></case><else><number>3</number></else></conditionalContent><number>4</number></group><p name="q"><collect componentType="number" from="$g"/>|<collect componentType="number" from="$g" maxNumber="2"/></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "1, 2, 4|1, 2");
    type_into(&mut doc, "n", "0");
    assert_eq!(shown(&doc), "3, 4|3, 4");
}

#[test]
fn a_shape_over_the_points_gathered_follows_the_case() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><graph name="g" shortDescription="g"><point>(1,2)</point><point>(5,2)</point><conditionalContent condition="$n > 2"><point>(3,4)</point></conditionalContent></graph><graph shortDescription="h"><polygon name="p" vertices="$c"/></graph><collect name="c" componentType="point" from="$g"/><p name="q">$p.numVertices</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "2");
    type_into(&mut doc, "n", "3");
    assert_eq!(shown(&doc), "3");
}

#[test]
fn a_case_that_reads_what_is_gathered_from_it_is_a_cycle() {
    for read in ["$c[1]", "<count>$c</count>", "<sum>$c</sum>"] {
        let doc = load(&format!(
            r#"<group name="g"><conditionalContent condition="$s > 0"><number>1</number></conditionalContent></group><collect name="c" componentType="number" from="$g"/><number name="s">{}</number>"#,
            read
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.message.contains("cycl") || d.message.contains("depend")),
            "{read}: {:?}",
            doc.diagnostics()
        );
    }
}
