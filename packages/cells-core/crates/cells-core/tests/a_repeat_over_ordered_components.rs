//! A `<repeat>` over a `<sort>` or a `<shuffle>` of components, and over
//! components that have a list of their own (LISTS-2.5, REPEATS-2.1): each
//! iteration's item is one of them whole.

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

mod common;
use common::{text, type_into};

const TWO: &str = r#"<graph><rectangle name="q" width="4" height="2"/><rectangle name="r" width="2" height="1"/></graph>"#;

/// Nothing is reported but what a graph with no description is told.
fn no_errors(doc: &Document) {
    let found: Vec<_> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

/// How many vertices each rectangle a viewer draws has, and its width: not
/// one in a list or a sort, which is no graph.
fn drawn(doc: &Document) -> Vec<(usize, f64)> {
    let root = View::new(doc, DisplayFlags::default(), HashMap::new()).tree(doc);
    let mut ids: Vec<u32> = root.elements.keys().copied().collect();
    ids.sort_unstable();
    ids.iter()
        .filter_map(|id| match &root.elements[id] {
            Element::Component {
                component_type,
                properties,
                ..
            } if component_type == "rectangle" => {
                let v = properties.get("numericalVertices")?.as_array().unwrap();
                let x = v.get(1).map_or(f64::NAN, |p| p[0].as_f64().unwrap());
                Some((v.len(), x))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_repeat_over_a_sort_of_components_follows_its_order() {
    let mut doc = load(
        r#"<mathInput name="w" prefill="1"/><graph><rectangle name="q" width="$w"/><rectangle name="r" width="2"/></graph>
<sort name="s" sortByProp="width">$q$r</sort>
<p name="p"><repeat for="$s" valueName="v" indexName="i">[$i $v.width]</repeat></p>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(text(&doc, "p"), "[1 1], [2 2]");
    type_into(&mut doc, "w", "5");
    assert_eq!(text(&doc, "p"), "[1 2], [2 5]");
}

#[test]
fn what_a_repeat_over_shapes_draws_has_their_vertices() {
    let sorted = r#"<sort name="s" sortByProp="width">$q$r</sort>"#;
    for (holds, over, widths) in [
        ("", "$q $r", [4.0, 2.0]),
        (r#"<list name="l">$q$r</list>"#, "$l", [4.0, 2.0]),
        (sorted, "$s", [2.0, 4.0]),
    ] {
        for body in ["$v", r#"<rectangle extend="$v"/>"#] {
            let doc = load(&format!(
                r#"{TWO}{holds}<graph><repeat for="{over}" valueName="v">{body}</repeat></graph>"#
            ))
            .unwrap();
            no_errors(&doc);
            assert_eq!(
                drawn(&doc)[2..],
                widths.map(|w| (4, w)),
                "{over} with {body}"
            );
        }
    }
}

#[test]
fn a_repeat_over_shuffled_paragraphs_shows_each() {
    let doc = load(
        r#"<shuffle name="s"><p>one</p><p>one</p></shuffle><section name="g"><repeat for="$s" valueName="v">$v</repeat></section>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(text(&doc, "g"), "oneone");
}

#[test]
fn a_list_of_a_sort_has_the_items_it_orders() {
    let doc = load(&format!(
        r#"{TWO}<sort name="s" sortByProp="width">$q$r</sort><list name="z">$s</list><list name="y">$s $q</list>
<p name="p">$z[1].width $z[2].width $z.numItems</p><p name="o">$y[1].width $y[3].width $y.numItems</p>
<p name="t"><repeat for="$z" valueName="v">[$v.width]</repeat></p>"#
    ))
    .unwrap();
    no_errors(&doc);
    assert_eq!(text(&doc, "p"), "2 4 2");
    assert_eq!(text(&doc, "o"), "2 4 3");
    assert_eq!(text(&doc, "t"), "[2], [4]");
}

#[test]
fn a_collect_gathers_what_a_repeat_shows_of_its_item_once() {
    let doc = load(&format!(
        r#"{TWO}<p name="a">x</p><p name="b">y</p><section name="g"><repeat for="$a $b" valueName="v">$v</repeat></section>
<graph name="h"><repeat for="$q $r" valueName="v">$v</repeat></graph>
<collect name="c" from="$g" componentType="p"/><collect name="d" from="$h" componentType="rectangle"/>
<p name="p">$c.numItems $d.numItems <repeat for="$d" valueName="w">[$w.width]</repeat></p>"#
    ))
    .unwrap();
    no_errors(&doc);
    assert_eq!(text(&doc, "p"), "2 2 [4], [2]");
}
