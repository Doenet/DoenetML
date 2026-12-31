//! A math or a number in error keeps its type: what reads it, in whatever
//! way, reads the blank, and is not in error with it (VALUES-1.2,
//! DIAGNOSTICS-2.5, #3311).

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn read_as_a_text_by_a_property_or_as_a_value() {
    for tag in ["math", "number"] {
        let read = |p: &str| {
            shown(&format!(
                r#"<{tag} name="m"><mathInput/></{tag}><p name="p">[{p}]</p>"#
            ))
        };
        for p in [
            "$m",
            "$m.text",
            "$m.value",
            "<text>$m</text>",
            "<math>$m</math>",
        ] {
            assert_eq!(read(p), "[＿]", "<{tag}> {p}");
        }
        assert_eq!(read("<text>$m a</text>"), "[＿ a]", "<{tag}>");
    }
}

#[test]
fn a_repeat_over_one_has_one_iteration() {
    for (tag, ty) in [("math", r#" type="text""#), ("math", ""), ("number", "")] {
        let text = shown(&format!(
            r#"<{tag} name="m"><mathInput/></{tag}><p name="p">[<repeat for="$m"{ty} valueName="v" indexName="i">$i <text>$v</text></repeat>]</p>"#
        ));
        assert_eq!(text, "[1 ＿]", "<{tag}>{ty}");
    }
}
