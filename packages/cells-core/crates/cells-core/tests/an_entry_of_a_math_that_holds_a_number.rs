//! An entry of a tuple that names a math holding a number's tag is that math
//! as it is written, as one that names a number is (math.content).

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

#[test]
fn it_shows_as_written_and_follows_the_number() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="5"/><math name="a">3+<number>$mi</number></math><math name="b">3 <number>4</number></math><math name="c" simplify>3+<number>4</number></math><p name="p"><math>($a, 2)</math>|<math>(2, $b)</math>|<math>($c, 2)</math>|<math simplify>($a, 2)</math>|<point>($a, 2)</point></p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(3 + 5, 2)|(2, 3 * 4)|(7, 2)|(8, 2)|(8, 2)"
    );
    set(&mut doc, "mi", "value", 7.0);
    assert_eq!(
        text(&doc, "p"),
        "(3 + 7, 2)|(2, 3 * 4)|(7, 2)|(10, 2)|(10, 2)"
    );
}
