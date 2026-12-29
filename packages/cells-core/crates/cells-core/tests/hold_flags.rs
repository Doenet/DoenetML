//! `fixed` and `fixLocation` as values (ADR 0087): a 0/1 prop of every
//! type, a constant when the source decides it, a value a bound input may
//! write when nothing gives it; the hold reads it.

mod common;
use common::*;

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};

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

/// A component inside an extend takes what the extend sets, and is fixed
/// while its original is, whatever the extend writes (INHERITANCE-1.6).
#[test]
fn a_component_inside_a_copy_takes_the_copys_flag() {
    let doc = load_unpruned(
        r#"<graph><group name="g"><point name="A">(1,2)</point></group></graph>
           <graph><group extend="$g" fixed name="g2"/></graph>
           <graph><group extend="$g2" fixed="false" name="g3"/></graph>
           <graph><group extend="$g2" name="g4"/></graph>"#,
    )
    .unwrap();
    for (name, fixed) in [("g.A", 0.0), ("g2.A", 1.0), ("g3.A", 1.0), ("g4.A", 1.0)] {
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

/// An extend of itself reads its own flags through a ring of aliases,
/// which the hold follows no further than the ring: it loads.
#[test]
fn an_extend_of_itself_loads() {
    for doc in [
        r#"<list name="a" extend="$a">1</list>"#,
        r#"<point name="P" extend="$P"/><booleanInput bindValueTo="$P.fixed"/>"#,
    ] {
        let _ = cells_core::testing::test_utils::load(doc);
    }
}

/// `false` written on an extend can't unfix a source fixed in place
/// (INHERITANCE-1.6); on a copy it decides (INHERITANCE-1.7). No reference
/// names the flags, so each is a literal: a named one is a value of its
/// own, which decides (ATTRIBUTES-2.4).
#[test]
fn false_on_an_extend_cannot_unfix_its_source() {
    let mut doc = load_unpruned(
        r#"<graph><point name="F" fixLocation>(5,6)</point><point name="G" fixed>(1,1)</point></graph>
           <graph><point name="XF" extend="$F" fixLocation="false"/><point name="CF" copy="$F" fixLocation="false"/>
           <point name="XG" extend="$G" fixed="false"/></graph>"#,
    )
    .unwrap();
    assert_eq!(dropped(&mut doc, "XF", "x", 3.0), 1);
    assert_eq!(dropped(&mut doc, "CF", "x", 3.0), 0);
    assert_eq!(dropped(&mut doc, "XG", "x", 3.0), 1);
}

/// A shape's drag flags read as booleans, as they are (#3320).
#[test]
fn drag_flags_read_as_booleans() {
    let doc = cells_core::testing::test_utils::load(
        r#"<graph><point name="P">(1,2)</point><point name="Q" draggable="false">(1,2)</point>
           <vector name="v" headDraggable="false"/></graph>
           <p name="p">$P.draggable $Q.draggable $v.headDraggable $v.tailDraggable $P.constraintUsed</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "true false false true false");
}

/// A `fixed` written on the element or its container is a value a bound
/// input writes, where a reference names it (INHERITANCE-1.1,
/// INHERITANCE-1.5): unchecked, the point drags, and the change is the
/// item's own, beating its container.
#[test]
fn a_written_fixed_takes_a_change_where_it_is_named() {
    for src in [
        r#"<graph><point name="P" fixed>(1,2)</point></graph>
           <booleanInput name="b" bindValueTo="$P.fixed"/>"#,
        r#"<graph fixed><point name="P">(1,2)</point></graph>
           <booleanInput name="b" bindValueTo="$P.fixed"/>"#,
    ] {
        let mut doc = load_unpruned(src).unwrap();
        assert_eq!(v(&doc, "P", "fixed"), 1.0, "{src}");
        assert_eq!(dropped(&mut doc, "P", "x", 3.0), 1, "{src}");
        assert_eq!(dropped(&mut doc, "b", "value", 0.0), 0, "{src}");
        assert_eq!(v(&doc, "P", "fixed"), 0.0, "{src}");
        assert_eq!(dropped(&mut doc, "P", "x", 3.0), 0, "{src}");
        assert_eq!(v(&doc, "P", "x"), 3.0, "{src}");
    }
}

/// A `<case>`'s flags hold what it holds, as a container's do; on a
/// constraint, which nothing writes through, they are accepted and hold
/// nothing, as in the current core.
#[test]
fn a_cases_flags_hold_its_content_and_a_constraints_are_accepted() {
    let doc = load_unpruned(
        r#"<conditionalContent><case condition="true" fixed><math name="m">x</math></case></conditionalContent>
           <conditionalContent><case condition="false" fixLocation><math name="n">x</math></case><else fixed="false"><math name="k">y</math></else></conditionalContent>
           <conditionalContent fixed><case condition="true"><math name="j">x</math></case></conditionalContent>
           <conditionalContent><case condition="true" fixed/></conditionalContent>
           <graph><point name="P">(1,2)<constrainToGrid fixed fixLocation/></point></graph>"#,
    )
    .unwrap();
    for (name, fixed, fix_location) in [
        ("m", 1.0, 0.0),
        ("n", 0.0, 1.0),
        ("k", 0.0, 0.0),
        ("j", 1.0, 0.0),
        ("P", 0.0, 0.0),
    ] {
        assert_eq!(v(&doc, name, "fixed"), fixed, "{name}.fixed");
        assert_eq!(
            v(&doc, name, "fixLocation"),
            fix_location,
            "{name}.fixLocation"
        );
    }
}

/// A parabola's coefficients are its location (INHERITANCE-2.1): with
/// `fixLocation` an input bound to one is refused, warned at the input as
/// with `fixed` (INHERITANCE-1.2, INTERACTION-1.1, #4959).
#[test]
fn fix_location_holds_a_parabola_s_coefficients() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<graph><parabola name="q" through="(0,0)" fixLocation/><parabola name="r" through="(0,0)" fixed/></graph>
<mathInput name="mi" bindValueTo="$q.c"/><mathInput name="mf" bindValueTo="$r.c"/>
<p name="o">$q.equation|$r.equation</p>"#,
    )
    .unwrap();
    let lands_nowhere = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-request-lands-nowhere")
        .count();
    assert_eq!(lands_nowhere, 2);
    type_into(&mut doc, "mi", "3");
    assert_eq!(text(&doc, "o"), "y = x²|y = x²");
}

/// A graphical's `disabled` is a flag of its own (ADR 0122, addendum): no
/// attribute writes it (INHERITANCE-1.4), an input bound to it sets it, and
/// `fixed` holds it as it holds the rest of the graphical. It stops
/// nothing: a disabled point is still dragged.
#[test]
fn a_graphical_s_disabled_is_held_and_stops_nothing() {
    let src = |fixed: &str| {
        format!(
            r#"<graph><image name="u" anchor="(5,5)" fixed="$f" source="x.png" decorative/><point name="P">(1,2)</point></graph>
            <booleanInput name="f" prefill="{fixed}"/><booleanInput name="bdis" bindValueTo="$u.disabled"/><booleanInput name="pdis" bindValueTo="$P.disabled"/>
            <p name="q">$u.disabled $P.disabled</p>"#
        )
    };
    let mut doc = load(&src("false")).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-request-lands-nowhere")
    );
    set(&mut doc, "bdis", "value", 1.0);
    set(&mut doc, "pdis", "value", 1.0);
    assert_eq!(text(&doc, "q"), "true true");
    move_point(&mut doc, "P", 3.0, 4.0);
    assert_eq!(v(&doc, "P", "x"), 3.0);
    // Fixed, the image's is held.
    let mut doc = load(&src("true")).unwrap();
    set(&mut doc, "bdis", "value", 1.0);
    assert_eq!(text(&doc, "q"), "false false");
    // And no attribute writes it.
    let doc = load(r#"<graph><point name="P" disabled>(1,2)</point></graph>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported-attribute")
    );
}
