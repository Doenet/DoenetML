//! Each iteration of several components is one item of a list with no
//! `type`, a repeat among them or not, named or written in the list
//! (LISTS-2.11, #3732). In a list of maths it is an error.

use cells_core::testing::test_utils::load;

fn shown(held: &str, list: &str) -> (String, bool) {
    let repeat = format!(r#"<repeat name="r" for="1 2" valueName="i">{held}</repeat>"#);
    let (setup, list) = match list.contains("$r") {
        true => (format!("<setup>{repeat}</setup>"), list.to_string()),
        false => (String::new(), list.replace("REPEAT", &repeat)),
    };
    let doc = load(&format!("{setup}<p name=\"p\">{list}|$l.numItems</p>")).unwrap();
    let error =
        (doc.diagnostics().iter()).any(|d| matches!(d.kind, cells_core::DiagnosticKind::Error));
    (doc.rendered_text(doc.resolve_path("p").unwrap()), error)
}

#[test]
fn an_iteration_is_an_item() {
    let inner = r#"<repeat for="1" valueName="j"><point>(3,4)</point></repeat>"#;
    for second in [inner, "<point>(3,4)</point>"] {
        let held = format!("<point>($i,2)</point>{second}");
        for list in [
            r#"<list name="l">$r</list>"#,
            r#"<list name="l">REPEAT</list>"#,
        ] {
            let want = ("(1, 2)(3, 4), (2, 2)(3, 4)|2".to_string(), false);
            assert_eq!(shown(&held, list), want, "{held} {list}");
        }
        assert!(shown(&held, r#"<list name="l" type="math">$r</list>"#).1);
    }
    assert!(shown(inner, r#"<list name="l">$r</list>"#).1);
}
