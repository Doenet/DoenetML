//! A list, a repeat or an index over a `<sort>` or a `<shuffle>` reads its
//! entries as what they are: points, booleans or texts (LISTS-1.4,
//! LISTS-2.3), not a point's first coordinate or a boolean's number.

use cells_core::testing::test_utils::load;

#[test]
fn a_sort_s_entries_keep_their_type() {
    let points = r#"<sort name="s"><point>(4,5)</point><point>(1,2)</point></sort>"#;
    let named = r#"<point name="A">(4,5)</point><vector name="v" head="(1,2)"/><sort name="s">$A $v</sort>"#;
    let booleans = r#"<sort name="s"><boolean>true</boolean><boolean>false</boolean></sort>"#;
    let texts = r#"<text name="a">b</text><sort name="s">$a <text>a</text></sort>"#;
    for (source, one, two) in [
        (points, "(1, 2)", "(4, 5)"),
        (named, "(1, 2)", "(4, 5)"),
        (booleans, "false", "true"),
        (texts, "a", "b"),
    ] {
        let all = format!("{one}, {two}");
        for (body, want) in [
            ("$s", &*all),
            ("<list>$s</list>", &all),
            (r#"<list extend="$s"/>"#, &all),
            (r#"<list copy="$s"/>"#, &all),
            (r#"<repeat for="$s" valueName="q">$q</repeat>"#, &all),
            ("$s[1]", one),
            ("<list>$s[1] $s[2]</list>", &all),
        ] {
            let doc = load(&format!(r#"{source}<p name="p">{body}</p>"#)).unwrap();
            assert!(
                doc.diagnostics().is_empty(),
                "{body} of {source}: {:?}",
                doc.diagnostics()
            );
            let p = doc.resolve_path("p").unwrap();
            assert_eq!(doc.rendered_text(p), want, "{body} of {source}");
        }
    }
}
