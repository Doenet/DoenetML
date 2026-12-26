//! A repeat named among a shape's written vertices (CORE-REQUESTS row
//! 208): its iterations' points in its place, none where its iterations
//! hold nothing drawn, as the current core draws them.

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> String {
    let doc = load(src).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

#[test]
fn an_empty_repeat_among_vertices_adds_none() {
    assert_eq!(
        shown(
            r#"<setup><repeatForSequence name="s" from="1" to="0" valueName="i"></repeatForSequence></setup>
            <graph shortDescription="g"><polyline name="pl" vertices="(0,0) $s (10,10)"/></graph><p name="q">$pl.numVertices $pl.vertices[2]</p>"#
        ),
        "2 (10, 10)"
    );
}

#[test]
fn a_repeat_of_points_among_vertices_adds_one_per_iteration() {
    assert_eq!(
        shown(
            r#"<setup><repeatForSequence name="s" from="1" to="2" valueName="i"><point>($i,1)</point></repeatForSequence></setup>
            <graph shortDescription="g"><polyline name="pl" vertices="(0,0) $s (10,10)"/></graph><p name="q">$pl.numVertices $pl.vertices[3]</p>"#
        ),
        "4 (2, 1)"
    );
}

/// Several points an iteration, as a step curve writes them (#3015).
#[test]
fn a_repeat_of_two_points_among_vertices_adds_both() {
    for (vertices, count) in [("(0,0) $s (10,10)", "6"), ("$s", "4")] {
        assert_eq!(
            shown(&format!(
                r#"<setup><repeatForSequence name="s" from="1" to="2" valueName="i"><point>($i,1)</point><point>($i,2)</point></repeatForSequence></setup>
                <graph shortDescription="g"><polyline name="pl" vertices="{vertices}"/></graph><p name="q">$pl.numVertices $pl.vertices[3]</p>"#
            )),
            format!("{count} {}", if count == "6" { "(1, 2)" } else { "(2, 1)" })
        );
    }
}
