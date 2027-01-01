//! The pieces of a text shown as a list: an info at an entry that holds a
//! comma (DIAGNOSTICS-2.3, `doenet-i0065`), and an error at a `type`
//! written on an extend of what is no list (LISTS-2.8, `doenet-e0056`).

mod common;

use cells_core::testing::test_utils::load;

fn codes(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    doc.diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .filter(|code| !code.starts_with("doenet-a"))
        .collect()
}

#[test]
fn an_entry_with_a_comma_has_an_info_where_the_list_is_shown() {
    for (source, infos) in [
        (r#"<text name="t">a b,c</text><p>$t.words</p>"#, 1),
        (r#"<text name="t">a b,c</text><p>$t.characters</p>"#, 1),
        (r#"<textInput name="t" prefill="a b,c"/><p>$t.words</p>"#, 1),
        // What a text is made from, in a `<setup>` too.
        (
            r#"<setup><text name="s">a,b</text></setup><text name="t">$s</text><p>$t.words</p>"#,
            1,
        ),
        (
            r#"<text name="t">a b,c</text><p><list>$t.words</list></p>"#,
            1,
        ),
        (
            r#"<text name="t">a b,c</text><p><list extend="$t.words"/></p>"#,
            1,
        ),
        // One entry, no list; none with a comma; what a reader types.
        (r#"<text name="t">a b,c</text><p>$t.words[2]</p>"#, 0),
        (r#"<text name="t">a b c</text><p>$t.words</p>"#, 0),
        (r#"<textInput name="t"/><p>$t.words</p>"#, 0),
    ] {
        assert_eq!(codes(source), vec!["doenet-i0065"; infos], "{source}");
    }
}

#[test]
fn a_type_on_an_extend_of_what_is_no_list_is_an_error() {
    for source in [
        r#"<text name="t">a b,c</text><p><list type="text" extend="$t.words"/></p>"#,
        r#"<math name="m">x</math><p><list type="text" extend="$m"/></p>"#,
        r#"<sequence name="s" to="3"/><p><list type="text" extend="$s"/></p>"#,
        r#"<list name="l">1 2</list><p><list type="number" extend="$l"/></p>"#,
    ] {
        assert_eq!(codes(source), ["doenet-e0056"], "{source}");
    }
    for source in [
        r#"<sequence name="s" to="3"/><p><list type="text" copy="$s"/></p>"#,
        r#"<list name="l">1 2</list><p><list type="text">$l</list></p>"#,
    ] {
        assert_eq!(codes(source), Vec::<String>::new(), "{source}");
    }
}
