use cells_core::api::FlatDastElement;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use std::collections::HashMap;
#[test]
fn probe() {
    let doc = load(r#"<answer name="a"><shortDescription>Speed</shortDescription><mathInput name="mi"/><award>x</award></answer>"#).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.flat_dast(&doc);
    for n in ["a", "mi"] {
        let c = doc.resolve_path(n).unwrap();
        if let FlatDastElement::Element { data, name, .. } = &root.elements[&view.id_of(c).unwrap()]
        {
            println!("{n} {name} {:?}", data.props.get("shortDescription"));
        }
    }
    let a = doc.resolve_path("a").unwrap();
    println!(
        "kids {:?}",
        doc.children(a)
            .filter_map(|k| match k {
                cells_core::Child::Component(k) => Some(doc.component_type(k).tag()),
                _ => None,
            })
            .collect::<Vec<_>>()
    );
}
