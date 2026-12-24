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
/// graph or one PreFigure doesn't draw, and one with no text: a warning at
/// each, in the graph's last `<annotations>` alone.
#[test]
fn an_annotation_prefigure_cannot_follow_is_a_warning_at_it() {
    let got = coded(
        r#"<point name="out">(5,5)</point>
<graph renderer="prefigure" decorative name="g">
  <point name="P">(1,2)</point><point name="Q">(0,0)</point><parabola name="pb"/>
  <annotations><annotation ref="$P" text="ignored, not the last"/></annotations>
  <annotations>
    <annotation ref="$g" text="the figure">
      <annotation ref="$P $Q" text="two"/>
      <annotation ref="$out" text="outside"/>
      <annotation ref="$pb" text="a parabola"/>
      <annotation ref="$P"/>
      <annotation ref="$Q" text="fine"/>
    </annotation>
  </annotations>
</graph>"#,
    );
    let codes: Vec<_> = got
        .iter()
        .filter(|(c, ..)| {
            [
                "doenet-w0096",
                "doenet-w0097",
                "doenet-w0098",
                "doenet-w0099",
            ]
            .contains(&c.as_str())
        })
        .map(|(c, ..)| c.as_str())
        .collect();
    assert_eq!(
        codes,
        [
            "doenet-w0096",
            "doenet-w0097",
            "doenet-w0098",
            "doenet-w0099"
        ],
        "{got:?}"
    );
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
