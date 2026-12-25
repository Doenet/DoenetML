//! A list of points read whole gives every one of its points, however they
//! were given: by a shape's own number, an extend, or a list of them
//! (#4315).

use cells_core::testing::test_utils::load;

/// The text `body` shows after the shapes and lists it reads.
fn shown(body: &str) -> String {
    let doc = load(&format!(
        r#"<graph decorative><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><polygon name="e" extend="$pg"/>
           <polygon name="own" extend="$pg" vertices="(1,1) (2,2)"/>
           <triangle name="tr"/><triangle name="te" extend="$tr"/><rectangle name="re"/>
           <point name="A">(1,1)</point><point name="B">(5,1)</point>
           <polyline name="pn" vertices="$pl"/><polyline name="pr" vertices="$refs (9,9)"/>
           <polyline name="pp" vertices="$both"/><circle name="c" through="$refs"/></graph>
           <list name="pl" type="point">(1,2) (3,4)</list><list name="refs" type="point">$A $B</list>
           <list name="both" type="point">$pl (5,6) $pg.vertices</list><p name="p">{body}</p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.rendered_text(doc.resolve_path("p").unwrap())
        .replace(' ', "")
}

#[test]
fn a_shapes_vertices_in_a_list_are_all_of_them() {
    for (shape, all) in [
        ("e", "(1,2),(3,4),(5,6)"),
        ("own", "(1,1),(2,2)"),
        ("tr", "(0,1),(1,0),(0,0)"),
        ("te", "(0,1),(1,0),(0,0)"),
        ("re", "(0,0),(1,0),(1,1),(0,1)"),
        ("pn", "(1,2),(3,4)"),
        ("pr", "(1,1),(5,1),(9,9)"),
        ("pp", "(1,2),(3,4),(5,6),(1,2),(3,4),(5,6)"),
    ] {
        for list in ["<list>", r#"<list type="point">"#] {
            let body = format!("{list}${shape}.vertices</list>");
            assert_eq!(shown(&body), all, "{body}");
        }
        let n = all.matches('(').count().to_string();
        assert_eq!(
            shown(&format!("<count>${shape}.vertices</count>")),
            n,
            "{shape}"
        );
        assert_eq!(shown(&format!("${shape}.numVertices")), n, "{shape}");
    }
    assert_eq!(shown("$c.radius"), "2");
}

#[test]
fn a_count_of_a_list_of_points_counts_each() {
    assert_eq!(shown("<count>$pl</count>"), "2");
    assert_eq!(shown("<count>$pl (7,8) $both 3</count>"), "10");
    assert_eq!(shown("<count>$pl[1]</count>,<count>$A</count>"), "1,1");
    let list = r#"<list name="m" type="point">$tr.vertices (7,8)</list>"#;
    assert_eq!(
        shown(&format!("{list},$m[4],$m.numItems")),
        "(0,1),(1,0),(0,0),(7,8),(7,8),4"
    );
}
