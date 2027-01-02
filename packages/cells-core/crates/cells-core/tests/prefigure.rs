//! PreFigure's warnings, raised by the core at compile from what a graph
//! written `renderer="prefigure"` holds (CORE-REQUESTS row 187).

use cells_core::testing::test_utils::load;

/// Each diagnostic's code, with the attribute it marks.
fn coded(src: &str) -> Vec<(String, Option<String>, String)> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("doenet-w"))
        .map(|d| (d.code.to_string(), d.attribute.clone(), d.message.clone()))
        .collect()
}

/// The code of each diagnostic of a document.
fn codes_of(src: &str) -> Vec<&'static str> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .collect()
}

/// An axis label PreFigure can't place, a width or an aspect ratio that is
/// no positive number: a warning at each attribute, only where PreFigure
/// draws the graph.
#[test]
fn a_graph_setting_prefigure_cannot_follow_is_a_warning_at_it() {
    let src = |renderer: &str| {
        format!(
            r#"<graph renderer="{renderer}" xLabelPosition="left" yLabelPosition="bottom" width="0px" aspectRatio="-1" decorative/>"#
        )
    };
    let got = coded(&src("prefigure"));
    let at: Vec<_> = got
        .iter()
        .map(|(c, a, _)| (c.as_str(), a.as_deref()))
        .collect();
    for want in [
        ("doenet-w0060", Some("xLabelPosition")),
        ("doenet-w0061", Some("yLabelPosition")),
        ("doenet-w0063", Some("width")),
        ("doenet-w0064", Some("aspectRatio")),
    ] {
        assert!(at.contains(&want), "{want:?} in {got:?}");
    }
    let doenet: Vec<_> = coded(&src("doenet"))
        .into_iter()
        .filter(|(c, ..)| {
            [
                "doenet-w0060",
                "doenet-w0061",
                "doenet-w0063",
                "doenet-w0064",
            ]
            .contains(&c.as_str())
        })
        .collect();
    assert!(doenet.is_empty(), "{doenet:?}");
}

/// A descendant PreFigure doesn't draw is a warning at it, named as the
/// current core names it; one it draws, none.
#[test]
fn a_descendant_prefigure_does_not_draw_is_a_warning_at_it() {
    let got = coded(
        r#"<graph renderer="prefigure" decorative><point>(1,2)</point><group><regularPolygon name="rp" center="(0,0)"/></group><parabola/></graph>"#,
    );
    let undrawn: Vec<_> = got
        .iter()
        .filter(|(c, ..)| c == "doenet-w0084")
        .map(|(_, _, m)| m.as_str())
        .collect();
    assert_eq!(
        undrawn,
        [
            "<regularPolygon> (rp): unsupported in graph prefigure renderer; descendant skipped.",
            "<parabola>: unsupported in graph prefigure renderer; descendant skipped.",
        ],
        "{got:?}"
    );
    let drawn = coded(r#"<graph decorative><parabola/></graph>"#);
    assert!(drawn.iter().all(|(c, ..)| c != "doenet-w0084"), "{drawn:?}");
}

/// A curve's label PreFigure omits, a region it can't draw flipped or
/// between functions given by points: a warning at each; none when hidden.
#[test]
fn a_curve_label_or_a_region_prefigure_cannot_draw_is_a_warning_at_it() {
    let got = coded(
        r#"<graph renderer="prefigure" decorative>
  <curve name="c" label="C"><function>x^2</function></curve>
  <curve hide label="H"><function>x</function></curve>
  <regionBetweenCurves name="r" flipFunctions boundaryValues="0 1"><function>x</function><function>x^2</function></regionBetweenCurves>
  <regionBetweenCurves boundaryValues="0 1"><function through="(0,0) (1,1)"/><function>x^2</function></regionBetweenCurves>
</graph>"#,
    );
    let codes: Vec<_> = got
        .iter()
        .map(|(c, _, m)| (c.as_str(), m.as_str()))
        .collect();
    assert_eq!(
        codes,
        [
            (
                "doenet-w0086",
                "<curve> (c): labels are not supported on converted curve elements; label omitted."
            ),
            (
                "doenet-w0088",
                "<regionBetweenCurves> (r): unsupported flipFunctions attribute on regionBetweenCurves; descendant skipped."
            ),
            (
                "doenet-w0089",
                "<regionBetweenCurves>: only formula-typed child functions are supported on regionBetweenCurves; descendant skipped."
            ),
        ],
        "{got:?}"
    );
}

/// A point PreFigure draws with a triangle marker, its own or its style's,
/// is drawn as a diamond: a warning at it; none for a hidden one, or where
/// the style number is given by reference.
#[test]
fn a_triangle_marker_prefigure_draws_as_a_diamond_is_a_warning_at_it() {
    let got = coded(
        r#"<setup><styleDefinition styleNumber="2" markerStyle="triangleDown"/></setup>
<number name="sn">2</number>
<graph renderer="prefigure" decorative>
  <point name="A" markerStyle="triangleUp">(1,2)</point>
  <point styleNumber="2">(0,0)</point>
  <point hide markerStyle="triangle">(1,1)</point>
  <point styleNumber="$sn">(2,2)</point>
  <point>(3,3)</point>
</graph>
<graph decorative><point markerStyle="triangle">(1,1)</point></graph>"#,
    );
    let markers: Vec<_> = got
        .iter()
        .filter(|(c, ..)| c == "doenet-w0093")
        .map(|(_, _, m)| m.as_str())
        .collect();
    assert_eq!(
        markers,
        [
            "<point> (A): marker style 'triangleUp' mapped to PreFigure style 'diamond'.",
            "<point>: marker style 'triangledown' mapped to PreFigure style 'diamond'.",
        ],
        "{got:?}"
    );
}

/// An annotation whose `ref` names several components, one outside the
/// graph or one PreFigure doesn't draw is an error at the `ref`, and one with
/// no text an error at it, in the graph's last `<annotations>` alone; one of
/// what is always hidden, and one after the first, are never read
/// (docs/tags/annotations.md).
#[test]
fn an_annotation_prefigure_cannot_follow_is_told() {
    let got = codes_of(
        r#"<point name="out">(5,5)</point>
<graph renderer="prefigure" decorative name="g">
  <point name="P">(1,2)</point><point name="Q">(0,0)</point><parabola name="pb"/>
  <textInput name="ti"/><curve><function name="c">x</function></curve>
  <group hide><point name="H">(3,3)</point></group>
  <annotations><annotation ref="$P" text="ignored, not the last"/></annotations>
  <annotations>
    <annotation ref="$g" text="the figure">
      <annotation ref="$P $Q" text="two"/>
      <annotation ref="$out" text="outside"/>
      <annotation ref="$pb" text="a parabola"/>
      <annotation ref="$ti" text="an input"/>
      <annotation ref="$c" text="the function of a curve"/>
      <annotation ref="$H" text="a hidden point"/>
      <annotation ref="$P"/>
      <annotation ref="$Q" text="fine"/>
    </annotation>
    <annotation ref="$P" text="after the first"/>
  </annotations>
</graph>"#,
    );
    let codes: Vec<_> = (got.iter().copied())
        .filter(|c| c.starts_with("cells-annotation") || *c == "cells-missing-attribute")
        .collect();
    let mut wanted = vec!["cells-annotation-ref"; 5];
    wanted.extend(["cells-annotation-unread"; 2]);
    wanted.push("cells-missing-attribute");
    let mut sorted = codes.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, wanted, "{got:?}");
}

/// A `ref` may name each kind of object PreFigure draws, those that show
/// outside a graph too among them.
#[test]
fn an_annotation_may_name_each_object_prefigure_draws() {
    for object in [
        r#"<point name="o">(1,2)</point>"#,
        r#"<line name="o" through="(1,2) (3,4)"/>"#,
        r#"<line name="o">y=x</line>"#,
        r#"<lineSegment name="o" endpoints="(1,2) (3,4)"/>"#,
        r#"<ray name="o" endpoint="(1,2)" through="(3,4)"/>"#,
        r#"<vector name="o" head="(1,2)"/>"#,
        r#"<angle name="o" through="(1,0) (0,0) (0,1)"/>"#,
        r#"<circle name="o"/>"#,
        r#"<triangle name="o"/>"#,
        r#"<rectangle name="o"/>"#,
        r#"<polygon name="o" vertices="(1,2) (3,4) (5,1)"/>"#,
        r#"<polyline name="o" vertices="(1,2) (3,4) (5,1)"/>"#,
        r#"<function name="o">x^2</function>"#,
        r#"<curve name="o">x^2</curve>"#,
        r#"<slopeField name="o">x</slopeField>"#,
        r#"<vectorField name="o">(x,y)</vectorField>"#,
        r#"<text name="o">a</text>"#,
        r#"<math name="o">x</math>"#,
        r#"<number name="o">1</number>"#,
        r#"<boolean name="o">true</boolean>"#,
        r#"<label name="o">a</label>"#,
        r#"<group><line name="o">y=x</line></group>"#,
    ] {
        let got = codes_of(&format!(
            r#"<graph renderer="prefigure" decorative>{object}<annotations><annotation ref="$o" text="a"/></annotations></graph>"#
        ));
        assert!(!got.contains(&"cells-annotation-ref"), "{object}: {got:?}");
    }
}

/// Annotations are read by PreFigure alone: elsewhere a warning at them, and
/// none for a graph that extends one PreFigure draws.
#[test]
fn annotations_no_renderer_reads_are_a_warning_at_them() {
    let unread = |doenetml: &str| {
        codes_of(doenetml)
            .iter()
            .filter(|&&c| c == "cells-annotation-unread")
            .count()
    };
    let graph = |renderer: &str| {
        format!(
            r#"<graph name="g" decorative {renderer}><annotations><annotation text="a"/></annotations></graph><graph extend="$g" name="h"/>"#
        )
    };
    assert_eq!(unread(&graph("")), 1);
    assert_eq!(unread(&graph(r#"renderer="prefigure""#)), 0);
}

/// A field PreFigure can't draw from its function, a slope field's mark
/// length it ignores and a field's dashed line it draws solid: a warning
/// at each field.
#[test]
fn a_field_prefigure_cannot_follow_is_a_warning_at_it() {
    let got = coded(
        r#"<graph renderer="prefigure" decorative>
  <slopeField name="s"><function through="(0,0) (1,1)"/></slopeField>
  <slopeField name="m" markLength="5">x y</slopeField>
  <slopeField markLength="20">x y</slopeField>
  <vectorField name="v" lineStyle="dashed">(y, -x)</vectorField>
</graph>"#,
    );
    let codes: Vec<_> = got
        .iter()
        .map(|(c, _, m)| (c.as_str(), m.as_str()))
        .collect();
    let at: Vec<_> = got.iter().map(|(_, a, _)| a.as_deref()).collect();
    assert_eq!(at, [None, Some("markLength"), Some("lineStyle")]);
    assert_eq!(
        codes,
        [
            (
                "doenet-w0171",
                "<slopeField> (s): PreFigure can draw a field only from a function given by a formula, not one of type 'interpolated'; descendant skipped."
            ),
            (
                "doenet-w0173",
                "<slopeField> (m): PreFigure sizes each slope mark from the lattice spacing, so `markLength` is ignored."
            ),
            (
                "doenet-w0175",
                "<vectorField> (v): PreFigure draws a field's marks as solid lines; `lineStyle` 'dashed' is ignored."
            ),
        ],
        "{got:?}"
    );
}

/// A field's opacity, its own or a style definition's, and a vector
/// field's `normalize` where the axes' scales differ: a warning, and an
/// info for `normalize` (#5999), at the attribute, or at the field for a definition's (#5699). None for the
/// opacity of a style no one writes, or for scales a reference decides.
#[test]
fn a_fields_opacity_and_normalize_are_told_at_them() {
    let at = |graph: &str, field: &str| -> Vec<(String, Option<String>)> {
        coded(&format!(
            r#"<setup><styleDefinition styleNumber="7" lineOpacity="0.3"/></setup><number name="n">3</number><graph renderer="prefigure" decorative {graph}>{field}</graph>"#
        ))
        .into_iter()
        .map(|(c, a, _)| (c, a))
        .collect()
    };
    let opacity = |a: Option<&str>| vec![("doenet-w0280".to_string(), a.map(str::to_string))];
    assert_eq!(
        at("", r#"<slopeField lineOpacity="0.5">x</slopeField>"#),
        opacity(Some("lineOpacity"))
    );
    assert_eq!(
        at("", r#"<vectorField styleNumber="7">(1,x)</vectorField>"#),
        opacity(None)
    );
    for field in [
        "<slopeField>x</slopeField>",
        r#"<slopeField styleNumber="2">x</slopeField>"#,
        r#"<slopeField lineOpacity="1">x</slopeField>"#,
    ] {
        assert_eq!(at("", field), [], "{field}");
    }
    let normalized = "<vectorField normalize>(1,x)</vectorField>";
    for (graph, warned) in [
        ("", false),
        (r#"yMin="-5" yMax="5""#, true),
        (r#"yMin="-5" yMax="5" aspectRatio="2""#, false),
        (r#"yMin="-5" yMax="5" identicalAxisScales"#, false),
        (r#"aspectRatio="2""#, true),
        (r#"yMax="$n""#, false),
    ] {
        let want = vec![("doenet-w0174".to_string(), Some("normalize".to_string()))];
        assert_eq!(
            at(graph, normalized),
            if warned { want } else { vec![] },
            "{graph}"
        );
    }
}

/// A curve's label is a warning at its `<label>`, a function's drawn on its
/// own too (#5666); one of a function a curve draws, or hidden, none.
#[test]
fn a_label_prefigure_omits_is_a_warning_at_it() {
    let doc = load(
        r#"<graph renderer="prefigure" decorative>
  <curve name="c"><function>x^2</function><label name="a">f</label></curve>
  <function>x<label name="b">h</label></function>
  <curve><function>x<label>not drawn anyway</label></function></curve>
  <function>2x<label hide>h</label></function>
  <function name="g" labelIsName>3x</function>
</graph>"#,
    )
    .unwrap();
    let got: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0086")
        .map(|d| {
            (
                d.attribute.as_deref(),
                &d.message[..d.message.find(':').unwrap()],
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (None, "<curve> (c)"),
            (None, "<function>"),
            (Some("labelIsName"), "<function> (g)"),
        ]
    );
}

/// What a chart writes that PreFigure, which draws every chart, doesn't
/// use: a warning at each attribute, or at the chart for a pie's axis name.
#[test]
fn a_chart_setting_prefigure_does_not_use_is_a_warning_at_it() {
    let at = |src: &str| -> Vec<(String, Option<String>)> {
        coded(src)
            .into_iter()
            .filter(|(c, ..)| c.as_str() >= "doenet-w0153" && c.as_str() <= "doenet-w0161")
            .map(|(c, a, _)| (c, a))
            .collect()
    };
    let own = |c: &str, a: Option<&str>| (c.to_string(), a.map(str::to_string));
    assert_eq!(
        at(r#"<chart type="box" categories="a b" decorative>1 2 3</chart>"#),
        [own("doenet-w0155", Some("categories"))]
    );
    assert_eq!(
        at(
            r#"<chart type="histogram" categories="a" barWidth="0.5" bins="2.5" decorative>1 2 3</chart>"#
        ),
        [
            own("doenet-w0158", Some("bins")),
            own("doenet-w0160", Some("categories")),
            own("doenet-w0161", Some("barWidth")),
        ]
    );
    assert_eq!(
        at(r#"<chart type="histogram" bins="0 2 1" decorative>1 2 3</chart>"#),
        [own("doenet-w0159", Some("bins"))]
    );
    assert!(at(r#"<chart type="histogram" bins="0 1 2" decorative>1 2 3</chart>"#).is_empty());
    assert!(
        at(r#"<chart type="bar" categories="a b c" barWidth="0.5" decorative>1 2 3</chart>"#)
            .is_empty()
    );
}

/// A chart's values written as text that PreFigure can't draw: a warning
/// at the chart; none for values a reference gives, or numbers written as
/// math (`pi`).
#[test]
fn a_chart_value_prefigure_cannot_draw_is_a_warning_at_it() {
    let codes = |src: &str| -> Vec<String> {
        coded(src)
            .into_iter()
            .map(|(c, ..)| c)
            .filter(|c| {
                [
                    "doenet-w0144",
                    "doenet-w0148",
                    "doenet-w0149",
                    "doenet-w0150",
                    "doenet-w0151",
                    "doenet-w0154",
                    "doenet-w0156",
                ]
                .contains(&c.as_str())
            })
            .collect()
    };
    assert_eq!(
        codes(r#"<chart type="bar" decorative>1 x 3</chart>"#),
        ["doenet-w0144"]
    );
    assert_eq!(
        codes(r#"<chart type="pie" decorative>1 -2 y</chart>"#),
        ["doenet-w0149", "doenet-w0150"]
    );
    assert_eq!(
        codes(r#"<chart type="pie" decorative>0 0</chart>"#),
        ["doenet-w0151"]
    );
    assert_eq!(
        codes(r#"<chart type="box" decorative>1, z, 3</chart>"#),
        ["doenet-w0154"]
    );
    assert_eq!(
        codes(r#"<chart type="histogram" decorative>1 @ 3</chart>"#),
        ["doenet-w0156"]
    );
    assert_eq!(
        codes(r#"<chart type="line" decorative>1 q</chart>"#),
        ["doenet-w0148"]
    );
    assert!(codes(r#"<chart type="bar" decorative>1 pi 2/3</chart>"#).is_empty());
    assert!(
        codes(r#"<number name="n">-1</number><chart type="pie" decorative>1 $n</chart>"#)
            .is_empty()
    );
    // A pie and a histogram draw one series.
    let series = |t: &str| {
        coded(&format!(
            r#"<chart type="{t}" decorative><series>1 2</series><series>3 4</series></chart>"#
        ))
        .into_iter()
        .map(|(c, ..)| c)
        .filter(|c| c == "doenet-w0152" || c == "doenet-w0157")
        .collect::<Vec<_>>()
    };
    assert_eq!(series("pie"), ["doenet-w0152"]);
    assert_eq!(series("histogram"), ["doenet-w0157"]);
    assert!(series("bar").is_empty());
}

/// A formula PreFigure can't evaluate, written as text, is a warning at
/// what draws it, naming what it can't (`doenet-w0170`): a function on its
/// own, a curve's, a region's or a field's; a formula it can, or one in a
/// graph it doesn't draw, none.
#[test]
fn a_formula_prefigure_cannot_evaluate_is_a_warning_at_what_draws_it() {
    let w0170 = |src: &str| -> Vec<String> {
        coded(src)
            .into_iter()
            .filter(|(c, ..)| c == "doenet-w0170")
            .map(|(_, _, m)| m)
            .collect()
    };
    let got = w0170(
        r#"<graph renderer="prefigure" decorative><function name="f">x^2 + sign(x)</function><curve name="c"><function>gcd(x, 2)</function></curve><regionBetweenCurves name="r"><function>x</function><function>x + gcd(x, 3)</function></regionBetweenCurves><slopeField name="s"><function variables="x y">x*y + sign(y)</function></slopeField><function name="g">sin(x)^2 + arcsec(x) + log(x, 2)</function></graph>"#,
    );
    assert_eq!(
        got,
        [
            "<function> (f): the PreFigure renderer cannot evaluate 'sign' in this formula; formula not drawn.",
            "<curve> (c): the PreFigure renderer cannot evaluate 'gcd' in this formula; formula not drawn.",
            "<regionBetweenCurves> (r): the PreFigure renderer cannot evaluate 'gcd' in this formula; formula not drawn.",
            "<slopeField> (s): the PreFigure renderer cannot evaluate 'sign' in this formula; formula not drawn.",
        ]
    );
    assert!(w0170(r#"<graph decorative><function>sign(x)</function></graph>"#).is_empty());
    // One with another symbol has no value, so no graph draws it (#5700).
    assert!(
        w0170(
            r#"<graph renderer="prefigure" decorative><function>x^2 + a</function><curve><function>sign(k x)</function></curve><regionBetweenCurves><function>sign(x)</function><function>x + b</function></regionBetweenCurves><slopeField><function variables="x y">x*y + c</function></slopeField><vectorField>(sign(x), k)</vectorField></graph>"#
        )
        .is_empty()
    );
}
