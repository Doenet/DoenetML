//! An emptied entry (the plain NaN) into a value that starts as the blank
//! is the blank again, live as after a reload (#4555, #4604); one into a
//! `<number>` is refused (INTERACTION-1.1, #3202).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

fn cleared(doenet: &str) -> (String, String) {
    let mut doc = load(doenet).unwrap();
    set(&mut doc, "mi", "value", 0.5);
    assert_eq!(text(&doc, "p"), "0.5|1.5", "{doenet}");
    set(&mut doc, "mi", "value", f64::NAN);
    let live = text(&doc, "p");
    let mut reloaded = load(doenet).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    (live, text(&reloaded, "p"))
}

#[test]
fn an_images_aspect_ratio_cleared_is_the_blank_through_a_reload() {
    let blank = "\u{ff3f}|\u{ff3f}".to_string();
    assert_eq!(
        cleared(
            r#"<graph><image source="a.png" name="im" decorative/></graph><mathInput name="mi" bindValueTo="$im.aspectRatio"/><p name="p">$im.aspectRatio|<number>$im.aspectRatio + 1</number></p>"#
        ),
        (blank.clone(), blank)
    );
}

#[test]
fn a_number_keeps_its_value_when_a_reader_clears_its_input() {
    let kept = "0.5|1.5".to_string();
    assert_eq!(
        cleared(
            r#"<number name="n">3</number><mathInput name="mi" bindValueTo="$n"/><p name="p">$n|<number>$n + 1</number></p>"#
        ),
        (kept.clone(), kept)
    );
}
