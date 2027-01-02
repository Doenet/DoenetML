//! The derivative of nothing is nothing (`＿`), not a constant's 0: of no
//! content, or of content with no value, an empty `<number/>` too
//! (`derivative.of`, #4825). A function with no formula written is 0, and so
//! is its derivative.

mod common;

use cells_core::BoxPlace;
use cells_core::testing::test_utils::load;

#[test]
fn the_derivative_of_nothing_is_blank() {
    let doc = load(
        r#"<number name="n">5</number><number name="b"/><number name="x">x</number>
           <p><math name="a"><derivative>$f</derivative></math> <math name="c"><derivative/></math>
           <math name="d"><derivative>$b</derivative></math> <math name="e"><derivative>$n</derivative></math>
           <math name="g"><derivative><function/></derivative></math>
           <math name="h"><derivative>$n x^2</derivative></math>
           <math name="i"><derivative>$x</derivative></math></p>"#,
    )
    .unwrap();
    let shown = ["a", "c", "d", "e", "g", "h", "i"].map(|m| common::text(&doc, m));
    assert_eq!(
        shown,
        [
            "\u{ff3f}", "\u{ff3f}", "\u{ff3f}", "0", "0", "10 x", "\u{ff3f}"
        ]
    );
}

/// A function or a derivative in text is drawn there, so the box of an error
/// in it follows it (DIAGNOSTICS-2.7), as after any other component.
#[test]
fn the_box_of_a_function_drawn_as_its_formula_follows_it() {
    for tag in ["derivative", "function"] {
        let doc = load(&format!("<p><{tag}>$nothing</{tag}></p>")).unwrap();
        let places: Vec<BoxPlace> = doc.error_boxes().iter().map(|b| b.place).collect();
        assert_eq!(places, [BoxPlace::After], "{tag}");
    }
}
