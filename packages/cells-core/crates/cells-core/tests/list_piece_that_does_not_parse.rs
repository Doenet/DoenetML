//! A piece of a list of maths or numbers that doesn't parse is a blank
//! entry, with a warning at the list (LISTS-1.8, VALUES-1.2, VALUES-2.3,
//! #5770); one that parses with no value stays NaN in numbers.

use cells_core::testing::test_utils::load;

#[test]
fn it_is_a_blank_with_a_warning_at_the_list() {
    let doc = load(r#"<p name="p"><list>a @ 1+1</list>|<list type="number">5 @ 2</list>|<list type="number">5 x 2</list></p>"#).unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "a, ＿, 1 + 1|5, ＿, 2|5, NaN, 2"
    );
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["cells-bad-math", "cells-bad-math"]);
}
