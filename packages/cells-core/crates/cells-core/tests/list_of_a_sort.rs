//! A list, a repeat or an index over a `<sort>` or a `<shuffle>` reads its
//! entries as what they are: points, booleans or texts (LISTS-1.4,
//! LISTS-2.3), not a point's first coordinate or a boolean's number.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn a_sort_s_entries_keep_their_type() {
    let points = r#"<sort name="s"><point>(4,5)</point><point>(1,2)</point></sort>"#;
    // A point beside a vector is two types (LISTS-2.5, #5764).
    let named =
        r#"<point name="A">(4,5)</point><point name="B">(1,2)</point><sort name="s">$A $B</sort>"#;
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

/// A collect from a list written as words gathers its entries, in a sort as
/// in a list, beside the list itself too (LISTS-1.2, #5884).
#[test]
fn a_collect_from_a_list_of_words_in_a_sort_gives_its_entries() {
    let doc = cells_core::testing::test_utils::load(
        r#"<setup><list name="a" type="number">7 2 9</list></setup><p name="p"><sort>$a <collect componentType="number" from="$a"/></sort>|<sort><collect componentType="number" from="$a"/></sort>|<list><collect componentType="number" from="$a"/></list></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "2, 2, 7, 7, 9, 9|2, 7, 9|7, 2, 9");
}
