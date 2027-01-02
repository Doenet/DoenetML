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

/// A text in an iteration is compared as a text, and a conditional of words
/// or of a text or a math by any path as by its own name (CHOICES-1.8,
/// VALUES-1.4): each was an error.
#[test]
fn what_an_iteration_holds_is_compared_and_computed_with() {
    let doc = load(
        r#"<setup><repeat name="r" for="1 2" valueName="k">
            <text name="t">cat$k</text>
            <conditionalContent name="w" condition="true">2</conditionalContent>
            <conditionalContent name="x"><case condition="$k=2"><text>3</text></case><else><math>q</math></else></conditionalContent>
        </repeat></setup>
        <textInput name="ti" prefill="cat2"><label>t</label></textInput><mathInput name="mi" prefill="2"><label>m</label></mathInput>
        <p name="t"><boolean>$ti = $r[2].t</boolean> <boolean>$r[1].t = $r[2].t</boolean> <boolean>$r[1].t = dog or $ti = $r[2].t</boolean></p>
        <p name="w"><boolean>$mi = $r[2].w</boolean></p>
        <p name="x"><math>$r[2].x</math> <math>$r[1].x + 1</math></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "t"), "true false true");
    assert_eq!(text(&doc, "w"), "true");
    assert_eq!(text(&doc, "x"), "3 q + 1");
}
