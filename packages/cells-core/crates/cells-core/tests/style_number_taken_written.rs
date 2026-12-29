//! A change to the style number a component takes from its container is
//! its own from then on, and a change to the container's still reaches
//! what takes it from there (INHERITANCE-1.5, ACTIONS-1.2, #4819).

use cells_core::testing::test_utils::load;

#[test]
fn a_write_to_a_style_number_taken_from_the_graph_is_the_circles_own() {
    let mut doc = load(
        r#"<graph name="g" styleNumber="3"><circle name="c"/><point name="P"/><point name="Q" styleNumber="5"/></graph>
           <p name="p">$g.styleNumber $c.styleNumber $P.styleNumber $Q.styleNumber</p>
           <updateValue name="uc" target="$c.styleNumber" newValue="2"/>
           <updateValue name="ug" target="$g.styleNumber" newValue="4"/>"#,
    )
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(shown(&doc), "3 3 3 5");
    let uc = doc.resolve_path("uc").unwrap();
    doc.act(uc, "updateValue", &[]);
    assert_eq!(shown(&doc), "3 2 3 5");
    let ug = doc.resolve_path("ug").unwrap();
    doc.act(ug, "updateValue", &[]);
    assert_eq!(shown(&doc), "4 2 4 5");
}
