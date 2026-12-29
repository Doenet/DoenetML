//! The display settings a copy reads (`$c.displayDigits`) are those it
//! shows by: its source's where it writes none (COPIES-1.9, #5030).

use cells_core::testing::test_utils::load;

#[test]
fn a_copy_reads_the_digits_its_source_writes() {
    let doc = load(
        r#"<math name="m" displayDigits="2">1.2345</math><math name="r" extend="$m"/><math name="c" copy="$r"/><math name="r2" extend="$m" displayDigits="4"/><math name="c2" copy="$r2"/><math name="d" copy="$m"/><p name="p">$c.displayDigits|$c2.displayDigits|$d.displayDigits|$d</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "2|4|2|1.2"
    );
}

/// A point in a copied group whose `displayDigits` a value in the group
/// gives shows by the copy's value, not the source's (#4419).
#[test]
fn a_copied_groups_point_shows_by_the_copys_digits() {
    let mut doc = load(
        r#"<group name="g"><mathInput name="k" prefill="3"/><point name="Q" displayDigits="$k" hide>(1.23456,2)</point><math extend="$Q.x" name="c"/></group><group copy="$g" name="g3"/><p name="p">$g.c|$g3.c|$g3.Q.displayDigits</p>"#,
    )
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let type_math = |doc: &mut cells_core::Document, name: &str, v: &str| {
        let h = doc.parse_math(v).unwrap();
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "updateImmediateValue", &[h]);
        doc.act(c, "updateValue", &[]);
    };
    assert_eq!(shown(&doc), "1.23|1.23|3");
    type_math(&mut doc, "g.k", "5");
    assert_eq!(shown(&doc), "1.2346|1.23|3");
    type_math(&mut doc, "g3.k", "2");
    assert_eq!(shown(&doc), "1.2346|1.2|2");
}
