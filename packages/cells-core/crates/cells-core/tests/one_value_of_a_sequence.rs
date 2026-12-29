//! One value is not made from a property that is a list, a named
//! sequence such as a tally's `categories` too, whatever its count
//! (LISTS-1.3, TYPES-2.1, #4735).

use cells_core::testing::test_utils::load;

#[test]
fn a_point_or_a_math_from_a_tallys_categories_is_an_error() {
    let doc = load(
        r#"<setup><tally name="t" type="number">1 2 2</tally><tally name="e"></tally></setup><p name="p">[<point extend="$t.categories"/>]|[<point extend="$e.categories"/>]|[<math extend="$t.categories"/>]</p>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0064"; 3]);
}
