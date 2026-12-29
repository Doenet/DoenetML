//! What a `<chart>` sends its PreFigure drawing beside its data
//! (`packages/utils/src/prefigure/cells/charts.ts`).

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};
use std::collections::HashMap;

/// The props the view sends for the first chart of `source`.
fn sent(source: &str) -> Value {
    let doc = load(source).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    root.elements
        .iter()
        .find_map(|(_, e)| match e {
            Element::Component {
                component_type: name,
                ..
            } if name == "chart" => Some(serde_json::to_value(e).unwrap()["properties"].clone()),
            _ => None,
        })
        .expect("a chart")
}

#[test]
fn a_chart_sends_what_its_drawing_reads() {
    let c = sent(
        r#"<number name="w">0.5</number><number name="hi">20</number>
        <chart type="bar" barWidth="$w" aspectRatio="2" size="small" yMin="-1" yMax="$hi" xMin="q"
          showBorder="false" decorative><title>Sales</title><xLabel>year</xLabel><yLabel>in <m>x^2</m></yLabel>4 9</chart>"#,
    );
    assert_eq!(c["barWidth"], json!(0.5));
    assert_eq!(c["aspectRatio"], json!(2.0));
    assert_eq!(c["width"]["isAbsolute"], json!(true));
    assert_eq!(c["yMin"], json!(-1.0));
    assert_eq!(c["yMax"], json!(20.0));
    assert_eq!(c.get("xMin"), None);
    assert_eq!(c["showBorder"], json!(false));
    assert_eq!(c["title"], json!("Sales"));
    assert_eq!(c["xLabel"], json!("year"));
    assert_eq!(c["xLabelHasLatex"], json!(false));
    assert_eq!(c["yLabelHasLatex"], json!(true));
    assert_eq!(c["values"], json!([4.0, 9.0]));
    assert!(c["selectedStyle"]["lineColor"].is_string(), "{c}");
}

#[test]
fn a_histogram_sends_its_bins() {
    for (bins, expected) in [
        ("4", json!([4])),
        ("0 1/3 10", json!([0, 1.0 / 3.0, 10])),
        ("$n", json!([5])),
        ("$l", json!([0, 2, 8])),
        ("0 $l", json!([0, 0, 2, 8])),
        ("0 x", json!([0, null])),
    ] {
        let c = sent(&format!(
            r#"<number name="n">5</number><numberList name="l">0 2 8</numberList><chart type="histogram" bins="{bins}" decorative>1 2 3</chart>"#
        ));
        assert_eq!(c["bins"], expected, "{bins}");
    }
}

#[test]
fn a_series_sends_where_its_points_are() {
    let c = sent(
        r#"<numberList name="l">5 6</numberList><chart type="scatter" decorative>
        <series x="1 2.5 4">3 1 2</series><series x="$l">8</series><series hide>1</series><series>7</series></chart>"#,
    );
    let series = c["series"].as_array().unwrap();
    assert_eq!(series.len(), 3, "{c}");
    assert_eq!(series[0]["x"], json!([1.0, 2.5, 4.0]), "{c}");
    assert_eq!(series[0]["values"], json!([3.0, 1.0, 2.0]));
    assert_eq!(series[1]["x"], json!([5.0, 6.0]));
    assert_eq!(series[1]["values"], json!([8.0]));
    assert_eq!(series[2].get("x"), None);
    assert_eq!(series[2]["styleNumber"], json!(4.0));
}

/// A slice each value that is a share of the total takes a style.
#[test]
fn a_pie_sends_a_style_for_each_slice() {
    let c = sent(r#"<chart type="pie" styleNumber="2" decorative>3 0 -1 x 2</chart>"#);
    let styles = c["sliceStyles"].as_array().unwrap();
    assert_eq!(styles.len(), 3);
    assert_ne!(styles[0]["lineColor"], styles[1]["lineColor"]);
}

/// Framed as the current core frames it, whatever is written.
#[test]
fn a_chart_of_a_type_sends_its_frame() {
    let c = sent(r#"<chart type="bar" decorative>1 2</chart>"#);
    assert_eq!(c["width"]["size"], json!(425.0));
    assert_eq!(c["aspectRatio"], json!(1.5));
    assert_eq!(c["showBorder"], json!(true));
    assert_eq!(c["displayMode"], json!("block"));
    assert_eq!(c["horizontalAlign"], json!("center"));
    assert_eq!(c.get("barWidth"), None);
    let c =
        sent(r#"<chart type="bar" displayMode="Inline" horizontalAlign="q" decorative>1</chart>"#);
    assert_eq!(c["displayMode"], json!("inline"));
    assert_eq!(c["horizontalAlign"], json!("center"));
}

/// A chart's last `<title>`, hidden on its own account, is drawn as no
/// title, as the current core's `title` (`hiddenIgnoreParent`); one shown
/// by a condition follows it.
#[test]
fn a_chart_draws_no_hidden_title() {
    let c = sent(r#"<chart type="bar" decorative><title hide>Not this</title>4 9</chart>"#);
    assert_eq!(c.get("title"), None, "{c}");
    let c = sent(
        r#"<boolean name="b">false</boolean><chart type="bar" decorative><title hide="$b">Shown</title>4 9</chart>"#,
    );
    assert_eq!(c["title"], json!("Shown"));
}

/// The `<series>` a repeat makes are series of the chart, one an
/// iteration, beside those written, in order (`seriesData`, as the
/// current core's series children are those its composites make): what
/// it sends and how many it counts (`numSeries`).
#[test]
fn a_repeat_of_series_makes_one_series_an_iteration() {
    for (source, values, count) in [
        (
            r#"<repeat for="1 2" valueName="v"><series>$v</series></repeat>"#,
            json!([[1.0], [2.0]]),
            "2",
        ),
        (
            r#"<series>0</series><repeat for="1 2" valueName="v"><series>$v 5</series></repeat>"#,
            json!([[0.0], [1.0, 5.0], [2.0, 5.0]]),
            "3",
        ),
        (
            r#"<repeatForSequence length="2" valueName="v"><series>$v 1 2</series></repeatForSequence><series>4</series>"#,
            json!([[1.0, 1.0, 2.0], [2.0, 1.0, 2.0], [4.0]]),
            "3",
        ),
    ] {
        let doc = format!(
            r#"<chart name="c" type="line"><shortDescription>s</shortDescription>{source}</chart><p name="p">$c.numSeries</p>"#
        );
        let c = sent(&doc);
        let got: Vec<Value> = (c["series"].as_array().expect(source).iter())
            .map(|s| s["values"].clone())
            .collect();
        assert_eq!(Value::Array(got), values, "{source}");
        let styles: Vec<Value> = (c["series"].as_array().unwrap().iter())
            .map(|s| s["styleNumber"].clone())
            .collect();
        let expected: Vec<Value> = (1..=styles.len()).map(|n| json!(n as f64)).collect();
        assert_eq!(styles, expected, "{source}");
        let loaded = load(&doc).unwrap();
        assert!(
            loaded.diagnostics().is_empty(),
            "{source}: {:?}",
            loaded.diagnostics()
        );
        let p = loaded.resolve_path("p").unwrap();
        assert_eq!(loaded.rendered_text(p), count, "{source}");
    }
}

/// A repeat of series whose count follows a value: an error at the chart,
/// not series uncounted.
#[test]
fn a_repeat_of_series_of_a_count_that_follows_a_value_is_refused() {
    let doc = load(
        r#"<number name="n">3</number><chart name="c" type="line"><shortDescription>s</shortDescription><repeatForSequence length="$n" valueName="v"><series>$v</series></repeatForSequence></chart>"#,
    )
    .unwrap();
    assert!(
        (doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
}
