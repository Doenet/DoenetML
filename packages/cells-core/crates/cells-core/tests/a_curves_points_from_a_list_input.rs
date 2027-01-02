//! A curve through the points a math input's list gives: a view is sent
//! those it has now, as of one whose points are written, and no place left
//! for more: it would draw a handle for each, and the outer control of the
//! curve's last point, which it shows only where the curve goes on past it.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::{move_point, type_into};
use serde_json::Value;

/// What a view is sent of the one curve of `doc`.
fn curve(doc: &Document) -> Value {
    let root = View::new(doc, DisplayFlags::default(), Default::default()).tree(doc);
    let sent = serde_json::to_value(root).unwrap();
    let (_, curve) = (sent["elements"].as_object().unwrap())
        .iter()
        .find(|(_, e)| e["properties"]["numericalThroughPoints"].is_array())
        .expect("a curve");
    curve["properties"].clone()
}

#[test]
fn it_is_sent_as_one_whose_points_are_written() {
    for controls in [
        "",
        "<bezierControls/>",
        "<bezierControls>(3,1) (-1,5)</bezierControls>",
    ] {
        let end = format!(
            r#"{controls}</curve></graph><setup><point name="e" extend="$c.throughPoints[2]"/></setup>"#
        );
        let written = |points: &str| {
            let points = points.replace("),(", ") (");
            load(&format!(
                r#"<graph><curve name="c" through="{points}">{end}"#
            ))
            .unwrap()
        };
        let (two, three) = ("(1,1),(2,3)", "(0,1),(2,2),(4,0)");
        let mut given = load(&format!(
            r#"<mathInput name="h" list prefill="{two}"/><graph><curve name="c" through="$h">{end}"#
        ))
        .unwrap();
        assert_eq!(curve(&given), curve(&written(two)), "{controls}");
        move_point(&mut given, "e", 5.0, 6.0);
        assert_eq!(curve(&given), curve(&written("(1,1),(5,6)")), "{controls}");
        type_into(&mut given, "h", three);
        assert_eq!(curve(&given), curve(&written(three)), "{controls}");
        type_into(&mut given, "h", two);
        assert_eq!(curve(&given), curve(&written(two)), "{controls}");
    }
}
