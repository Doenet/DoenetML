//! What the view sends of things drawn in a graph, by the rows of
//! CORE-REQUESTS that found them missing.

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};

/// The `props` of the elements named `name`, or of any name with none given,
/// the view of `source` sends, in order.
fn props<'a>(source: &str, name: impl Into<Option<&'a str>>) -> Vec<Value> {
    let name = name.into();
    let doc = load(source).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    let mut found: Vec<(u32, Value)> = root
        .elements
        .iter()
        .filter_map(|(id, e)| match e {
            Element::Component {
                component_type: n, ..
            } if name.is_none_or(|name| n == name) => {
                let e = serde_json::to_value(e).unwrap();
                Some((*id, e["properties"].clone()))
            }
            _ => None,
        })
        .collect();
    found.sort_by_key(|(id, _)| *id);
    found.into_iter().map(|(_, p)| p).collect()
}

/// An angle given its measure alone has a third point, a unit from its
/// vertex, which the PreFigure conversion draws it through (row 220).
#[test]
fn an_angle_of_a_measure_has_its_third_point() {
    for (measure, [x, y]) in [
        ("degrees=\"65\"", [0.42261826174069944, 0.9063077870366499]),
        ("radians=\"pi/2\"", [0.0, 1.0]),
    ] {
        let p = &props(
            &format!(r#"<graph><angle {measure} radius="5"/></graph>"#),
            "angle",
        )[0];
        assert_eq!(p["numericalFirstPoint"], json!([1.0, 0.0]));
        assert_eq!(p["numericalVertex"], json!([0.0, 0.0]));
        assert_eq!(p["radius"], json!(5.0));
        let third = p["numericalThirdPoint"].as_array().unwrap();
        assert!((third[0].as_f64().unwrap() - x).abs() < 1e-12);
        assert!((third[1].as_f64().unwrap() - y).abs() < 1e-12);
    }
}

/// A flipped curve says it is flipped (row 222).
#[test]
fn a_flipped_curve_says_so() {
    let p = props(
        r#"<graph><curve flipFunction>x^2</curve><curve>x^3</curve></graph>"#,
        "polyline",
    );
    assert_eq!(p[0]["flipFunction"], json!(true));
    assert_eq!(p[1]["flipFunction"], json!(false));
}

/// Where a label is put is sent for each type with a `labelPosition` (row
/// 223).
#[test]
fn a_label_position_is_sent() {
    for (tag, inner) in [
        ("endpoint", "(1,2)"),
        ("equilibriumPoint", "(1,2)"),
        ("equilibriumLine", "y=1"),
        ("equilibriumCurve", "x^2"),
        ("circle", ""),
        ("parabola", ""),
        ("point", "(1,2)"),
        ("bestFitLine", ""),
        ("piecewiseFunction", "<function>x</function>"),
    ] {
        // One with no points written is an error (bestFitLine.no-data).
        let data = match tag {
            "bestFitLine" => r#" data="(0,0) (1,1)""#,
            _ => "",
        };
        let source = format!(
            r#"<graph><{tag}{data} labelPosition="lowerLeft">{inner}<label>P</label></{tag}></graph>"#
        );
        let sent: Vec<Value> = props(&source, None)
            .into_iter()
            .filter_map(|p| p.get("labelPosition").cloned())
            .collect();
        assert_eq!(sent, [json!("lowerleft")], "<{tag}>");
    }
}

/// Displayed math takes its text's color from its style (row 224).
#[test]
fn displayed_math_is_in_its_styles_color() {
    for (tag, inner) in [
        ("md", "<mrow>a</mrow>"),
        ("mdn", "<mrow>a</mrow>"),
        ("me", "a"),
        ("men", "a"),
    ] {
        let source =
            format!(r#"<graph><{tag} anchor="(1,1)" styleNumber="2">{inner}</{tag}></graph>"#);
        let p = props(&source, tag);
        assert_eq!(
            p[0]["selectedStyle"]["textColor"],
            json!("#D4042D"),
            "<{tag}>"
        );
    }
}

/// A line in text shows its equation: as written where it is, else from
/// its points, in its variables and its number-display settings.
#[test]
fn a_line_in_text_shows_its_equation() {
    for (line, latex) in [
        ("<line>x+5y/2=3</line>", "x + \\frac{5 y}{2} = 3"),
        ("<line equation=\"2s=t\" variables=\"s t\"/>", "2 s = t"),
        ("<line through=\"(0,0) (1,1)\"/>", "0 = -x + y"),
        (
            "<line through=\"(0,2) (1,2)\" variables=\"s t\"/>",
            "0 = t - 2",
        ),
        ("<line through=\"(1,1) (1,1)\"/>", "\u{ff3f}"),
        ("<line through=\"(0,0) (3,1.5)\"/>", "0 = -1.5 x + 3 y"),
        (
            "<line displayDigits=\"3\" through=\"(0,0) (3,1)\"/>",
            "0 = -x + 3 y",
        ),
        (
            "<bestFitLine data=\"(0,0) (1,1) (2,3)\"/>",
            "y = 1.5 x - 0.167",
        ),
        ("<equilibriumLine>x=2</equilibriumLine>", "x = 2"),
    ] {
        let p = props(&format!("<p>{line}</p>"), None);
        let sent = p.iter().find_map(|p| p.get("latex")).unwrap();
        assert_eq!(sent, &json!(latex), "{line}");
    }
}
