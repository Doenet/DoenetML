//! What picks or samples one value, extended from an iteration a written
//! index names (`extend="$r[2].x"`), is that value where one value is read
//! (CHOICES-1.8): a build before the repeat has iterations stopped the load.

use cells_core::testing::test_utils::load;
mod common;

fn shown(tag: &str, attrs: &str, read: &str) -> String {
    let doc = load(&format!(
        r#"<setup><repeat name="r" for="1 2"><{tag} name="x" {attrs}/></repeat><{tag} name="y" extend="$r[2].x"/></setup><p name="p">{read}</p>"#
    ))
    .unwrap();
    common::text(&doc, "p")
}

#[test]
fn is_the_one_value_a_number_reads() {
    for (tag, attrs) in [
        ("selectFromSequence", r#"from="5" to="5""#),
        ("selectPrimeNumbers", r#"from="5" to="5""#),
        (
            "sampleRandomNumbers",
            r#"type="discreteUniform" from="5" to="5""#,
        ),
    ] {
        assert_eq!(shown(tag, attrs, "<number>$y</number>"), "5", "{tag}");
        assert_eq!(shown(tag, attrs, "<number>$y+1</number>"), "6", "{tag}");
    }
}

#[test]
fn and_a_points_coordinate() {
    let read = r#"<graph><point name="q" x="$y" y="1"/></graph>$q.x"#;
    let shows = shown("selectFromSequence", r#"from="5" to="5""#, read);
    assert!(shows.ends_with('5'), "{shows}");
}
