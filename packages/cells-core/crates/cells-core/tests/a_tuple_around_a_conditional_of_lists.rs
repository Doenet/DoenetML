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
