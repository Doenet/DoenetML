//! What a chart says of what it doesn't draw (chart.axes, chart.points,
//! chart.settings, DIAGNOSTICS-2.1): what `tags/chart.md` doesn't show,
//! and where there is nothing to say.

use cells_core::testing::test_utils::load;

fn said(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    let mut codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| {
            d.code.contains("chart")
                || d.code.starts_with("doenet-w")
                || d.code.starts_with("cells-attribute")
        })
        .map(|d| d.code.to_string())
        .collect();
    codes.sort();
    codes
}

#[test]
fn what_is_drawn_is_not_said() {
    for src in [
        // A bar that ends at the bound, and one the bound cuts off.
        r#"<chart type="bar" yMin="4" yMax="8" decorative>4 9</chart>"#,
        // Stacked, the second bar reaches into view.
        r#"<chart type="bar" layout="stacked" yMin="5" decorative><series>6</series><series>3</series></chart>"#,
        // A slider that stays in view.
        r#"<slider name="m" from="0" to="4"/><chart type="scatter" yMax="5" decorative><series x="1 2">$m 2</series></chart>"#,
        // Values the run gives.
        r#"<list name="l" type="number">1 9</list><chart type="scatter" yMax="5" decorative>$l</chart>"#,
        r#"<chart type="line" categories="A B" decorative>1 2</chart>"#,
        r#"<chart type="line" categories="A B C" decorative/>"#,
    ] {
        assert_eq!(said(src), [""; 0], "{src}");
    }
}

#[test]
fn what_is_left_out_is() {
    for (src, want) in [
        (
            r#"<chart type="bar" layout="stacked" yMin="5" decorative><series>4</series><series>3</series></chart>"#,
            vec!["cells-chart-value-past-bound"],
        ),
        (
            r#"<mathInput name="m" prefill="9"/><chart type="scatter" yMin="0" yMax="$m" decorative>4 8</chart>"#,
            vec!["cells-chart-bound-may-hide"],
        ),
        (
            r#"<chart type="line" xMin="0" decorative>4 8</chart>"#,
            vec!["cells-attribute-ignored"],
        ),
    ] {
        assert_eq!(said(src), want, "{src}");
    }
}
