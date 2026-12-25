//! The derivative of nothing is nothing (`＿`), not a constant's 0, as in the
//! current core; that of a number, even one that is none, is 0, and a function
//! with no formula written is 0, and so is its derivative.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn the_derivative_of_nothing_is_blank() {
    let doc = load(
        r#"<number name="n">5</number><number name="b"/>
           <p><math name="a"><derivative>$f</derivative></math> <math name="c"><derivative/></math>
           <math name="d"><derivative>$b</derivative></math> <math name="e"><derivative>$n</derivative></math>
           <math name="g"><derivative><function/></derivative></math>
           <math name="h"><derivative>$n x^2</derivative></math></p>"#,
    )
    .unwrap();
    let shown = ["a", "c", "d", "e", "g", "h"].map(|m| common::text(&doc, m));
    assert_eq!(
        shown,
        ["\u{ff3f}", "\u{ff3f}", "\u{ff3f}", "0", "0", "10 x"]
    );
}
