//! A `<graph>` with `identicalAxisScales` and an `aspectRatio` whose x
//! range follows from a y range given (ADR 0084, as the current core's
//! `graph.test.ts` reads it). The rest of the graph is its spec,
//! `src/components/containers/graph.spec.rs`; these two are not, because a
//! pan of such a graph does not round-trip: a request on `xmin` lands on
//! the range it follows from.

mod common;
use cells_core::testing::test_utils::load_unpruned;
use common::*;

fn limits(doc: &cells_core::Document) -> [f64; 4] {
    ["xmin", "xmax", "ymin", "ymax"].map(|p| v(doc, "g", p))
}

#[test]
fn identical_scales_fill_in_the_x_range_from_the_y_range() {
    let src = |limits: &str| {
        format!(
            r#"<mathInput name="ar" prefill="2" />
<graph name="g" identicalAxisScales aspectRatio="$ar" {limits} />"#
        )
    };
    for (given, expected) in [
        (r#"ymin="-20" ymax="40""#, [-60.0, 60.0, -20.0, 40.0]),
        (
            r#"xmax="30" ymin="-20" ymax="40""#,
            [-90.0, 30.0, -20.0, 40.0],
        ),
    ] {
        let doc = load_unpruned(&src(given)).unwrap();
        assert_eq!(limits(&doc), expected, "{given}");
    }
}
