//! A list whose length only the run knows (a `<tally>` with no
//! `categories`) read by a chart and by other lists: its live entries, no
//! empty places (CORE-REQUESTS row 239, ADR 0129).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};

const FRUIT: &str = r#"<list type="text" name="fruit">apple fig apple pear fig apple</list><tally name="t">$fruit</tally>"#;

/// What the view sends of each `tag` of `source`, in order.
fn sent(source: &str, tag: &str) -> Vec<Value> {
    let doc = load(source).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    let mut found: Vec<(u32, Value)> = root
        .elements
        .iter()
        .filter_map(|(id, e)| match e {
            Element::Component {
                component_type: name,
                ..
            } if name == tag => Some((*id, serde_json::to_value(e).unwrap()["properties"].clone())),
            _ => None,
        })
        .collect();
    found.sort_by_key(|(id, _)| *id);
    found.into_iter().map(|(_, p)| p).collect()
}

/// What `body`, after the fruit and their tally, shows.
fn shown(body: &str) -> String {
    let doc = load(&format!("{FRUIT}{body}")).unwrap();
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

#[test]
fn a_chart_of_a_tally_has_its_counts_and_categories() {
    let c = &sent(
        &format!(
            r#"{FRUIT}<chart type="bar" categories="$t.categories"><shortDescription>How many of each fruit</shortDescription>$t</chart>"#
        ),
        "chart",
    )[0];
    assert_eq!(c["shortDescription"], json!("How many of each fruit"));
    assert_eq!(c["categories"], json!(["apple", "fig", "pear"]));
    assert_eq!(c["values"], json!([3.0, 2.0, 1.0]));
}

/// A copy is described as what it is a copy of.
#[test]
fn a_chart_and_a_copy_of_one_are_described() {
    for (tag, source) in [
        (
            "chart",
            r#"<chart name="c" type="bar"><shortDescription>D</shortDescription>1 2</chart>$c<chart extend="$c"/>"#,
        ),
        (
            "image",
            r#"<image name="c" source="a.png"><shortDescription>D</shortDescription></image>$c"#,
        ),
        (
            "graph",
            r#"<graph name="c"><shortDescription>D</shortDescription></graph>$c"#,
        ),
    ] {
        for p in sent(source, tag) {
            assert_eq!(p["shortDescription"], json!("D"), "{source}");
        }
    }
}

/// Series of live lengths, one after another, and values after a list of
/// one; the positions are the longest series'.
#[test]
fn a_chart_packs_its_series() {
    let body = r#"<chart name="c" type="bar" categories="a $t.categories">
        <series name="s">$t</series><series name="u">$t 4 $t</series><series>$t</series></chart>
        <p name="q">$c.values|$c.numValues|$c.categories|$s.values|$u.values|$u.maximum</p>"#;
    assert_eq!(
        shown(body),
        "3, 2, 1, 3, 2, 1, 4, 3, 2, 1, 3, 2, 1|13|a, apple, fig, pear, 5, 6, 7|3, 2, 1|3, 2, 1, 4, 3, 2, 1|4"
    );
    let source = format!("{FRUIT}{body}");
    let c = &sent(&source, "chart")[0];
    assert_eq!(
        c["series"][1]["values"],
        json!([3.0, 2.0, 1.0, 4.0, 3.0, 2.0, 1.0])
    );
    assert_eq!(c["categories"].as_array().unwrap().len(), 7);
}

/// A chart of no type it knows draws nothing, so sends no names (one
/// with no type at all is an error, boxing it: #5235).
#[test]
fn a_chart_of_no_type_sends_no_categories() {
    let c = &sent(r#"<chart type="donut">4 9</chart>"#, "chart")[0];
    assert_eq!(c["categories"], json!([]));
    assert_eq!(c["values"], json!([4.0, 9.0]));
}

/// Its categories are a list of texts: a number's text, commas where there
/// is one (LISTS-1.6), and none past its values.
#[test]
fn a_charts_categories_are_read_as_texts() {
    for (attr, expect) in [
        ("$x Boston (a b)", "New York, Boston, (a b), 4"),
        ("New York, L.A.", "New York, L.A., 3, 4"),
        ("$n $n b", "3, 3, b, 4"),
        ("a b c d e f", "a, b, c, d"),
    ] {
        let body = format!(
            r#"<text name="x">New York</text><number name="n">3</number>
               <chart name="c" type="bar" categories="{attr}">1 2 3 4</chart><p name="q">$c.categories</p>"#
        );
        assert_eq!(shown(&body), expect, "{attr}");
    }
}

/// The title and the description of a chart are none of its values.
#[test]
fn a_chart_read_as_a_list_is_its_values() {
    assert_eq!(
        shown(
            r#"<chart name="c" type="bar"><title>T</title><shortDescription>D</shortDescription>1 2</chart>
               <p name="q"><sum>$c</sum>|<count>$c</count>|<list>$c</list></p>"#
        ),
        "3|2|1, 2"
    );
}

/// A tally's counts read by other lists and operators, whole or by name.
#[test]
fn a_tally_is_read_as_its_live_counts() {
    for (body, expect) in [
        ("<list>$t</list>", "3, 2, 1"),
        (
            r#"<list type="number" name="l">$t 7</list>|$l.numItems"#,
            "3, 2, 1, 7|4",
        ),
        (
            r#"<list type="number" name="l">$t 7 $t</list>|$l.numItems"#,
            "3, 2, 1, 7, 3, 2, 1|7",
        ),
        (
            r#"<list type="math" name="l">$t 7</list>|$l.numItems"#,
            "3, 2, 1, 7|4",
        ),
        (
            "<sum>$t</sum>|<count>$t</count>|<mean>$t</mean>|<max>$t 9</max>",
            "6|3|2|9",
        ),
        ("<sort>$t</sort>", "1, 2, 3"),
        // A text is no number (VALUES, #4344): never its place in the table
        // of texts.
        ("<number>$t.categories[1]</number>", "NaN"),
        (
            r#"<list type="number">$t.categories</list>"#,
            "NaN, NaN, NaN",
        ),
        (
            r#"<tally categories="apple, L.A., x y">$fruit <text>L.A.</text> <text>x y</text></tally>"#,
            "3, 1, 1",
        ),
    ] {
        assert_eq!(
            shown(&format!(r#"<p name="q">{body}</p>"#)),
            expect,
            "{body}"
        );
    }
}
