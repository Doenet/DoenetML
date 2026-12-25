//! A whole number's factorial is exact to a number's digits, and one is had
//! for every whole number whose factorial a number holds.

use cells_core::testing::test_utils::load;
mod common;
use common::{text, type_into};

#[test]
fn a_whole_numbers_factorial_is_its_product() {
    let mut doc = load(r#"<mathInput name="k" prefill="20"/><p name="z"><number>20!</number>|<number>$k!</number>|<number>0!</number>|<number>170!/169!</number>|<number>2.5!</number></p>"#).unwrap();
    assert_eq!(
        text(&doc, "z"),
        "2432902008176640000|2432902008176640000|1|170|3.32"
    );
    type_into(&mut doc, "k", "3");
    assert_eq!(text(&doc, "z").split('|').nth(1), Some("6"));
}
