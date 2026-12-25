//! What a value of a `<sort>`, a `<shuffle>` or a tally's `categories` is
//! where a text, a list, another operator or a chart reads it: the kind of
//! the operands, references among them (CORE-REQUESTS row 243).

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// What the paragraph `body` shows after `before`.
fn shown(before: &str, body: &str) -> String {
    let doc = load(&format!(r#"{before}<p name="p">{body}</p>"#)).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

const CATEGORIES: &str = r#"<list type="text">$t.categories</list>|<text>$t.categories[1]</text>|<list>$t.categories</list>"#;

#[test]
fn a_tally_s_categories_are_what_it_counts() {
    for (tally, shows) in [
        (r#"<tally name="t">x y^2 x</tally>"#, "x, y²|x|x, y²"),
        (r#"<tally name="t">1 2 1</tally>"#, "1, 2|1|1, 2"),
        (
            r#"<tally name="t" type="text">b a b</tally>"#,
            "a, b|a|a, b",
        ),
        (
            r#"<tally name="t"><boolean>true</boolean><boolean>false</boolean></tally>"#,
            "false, true|false|false, true",
        ),
        // A reference among the operands, or in the declared categories.
        (
            r#"<math name="m">z</math><tally name="t">$m y</tally>"#,
            "y, z|y|y, z",
        ),
        (
            r#"<list name="l" type="text">z y z</list><tally name="t">$l</tally>"#,
            "y, z|y|y, z",
        ),
        (
            r#"<number name="q">3</number><tally name="t" categories="2 $q">3 2 3</tally>"#,
            "2, 3|2|2, 3",
        ),
    ] {
        assert_eq!(shown(tally, CATEGORIES), shows, "{tally}");
    }
}

#[test]
fn a_sort_s_values_are_what_it_sorts() {
    let body = |target: &str| {
        format!(
            r#"<list type="text">$s</list>|<text>$s[1]</text>|<sort>$s</sort>|<tally>$s</tally>|<indexOf target="{target}">$s</indexOf>"#
        )
    };
    for (sort, shows) in [
        (
            r#"<math name="m">z</math><sort name="s">$m y</sort>"#,
            "y, z|y|y, z|1, 1|2",
        ),
        (
            r#"<list name="l" type="text">z y</list><sort name="s">$l</sort>"#,
            "y, z|y|y, z|1, 1|2",
        ),
        (
            r#"<list name="l">3 2</list><sort name="s">$l</sort>"#,
            "2, 3|2|2, 3|1, 1|2",
        ),
        // Through another, and by an extend.
        (
            r#"<mathInput name="m" prefill="z"/><sort name="r">$m y</sort><sort name="s">$r</sort>"#,
            "y, z|y|y, z|1, 1|2",
        ),
        (
            r#"<sort name="r">z y</sort><sort name="s" extend="$r"/>"#,
            "y, z|y|y, z|1, 1|2",
        ),
    ] {
        assert_eq!(shown(sort, &body(&shows[3..4])), shows, "{sort}");
    }
}

#[test]
fn values_that_are_true_or_false_show_as_such() {
    let operands = "<boolean>true</boolean><boolean>false</boolean>";
    let tally = format!(r#"<tally name="t">{operands}</tally>"#);
    assert_eq!(
        shown(&tally, "$t.categories|$t.categories[1]|$t"),
        "false, true|false|1, 1"
    );
    let sort = format!(r#"<sort name="s">{operands}</sort>"#);
    assert_eq!(
        shown(&sort, "$s|$s[1]|$s.values|$s.values[2]"),
        "false, true|false|false, true|true"
    );
}

#[test]
fn a_chart_is_labeled_by_a_tally_s_categories() {
    for (items, labels) in [
        ("apple fig apple", r#"["a p p l e","f i g"]"#),
        ("1 2 1", r#"["1","2"]"#),
    ] {
        let doc = load(&format!(
            r#"<tally name="t">{items}</tally><chart name="c" type="bar" categories="$t.categories">$t</chart>"#
        ))
        .unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
        let root = view.flat_dast(&doc);
        let id = view.id_of(doc.resolve_path("c").unwrap()).unwrap();
        let sent = serde_json::to_value(&root.elements[&id]).unwrap();
        assert_eq!(sent["data"]["props"]["categories"].to_string(), labels);
    }
}
