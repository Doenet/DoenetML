//! A vector's head is its tail plus its displacement as math, so a
//! symbol such as `π` in the displacement is `π` in the head, not 3.14
//! (#5322).

use cells_core::Document;
use cells_core::testing::request_prop as request;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_head_shows_pi() {
    let doc = load(
        r#"<vector name="w">(1,2,pi)</vector><vector name="t" tail="(1,1)">(1,pi)</vector><vector name="h" head="(1,pi)">(1,1)</vector>
<p name="p">$w.head | $t.head | $h.tail | $w.tail</p>"#,
    )
    .unwrap();
    assert_eq!(
        shown(&doc, "p"),
        "(1, 2, π) | (2, π + 1) | (0, π - 1) | (0, 0, 0)"
    );
}

#[test]
fn a_dragged_head_keeps_the_pi_not_dragged() {
    let mut doc =
        load(r#"<graph><vector name="w">(1,2,pi)</vector></graph><p name="p">$w.head</p>"#)
            .unwrap();
    request(&mut doc, "w.headX", 5.0);
    assert_eq!(shown(&doc, "p"), "(5, 2, π)");
}
