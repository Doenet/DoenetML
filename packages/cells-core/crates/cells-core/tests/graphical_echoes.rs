//! A graphical object's attributes read back as props where a reference
//! reads them (ADR 0124, 0127): its number display settings, and an
//! extend's echo of what its referent writes.

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// A point's, a circle's and a graph's number display settings: as
/// written, else the current core's defaults; `displayDigits` is 0 where
/// `displayDecimals` is written, and `displayDecimals` -Infinity where
/// `displayDigits` is (`numberDisplay.js`).
#[test]
fn a_graphical_objects_number_display_settings_read_back() {
    let doc = load(
        r#"<graph name="g"><shortDescription>G</shortDescription>
             <point name="P" displayDigits="5">(1,2)</point>
             <point name="Q" displayDecimals="4">(1,2)</point><point name="Z" padZeros>(1,2)</point>
             <circle name="c"/></graph>
           <p name="p">$P.displayDigits $P.displayDecimals $Q.displayDigits $Q.displayDecimals $Z.padZeros</p>
           <p name="d">$c.displayDigits $c.displayDecimals $c.padZeros $c.avoidScientificNotation $g.displayDigits</p>
           <p name="z">$c.displaySmallAsZero</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "5 -∞ 0 4 true");
    assert_eq!(text(&doc, "d"), "3 2 false false 3");
    assert_eq!(text(&doc, "z"), "1 * 10^(-14)");
}

/// An extend that writes none of an attribute echoes what its referent
/// writes, where the extend aliases the referent's props as a point's
/// does (ADR 0124 §5).
#[test]
fn an_extended_points_echo_is_its_referents() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription>
             <point name="P" displayDigits="5" layer="2">(1,2)</point>
             <point name="R" extend="$P"/><point name="S" extend="$P" layer="3"/></graph>
           <p name="p">$R.displayDigits $R.layer $S.layer</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "5 2 3");
}

/// A graphical object's label reads back as a point's does: its `<label>`
/// child, its attribute, its name with labelIsName, an extend's referent's
/// (INHERITANCE-1.9); and its points' dimension is two, as they are here.
#[test]
fn a_graphical_objects_label_and_dimension_read_back() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription>
        <circle name="c"><label>C</label></circle><polygon name="q" vertices="(0,0) (1,0) (0,1)"><label>Q</label></polygon>
        <angle name="a" labelIsName/><equilibriumLine name="e" stable="false"><label>E</label>y=1</equilibriumLine>
        <circle name="d" extend="$c"/><triangle name="t"/></graph>
        <p name="p">$c.label $q.label $a.label $e.label $d.label $e.stable</p>
        <p name="n">$q.numDimensions $t.numDimensions $e.numDimensions</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "C Q a E C false");
    assert_eq!(text(&doc, "n"), "2 2 2");
}

/// A text's anchor reads back, as an image's and a label's do: where it is
/// written, else (0, 0) (CORE-REQUESTS row 67).
#[test]
fn a_texts_anchor_reads_back() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription><text name="t1" anchor="(3,4)">One</text><text name="t2">Two</text></graph>
        <p name="p">$t1.anchor $t2.anchor</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "(3, 4) (0, 0)");
}

/// Whether a circle, an image or a label may be dragged reads back as
/// written, true by default, an extend's as its referent's.
#[test]
fn draggable_reads_back_where_it_is_honored() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription><circle name="c" draggable="false"/><circle name="d" extend="$c"/>
        <circle name="e"/><label name="la" anchor="(1,1)" draggable="$b">x</label></graph>
        <booleanInput name="b"><label>b</label></booleanInput><p name="p">$c.draggable $d.draggable $e.draggable $la.draggable</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "false false true false");
}

/// How a drag may move a polygon reads back as the current core gives it:
/// `rigid` makes it similar and not dilated, whatever is written of those.
#[test]
fn a_polygons_similarity_and_dilation_read_back() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription>
        <polygon name="a" vertices="(0,0) (1,0) (0,1)"/>
        <polygon name="b" vertices="(0,0) (1,0) (0,1)" preserveSimilarity allowDilation="false"/>
        <triangle name="c" rigid allowDilation/>
        <polyline name="d" vertices="(0,0) (1,0)" rigid="false" preserveSimilarity/></graph>
        <p name="p">$a.preserveSimilarity $a.allowDilation, $b.preserveSimilarity $b.allowDilation, $c.preserveSimilarity $c.allowDilation, $d.preserveSimilarity $d.allowDilation</p>"#,
    )
    .unwrap();
    // `allowDilation` beside `rigid` is ignored, a warning at it
    // (polygon.rigid, #5843).
    let said: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code.starts_with("cells-"))
        .map(|d| (d.code, d.attribute.as_deref()))
        .collect();
    assert_eq!(said, [("cells-attribute-ignored", Some("allowDilation"))]);
    assert_eq!(
        text(&doc, "p"),
        "false true, true false, true false, true true"
    );
}

/// A polygon's sides are as many as its vertices; a regular polygon's
/// radii read by either spelling.
#[test]
fn a_polygons_sides_and_radii_read_back() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription><polygon name="q" vertices="(0,0) (1,0) (1,1) (0,1)"/><triangle name="t"/><rectangle name="r"/>
        <regularPolygon name="g" numVertices="4" circumradius="2"/></graph>
        <p name="p">$q.numSides $t.numSides $r.numSides $g.circumRadius $g.inRadius $g.apothem</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "4 3 4 2 1.41 1.41");
}

/// A line's equation coefficients read by the current core's spelling.
#[test]
fn a_lines_coefficients_read_by_their_names() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription><line name="l" through="(0,0) (1,2)"/></graph>
        <p name="p">$l.coeffVar1 $l.coeffVar2 $l.coeff0</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "-2 1 0");
}

/// A parabola's parameter range reads as the current core gives it: the
/// whole line.
#[test]
fn a_parabolas_parameter_range_reads_back() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription><parabola name="q"/></graph>
        <p name="p">$q.parMin $q.parMax</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "-∞ ∞");
}

/// A value's anchor outside a graph is a constant nothing draws or drags:
/// not writable, a text's or an image's; in a graph it is.
#[test]
fn an_anchor_outside_a_graph_is_not_writable() {
    let doc = load(
        r#"<text name="out" anchor="(1,2)">x</text><image name="im" anchor="(1,2)" source="a.png"><shortDescription>d</shortDescription></image>
        <graph><shortDescription>G</shortDescription><text name="t" anchor="(1,2)">hi</text></graph>"#,
    )
    .unwrap();
    let w = |n: &str, p: &str| doc.is_writable_prop(doc.resolve_path(n).unwrap(), p);
    assert!(!w("out", "anchor") && !w("out", "anchorX") && !w("im", "anchor"));
    assert!(w("t", "anchor"));
}

/// A line's, a ray's, a circle's and a curve's `draggable` (ADR 0070):
/// read back as written, true by default, false where a container writes
/// it false; and the core API refuses a drag of one written false.
#[test]
fn a_line_ray_circle_or_curve_not_draggable_refuses_a_drag() {
    let doc = load(
        r#"<graph><shortDescription>G</shortDescription>
        <line name="l" through="(0,0) (1,1)" draggable="false"/><line name="m" through="(0,0) (1,2)"/>
        <ray name="r" endpoint="(0,0)" through="(1,1)" draggable="false"/>
        <circle name="c" draggable="false"/>
        <curve name="u" through="(0,0) (1,1) (2,0)" draggable="false"/>
        <equilibriumLine name="e" draggable="false">y=2</equilibriumLine>
        <equilibriumCurve name="q" through="(0,0) (1,1)" draggable="false"/></graph>
        <graph draggable="false"><shortDescription>H</shortDescription><line name="n" through="(0,0) (1,1)"/></graph>
        <p name="p">$l.draggable $m.draggable $r.draggable $c.draggable $u.draggable $e.draggable $q.draggable $n.draggable</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        text(&doc, "p"),
        "false true false false false false false false"
    );
    let refused = |name: &str, prop: &str| {
        let c = doc.resolve_path(name).unwrap();
        doc.is_drag_refused(c, prop, false, false)
    };
    assert!(refused("l", "x1"));
    assert!(!refused("m", "x1"));
    assert!(refused("r", "endpointX"));
    assert!(refused("c", "cx"));
    assert!(refused("n", "x1"));
}

/// A line's `text` and `latex` are its equation rounded as its display
/// settings ask, an extend's own settings over its referent's; a written
/// equation shows as written until a drag moves it, then as `0 = a x + b
/// y + c`, its coefficients those of the equation as written (a zero side
/// oriented to the other).
#[test]
fn a_lines_text_and_latex_are_its_equation_rounded() {
    let mut doc = load(
        r#"<graph><line name="l" equation="y = 2x+1" /></graph>
        <line name="e" equation="0=528.2340235234x + 2.235980242343224y+0.0486234234" />
        <line name="ldg4" displayDigits="4" extend="$e" />
        <line name="ldc3" displayDecimals="3" extend="$e" />
        <line name="ldc3dg4" displayDigits="4" displayDecimals="3" extend="$ldc3" />
        <line name="m" through="(1,2) (3,5)"/>
        <mathInput name="mi" prefill="y=3x"/><line name="k" equation="$mi" />
        <p name="tl">$l.text</p><p name="te">$e.text</p><p name="dg4">$ldg4.text</p>
        <p name="dc3">$ldc3.text</p><p name="both">$ldc3dg4.latex</p><p name="tm">$m.latex</p>
        <p name="tk">$k.text</p><p name="coeffs">$e.coeff0 $e.coeffVar2</p>"#,
    )
    .unwrap();
    let expect = [
        ("tl", "y = 2 x + 1"),
        ("te", "0 = 528.23 x + 2.24 y + 0.0486"),
        ("dg4", "0 = 528.2 x + 2.236 y + 0.04862"),
        ("dc3", "0 = 528.234 x + 2.236 y + 0.049"),
        ("both", "0 = 528.234 x + 2.236 y + 0.04862"),
        ("tm", "0 = -3 x + 2 y - 1"),
        ("tk", "y = 3 x"),
        ("coeffs", "0.0486 2.24"),
    ];
    for (p, want) in expect {
        assert_eq!(text(&doc, p), want, "{p}");
    }
    move_points(
        &mut doc,
        "l",
        &[("x1", "y1"), ("x2", "y2")],
        &[(1.0, 5.0), (2.0, 9.0)],
    );
    assert_eq!(text(&doc, "tl"), "0 = 4 x - y + 1");
    type_into(&mut doc, "mi", "y=-x+4");
    assert_eq!(text(&doc, "tk"), "y = -x + 4");
}

/// A value drawn at its anchor (a text, an `<m>`, a text input, a
/// boolean input): its `positionFromAnchor` from an input follows it in
/// the graph; its `draggable` from an input, or its own a bound input
/// sets, decides whether a drag moves it; and `fixLocation` holds its
/// anchor, not its value (INTERACTION-1.1, INHERITANCE-1.2).
#[test]
fn an_anchored_values_position_and_draggable_follow_inputs() {
    use cells_core::api::Element;
    use cells_core::view::{DisplayFlags, View};
    const SOURCE: &str = r#"<graph decorative>
             <text name="t" anchor="(1,3)" positionFromAnchor="$pos" draggable="$d" fixLocation="$fl">t</text>
             <text name="u">u</text>
             <textInput name="ti" anchor="(1,2)" positionFromAnchor="$pos"><label>A</label></textInput>
             <booleanInput name="bi" anchor="(1,2)" positionFromAnchor="$pos"><label>B</label></booleanInput>
             <m name="m" anchor="(1,2)" positionFromAnchor="$pos">x</m>
           </graph>
           <textInput name="pos" prefill="top"><label>P</label></textInput>
           <booleanInput name="d" prefill="true"><label>D</label></booleanInput>
           <booleanInput name="fl"><label>F</label></booleanInput>
           <booleanInput name="bd" bindValueTo="$u.draggable"><label>U</label></booleanInput>
           <p name="p">$t.draggable $u.draggable</p>"#;
    let mut doc = load(SOURCE).unwrap();
    let rendered = |doc: &cells_core::Document, name: &str, prop: &str| {
        let mut view = View::new(doc, DisplayFlags::default(), Default::default());
        let root = view.tree(doc);
        let c = doc.resolve_path(name).unwrap();
        match view.id_of(c).and_then(|id| root.elements.get(&id)) {
            Some(Element::Component {
                properties: data_props,
                ..
            }) => data_props.get(prop).cloned(),
            _ => None,
        }
    };
    for n in ["t", "ti", "bi", "m"] {
        assert_eq!(
            rendered(&doc, n, "positionFromAnchor"),
            Some("top".into()),
            "{n}"
        );
    }
    let id = doc.intern("lowerLeft");
    set(&mut doc, "pos", "value", id);
    for n in ["t", "ti", "bi", "m"] {
        assert_eq!(
            rendered(&doc, n, "positionFromAnchor"),
            Some("lowerleft".into()),
            "{n}"
        );
    }
    let movable = |doc: &cells_core::Document, n: &str| doc.movable(doc.resolve_path(n).unwrap());
    assert_eq!(text(&doc, "p"), "true true");
    assert!(movable(&doc, "t") && movable(&doc, "u"));
    set(&mut doc, "bd", "value", 0.0);
    set(&mut doc, "d", "value", 0.0);
    assert_eq!(text(&doc, "p"), "false false");
    assert!(!movable(&doc, "t") && !movable(&doc, "u"));
    assert_eq!(rendered(&doc, "u", "draggable"), Some(false.into()));
    set(&mut doc, "d", "value", 1.0);
    set(&mut doc, "fl", "value", 1.0);
    let moved = set(&mut doc, "t", "anchorX", 7.0);
    assert!(!moved.dropped.is_empty());
    assert_eq!(doc.value("t", "anchorX"), Some(1.0));
    set(&mut doc, "fl", "value", 0.0);
    set(&mut doc, "t", "anchorX", 7.0);
    assert_eq!(doc.value("t", "anchorX"), Some(7.0));
    // What a bound input set is saved, and restored.
    let saved = doc.save_state();
    let mut again = load(SOURCE).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(text(&again, "p"), "true false");
    assert!(!movable(&again, "u"));
}

/// `fixLocation` holds where a text is drawn: its anchor and its position
/// against it, a request through a bound input refused while it holds
/// (INHERITANCE-1.2).
#[test]
fn fix_location_holds_a_texts_position_from_its_anchor() {
    let mut doc = load(
        r#"<graph decorative><text name="u" anchor="(5,5)" positionFromAnchor="left" fixLocation="$fl">u</text></graph>
           <booleanInput name="fl" prefill="true"><label>F</label></booleanInput>
           <textInput name="bpos" bindValueTo="$u.positionFromAnchor"><label>P</label></textInput>
           <p name="p">$u.positionFromAnchor</p>"#,
    )
    .unwrap();
    let right = doc.intern("right");
    set(&mut doc, "bpos", "value", right);
    assert_eq!(text(&doc, "p"), "left");
    set(&mut doc, "fl", "value", 0.0);
    set(&mut doc, "bpos", "value", right);
    assert_eq!(text(&doc, "p"), "right");
}

/// A point held by `fixLocation` holds where its `<label>` is drawn, not
/// what it says: an input bound to the label still changes it
/// (INHERITANCE-2.1).
#[test]
fn a_held_points_label_takes_a_change() {
    let mut doc = load(
        r#"<graph decorative><point name="P" fixLocation><label>A</label>(1,2)</point></graph><textInput name="ti">$P.label</textInput>"#,
    )
    .unwrap();
    let id = doc.intern("B");
    set(&mut doc, "ti", "value", id);
    assert_eq!(text(&doc, "ti"), "B");
}

/// A value drawn at its anchor whose `draggable` a bound input sets
/// refuses a drag while it is false (ADR 0120).
#[test]
fn an_anchored_values_draggable_from_an_input_refuses_a_drag() {
    let mut doc = load(
        r#"<graph decorative><m name="m" anchor="(1,2)">x</m></graph><booleanInput name="bmd" bindValueTo="$m.draggable"><label>a</label></booleanInput>"#,
    )
    .unwrap();
    let c = doc.resolve_path("m").unwrap();
    assert!(!doc.is_drag_refused(c, "anchor", false, true));
    set(&mut doc, "bmd", "value", 0.0);
    assert!(doc.is_drag_refused(c, "anchor", false, true));
    assert!(!doc.movable(c));
}

/// One whose `draggable` is written as `false` refuses a drag too, and a copy
/// of it, though its flag has no cell.
#[test]
fn an_anchored_value_written_as_not_draggable_refuses_a_drag() {
    let doc = load(
        r#"<graph decorative><number name="n" anchor="(1,2)" draggable="false">3</number><number name="c" extend="$n"/><math name="m" anchor="(1,2)">x</math></graph>"#,
    )
    .unwrap();
    for (name, refused) in [("n", true), ("c", true), ("m", false)] {
        let c = doc.resolve_path(name).unwrap();
        assert_eq!(
            doc.is_drag_refused(c, "anchor", false, true),
            refused,
            "{name}"
        );
        assert_eq!(doc.movable(c), !refused, "{name}");
    }
}

/// Where a value sits against its anchor, not written, is a value of its
/// own, centered to start, which a bound input writes and a reload keeps
/// (#4237).
#[test]
fn an_anchored_values_position_unwritten_is_written_by_a_bound_input() {
    let src = r#"<graph decorative><m name="m">x</m><math name="k">y</math><md name="d"><mrow>w</mrow></md><me name="e" extend="$z"/><me name="z">z</me></graph>
        <textInput name="pm" bindValueTo="$m.positionFromAnchor"><label>a</label></textInput>
        <textInput name="pk" bindValueTo="$k.positionFromAnchor"><label>a</label></textInput>
        <textInput name="pd" bindValueTo="$d.positionFromAnchor"><label>a</label></textInput>
        <textInput name="pe" bindValueTo="$e.positionFromAnchor"><label>a</label></textInput>
        <p name="p">$m.positionFromAnchor $k.positionFromAnchor $d.positionFromAnchor $e.positionFromAnchor $z.positionFromAnchor</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "center center center center center");
    for (input, at) in [
        ("pm", "top"),
        ("pk", "left"),
        ("pd", "lowerRight"),
        ("pe", "right"),
    ] {
        let id = doc.intern(at);
        set(&mut doc, input, "value", id);
    }
    assert_eq!(text(&doc, "p"), "top left lowerRight right right");
    let state = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(text(&again, "p"), "top left lowerRight right right");
}

/// An extend and a copy of a graph have its `fixAxes`, a condition's too:
/// the value, and what it holds (REFERENCES-1.5, INHERITANCE-1.7, #4067).
#[test]
fn an_extend_or_a_copy_of_a_graph_has_its_fix_axes() {
    let load = |fix: &str| {
        load(&format!(
            r#"<booleanInput name="b"/><graph name="g" {fix}/><graph name="x" extend="$g"/><graph name="c" copy="$g"/><graph name="xc" extend="$c"/><graph name="own" copy="$g" fixAxes="false"/><p>$x.fixAxes $c.fixAxes</p>"#
        ))
        .unwrap()
    };
    let check = |doc: &cells_core::Document, name: &str, on: bool| {
        let c = doc.resolve_path(name).unwrap();
        let cell = |p: &str| doc.prop_cells(c, p).unwrap()[0];
        assert_eq!(
            doc.cells[cell("fixAxes").index()],
            f64::from(u8::from(on)),
            "{name}"
        );
        assert_eq!(doc.is_held(cell("xMin")), on, "{name} held");
    };
    for (fix, before, after) in [
        ("fixAxes", true, true),
        (r#"fixAxes="$b""#, false, true),
        (r#"fixAxes="not $b""#, true, false),
        ("", false, false),
    ] {
        let mut doc = load(fix);
        for on in [before, after] {
            for name in ["g", "x", "c", "xc"] {
                check(&doc, name, on);
            }
            check(&doc, "own", false);
            set(&mut doc, "b", "value", 1.0);
        }
    }
}

/// A grid is split as a list is: at its commas where it has one outside
/// brackets, the spaces inside an entry its own (LISTS-1.6, #4069).
#[test]
fn a_grid_is_split_at_its_commas() {
    let doc = load(
        r#"<mathInput name="a" prefill="2"/><graph name="g1" grid="1,2"/><graph name="g2" grid="pi / 2, 1"/><graph name="g3" grid="2 $a, $a + 1"/><graph name="g4" grid="(1 + 2) 3"/>
           <graph name="n1" grid="1,,2"/><graph name="n2" grid="1,"/><graph name="n3" grid="$a,"/>"#,
    )
    .unwrap();
    let spacings = |name: &str| {
        let c = doc.resolve_path(name).unwrap();
        ["xGridSpacing", "yGridSpacing"]
            .map(|p| doc.cells[doc.prop_cells(c, p).unwrap()[0].index()])
    };
    assert_eq!(spacings("g1"), [1.0, 2.0]);
    assert_eq!(spacings("g2"), [std::f64::consts::FRAC_PI_2, 1.0]);
    assert_eq!(spacings("g3"), [4.0, 3.0]);
    assert_eq!(spacings("g4"), [3.0, 3.0]);
    for name in ["n1", "n2", "n3"] {
        assert!(spacings(name)[0].is_nan(), "{name}");
    }
}

/// Where a value is from its anchor, not written, is held as its anchor is
/// (INHERITANCE-1.1, 1.2, #4237): `fixLocation` or `fixed` refuses a bound
/// input's change of it.
#[test]
fn a_held_values_position_takes_no_change() {
    for hold in ["fixLocation", "fixed"] {
        let mut doc = load(&format!(
            r#"<graph decorative><m name="m">x</m></graph><booleanInput name="b" bindValueTo="$m.{hold}"><label>a</label></booleanInput>
            <textInput name="pm" bindValueTo="$m.positionFromAnchor"><label>a</label></textInput><p name="p">$m.positionFromAnchor</p>"#
        ))
        .unwrap();
        let put = |doc: &mut cells_core::Document, at: &str| {
            let id = doc.intern(at);
            set(doc, "pm", "value", id);
            text(doc, "p")
        };
        assert_eq!(put(&mut doc, "top"), "top", "{hold}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(put(&mut doc, "left"), "top", "{hold}");
        set(&mut doc, "b", "value", 0.0);
        if hold == "fixLocation" {
            assert_eq!(put(&mut doc, "left"), "left");
        }
    }
}

/// A disabled input or button takes nothing a reader enters and doesn't
/// act, but is still dragged in its graph, its anchor written back to the
/// value it is read from (INHERITANCE-1.4, #4153, #4110).
#[test]
fn a_disabled_input_or_button_is_dragged() {
    for (tag, more) in [
        ("textInput", ""),
        ("booleanInput", ""),
        ("mathInput", ""),
        ("updateValue", r#" target="$n" newValue="2""#),
    ] {
        let mut doc = load(&format!(
            r#"<number name="n">1</number><graph decorative><{tag} name="w" anchor="$a" disabled{more}><label>w</label></{tag}></graph><mathInput name="a" prefill="(1,3)"><label>a</label></mathInput>"#
        ))
        .unwrap();
        let w = doc.resolve_path("w").unwrap();
        assert!(doc.comp_disabled(w), "{tag}");
        let to = |doc: &cells_core::Document| {
            [
                common::req(doc, "w", "anchorX", -2.0),
                common::req(doc, "w", "anchorY", 4.0),
            ]
        };
        let ask = to(&doc);
        assert!(doc.request_from(w, &ask).dropped.is_empty(), "{tag}");
        assert_eq!(text(&doc, "a"), "(-2, 4)", "{tag}");
    }
    let mut doc = load(
        r#"<graph decorative><booleanInput name="w" disabled><label>w</label></booleanInput></graph>"#,
    )
    .unwrap();
    let w = doc.resolve_path("w").unwrap();
    let ask = [common::req(&doc, "w", "value", 1.0)];
    assert_eq!(doc.request_from(w, &ask).dropped.len(), 1);
}

/// A graph's on/off settings take a change through a bound input, in a
/// copy too, and are kept by a saved state; its layout takes none
/// (ATTRIBUTES-2.1, #4076).
#[test]
fn a_graphs_settings_take_a_bound_inputs_change() {
    const SETTINGS: [&str; 7] = [
        "displayXAxis",
        "displayYAxis",
        "displayXAxisTickLabels",
        "displayXAxisTicks",
        "showBorder",
        "showNavigation",
        "fixAxes",
    ];
    let inputs: String = (SETTINGS.iter().enumerate())
        .map(|(i, s)| format!(r#"<booleanInput name="b{i}" bindValueTo="$g.{s}"/>"#))
        .collect();
    let src = format!(
        r#"<graph name="g" displayYAxis="true"/><graph name="x" extend="$g"/>{inputs}
        <mathInput name="lo" bindValueTo="$g.xMin"/>
        <textInput name="ts" bindValueTo="$g.size"/>
        <mathInput name="mw" bindValueTo="$g.width"/>
        <mathInput name="ma" bindValueTo="$g.aspectRatio"/>
        <p name="p">$g.size $g.width $g.aspectRatio</p>"#
    );
    let mut d = load(&src).unwrap();
    let all = |d: &cells_core::Document, n: &str| SETTINGS.map(|s| d.value(n, s).unwrap());
    assert_eq!(all(&d, "g"), [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0]);
    set(&mut d, "lo", "value", -5.0);
    assert_eq!(d.value("g", "xmin"), Some(-5.0));
    // Held by `fixAxes`, a graph's bounds take no change; its settings do,
    // `fixAxes` itself among them.
    set(&mut d, "b6", "value", 1.0);
    set(&mut d, "lo", "value", -7.0);
    assert_eq!(d.value("g", "xmin"), Some(-5.0));
    for i in 0..6 {
        set(&mut d, &format!("b{i}"), "value", 0.0);
    }
    let off = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    assert_eq!(all(&d, "g"), off);
    assert_eq!(all(&d, "x"), off);
    let large = d.intern("large");
    set(&mut d, "ts", "value", large);
    set(&mut d, "mw", "value", 700.0);
    set(&mut d, "ma", "value", 2.0);
    assert_eq!(text(&d, "p"), "medium 425px 1");
    let state = d.save_state();
    let mut again = load(&src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(all(&again, "g"), off);
    set(&mut d, "b6", "value", 0.0);
    set(&mut d, "lo", "value", -7.0);
    assert_eq!(d.value("g", "xmin"), Some(-7.0));
}

/// A `fixed` button keeps its `disabled` as an input does, and still acts;
/// one held by `fixLocation` alone may change it (INHERITANCE-1.1, 1.2,
/// 1.4, #4252).
#[test]
fn a_fixed_buttons_disabled_holds() {
    let buttons = [
        r#"<updateValue name="b" target="$n" newValue="$n+1" HOLD/>"#,
        r#"<callAction name="b" target="$b2" actionName="updateValue" HOLD/><updateValue name="b2" target="$n" newValue="$n+1"/>"#,
        r#"<triggerSet name="b" HOLD><updateValue target="$n" newValue="$n+1"/></triggerSet>"#,
    ];
    for button in buttons {
        for (hold, disabled) in [("fixed", 0.0), ("fixLocation", 1.0), ("", 1.0)] {
            let button = button.replace("HOLD", hold);
            let mut doc = load(&format!(
                r#"<number name="n">1</number><graph>{button}</graph><booleanInput name="d" bindValueTo="$b.disabled"/>"#
            ))
            .unwrap();
            set(&mut doc, "d", "value", 1.0);
            assert_eq!(doc.value("b", "disabled"), Some(disabled), "{button}");
        }
    }
    let mut doc = load(
        r#"<number name="n">1</number><updateValue name="b" target="$n" newValue="$n+1" fixed/>"#,
    )
    .unwrap();
    let b = doc.resolve_path("b").unwrap();
    doc.act(b, "updateValue", &[]);
    assert_eq!(doc.value("n", "value"), Some(2.0));
}

/// An input in a graph that may not be dragged still takes an entry: its
/// `draggable` holds where it is, not its value.
#[test]
fn an_input_that_may_not_be_dragged_takes_an_entry() {
    let doc = load(
        r#"<graph decorative><mathInput name="mi" draggable="false"/><textInput name="ti" draggable="false"/></graph>"#,
    )
    .unwrap();
    for name in ["mi", "ti"] {
        let c = doc.resolve_path(name).unwrap();
        assert!(doc.is_drag_refused(c, "anchor", false, true), "{name}");
        assert!(!doc.is_drag_refused(c, "value", false, true), "{name}");
    }
}
