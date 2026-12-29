//! What is made from a property that is a list (`$P.xs`, `$poly.vertices`):
//! a list of its entries, counted, or, of a tag of one value, an error
//! (LISTS-1.3, REFERENCES-2.2, #4735).

use cells_core::testing::test_utils::load;

const SOURCES: &str = r#"<point name="P">(1,2,3)</point><polygon name="poly" vertices="(3,4) (1,2)"/><line name="l" through="(1,2) (3,4)"/><lineSegment name="s" endpoints="(1,2) (3,4)"/><triangle name="t"/>"#;

fn shown(body: &str) -> (String, Vec<String>) {
    let doc = load(&format!("{SOURCES}{body}")).unwrap();
    let text = doc.rendered_text(doc.resolve_path("p").unwrap());
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    (text, codes)
}

#[test]
fn a_tag_of_one_value_is_an_error() {
    for tag in [
        r#"<math extend="$P.xs"/>"#,
        r#"<math copy="$P.xs"/>"#,
        r#"<point extend="$poly.vertices"/>"#,
        r#"<point extend="$l.points"/>"#,
    ] {
        let (_, codes) = shown(&format!(r#"<p name="p">{tag}</p>"#));
        assert_eq!(codes, ["doenet-e0064"], "{tag}");
    }
}

#[test]
fn an_entry_or_the_one_value_of_them_all_is_not() {
    for (tag, want) in [
        (r#"<math extend="$P.xs[2]"/>"#, "2"),
        (r#"<math extend="$P.coords"/>"#, "(1, 2, 3)"),
        (r#"<point extend="$poly.vertices[1]"/>"#, "(3, 4)"),
        (r#"<list extend="$P.xs"/>"#, "1, 2, 3"),
    ] {
        let (text, codes) = shown(&format!(r#"<p name="p">{tag}</p>"#));
        assert_eq!(text, want, "{tag}");
        assert!(codes.is_empty(), "{tag}: {codes:?}");
    }
}

#[test]
fn a_list_of_a_shape_s_points_counts_them() {
    for (of, want) in [
        ("$poly.vertices", "2"),
        ("$t.vertices", "3"),
        ("$l.points", "2"),
        ("$s.endpoints", "2"),
    ] {
        let (text, _) = shown(&format!(
            r#"<list name="e" extend="{of}"/><list name="h" extend="$e"/><p name="p">$e.numItems $h.numItems</p>"#
        ));
        assert_eq!(text, format!("{want} {want}"), "{of}");
    }
}

/// So is one thing made from any collection named whole, by the tag the
/// author wrote (REFERENCES-2.2).
#[test]
fn one_thing_made_from_a_collection_is_an_error() {
    for (source, tag) in [
        ("<list name=\"s\">1 2</list>", "math"),
        ("<list name=\"s\" type=\"text\">a b</list>", "text"),
        ("<list name=\"s\"><p>a</p><p>b</p></list>", "p"),
        ("<sort name=\"s\">1 2</sort>", "math"),
        ("<sequence name=\"s\" length=\"2\"/>", "number"),
    ] {
        let doc = load(&format!(r#"{source}<p><{tag} extend="$s"/></p>"#)).unwrap();
        let found: Vec<_> = doc
            .diagnostics()
            .iter()
            .map(|d| (d.code.to_string(), d.message.clone()))
            .collect();
        assert_eq!(found.len(), 1, "{source}: {found:?}");
        assert_eq!(found[0].0, "doenet-e0064", "{source}");
        let written = &source[1..source.find(' ').unwrap()];
        assert!(
            found[0].1.contains(&format!("a `<{written}>`")),
            "{source}: {found:?}"
        );
    }
}

/// An entry named by its index is one thing, even where the list's
/// entries are in error, which is said at the list alone (#4735, #2989).
#[test]
fn an_entry_by_index_is_one_thing_whatever_the_list() {
    let d = load(
        r#"<list name="l"><point>(7,8,9)</point><point>(1,1)</point><point>2</point></list>
        <point name="X" extend="$l[2]"/>"#,
    )
    .unwrap();
    assert!(
        d.diagnostics().iter().all(|d| d.code != "doenet-e0064"),
        "{:?}",
        d.diagnostics()
    );
}
