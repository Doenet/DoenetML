//! A `<number convertBoolean>` of one boolean takes 1 or 0 written back,
//! and refuses any other value (#3506).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn it_refuses_a_value_other_than_one_or_zero() {
    let src = r#"<p name="p"><boolean name="b">true</boolean> <number name="n" convertBoolean>$b</number> <number name="m" extend="$n"/></p><mathInput name="mi">$n</mathInput>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "true 1 1");
        for (typed, shows) in [
            (0.0, "false 0 0"),
            (5.0, "false 0 0"),
            (f64::NAN, "false 0 0"),
            (1.0, "true 1 1"),
            (0.5, "true 1 1"),
        ] {
            let cell = doc.cell("mi", "value").unwrap();
            doc.request(&[cells_core::Request { cell, value: typed }]);
            assert_eq!(text(&doc, "p"), shows, "after {typed}");
        }
    }
}
