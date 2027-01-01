//! `<math>($cc,3)</math>` of a conditional of lists is the tuple of the
//! items the case shown has and 3 (LISTS-2.9), and `$m[2]` its second
//! entry. It showed an internal marker where no case may show, and its
//! second entry was a blank.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn it_has_the_items_of_the_case_shown() {
    for (other, first) in [
        ("", "(＿, 3)|3|＿"),
        ("<else><list>4 5 6</list></else>", "(4, 5, 6, 3)|5|6"),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="1"/><conditionalContent name="cc"><case condition="$n=2"><list>1 2</list></case>{other}</conditionalContent><p name="p"><math name="m">($cc,3)</math>|$m[2]|$m[3]</p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        for (typed, shown) in [("1", first), ("2", "(1, 2, 3)|2|3"), ("1", first)] {
            common::type_into(&mut doc, "n", typed);
            assert_eq!(doc.rendered_text(p), shown, "{other}: {typed}");
        }
    }
}

/// So is one of a group of it (LISTS-2.4), and a hidden group's items are
/// not shown in a list, by what the group writes (LISTS-1.5).
#[test]
fn a_group_of_it_is_what_it_shows() {
    let of = |hide: &str, p: &str| {
        load(&format!(
            r#"<mathInput name="n" prefill="1"/><group name="g"{hide}><conditionalContent><case condition="$n=2"><list>1 2</list></case><else><list>4 5 6</list></else></conditionalContent></group><p name="p">{p}</p>"#
        ))
        .unwrap()
    };
    let mut doc = of("", "<math>($g,3)</math>");
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "(4, 5, 6, 3)");
    common::type_into(&mut doc, "n", "2");
    assert_eq!(doc.rendered_text(p), "(1, 2, 3)");
    let hidden = of(" hide", "<list>$g 7</list>");
    assert_eq!(hidden.rendered_text(hidden.resolve_path("p").unwrap()), "7");
}
