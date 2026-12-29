//! An `extend` with attributes or children of its own is the referent with
//! those changes, and what it takes from the referent keeps the meaning it
//! has there: a reference in an inherited attribute, child or constraint
//! binds where the referent sits, while a reference the extend writes
//! itself binds where the extend sits.

mod common;
use common::{set, v};

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// Two sections each with an `n`; the point in the first reads it.
const TWO_SCOPES: &str = r#"
<section name="A">
  <number name="n">1</number>
  <boolean name="h">true</boolean>
  <circle name="c" center="(0,0)" radius="1"/>
  <point name="P" x="$n" y="0" hide="$h"/>
  <point name="T">($n, 0)</point>
  <point name="K" x="5" y="0"><constrainTo>$c</constrainTo></point>
</section>
<section name="B">
  <number name="n">2</number>
  <boolean name="h">false</boolean>
  <circle name="c" center="(10,0)" radius="1"/>
  <point name="Q" extend="$A.P" y="5"/>
  <point name="R" extend="$A.P" x="$n"/>
  <point name="U" extend="$A.T" y="5"/>
  <point name="L" extend="$A.K" y="0"/>
</section>"#;

#[test]
fn an_inherited_attribute_keeps_the_referents_binding() {
    let doc = load(TWO_SCOPES).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    // `x="$n"` inherited from `A.P` is A's `n`, though B has one too.
    assert_eq!((v(&doc, "B.Q", "x"), v(&doc, "B.Q", "y")), (1.0, 5.0));
    // So is the inherited `hide="$h"`.
    assert_eq!(v(&doc, "B.Q", "hide"), 1.0);
}

#[test]
fn an_attribute_written_on_the_extend_binds_where_it_sits() {
    let mut doc = load(TWO_SCOPES).unwrap();
    assert_eq!(v(&doc, "B.R", "x"), 2.0);
    // And a write through it lands on B's `n`.
    assert!(set(&mut doc, "B.R", "x", 7.0).dropped.is_empty());
    assert_eq!(
        (v(&doc, "B.n", "value"), v(&doc, "A.n", "value")),
        (7.0, 1.0)
    );
}

#[test]
fn inherited_children_keep_the_referents_binding() {
    let doc = load(TWO_SCOPES).unwrap();
    // `($n, 0)` from `A.T`: A's `n`.
    assert_eq!((v(&doc, "B.U", "x"), v(&doc, "B.U", "y")), (1.0, 5.0));
}

#[test]
fn an_inherited_constraint_keeps_the_referents_binding() {
    let doc = load(TWO_SCOPES).unwrap();
    // `K` at (5, 0) constrained to A's unit circle at the origin lands at
    // (1, 0); constrained to B's circle at (10, 0) it would land at (9, 0).
    assert_eq!(v(&doc, "A.K", "x"), 1.0);
    assert_eq!(v(&doc, "B.L", "x"), 1.0);
}

/// An extend whose referent is reached by an index, or sits in another
/// repeat or choice, takes what it does not write from the referent's
/// record, rebased through the path: a reference in an inherited attribute
/// means what it means at the referent, in the iteration the path names,
/// and a given leaf the extend does not write is shared with that
/// iteration's.
#[test]
fn overrides_on_an_extend_across_a_scope_take_the_referents_values() {
    let mut doc = load(
        r#"<repeatForSequence name="r" from="1" to="3" valueName="v">
             <point name="P" x="$v" y="0"/>
             <point name="L" x="1" y="0"/>
           </repeatForSequence>
           <point name="Q" extend="$r[2].P" y="5"/>
           <point name="S" extend="$r[2].P"/>
           <point name="M" extend="$r[3].L" y="5"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    // `x="$v"` inherited from `r[2].P` is iteration 2's `v`.
    assert_eq!((v(&doc, "Q", "x"), v(&doc, "Q", "y")), (2.0, 5.0));
    // The bare extend aliases the iteration's point.
    assert_eq!(v(&doc, "S", "x"), 2.0);
    // A given leaf the extend does not write is shared with the
    // iteration's: a write on either side reaches the other, and no
    // other iteration.
    assert_eq!((v(&doc, "M", "x"), v(&doc, "M", "y")), (1.0, 5.0));
    assert!(set(&mut doc, "M", "x", 7.0).dropped.is_empty());
    assert_eq!((v(&doc, "r[3].L", "x"), v(&doc, "r[1].L", "x")), (7.0, 1.0));
    set(&mut doc, "r[3].L", "x", 3.0);
    assert_eq!(v(&doc, "M", "x"), 3.0);
    // `y` is the extend's own.
    set(&mut doc, "M", "y", 6.0);
    assert_eq!((v(&doc, "r[3].L", "y"), v(&doc, "M", "y")), (0.0, 6.0));
}

// Children written inside a container extend are appended after the
// referent's (REFERENCES-1.6), and a `<label>` child is a component of its element,
// which a reference presents through its referent (ADR 0024).

#[test]
fn children_written_inside_a_container_extend_are_appended() {
    let doc = load(
        r#"<p name="p">a<text name="t">x</text></p>
           <p name="pe" extend="$p">b<text name="u">y</text></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let pe = doc.resolve_path("pe").unwrap();
    assert_eq!(doc.rendered_text(pe), "axby");
    // The clone of `t` is reached through the copy's name, and so is the
    // copy's own child.
    assert!(doc.resolve_path("pe.t").is_some());
    assert!(doc.resolve_path("pe.u").is_some());
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "ax");
}

#[test]
fn a_label_child_is_kept_and_a_reference_knows_its_referent() {
    let doc = load(
        r#"<graph><point name="P">(1,2)<label>A</label></point></graph>
           <graph><point name="Q" extend="$P"/>$P</graph>
           <mathInput name="mi"><label>x</label></mathInput>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("P").unwrap();
    assert_eq!(v(&doc, "P", "x"), 1.0);
    // The label is a child component of the point, with its text.
    let kids: Vec<_> = doc
        .children(p)
        .filter_map(|c| match c {
            cells_core::Child::Component(k) => Some(k),
            _ => None,
        })
        .collect();
    assert_eq!(kids.len(), 1);
    assert_eq!(doc.rendered_text(kids[0]), "A");
    // References record what they refer to; the original refers to nothing.
    let q = doc.resolve_path("Q").unwrap();
    assert_eq!(doc.components.referent(q), Some(p));
    assert_eq!(doc.components.referent(p), None);
    let mi = doc.resolve_path("mi").unwrap();
    assert_eq!(doc.children(mi).count(), 1);
}

// A bare reference to an input is its value (REFERENCES-1.3, ADR 0025), and an
// extend across related types is the referent's value as the element's
// type; any other pair is refused (REFERENCES-2.2).

fn child_types(doc: &cells_core::Document, path: &str) -> Vec<&'static str> {
    let c = doc.resolve_path(path).unwrap();
    doc.children(c)
        .filter_map(|ch| match ch {
            cells_core::Child::Component(k) => Some(doc.component_type(k).tag()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_bare_reference_to_an_input_is_its_value() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="2"/><textInput name="ti" prefill="hi"/>
           <booleanInput name="bi" prefill="true"/><numberInput name="ni" value="4"/>
           <p name="out">$mi $ti $bi $ni</p>
           <repeatForSequence name="r" from="1" to="1"><mathInput name="in" prefill="7"/></repeatForSequence>
           <p name="iter">$r[1]</p>
           <p name="second"><mathInput extend="$mi"/></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        child_types(&doc, "out"),
        ["math", "text", "boolean", "number"]
    );
    // Through an iteration, and written out, it is the input.
    assert_eq!(child_types(&doc, "iter"), ["mathInput"]);
    assert_eq!(child_types(&doc, "second"), ["mathInput"]);
    // The value follows the input, and the math knows its referent.
    let out = doc.resolve_path("out").unwrap();
    let m = doc
        .children(out)
        .find_map(|ch| match ch {
            cells_core::Child::Component(k) => Some(k),
            _ => None,
        })
        .unwrap();
    assert_eq!(doc.components.referent(m), doc.resolve_path("mi"));
    assert_eq!(doc.rendered_text(m), "2");
    set(&mut doc, "mi", "value", 5.0);
    assert_eq!(doc.rendered_text(m), "5");
}

#[test]
fn an_extend_across_related_types_is_the_value_as_that_type() {
    let mut doc = load(
        r#"<number name="n">3</number>
           <math name="m" extend="$n"/>
           <math name="sym">x</math><number name="k" extend="$sym"/>
           <mathInput name="mi" bindValueTo="$n"/>
           <textInput name="ti" prefill="hi"/><text name="t" extend="$ti"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(v(&doc, "m", "value"), 3.0);
    assert!(
        v(&doc, "k", "value").is_nan(),
        "a symbolic math has no number"
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("t").unwrap()), "hi");
    // The input is bound to n: typing changes n, and m follows.
    assert!(set(&mut doc, "mi", "value", 8.0).dropped.is_empty());
    assert_eq!((v(&doc, "n", "value"), v(&doc, "m", "value")), (8.0, 8.0));
}

#[test]
fn an_extend_across_unrelated_types_is_refused() {
    let doc = load(r#"<section name="s"><p>x</p></section><math name="m" extend="$s"/><number name="ok">1</number>"#).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .collect();
    assert_eq!(errors.len(), 1, "{:?}", doc.diagnostics());
    // A container made into another tag (ADR 0064 §3).
    assert_eq!(errors[0].code, "doenet-e0063");
    assert!(
        errors[0].message.contains("<section>") && errors[0].message.contains("<math>"),
        "{}",
        errors[0].message
    );
    assert_eq!(v(&doc, "ok", "value"), 1.0);
}

/// What an extend shares with its referent does not depend on which comes
/// first in the document: the referent is planned before the copy reads
/// its shared state.
#[test]
fn an_extend_shares_state_whichever_comes_first() {
    for source in [
        r#"<graph><point name="P" x="1" y="2"/><point name="Q" extend="$P" y="5"/></graph>"#,
        r#"<graph><point name="Q" extend="$P" y="5"/><point name="P" x="1" y="2"/></graph>"#,
    ] {
        let mut doc = load(source).unwrap();
        assert_eq!(
            (v(&doc, "Q", "x"), v(&doc, "Q", "y")),
            (1.0, 5.0),
            "{source}"
        );
        // `x` is shared, from either side.
        assert!(set(&mut doc, "Q", "x", 7.0).dropped.is_empty(), "{source}");
        assert_eq!(v(&doc, "P", "x"), 7.0, "{source}");
        set(&mut doc, "P", "x", 3.0);
        assert_eq!(v(&doc, "Q", "x"), 3.0, "{source}");
        // `y` is the copy's own.
        set(&mut doc, "Q", "y", 6.0);
        assert_eq!(
            (v(&doc, "P", "y"), v(&doc, "Q", "y")),
            (2.0, 6.0),
            "{source}"
        );
    }
}

/// An index into a `<collect>` later in the document is planned as one
/// earlier is: the collect is planned first, so `$c[1]` is indexable, in
/// an `extend` and in an attribute.
#[test]
fn an_index_into_a_later_collect_is_planned_as_an_earlier_one() {
    let collect = r#"<repeatForSequence name="r" length="2"><number>3</number></repeatForSequence>
<collect name="c" from="$r" componentType="number"/>"#;
    let reads =
        r#"<math name="m" extend="$c[1]"/><graph><point name="P" x="$c[1]" y="2"/></graph>"#;
    for source in [format!("{collect}{reads}"), format!("{reads}{collect}")] {
        let doc = load(&source).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::Error),
            "{source}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(
            (v(&doc, "m", "value"), v(&doc, "P", "x")),
            (3.0, 3.0),
            "{source}"
        );
    }
}

/// A container copy whose referent holds a `<collect>` gathers what it
/// does, whichever comes first: its collect is made again where its clone
/// stands (ADR 0128, #3868).
#[test]
fn a_copied_collect_gathers_whichever_comes_first() {
    let repeat = r#"<repeatForSequence name="r" length="2" valueName="v"><point x="$v"/></repeatForSequence>"#;
    let g = r#"<graph name="g"><collect name="c" from="$r" componentType="point"/></graph>"#;
    let copy = r#"<graph name="g2" extend="$g"/>"#;
    for source in [format!("{repeat}{g}{copy}"), format!("{repeat}{copy}{g}")] {
        let doc = load(&source).unwrap();
        let codes: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        assert!(codes.is_empty(), "{source}: {codes:?}");
        assert_eq!(v(&doc, "g2.c[2]", "x"), 2.0, "{source}");
    }
}

/// A container copy of a copy later in the document has the clones its
/// referent gets when planned.
#[test]
fn a_copy_of_a_later_container_copy_has_its_clones() {
    let g = r#"<graph name="g"><point name="A" x="3" y="0"/></graph>"#;
    let g2 = r#"<graph name="g2" extend="$g"/>"#;
    let g3 = r#"<graph name="g3" extend="$g2"/>"#;
    for source in [format!("{g}{g2}{g3}"), format!("{g3}{g2}{g}")] {
        let doc = load(&source).unwrap();
        assert_eq!(v(&doc, "g3.A", "x"), 3.0, "{source}");
    }
}

/// A bare reference to a container element is a copy of it, as an
/// `extend` of it is: its children are clones of the referent's, which
/// follow it, and no name reaches them, so the originals' names stay
/// unambiguous. A group referred to where it is shown is copied too.
#[test]
fn a_bare_reference_to_a_container_is_a_copy_of_it() {
    let doc = load(
        r#"<p name="p1">values: <number name="n1">1</number> <number name="n2">2</number></p>
           <section name="s"><p extend="$p1" name="p2"/></section>
           $p2
           <p name="q">($p1)</p>
           $s
           <mathInput name="mi" prefill="5"/>
           <number name="m">$n1 + 1</number>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let root = doc.resolve_path("p1").and_then(|c| doc.parent(c)).unwrap();
    let copies: Vec<_> = doc
        .children(root)
        .filter_map(|ch| match ch {
            cells_core::Child::Component(c) => Some(c),
            _ => None,
        })
        .filter(|&c| doc.name(c).is_none())
        .collect();
    let tags: Vec<_> = copies
        .iter()
        .map(|&c| doc.component_type(c).tag())
        .collect();
    assert_eq!(tags, ["p", "section"]);
    assert_eq!(doc.rendered_text(copies[0]), "values: 1 2");
    assert_eq!(
        doc.rendered_text(doc.resolve_path("q").unwrap()),
        "(values: 1 2)"
    );
    assert_eq!(v(&doc, "n1", "value"), 1.0);
    assert_eq!(v(&doc, "m", "value"), 2.0);

    // A bare reference to a group in the document shows what it shows
    // (REFERENCES-1.2), as one inside a container does.
    let doc = load(r#"<group name="g"><number>1</number></group> $g"#).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Error),
        "a bare reference to a group in the document is a copy of it"
    );
}

/// A copy of a container holding a container copy keeps that copy's
/// clones behind its clone's name, as the original copy does: `grp2.P` is
/// the clone of `g`'s point, not ambiguous with `grp2.g2.P`, while a child
/// written inside the copy is reached from the outer copy.
#[test]
fn a_copy_of_a_container_copy_keeps_its_clones_behind_its_name() {
    let doc = load(
        r#"<group name="grp1">
             <graph name="g"><point name="P" x="1" y="2"/></graph>
             <graph name="g2" extend="$g"><point name="v" x="4" y="5"/></graph>
           </group>
           <group extend="$grp1" name="grp2"/>
           <point extend="$grp2.P" name="Q"/>"#,
    )
    .unwrap();
    for path in ["P", "g2.P", "grp2.P", "grp2.g2.P", "grp2.g.P", "Q"] {
        assert_eq!(v(&doc, path, "x"), 1.0, "{path}");
    }
    assert_ne!(doc.resolve_path("grp2.P"), doc.resolve_path("grp2.g2.P"));
    assert_eq!(doc.resolve_path("grp2.P"), doc.resolve_path("grp2.g.P"));
    for path in ["v", "g2.v", "grp2.v", "grp2.g2.v"] {
        assert_eq!(v(&doc, path, "x"), 4.0, "{path}");
    }
}

/// A cycle of extends with attributes of their own is no cycle of plans:
/// the state they share is a cycle of values, which the build reports. A
/// cycle of container copies is an error on a copy in it.
#[test]
fn a_cycle_of_extends_is_reported() {
    for source in [
        r#"<graph><point name="A" extend="$B" x="1"/><point name="B" extend="$A" y="2"/></graph>"#,
        r#"<graph><point name="A" extend="$A" x="1"/></graph>"#,
    ] {
        let err = cells_core::testing::test_utils::load_cycle(source);
        assert!(err.contains("Circular dependency"), "{source}: {err}");
    }
    let source = r#"<graph name="g" extend="$h"/><graph name="h" extend="$g"/>"#;
    let doc = load(source).unwrap_or_else(|e| panic!("{source}: {e}"));
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Error
                && d.node.is_some()
                && d.message.contains("Circular dependency")),
        "{source}: {:?}",
        doc.diagnostics()
    );
}

/// A reference into a `<math>` reads the type planning gives it (a tuple
/// of two is a point) whichever comes first in the document.
#[test]
fn a_reference_into_a_later_math_reads_its_planned_type() {
    let m = r#"<math name="m">(3, 4)</math>"#;
    let reads =
        r#"<graph><point name="P" x="$m.x" y="$m[2]"/><point name="Q" extend="$m"/></graph>"#;
    for source in [format!("{m}{reads}"), format!("{reads}{m}")] {
        let doc = load(&source).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::Error),
            "{source}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(
            (v(&doc, "P", "x"), v(&doc, "P", "y"), v(&doc, "Q", "x")),
            (3.0, 4.0, 3.0),
            "{source}"
        );
    }
}

/// A cycle of values between elements is no cycle of plans: each is
/// planned without the other's, and the build reports the cycle.
#[test]
fn a_cycle_of_values_is_the_builds() {
    for source in [
        r#"<point name="a" x="$b.x"/><point name="b" x="$a.x"/>"#,
        r#"<math name="a">$b + 1</math><math name="b">$a + 1</math>"#,
    ] {
        let err = cells_core::testing::test_utils::load_cycle(source);
        assert!(err.contains("Circular dependency"), "{source}: {err}");
    }
}

/// A container copy is expanded before anything is planned: a clone of a
/// `<math>` takes the type planning gives it, and a name under the copy
/// resolves from any element, wherever it is written.
#[test]
fn a_container_copys_clones_exist_before_planning() {
    let g = r#"<graph name="g"><math name="m">(3, 4)</math><point name="A" x="$g2.m.x" y="1"/></graph>"#;
    let g2 = r#"<graph name="g2" extend="$g"/>"#;
    // A math holding a pair: its `y` is its second entry (ADR 0064 §1).
    let reads = r#"<number name="n">$g2.A.x</number><number name="my">$g2.m.y</number>"#;
    for source in [format!("{g}{g2}{reads}"), format!("{reads}{g2}{g}")] {
        let doc = load(&source).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != DiagnosticKind::Error),
            "{source}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(
            (
                v(&doc, "my", "value"),
                v(&doc, "A", "x"),
                v(&doc, "n", "value")
            ),
            (4.0, 3.0, 3.0),
            "{source}"
        );
    }
}

/// A container copy inside its own referent would hold itself: a cycle,
/// boxed, and the rest loads.
#[test]
fn a_container_copy_inside_its_referent_is_a_cycle() {
    let doc = load(
        r#"<graph name="g"><point name="A" x="1" y="2"/><graph name="h" extend="$g"/></graph><number name="n">5</number>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Error && d.message.contains("Circular dependency")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(v(&doc, "n", "value"), 5.0);
    assert_eq!(v(&doc, "A", "x"), 1.0);
}

/// A container copy whose referent is inside another copy's clones,
/// written before that copy, loads to the same values in either order.
#[test]
fn a_copy_of_what_is_inside_a_later_copy_has_its_clones() {
    let c = r#"<graph name="c" extend="$g2.inner"/>"#;
    let g2 = r#"<graph name="g2" extend="$g"/>"#;
    let g = r#"<graph name="g"><graph name="inner"><point name="P" x="3"/></graph></graph>"#;
    for src in [format!("{c}{g2}{g}"), format!("{g}{g2}{c}")] {
        let doc = cells_core::testing::test_utils::load(&src).unwrap();
        assert_eq!(doc.value("c.P", "x"), Some(3.0), "{src}");
    }
}

/// An extend of an extend with attributes of its own reads the value the
/// chain starts from: each link takes what it does not write from its
/// referent, which takes it from its own.
#[test]
fn an_extend_of_an_extend_reads_the_first_referents_value() {
    for (tag, value, shown) in [
        ("math", "6.5", "6.5"),
        ("math", "x+1", "x + 1"),
        ("number", "6.5", "6.5"),
        ("text", "hi", "hi"),
        ("boolean", "true", "true"),
    ] {
        // How a number shows is an error on a tag that shows none (#3214).
        let (own, last) = match tag {
            "text" | "boolean" => (r#" styleNumber="2""#, r#"styleNumber="3""#),
            _ => (r#" displayDecimals="5""#, r#"displayDigits="2""#),
        };
        for (b, c) in [(own, r#" label="q""#), (own, ""), ("", r#" label="q""#)] {
            let src = format!(
                r#"<{tag} name="a">{value}</{tag}><{tag} extend="$a" name="b"{b}/><{tag} extend="$b" name="c"{c}/>
                   <{tag} extend="$c" name="d" {last}/><p name="p">$b; $c; $d</p>"#
            );
            let doc = load(&src).unwrap();
            assert!(
                doc.diagnostics().is_empty(),
                "{src}: {:?}",
                doc.diagnostics()
            );
            let p = doc.rendered_text(doc.resolve_path("p").unwrap());
            assert_eq!(p, format!("{shown}; {shown}; {shown}"), "{src}");
        }
    }
}

/// Along a chain of extends, a math with no text reads the nearest text,
/// with the nearest link's settings: across a repeat, through a bare
/// link, from a link that writes text, and from a link that extends a
/// value of another type.
#[test]
fn a_math_extend_chain_reads_the_nearest_text() {
    for (src, shown) in [
        (
            r#"<repeatForSequence name="r" from="1" to="2" valueName="v"><math name="m">x+$v</math></repeatForSequence>
               <math name="b" extend="$r[2].m" displayDecimals="3"/><math name="c" extend="$b" label="q"/>"#,
            "x + 2; x + 2",
        ),
        (
            r#"<math name="a" simplify>x+x</math><math extend="$a" name="b" displayDecimals="2"/><math extend="$b" name="c" label="q"/>"#,
            "2 x; 2 x",
        ),
        (
            r#"<math name="a">x+x</math><math extend="$a" name="b"/><math extend="$b" name="c" label="q"/>"#,
            "x + x; x + x",
        ),
        (
            // A copy with its own text (an extend may have none,
            // REFERENCES-1.9); an extend of it reads that text.
            r#"<math name="a">x</math><math copy="$a" name="b" simplify>y+y</math><math extend="$b" name="c" label="q"/>"#,
            "2 y; 2 y",
        ),
        (
            r#"<number name="a">3</number><math extend="$a" name="b"/><math extend="$b" name="c" label="q"/>"#,
            "3; 3",
        ),
    ] {
        let src = format!(r#"{src}<p name="p">$b; $c</p>"#);
        let doc = load(&src).unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{src}: {:?}",
            doc.diagnostics()
        );
        let p = doc.rendered_text(doc.resolve_path("p").unwrap());
        assert_eq!(p, shown, "{src}");
    }
}

// An extend that names nothing (an unknown name, or a prop the referent
// lacks, with or without an index) is warned where it is written, and the
// element extends nothing where it is a container or writes attributes or
// children of its own: a container keeps its own children, and any other
// element is planned from its own record (ADR 0073). A bare extend of
// nothing is the missing value (ADR 0046).
#[test]
fn an_extend_that_names_nothing_extends_nothing_or_makes_a_blank() {
    let doc = load(
        r#"<p name="p">Hello</p>
           <p name="p2" extend="$p.badProp"> there</p>
           <graph name="g" extend="$invalid"><point name="P" x="3"/></graph>
           <point name="Pc" extend="$P"/>
           <point name="Q" extend="$nowhere" x="2" y="5"/>
           <point name="R"/>
           <text name="t" extend="$R.notAProp[1]"/>
           <text name="u" extend="$R.notAProp">u</text>"#,
    )
    .unwrap();
    // Each is an error at its reference (DIAGNOSTICS-2.7) that boxes nothing.
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .count();
    assert_eq!(errors, 5, "{:?}", doc.diagnostics());
    // A container with content of its own is made without it: a blank,
    // what is written in it not made, so a point made from one in it is
    // made from nothing (DIAGNOSTICS-2.7, #4900; ADR 0073 as amended).
    assert_eq!(doc.rendered_text(doc.resolve_path("p2").unwrap()), "");
    assert!(doc.resolve_path("P").is_none());
    assert!(v(&doc, "Pc", "x").is_nan());
    assert_eq!((v(&doc, "Q", "x"), v(&doc, "Q", "y")), (2.0, 5.0));
    assert_eq!(doc.rendered_text(doc.resolve_path("t").unwrap()), "＿");
    assert_eq!(doc.rendered_text(doc.resolve_path("u").unwrap()), "u");
}

/// A copy of a prop, and a reference to one in text, shows by its owner's
/// display settings where it writes none, as the current core's prop
/// copies shadow them (ADR 0107): a circle's radius, a vector's
/// displacement and tail, each through the copy that writes the settings.
#[test]
fn a_copy_of_a_prop_shows_by_its_owners_settings() {
    let doc = load(
        r#"<circle center="(12.3456789, 0.123456789)" radius="1234.56789" name="c1"/>
           <circle extend="$c1" displayDigits="4" displayDecimals="1" name="c1a"/>
           <p name="c"><number extend="$c1.radius"/>; <number extend="$c1a.radius"/>; <coords extend="$c1a.center"/>; <number extend="$c1a.radius" displayDigits="2"/></p>
           <vector tail="(2.58106823,510.523950183)" head="(5.2164162,623.5234601)" name="v1"/>
           <vector extend="$v1" name="v2" displayDigits="6"/>
           <p name="v"><vector extend="$v2.displacement"/>; <point extend="$v2.tail"/></p>
           <p name="r">$c1a.radius; $c1a.center; $c1.radius</p>"#,
    )
    .unwrap();
    let text = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(text("c"), "1234.57; 1234.6; (12.35, 0.1235); 1200");
    assert_eq!(text("v"), "(2.63535, 113); (2.58107, 510.524)");
    // A reference to the prop in text likewise.
    assert_eq!(text("r"), "1234.6; (12.35, 0.1235); 1234.57");
}

/// An extend of an action is a new button (ACTIONS-2.2): what presses its
/// referent does not press it, whether it writes nothing of its own or
/// something; a click on it acts.
#[test]
fn an_extend_of_an_action_takes_no_trigger() {
    for own in ["", " name=\"x\" disabled=\"false\""] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"><label>b</label></booleanInput><number name="n">1</number>
<updateValue name="uv" triggerWhen="$b" target="$n" newValue="$n+1"><label>u</label></updateValue>
<updateValue name="uv2" extend="$uv"{own}><label>v</label></updateValue>"#
        ))
        .unwrap();
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(v(&doc, "n", "value"), 2.0, "{own}");
        let uv2 = doc.resolve_path("uv2").unwrap();
        doc.act(uv2, "trigger", &[]);
        assert_eq!(v(&doc, "n", "value"), 3.0, "{own}");
    }
}

/// An action in a case not shown doesn't act, though what it is chained to
/// does (ACTIONS-1.1); and a click on a fixed component presses nothing
/// (INHERITANCE-1.1). The flag is read as a renderer reads it, which keeps
/// it live.
#[test]
fn an_action_not_shown_or_on_a_fixed_click_does_nothing() {
    let mut doc = load(
        r#"<booleanInput name="show" prefill="true"><label>s</label></booleanInput><number name="n">1</number>
<updateValue name="a" target="$n" newValue="$n+1"><label>a</label></updateValue>
<conditionalContent><case condition="$show"><updateValue triggerWith="$a" target="$n" newValue="$n+10"><label>b</label></updateValue></case></conditionalContent>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "trigger", &[]);
    assert_eq!(v(&doc, "n", "value"), 12.0);
    set(&mut doc, "show", "value", 0.0);
    doc.act(a, "trigger", &[]);
    assert_eq!(v(&doc, "n", "value"), 13.0);

    let mut doc = load(
        r#"<graph><point name="P" fixed>(1,2)</point><point name="Q">(3,4)</point></graph>
<number name="n">0</number><updateValue triggerWhenObjectsClicked="$P" target="$n" newValue="$n+1"><label>u</label></updateValue>
<number name="m">0</number><updateValue triggerWhenObjectsClicked="$Q" target="$m" newValue="$m+1"><label>w</label></updateValue>
<p>$P.fixed</p>"#,
    )
    .unwrap();
    let (p, q) = (
        doc.resolve_path("P").unwrap(),
        doc.resolve_path("Q").unwrap(),
    );
    assert!(!doc.click_target(p) && doc.click_target(q));
    doc.act(p, "pointClicked", &[]);
    doc.act(q, "pointClicked", &[]);
    assert_eq!((v(&doc, "n", "value"), v(&doc, "m", "value")), (0.0, 1.0));
}

/// An extend of a repeat whose iterations hold a repeat of points links
/// the inner iterations too (ADR 0128, decision 1, one level down): each
/// point is its counterpart, reached through the extend's own name, and a
/// drag of either moves both.
#[test]
fn an_extend_of_a_repeat_links_a_repeat_in_its_iterations() {
    let mut doc = load(
        r#"<repeat name="r" for="-10 5" valueName="n"><graph><repeat name="s" for="1 2" valueName="l"><point name="P">(1, 2)</point></repeat></graph></repeat>
           <repeat extend="$r" name="rc"/>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    common::move_point(&mut doc, "rc[2].s[2].P", 3.0, 4.0);
    assert_eq!(v(&doc, "r[2].s[2].P", "x"), 3.0);
    assert_eq!(v(&doc, "r[1].s[2].P", "x"), 1.0);
    common::move_point(&mut doc, "r[1].s[1].P", 5.0, 6.0);
    assert_eq!(v(&doc, "rc[1].s[1].P", "y"), 6.0);
}
