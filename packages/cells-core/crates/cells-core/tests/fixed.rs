//! `fixed` given by a reference: requests through the element are dropped
//! while the flag is set, and the element follows its sources either way.
//! A literal `fixed` makes its values constants. A circle's radius is
//! requested through an input bound to it. A graph's `fixAxes` is its
//! spec's.

mod common;
use common::*;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn set(doc: &mut Document, name: &str, prop: &str, value: f64) -> usize {
    let r = req(doc, name, prop, value);
    doc.request(&[r]).dropped.len()
}

#[test]
fn a_point_with_dynamic_fixed() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
           <point name="P" x="1" y="2" fixed="$b"/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "P", "x", 5.0), 1);
    assert_eq!(v(&doc, "P", "x"), 1.0);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(set(&mut doc, "P", "x", 5.0), 0);
    assert_eq!(v(&doc, "P", "x"), 5.0);
    // Fixing again holds the point where it was moved.
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(set(&mut doc, "P", "y", 7.0), 1);
    assert_eq!((v(&doc, "P", "x"), v(&doc, "P", "y")), (5.0, 2.0));
}

/// A fixed element cannot be moved, but what it references can: the gate
/// sits between the element and its sources.
#[test]
fn a_fixed_point_follows_the_point_it_references() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
           <point name="A" x="1" y="2"/>
           <point name="P" x="$A.x" y="3" fixed="$b"/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "P", "x", 9.0), 1);
    assert_eq!(v(&doc, "A", "x"), 1.0);
    assert_eq!(set(&mut doc, "A", "x", 4.0), 0);
    assert_eq!(v(&doc, "P", "x"), 4.0);
}

/// A copy shares the original's cells, so it shares the gate too.
#[test]
fn a_copy_of_a_dynamically_fixed_point_is_fixed() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
           <point name="P" x="1" y="2" fixed="$b"/>
           <point name="Q" extend="$P"/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "Q", "x", 5.0), 1);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(set(&mut doc, "Q", "x", 5.0), 0);
    assert_eq!(v(&doc, "P", "x"), 5.0);
}

/// Requests on a circle's center invert into its own center and
/// through-point slots, which are held.
#[test]
fn a_circle_with_dynamic_fixed() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
           <point name="C" x="0" y="0"/>
           <circle name="c" center="$C" through="(3, 4)" fixed="$b"/>
           <mathInput name="r" bindValueTo="$c.radius"/>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "c", "radius"), 5.0);
    let t = doc.request(&[req(&doc, "c", "cx", 2.0), req(&doc, "c", "cy", 2.0)]);
    assert!(!t.dropped.is_empty());
    assert_eq!(v(&doc, "C", "x"), 0.0);
    // The radius is the circle's own cell, held: the request stops there.
    assert_eq!(set(&mut doc, "r", "value", 10.0), 1);
    assert_eq!(v(&doc, "c", "radius"), 5.0);
    // The referenced center still moves the circle.
    set(&mut doc, "C", "x", 1.0);
    assert_eq!(v(&doc, "c", "cx"), 1.0);

    set(&mut doc, "b", "value", 0.0);
    assert_eq!(set(&mut doc, "r", "value", 10.0), 0);
    assert_close!(v(&doc, "c", "radius"), 10.0);
}

#[test]
fn an_input_with_dynamic_fixed() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
           <numberInput name="n" value="3" fixed="$b"/>
           <number name="twice">2 * $n</number>
           <mathInput name="t" bindValueTo="$twice"/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "n", "value", 4.0), 1);
    assert_eq!(set(&mut doc, "t", "value", 10.0), 1);
    assert_eq!(v(&doc, "n", "value"), 3.0);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(set(&mut doc, "t", "value", 10.0), 0);
    assert_eq!(v(&doc, "n", "value"), 5.0);
}

/// A copy with its own `fixed` gates only itself: the original stays free,
/// and the copy follows it.
#[test]
fn a_copy_fixed_on_its_own() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
           <numberInput name="n" value="3"/>
           <numberInput name="m" extend="$n" fixed="$b"/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "m", "value", 4.0), 1);
    assert_eq!(set(&mut doc, "n", "value", 6.0), 0);
    assert_eq!(v(&doc, "m", "value"), 6.0);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(set(&mut doc, "m", "value", 4.0), 0);
    assert_eq!(v(&doc, "n", "value"), 4.0);
}

/// A copy with a literal `fixed` refuses requests, like `fixed="$b"` while
/// `$b` is true, and still follows its referent.
fn literal_fixed_copy(source: &str, prop: &str, from: f64) {
    literal_fixed_copy_through(source, prop, from, [("P", prop), ("Q", prop)]);
}

/// `literal_fixed_copy`, requesting `P`'s and `Q`'s prop on the cells
/// `through` names: the props themselves, or inputs bound to them.
fn literal_fixed_copy_through(source: &str, prop: &str, from: f64, through: [(&str, &str); 2]) {
    let [(p, p_prop), (q, q_prop)] = through;
    let mut doc = load(source).unwrap();
    assert_eq!(set(&mut doc, q, q_prop, 9.0), 1, "{source}");
    assert_eq!(v(&doc, "P", prop), from, "{source}");
    assert_eq!(v(&doc, "Q", prop), from, "{source}");
    assert_eq!(set(&mut doc, p, p_prop, 5.0), 0, "{source}");
    assert_eq!(v(&doc, "Q", prop), 5.0, "{source}");
    assert_eq!(set(&mut doc, q, q_prop, 9.0), 1, "{source}");
    assert_eq!(v(&doc, "P", prop), 5.0, "{source}");
}

#[test]
fn a_point_copy_with_literal_fixed() {
    for fixed in ["fixed", r#"fixed="true""#] {
        literal_fixed_copy(
            &format!(
                r#"<graph><point name="P">(1,2)</point><point name="Q" extend="$P" {fixed}/></graph>"#
            ),
            "x",
            1.0,
        );
    }
}

#[test]
fn a_circle_copy_with_literal_fixed() {
    literal_fixed_copy_through(
        r#"<graph><circle name="P" radius="2"/><circle name="Q" extend="$P" fixed="true"/></graph>
           <mathInput name="iP" bindValueTo="$P.radius"/><mathInput name="iQ" bindValueTo="$Q.radius"/>"#,
        "radius",
        2.0,
        [("iP", "value"), ("iQ", "value")],
    );
}

#[test]
fn a_number_input_copy_with_literal_fixed() {
    literal_fixed_copy(
        r#"<numberInput name="P" value="3"/><numberInput name="Q" extend="$P" fixed="true"/>"#,
        "value",
        3.0,
    );
}

/// A literal `fixed` holds references too: the point refuses a move rather
/// than moving the point it references, and still follows it.
#[test]
fn a_literal_fixed_point_follows_the_point_it_references() {
    let mut doc = load(
        r#"<point name="A" x="1" y="2"/>
           <point name="P" x="$A.x" y="3" fixed/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "P", "x", 5.0), 1);
    assert_eq!(v(&doc, "A", "x"), 1.0);
    set(&mut doc, "A", "x", 4.0);
    assert_eq!(v(&doc, "P", "x"), 4.0);
}

// `fixed` and `fixLocation` are inherited from the nearest element around
// that gives them (ADR 0022; INHERITANCE-1.5 of the principles): a container's
// content is fixed with the container unless it says otherwise.

#[test]
fn a_fixed_graph_fixes_the_points_inside_it() {
    for container in ["graph", "group", "section", "p"] {
        let mut doc = load(&format!(
            r#"<{container} fixed><point name="P" x="1" y="2"/></{container}>"#
        ))
        .unwrap();
        assert_eq!(set(&mut doc, "P", "x", 9.0), 1, "<{container} fixed>");
        assert_eq!(v(&doc, "P", "x"), 1.0);
    }
}

#[test]
fn an_items_own_fixed_false_wins_over_its_container() {
    let mut doc = load(
        r#"<graph fixed>
             <point name="P" x="1" y="2" fixed="false"/>
             <group fixed="false"><point name="Q" x="3" y="4"/></group>
             <point name="R" x="5" y="6"/>
           </graph>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "P", "x", 9.0), 0, "its own fixed=\"false\"");
    assert_eq!(
        set(&mut doc, "Q", "x", 9.0),
        0,
        "the nearer group says false"
    );
    assert_eq!(set(&mut doc, "R", "x", 9.0), 1, "the graph's fixed");
    assert_eq!(
        (v(&doc, "P", "x"), v(&doc, "Q", "x"), v(&doc, "R", "x")),
        (9.0, 9.0, 5.0)
    );
}

#[test]
fn a_dynamic_fixed_on_a_container_gates_its_content() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
           <graph fixed="$b"><point name="P" x="1" y="2"/></graph>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "P", "x", 9.0), 1);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(set(&mut doc, "P", "x", 9.0), 0);
    assert_eq!(v(&doc, "P", "x"), 9.0);
}

/// Through a repeat: the container is in the template above, and a flag
/// it names resolves where the container sits, not where the point does.
#[test]
fn a_fixed_container_reaches_into_a_repeat() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
           <graph fixed>
             <repeatForSequence name="r" from="1" to="2"><point name="P" x="1" y="2"/></repeatForSequence>
           </graph>
           <graph fixed="$b">
             <repeatForSequence name="s" from="1" to="2">
               <booleanInput name="b" prefill="false"/>
               <point name="Q" x="3" y="4"/>
             </repeatForSequence>
           </graph>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "r[2].P", "x", 9.0), 1);
    // The graph's `$b` is the document's `b`, not the iteration's.
    assert_eq!(set(&mut doc, "s[1].Q", "x", 9.0), 1);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(set(&mut doc, "s[1].Q", "x", 9.0), 0);
    assert_eq!(v(&doc, "s[1].Q", "x"), 9.0);
}

/// A copy sits where it is written: a fixed copy of a graph holds its
/// clones' aliases, and the original's points still move.
#[test]
fn a_fixed_container_copy_holds_its_clones() {
    let mut doc = load(
        r#"<graph name="g"><point name="p" x="1" y="2"/></graph>
           <graph name="h" extend="$g" fixed/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "h.p", "x", 9.0), 1);
    assert_eq!(set(&mut doc, "g.p", "x", 9.0), 0);
    assert_eq!(v(&doc, "h.p", "x"), 9.0);
}

#[test]
fn fix_location_holds_a_shape_and_is_inherited() {
    let mut doc = load(
        r#"<graph fixLocation>
             <point name="P" x="1" y="2"/>
             <circle name="c" center="(0,0)" radius="2"/>
             <mathInput name="r" bindValueTo="$c.radius"/>
           </graph>
           <point name="Q" x="3" y="4" fixLocation/>
           <point name="R" x="5" y="6" fixLocation="false"/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "P", "x", 9.0), 1);
    assert_eq!(
        set(&mut doc, "r", "value", 5.0),
        1,
        "a radius is a location"
    );
    assert_eq!(set(&mut doc, "Q", "x", 9.0), 1);
    assert_eq!(set(&mut doc, "R", "x", 9.0), 0);
}

/// A type without location state has nothing for `fixLocation` to hold:
/// its value still takes a write.
#[test]
fn fix_location_leaves_a_value_writable() {
    let mut doc = load(
        r#"<number name="n">3</number>
           <mathInput name="mi" bindValueTo="$n" fixLocation/>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "mi", "value", 5.0), 0);
    assert_eq!(v(&doc, "n", "value"), 5.0);
}

/// Whatever planned an element, its hold applies: a type with a planner of
/// its own (a `<math>`, reached through an input bound to it), an `extend`
/// of a prop, and an essential math (an unbound `<mathInput>`'s
/// expression).
#[test]
fn fixed_holds_however_an_element_is_planned() {
    let mut doc = load(
        r#"<group fixed>
             <math name="m">3</math>
             <mathInput name="typed"/>
           </group>
           <mathInput name="mi" bindValueTo="$m"/>
           <point name="C">(1,2)</point>
           <graph fixed><point name="Q" extend="$C.coords"/></graph>"#,
    )
    .unwrap();
    assert_eq!(set(&mut doc, "mi", "value", 7.0), 1);
    assert_eq!(v(&doc, "m", "value"), 3.0);
    assert_eq!(set(&mut doc, "typed", "value", 7.0), 1);
    assert_eq!(set(&mut doc, "Q", "x", 9.0), 1);
    assert_eq!(v(&doc, "C", "x"), 1.0);
}

/// An extend of an entry a tag generates is fixed (INHERITANCE-2.3,
/// INHERITANCE-1.6), unless `false` is written on the tag or around it;
/// the tag's own `fixed` is its own (LISTS-2.3).
#[test]
fn an_extend_of_a_sequence_entry_is_fixed() {
    let doc = load(
        r#"<sequence name="s" from="1" to="2"/><math name="m" extend="$s[1]"/>
<sequence name="u" from="1" to="2" fixed="false"/><math name="n" extend="$u[1]"/>
<list name="l">1 2</list><math name="k" extend="$l[1]"/>
<p>$m.fixed $s.fixed $n.fixed $k.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "m", "fixed"), 1.0);
    assert_eq!(v(&doc, "s", "fixed"), 0.0);
    assert_eq!(v(&doc, "n", "fixed"), 0.0);
    assert_eq!(v(&doc, "k", "fixed"), 0.0);
}

/// A copy is a new component with a `fixed` of its own (ATTRIBUTES-2.4): a
/// change to it lands on the copy, not its source. What the source writes
/// is the copy's too, a reference staying live (LISTS-1.4).
#[test]
fn a_copys_fixed_is_its_own() {
    let mut doc = load(
        r#"<math name="m">1</math><math copy="$m" name="r"/>
<booleanInput name="bi" bindValueTo="$r.fixed"><label>b</label></booleanInput>
<booleanInput name="b"><label>c</label></booleanInput>
<math name="a" fixed="$b">2</math><math copy="$a" name="u"/>
<p>$m.fixed $r.fixed $u.fixed</p>"#,
    )
    .unwrap();
    doc.request(&[req(&doc, "bi", "value", 1.0)]);
    assert_eq!((v(&doc, "m", "fixed"), v(&doc, "r", "fixed")), (0.0, 1.0));
    doc.request(&[req(&doc, "b", "value", 1.0)]);
    assert_eq!(v(&doc, "u", "fixed"), 1.0);
}

/// A `fixed` extend of an input holds only the extend (#4557): typing into
/// the input still lands, also where the extend is inside a formula, and
/// the extend follows it.
#[test]
fn a_fixed_extend_of_an_input_leaves_the_input_free() {
    for src in [
        r#"<mathInput name="b" prefill="2"/><math name="w" extend="$b" fixed/><p name="p">$b $w</p>"#,
        r#"<mathInput name="a" prefill="-3"/><mathInput name="b" prefill="2"/><graph><point name="P">($a<math name="w" extend="$b" fixed/>, -7)</point></graph><p name="p">$b $w</p>"#,
    ] {
        let mut doc = load(src).unwrap();
        let b = doc.resolve_path("b").unwrap();
        let five = doc.parse_math("5").unwrap();
        doc.act(b, "updateImmediateValue", &[five]);
        let out = doc.act(b, "updateValue", &[]);
        assert!(out.dropped.is_empty(), "{src}: {:?}", out.dropped);
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "5 5", "{src}");
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code != "cells-request-lands-nowhere"),
            "{src}"
        );
    }
}

/// A fixed extend of a value follows that value, and only a change through
/// it is refused (#4557): an input bound to the value is not warned of,
/// one bound to the extend is.
#[test]
fn a_fixed_extend_follows_its_source_and_holds_only_itself() {
    for (src, warned, shows) in [
        (
            r#"<math name="v">1</math><math name="w" extend="$v" fixed/><mathInput name="mi" bindValueTo="$v"/><p name="p">$v $w</p>"#,
            false,
            "1 1",
        ),
        (
            r#"<math name="v">1</math><math name="w" extend="$v" fixed/><mathInput name="mi" bindValueTo="$w"/><p name="p">$v $w</p>"#,
            true,
            "1 1",
        ),
        (
            r#"<math name="v">(1,2)</math><math name="w" extend="$v" fixLocation/><mathInput name="mi" bindValueTo="$v"/><p name="p">$w $w[2]</p>"#,
            false,
            "(1, 2) 2",
        ),
    ] {
        let doc = load(src).unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shows, "{src}");
        let warns = doc
            .diagnostics()
            .iter()
            .any(|d| d.code == "cells-request-lands-nowhere");
        assert_eq!(warns, warned, "{src}");
    }
    // It follows a source an input sets.
    let src = r#"<mathInput name="a" prefill="1"/><math name="v">$a</math><math name="w" extend="$v" fixed/><mathInput name="mi" bindValueTo="$w"/><p name="p">$v $w</p>"#;
    let mut doc = load(src).unwrap();
    let a = doc.resolve_path("a").unwrap();
    let five = doc.parse_math("5").unwrap();
    doc.act(a, "updateImmediateValue", &[five]);
    let out = doc.act(a, "updateValue", &[]);
    assert!(out.dropped.is_empty(), "{:?}", out.dropped);
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "5 5");
}

// An extend of a choice's name that is a list in one case and a group of
// one list, a conditional showing one or a one-pick select of one in
// another reads `fixed` on the list it stands for, as the build's
// stand-in is (CORE-REQUESTS row 165).
#[test]
fn an_extend_of_a_choice_name_standing_for_a_list_reads_its_fixed() {
    for (inner, name) in [
        ("<group name=\"x\"><list>1 2</list></group>", "x"),
        (
            "<conditionalContent name=\"x\"><case condition=\"true\"><list>1 2</list></case></conditionalContent>",
            "x",
        ),
        (
            "<select name=\"x\"><option><list>1 2</list></option></select>",
            "x",
        ),
    ] {
        let src = format!(
            r#"<boolean name="b">true</boolean>
               <conditionalContent name="c"><case condition="$b">{inner}</case><else><list name="{name}">3 4</list></else></conditionalContent>
               <p name="p"><list extend="$c.{name}"/></p>"#
        );
        let doc = load(&src).unwrap_or_else(|e| panic!("{inner}: {e}"));
        assert_eq!(text(&doc, "p"), "1, 2", "{inner}");
    }
}

/// A collect's `fixed` holds the entries it gathers whose source writes
/// none, as it changes, and never their sources (#3851, INHERITANCE-1.5):
/// a change through an entry it doesn't hold still lands on the source.
#[test]
fn a_collects_fixed_holds_its_entries_and_not_their_sources() {
    let src = r#"<booleanInput name="f"/><graph name="g"><point name="A">(1,2)</point><point name="B" fixed="false">(3,4)</point></graph><graph><collect name="c" componentType="point" from="$g" fixed="$f"/></graph><p>$c[1].fixed $c[2].fixed</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(
        (v(&doc, "c[1]", "fixed"), v(&doc, "c[2]", "fixed")),
        (0.0, 0.0)
    );
    doc.request(&[req(&doc, "c[1]", "x", 5.0)]);
    assert_eq!((v(&doc, "A", "x"), v(&doc, "c[1]", "x")), (5.0, 5.0));

    doc.request(&[req(&doc, "f", "value", 1.0)]);
    assert_eq!(
        (v(&doc, "c[1]", "fixed"), v(&doc, "c[2]", "fixed")),
        (1.0, 0.0)
    );
    assert_eq!(v(&doc, "A", "fixed"), 0.0);
    doc.request(&[req(&doc, "c[1]", "x", 7.0)]);
    assert_eq!((v(&doc, "A", "x"), v(&doc, "c[1]", "x")), (5.0, 5.0));
    doc.request(&[req(&doc, "c[2]", "x", 7.0)]);
    assert_eq!((v(&doc, "B", "x"), v(&doc, "c[2]", "x")), (7.0, 7.0));
    doc.request(&[req(&doc, "A", "x", 8.0)]);
    assert_eq!((v(&doc, "A", "x"), v(&doc, "c[1]", "x")), (8.0, 8.0));

    // One fixed by its container alone, and always.
    let src = r#"<graph name="g"><point name="A">(1,2)</point></graph><graph fixed><collect name="c" componentType="point" from="$g"/></graph><p>$c[1].fixed</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(
        (v(&doc, "c[1]", "fixed"), v(&doc, "A", "fixed")),
        (1.0, 0.0)
    );
    doc.request(&[req(&doc, "c[1]", "x", 7.0)]);
    assert_eq!(v(&doc, "A", "x"), 1.0);
    doc.request(&[req(&doc, "A", "x", 8.0)]);
    assert_eq!(v(&doc, "c[1]", "x"), 8.0);
}

/// What `p` shows of the flags each `doc` reads, with every `$..` a flag.
fn flags(doc: &str, reads: &str) -> String {
    let doc = load(&format!(r#"{doc}<p name="flags">{reads}</p>"#)).unwrap();
    doc.rendered_text(doc.resolve_path("flags").unwrap())
}

/// An extend of a list is fixed by where it sits, though its source writes
/// `fixed="false"` (#4746).
#[test]
fn an_extend_of_a_list_is_fixed_by_where_it_sits() {
    for tag in ["list", "sort"] {
        assert_eq!(
            flags(
                &format!(
                    r#"<booleanInput name="b" prefill="true"/><{tag} name="l" type="number" fixed="false">1 2</{tag}><p fixed><{tag} extend="$l" name="a"/></p><p fixed="$b"><{tag} extend="$l" name="c"/></p><group fixLocation><{tag} extend="$l" name="d"/></group>"#
                ),
                "$l.fixed|$a.fixed $a.fixLocation|$c.fixed|$d.fixed $d.fixLocation"
            ),
            "false|true false|true|false true",
            "{tag}"
        );
    }
}

/// `fixed="false"` on an extend, or around one, can't unfix what it shows,
/// the components inside it included (INHERITANCE-1.6, #3204).
#[test]
fn an_extend_written_not_fixed_holds_what_its_source_fixes() {
    let g = r#"<graph><group name="g"><point name="A">(1,2)</point></group></graph><graph><group extend="$g" fixed name="g2"/></graph>"#;
    assert_eq!(
        flags(
            &format!(
                r#"{g}<graph><group extend="$g2" fixed="false" name="g3"/></graph><graph fixed="false"><group extend="$g2" name="g4"/></graph>"#
            ),
            "$g.A.fixed $g2.A.fixed $g3.A.fixed $g3.fixed $g4.A.fixed"
        ),
        "false true true true true"
    );
}

/// What is inside a copy is held as where it sits says: by what the copy's
/// source writes, an extend's `fixed` and a reference among them; by what
/// the copy or its container writes; never by where the source sits; one
/// that writes its own keeps it (INHERITANCE-1.7, #3843).
#[test]
fn a_component_in_a_copy_is_held_where_it_sits() {
    let g = r#"<booleanInput name="b" prefill="true"/><graph name="h" fixed><point name="A">(1,2)</point><point name="B" fixed="false">(3,4)</point></graph><graph><group name="g"><point name="A">(1,2)</point></group><group extend="$g" fixed="$b" name="g2"/></graph><group name="k" fixed="$b"><repeat for="1 2" name="r"><math name="m">x</math></repeat></group>"#;
    for (copies, reads, shows) in [
        (
            r#"<graph copy="$h" name="c"/><graph copy="$h" fixed="false" name="d"/>"#,
            "$c.A.fixed $c.B.fixed $d.A.fixed",
            "true false false",
        ),
        (
            r#"<graph><group copy="$g2" name="c"/></graph><graph><group copy="$g2" fixed="false" name="d"/></graph>"#,
            "$c.fixed $c.A.fixed $d.fixed $d.A.fixed",
            "true true false false",
        ),
        (
            r#"<graph fixed><group copy="$g" name="c"/></graph><graph><group copy="$g" name="d"/></graph>"#,
            "$c.A.fixed $d.A.fixed",
            "true false",
        ),
        (
            r#"<group copy="$k" name="c"/><group copy="$k" name="d" fixed="false"/>"#,
            "$c.r[1].m.fixed $d.r[2].m.fixed",
            "true false",
        ),
        (
            r#"<group name="i"><mathInput name="mi"/></group><group copy="$i" name="c" disabled/><group copy="$c" name="d" disabled="false"/>"#,
            "$c.mi.disabled $d.mi.disabled",
            "true false",
        ),
    ] {
        assert_eq!(flags(&format!("{g}{copies}"), reads), shows, "{copies}");
    }
}
