//! A vector of three or four coordinates takes a drag of its head or tail,
//! and a new one typed or given by a button: one of four stopped the core.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::{text, type_into};

const SHOWN: &str = r#"<p name="p">$v.head|$v.tail|$v.displacement</p>"#;

/// Sends `v` new places for its ends' first two coordinates, as the
/// renderer's `moveVector` does, and gives what it then is.
fn drag(doc: &mut Document, ends: &[(&str, &str, f64, f64)]) -> String {
    let asked: Vec<_> = (ends.iter())
        .flat_map(|&(x, y, to_x, to_y)| {
            [
                common::req(doc, "v", x, to_x),
                common::req(doc, "v", y, to_y),
            ]
        })
        .collect();
    let taken = doc.request(&asked);
    assert!(taken.dropped.is_empty(), "{:?}", taken.dropped);
    assert_eq!(reference::check(doc), None);
    text(doc, "p")
}

#[test]
fn its_ends_move_and_the_coordinates_not_drawn_stay() {
    let of = |vector: &str| load(&format!("<graph>{vector}</graph>{SHOWN}")).unwrap();
    let head = |x, y| ("headX", "headY", x, y);
    let tail = |x, y| ("tailX", "tailY", x, y);
    for vector in [
        r#"<vector name="v">(1,2,3,4)</vector>"#,
        r#"<vector name="v" displacement="(1,2,3,4)"/>"#,
        r#"<vector name="v" head="(1,2,3,4)"/>"#,
    ] {
        let mut doc = of(vector);
        let shown = drag(&mut doc, &[head(5.0, 6.0)]);
        assert_eq!(shown, "(5, 6, 3, 4)|(0, 0, 0, 0)|(5, 6, 3, 4)", "{vector}");
        let shown = drag(&mut doc, &[head(7.0, 8.0), tail(2.0, 2.0)]);
        assert_eq!(shown, "(7, 8, 3, 4)|(2, 2, 0, 0)|(5, 6, 3, 4)", "{vector}");
        let shown = drag(&mut doc, &[head(7.0, 8.0), tail(1.0, 1.0)]);
        assert_eq!(shown, "(7, 8, 3, 4)|(1, 1, 0, 0)|(6, 7, 3, 4)", "{vector}");
    }
    let mut doc = of(r#"<vector name="v">(1,2,3)</vector>"#);
    let shown = drag(&mut doc, &[head(5.0, 6.0)]);
    assert_eq!(shown, "(5, 6, 3)|(0, 0, 0)|(5, 6, 3)");
}

#[test]
fn a_head_typed_or_from_a_button_is_taken() {
    let doc = |more: &str| {
        load(&format!(
            r#"<graph><vector name="v">(1,2,3,4)</vector></graph>{SHOWN}{more}"#
        ))
        .unwrap()
    };
    let mut typed = doc(r#"<mathInput name="mi" bindValueTo="$v.head"/>"#);
    type_into(&mut typed, "mi", "(4,3,2,1)");
    let mut pressed = doc(r#"<updateValue name="b" target="$v.head" newValue="(4,3,2,1)"/>"#);
    let button = pressed.resolve_path("b").unwrap();
    pressed.act(button, "trigger", &[]);
    for doc in [typed, pressed] {
        assert_eq!(text(&doc, "p"), "(4, 3, 2, 1)|(0, 0, 0, 0)|(4, 3, 2, 1)");
    }
}
