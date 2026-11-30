//! `fixed` and `fixLocation` as values (ADR 0087): a 0/1 prop of every
//! type, a constant when the source decides it, a value a bound input may
//! write when nothing gives it; the hold reads it. And a point constrained
//! to a `<curve>`: ridden when the curve is a function's graph, refused
//! when it is parametric or a spline.

mod common;
use common::*;

use cells_core::Document;
use cells_core::testing::test_utils::load_unpruned;

/// How many requests on `name.prop` were dropped.
fn dropped(doc: &mut Document, name: &str, prop: &str, value: f64) -> usize {
    set(doc, name, prop, value).dropped.len()
}

/// Each flag is its own attribute, else the nearest container's, else a
/// copy's referent's, else 0.
#[test]
fn the_flags_are_values() {
    let doc = load_unpruned(
        r#"<graph fixed><point name="A">(1,2)</point></graph>
           <graph><point name="B" fixLocation>(3,4)</point><point name="C" extend="$A"/>
             <point name="D">(0,0)</point></graph>
           <group fixed><math name="m">x</math><math name="n" fixed="false">y</math></group>
           <p name="p" fixed>a</p>"#,
    )
    .unwrap();
    for (name, fixed, fix_location) in [
        ("A", 1.0, 0.0),
        ("B", 0.0, 1.0),
        ("C", 1.0, 0.0),
        ("D", 0.0, 0.0),
        ("m", 1.0, 0.0),
        ("n", 0.0, 0.0),
        ("p", 1.0, 0.0),
    ] {
        assert_eq!(v(&doc, name, "fixed"), fixed, "{name}.fixed");
        assert_eq!(
            v(&doc, name, "fixLocation"),
            fix_location,
            "{name}.fixLocation"
        );
    }
}

/// A component inside a copied one takes what the copy sets, its
/// original's only where the copy sets nothing.
#[test]
fn a_component_inside_a_copy_takes_the_copys_flag() {
    let doc = load_unpruned(
        r#"<graph><group name="g"><point name="A">(1,2)</point></group></graph>
           <graph><group extend="$g" fixed name="g2"/></graph>
           <graph><group extend="$g2" fixed="false" name="g3"/></graph>
           <graph><group extend="$g2" name="g4"/></graph>"#,
    )
    .unwrap();
    for (name, fixed) in [("g.A", 0.0), ("g2.A", 1.0), ("g3.A", 0.0), ("g4.A", 1.0)] {
        assert_eq!(v(&doc, name, "fixed"), fixed, "{name}");
    }
}

/// A flag nothing gives is a value a bound input writes, and the hold
/// reads it: `fixLocation` holds a point's location but not its settings,
/// `fixed` holds every cell but itself, so what fixed it can release it.
#[test]
fn a_bound_input_writes_the_flags_and_the_hold_reads_them() {
    let mut doc = load_unpruned(
        r#"<graph><point name="P">(1,2)</point></graph>
           <booleanInput name="fl" bindValueTo="$P.fixLocation"/>
           <booleanInput name="fx" bindValueTo="$P.fixed"/>
           <booleanInput name="dg" bindValueTo="$P.draggable"/>"#,
    )
    .unwrap();
    assert_eq!(dropped(&mut doc, "P", "x", 3.0), 0);
    assert_eq!(v(&doc, "P", "x"), 3.0);

    assert_eq!(dropped(&mut doc, "fl", "value", 1.0), 0);
    assert_eq!(v(&doc, "P", "fixLocation"), 1.0);
    assert_eq!(dropped(&mut doc, "P", "x", 5.0), 1);
    assert_eq!(v(&doc, "P", "x"), 3.0);
    // A setting beside the location.
    assert_eq!(dropped(&mut doc, "dg", "value", 0.0), 0);
    assert_eq!(v(&doc, "P", "draggable"), 0.0);

    assert_eq!(dropped(&mut doc, "fx", "value", 1.0), 0);
    assert_eq!(v(&doc, "P", "fixed"), 1.0);
    assert_eq!(dropped(&mut doc, "fl", "value", 0.0), 1);
    assert_eq!(dropped(&mut doc, "dg", "value", 1.0), 1);
    assert_eq!(
        (v(&doc, "P", "fixLocation"), v(&doc, "P", "draggable")),
        (1.0, 0.0)
    );
    // `fixed` does not hold itself.
    assert_eq!(dropped(&mut doc, "fx", "value", 0.0), 0);
    assert_eq!(v(&doc, "P", "fixed"), 0.0);
    assert_eq!(dropped(&mut doc, "fl", "value", 0.0), 0);
    assert_eq!(dropped(&mut doc, "P", "x", 5.0), 0);
    assert_eq!(v(&doc, "P", "x"), 5.0);
}

/// An `<updateValue>` writes a flag nothing gives, as a bound input does.
#[test]
fn an_update_value_writes_a_flag() {
    let mut doc = load_unpruned(
        r#"<graph><point name="A">(1,2)</point></graph>
           <updateValue name="u" target="$A.fixed" newValue="true" type="boolean"/>"#,
    )
    .unwrap();
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "trigger", &[]);
    assert_eq!(v(&doc, "A", "fixed"), 1.0);
    assert_eq!(dropped(&mut doc, "A", "x", 5.0), 1);
}

/// A flag given by a reference is that value, and holds while it is set,
/// as before (ADR 0022).
#[test]
fn a_flag_given_by_a_reference_is_its_value() {
    let mut doc = load_unpruned(
        r#"<booleanInput name="b" prefill="true"/>
           <graph><point name="P" fixed="$b">(1,2)</point></graph>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "P", "fixed"), 1.0);
    assert_eq!(dropped(&mut doc, "P", "x", 5.0), 1);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(v(&doc, "P", "fixed"), 0.0);
    assert_eq!(dropped(&mut doc, "P", "x", 5.0), 0);
}

/// A document that names no flag in a reference has no flag it can write:
/// each is a constant, and an unheld element holds nothing.
#[test]
fn a_flag_no_reference_names_is_a_constant() {
    let doc = load_unpruned(r#"<graph><point name="P">(1,2)</point></graph>"#).unwrap();
    for flag in ["fixed", "fixLocation"] {
        assert!(doc.is_const(doc.cell("P", flag).unwrap()), "{flag}");
    }
}

/// A point constrained to a curve that is a function's graph rides it, as
/// it rides the function's.
#[test]
fn a_point_rides_a_curve_that_is_a_functions_graph() {
    for curve in [
        r#"<curve name="c"><function variables="u">u^2</function></curve>"#,
        r#"<curve name="c">x^2</curve>"#,
    ] {
        let mut doc = load_unpruned(&format!(
            r#"<graph>{curve}<point name="P" x="3" y="5"><constrainTo>$c</constrainTo></point></graph>"#
        ))
        .unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind != cells_core::DiagnosticKind::Accessibility)
            .collect();
        assert!(errors.is_empty(), "{curve}: {errors:?}");
        assert_eq!(
            (v(&doc, "P", "x"), v(&doc, "P", "y")),
            (3.0, 9.0),
            "{curve}"
        );
        set(&mut doc, "P", "x", -2.0);
        assert_eq!(
            (v(&doc, "P", "x"), v(&doc, "P", "y")),
            (-2.0, 4.0),
            "{curve}"
        );
    }
}

/// A function's graph's domain holds a point riding it.
#[test]
fn a_point_riding_a_curve_stays_in_its_functions_domain() {
    let mut doc = load_unpruned(
        r#"<graph><curve name="c"><function domain="[0,2]">x^2</function></curve>
           <point name="P" x="1" y="5"><constrainTo>$c</constrainTo></point></graph>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "c", "domainMax"), 2.0);
    set(&mut doc, "P", "x", 5.0);
    assert_eq!((v(&doc, "P", "x"), v(&doc, "P", "y")), (2.0, 4.0));
}

/// A parametric curve and a spline are no target: the point is refused
/// where it is written.
#[test]
fn a_point_constrained_to_a_parametric_curve_or_a_spline_is_refused() {
    for (curve, says) in [
        (
            r#"<curve name="c">(t, t^2)</curve>"#,
            "constrainTo a parametric <curve>",
        ),
        (
            r#"<curve name="c"><function>(t, t^2)</function></curve>"#,
            "constrainTo a parametric <curve>",
        ),
        (
            r#"<curve name="c" through="(1,2) (3,4)"/>"#,
            "constrainTo a <curve> through points",
        ),
    ] {
        let doc = load_unpruned(&format!(
            r#"<graph>{curve}<point name="P" x="3" y="5"><constrainTo>$c</constrainTo></point></graph>"#
        ))
        .unwrap();
        let found = doc.diagnostics().iter().find(|d| d.message.contains(says));
        assert!(
            found.is_some_and(|d| d.node.is_some()),
            "{curve}: {:?}",
            doc.diagnostics()
        );
    }
}

/// An extend of itself reads its own flags through a ring of aliases,
/// which the hold follows no further than the ring: it loads.
#[test]
fn an_extend_of_itself_loads() {
    for doc in [
        r#"<mathList name="a" extend="$a">1</mathList>"#,
        r#"<point name="P" extend="$P"/><booleanInput bindValueTo="$P.fixed"/>"#,
    ] {
        let _ = cells_core::testing::test_utils::load(doc);
    }
}
