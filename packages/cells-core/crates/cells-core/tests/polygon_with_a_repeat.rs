//! A polygon's or a polyline's vertices holding a repeat whose count
//! follows a value, beside other points (#4852): the shape is over the
//! repeat's points with the others before and after them (ADR 0075,
//! amended). Elsewhere (a curve's `through`) such a repeat beside points
//! is refused, naming why, not read as one point.

mod common;

use cells_core::testing::test_utils::load;

const REPEAT: &str = r#"<math name="n">2</math><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence>"#;

fn errors(shape: &str) -> Vec<(&'static str, String)> {
    let doc = load(&format!(
        "<graph><shortDescription>g</shortDescription>{REPEAT}{shape}</graph>"
    ))
    .unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| (d.code, d.message.clone()))
        .collect()
}

#[test]
fn a_shape_takes_points_before_and_after_a_repeat_a_value_counts() {
    for shape in [
        r#"<polygon name="pg" vertices="$r (0,6)"/>"#,
        r#"<polyline name="pg" vertices="(2,5) (0,6) $r"/>"#,
        r#"<polygon name="pg" vertices="($n,5) (0,6) $r (1,1)"/>"#,
    ] {
        assert!(errors(shape).is_empty(), "{shape}: {:?}", errors(shape));
    }
}

#[test]
fn elsewhere_a_repeat_a_value_counts_beside_points_is_refused_naming_why() {
    // A curve takes one after its other points (#5262), not before them.
    let errors = errors(r#"<curve name="c" through="$r (2,5)"/>"#);
    assert!(
        matches!(&errors[..], [("cells-unsupported", m)] if m.contains("a repeat whose count a value gives")),
        "{errors:?}"
    );
}

#[test]
fn alone_or_with_a_fixed_count_it_loads() {
    assert!(errors(r#"<polygon name="pg" vertices="$r"/>"#).is_empty());
    let fixed = r#"<repeatForSequence name="f" from="1" to="2" valueName="w"><point>($w,1)</point></repeatForSequence><polygon name="q" vertices="(2,5) (0,6) $f"/>"#;
    assert!(errors(fixed).is_empty());
}

/// A copied graph holding several such shapes, of several points an
/// iteration: each vertex the copy's own point's, through a reload.
#[test]
fn a_copied_graph_holds_several_and_keeps_what_moves() {
    const SRC: &str = r#"<math name="n">2</math><graph name="g"><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point><point>($v,1)</point></repeatForSequence>
        <polyline name="a" vertices="(5,5) $r"/><polygon name="b" vertices="$r (6,6)"/></graph><graph name="h" copy="$g"/>
        <p name="p">$a.vertices[3] $b.vertices[2] $h.a.vertices[1] $h.a.vertices[3] $h.b.vertices[2] $h.b.vertices[5]</p>
        <updateValue name="u" target="$h.a.vertices[3].y" newValue="7"/><updateValue name="w" target="$h.b.vertices[5].x" newValue="8"/>"#;
    let mut doc = load(SRC).unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(shown(&doc), "(1, 1) (1, 1) (5, 5) (1, 1) (1, 1) (6, 6)");
    for button in ["u", "w"] {
        let c = doc.resolve_path(button).unwrap();
        doc.act(c, "updateValue", &[]);
    }
    let moved = "(1, 1) (1, 1) (5, 5) (1, 7) (1, 7) (8, 6)";
    assert_eq!(shown(&doc), moved);
    let saved = doc.save_state();
    let mut doc = load(SRC).unwrap();
    doc.restore_state(&saved).unwrap();
    assert_eq!(shown(&doc), moved);
}

/// A shape over a repeat's points holds a `<label>` of its own, which is
/// no vertex: it loads, and its label, mean and vertices read right.
#[test]
fn a_label_written_in_a_shape_over_a_repeat_is_no_vertex() {
    let doc = load(&format!(
        r#"<graph><shortDescription>g</shortDescription>{REPEAT}<polygon name="g" vertices="$r (0,6)"><label>P<m>$n</m></label></polygon><polyline name="h" vertices="$r" labelIsName/></graph>
        <graph copy="$g" name="k"/><p name="p">$g.label $h.label $g.center $g.vertices</p>"#
    ))
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "P\\(2\\) h (1, 2) (1, 0), (2, 0), (0, 6)"
    );
}

/// Its reflect action moves the points it can, rigid or not, while its
/// `allowReflection` lets it, which an extend of it follows.
#[test]
fn a_shape_over_a_repeat_is_reflected_while_it_may_be() {
    for rigid in ["", "rigid"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="true"/><graph><shortDescription>g</shortDescription>{REPEAT}
            <polygon name="g" vertices="$r (0,6) (5,1)" allowReflection="$b" draggable="$b" {rigid}/><polygon name="h" extend="$g"/></graph>
            <p name="p">$g.vertices[3] $g.vertices[4]</p><p name="q">$g.allowReflection $g.draggable $h.allowReflection $h.draggable</p>
            <callAction name="c" target="$g" actionName="reflectPolygon"/>"#
        ))
        .unwrap();
        let shown = |doc: &cells_core::Document, p| doc.rendered_text(doc.resolve_path(p).unwrap());
        assert_eq!(shown(&doc, "p"), "(0, 6) (5, 1)");
        assert_eq!(shown(&doc, "q"), "true true true true");
        let c = doc.resolve_path("c").unwrap();
        doc.act(c, "callAction", &[]);
        assert_eq!(shown(&doc, "p"), "(4, 6) (-1, 1)", "{rigid}");
        common::set(&mut doc, "b", "value", 0.0);
        assert_eq!(shown(&doc, "q"), "false false false false");
        doc.act(c, "callAction", &[]);
        assert_eq!(shown(&doc, "p"), "(4, 6) (-1, 1)", "{rigid}");
    }
}
