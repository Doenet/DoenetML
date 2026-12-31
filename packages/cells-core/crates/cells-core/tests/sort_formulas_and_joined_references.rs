//! In a `<sort>` or `<shuffle>` of numbers an item written as a formula
//! is the number it evaluates to (#5690), and references written side by
//! side are one item, their product, as in a list (LISTS-1.6, #5686);
//! texts side by side are joined in a sort of texts, and references to
//! points are items of their own, as are those in a sort of no type.

use cells_core::testing::test_utils::load;

const PRE: &str = r#"<number name="x">10</number> <number name="y">3</number><point name="P">(1,2)</point><point name="Q">(0,5)</point><text name="t">b</text><text name="u">a</text><boolean name="b">true</boolean>"#;

fn shown(body: &str) -> String {
    let doc = load(&format!(r#"{PRE}<p name="p">{body}</p>"#)).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_formula_among_numbers_is_its_value() {
    assert_eq!(
        shown(
            r#"<sort type="number">2$x, 7</sort>; <sort type="number">$x+$y, 7</sort>; <sort type="number">$x$y, 7</sort>; <shuffle type="number">2$x, 20</shuffle>"#
        ),
        "7, 20; 7, 13; 7, 30; 20, 20"
    );
}

#[test]
fn references_side_by_side_are_their_product() {
    assert_eq!(
        shown(
            r#"<sort type="number">$x$y 7</sort>; <shuffle type="number" name="s">$x$y</shuffle>; $s.numItems; <sort type="number">$x $y 7</sort>"#
        ),
        "7, 30; 30; 1; 3, 7, 10"
    );
}

#[test]
fn of_points_or_of_no_type_each_is_its_own() {
    assert_eq!(
        shown(
            r#"<sort>$P$Q</sort>; <sort>$t$u</sort>; <sort type="text">$t$u</sort>; <sort>$b$b</sort>"#
        ),
        "(0, 5), (1, 2); a, b; ba; true, true"
    );
}
