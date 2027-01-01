//! A sequence made from one whose bounds follow a value, in an iteration or
//! alone in a group, has that one's entries, not the default 1 to 10
//! (REFERENCES-1.1, LISTS-2.4, REPEATS-1.2, #3794).
mod common;

use cells_core::testing::test_utils::load;

const SOURCES: &str = r#"<mathInput name="n" prefill="2"/><setup>
    <repeat name="r" for="1 2" valueName="v"><sequence name="s" from="$v" to="3"/></repeat>
    <group name="g"><sequence from="$n" to="3"/></group></setup>"#;

#[test]
fn has_the_entries_of_the_one_it_is_made_from() {
    for (made, two, one) in [
        (r#"<sequence extend="$r[1].s"/>"#, "1, 2, 3", "1, 2, 3"),
        (r#"<sequence extend="$r[1]"/>"#, "1, 2, 3", "1, 2, 3"),
        (r#"<sequence copy="$r[2].s"/>"#, "2, 3", "2, 3"),
        (r#"<sequence extend="$r[$n].s"/>"#, "2, 3", "1, 2, 3"),
        (r#"<sequence extend="$r[$n]"/>"#, "2, 3", "1, 2, 3"),
        (r#"<sequence extend="$g"/>"#, "2, 3", "1, 2, 3"),
        (
            r#"<sequence copy="$g" to="5"/>"#,
            "2, 3, 4, 5",
            "1, 2, 3, 4, 5",
        ),
    ] {
        let mut doc = load(&format!(r#"{SOURCES}<p name="p">{made}</p>"#)).unwrap();
        let p = |doc: &cells_core::Document| doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p(&doc)), two, "{made}");
        common::type_into(&mut doc, "n", "1");
        assert_eq!(doc.rendered_text(p(&doc)), one, "{made} at 1");
    }
}
