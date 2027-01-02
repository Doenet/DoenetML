//! What a selection of one or a conditional shows is read by any path that
//! names it, as by its own name alone (CHOICES-1.8, REFERENCES-2.2): in a
//! group, a section, a copy of one and an iteration, and by the name of a
//! wrapper that holds nothing else (LISTS-2.4).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

#[test]
fn a_choice_is_read_by_any_path() {
    let choices = [
        (
            r#"<select name="x"><option><number>5</number></option><option><number>5</number></option></select>"#,
            "5|5|5|5|5",
        ),
        (
            r#"<select name="x" type="math">b b b</select>"#,
            "NaN|b|b|b|b",
        ),
        (
            r#"<select name="x"><option>cat</option><option>cat</option></select>"#,
            "NaN|c a t|cat|c a t|cat",
        ),
        (
            r#"<conditionalContent name="x" condition="true">cat</conditionalContent>"#,
            "NaN|c a t|cat|c a t|cat",
        ),
    ];
    let ways = [
        ("<group name=\"g\">X</group>", "$g.x"),
        ("<group name=\"g\">X</group>", "$g"),
        ("<section name=\"s\">X</section>", "$s.x"),
        (
            "<section name=\"s\">X</section><section name=\"t\" copy=\"$s\"/>",
            "$t.x",
        ),
        (
            "<section name=\"s\">X</section><section name=\"t\" extend=\"$s\"/>",
            "$t.x",
        ),
        ("<repeat name=\"r\" for=\"1 2\">X</repeat>", "$r[2].x"),
        ("<repeat name=\"r\" for=\"1 2\">X</repeat>", "$r[2]"),
        (
            "<repeat name=\"r\" for=\"1 2\"><group name=\"g\">X</group></repeat>",
            "$r[2].g",
        ),
    ];
    for (choice, shown) in choices {
        for (around, by) in ways {
            let setup = around.replace('X', choice);
            let doc = load(&format!(
                r#"<setup>{setup}</setup><p name="p"><number>{by}</number>|<math>{by}</math>|<text>{by}</text>|<sum>{by}</sum>|<list>{by}</list></p>"#
            ))
            .unwrap();
            assert_eq!(text(&doc, "p"), shown, "{by} of {setup}");
            let wrong = (doc.diagnostics().iter()).find(|d| d.code.starts_with("cells-"));
            assert!(wrong.is_none(), "{by} of {setup}: {wrong:?}");
        }
    }
}
