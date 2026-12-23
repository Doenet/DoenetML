use cells_core::CompIdx;
use cells_core::components::ComponentType;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_cycle, load_error, load_via_binary};
use cells_core::{Child, Document, Error};

fn load_ok(src: &str) -> Document {
    let doc = load(src).unwrap_or_else(|e| panic!("load failed: {e}\n{src}"));
    assert_eq!(
        reference::check(&doc),
        None,
        "scheduled values disagree with reference evaluator"
    );
    // The binary wire format must produce the identical document.
    let bin = load_via_binary(src).unwrap_or_else(|e| panic!("binary load failed: {e}\n{src}"));
    assert_eq!(bin.cells.len(), doc.cells.len());
    assert!(
        bin.cells
            .iter()
            .zip(&doc.cells)
            .all(|(a, b)| a == b || (a.is_nan() && b.is_nan()))
    );
    assert_eq!(bin.program.instrs, doc.program.instrs);
    assert_eq!(bin.n_components(), doc.n_components());
    doc
}

#[test]
fn three_cells_for_three_coordinates_plus_one_hide_per_point() {
    // Every count here includes the document's `creditAchieved` and
    // `percentCreditAchieved`: two constants when nothing is scored; its
    // section-wide check work's (ADR 0097): `justSubmitted`, a constant
    // with nothing to submit, and the pooled 0 and infinity its attempts
    // are counted from; and,
    // with a point, the one pooled constant every point's `draggable`
    // shares (ADR 0070, ADR 0080), the one its `labelPosition` shares,
    // a text (ADR 0089), and the two its `numDimensions` and `z` share
    // (#2989). A graph has four such settings.
    let doc = load_ok(r#"<point name="p1" x="1" y="2"/><point name="p2" x="5" y="$p1.y"/>"#);
    // One more: the empty label its points share (INHERITANCE-1.9).
    assert_eq!(doc.cells.len(), 14);
    // The coordinates a drag writes; each point's `hide` is a constant, since
    // nothing a student does writes it (ADR 0018), and a document constant,
    // so both points' share one pooled cell (ADR 0028).
    assert_eq!(doc.n_essential, 3);
    assert!(doc.is_const(doc.cell("p1", "hide").unwrap()));
    assert_eq!(doc.cell("p1", "hide"), doc.cell("p2", "hide"));
    assert_eq!(doc.cell("p1", "y"), doc.cell("p2", "y"));
    assert_ne!(doc.cell("p1", "x"), doc.cell("p2", "x"));
    assert_eq!(doc.value("p2", "y"), Some(2.0));
    assert_eq!(doc.value("p2", "x"), Some(5.0));
}

#[test]
fn bare_component_reference_shares_every_cell() {
    let doc = load_ok(r#"<graph name="g"><point name="p1" x="1" y="2"/>$p1</graph>"#);
    // four graph bounds plus two coordinates, a hide and a draggable, and
    // the document's two constant credit cells, and the pooled constants
    // the graph's layout and display settings read, which its renderer
    // draws (#3345); the copy adds none
    // One more: the empty label its points share (INHERITANCE-1.9).
    assert_eq!(doc.cells.len(), 25);
    let g = doc.resolve_path("g").unwrap();
    let kids: Vec<_> = doc
        .children(g)
        .filter_map(|c| {
            if let Child::Component(i) = c {
                Some(i)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(kids.len(), 2);
    assert_eq!(doc.component_type(kids[1]), ComponentType::Point);
    assert_eq!(doc.name(kids[1]), None);
    assert_eq!(
        doc.prop_cells(kids[1], "coords"),
        doc.prop_cells(kids[0], "coords")
    );
}

#[test]
fn extend_with_override_shares_only_unoverridden_props() {
    let doc = load_ok(r#"<point name="p1" x="1" y="2"/><point name="p2" extend="$p1" y="3"/>"#);
    // One more: the empty label its points share (INHERITANCE-1.9).
    assert_eq!(doc.cells.len(), 14);
    assert_eq!(doc.cell("p1", "x"), doc.cell("p2", "x"));
    assert_ne!(doc.cell("p1", "y"), doc.cell("p2", "y"));
    assert_eq!(doc.value("p2", "y"), Some(3.0));
}

#[test]
fn coords_attribute_aliases_both_cells() {
    let doc = load_ok(
        r#"<point name="p1" x="1" y="2"/><point name="q" coords="$p1"/><point name="r" coords="$p1.coords"/>"#,
    );
    // Two coordinates, the credit's two constants, and one pooled `hide`
    // and `draggable` for the three points (ADR 0028).
    // One more: the empty label its points share (INHERITANCE-1.9).
    assert_eq!(doc.cells.len(), 13);
    assert_eq!(doc.cell("q", "x"), doc.cell("p1", "x"));
    assert_eq!(doc.cell("r", "y"), doc.cell("p1", "y"));
}

#[test]
fn number_input_feeds_point_through_default_prop() {
    let mut doc = load_ok(r#"<numberInput name="n" value="4"/><point name="p" x="$n"/>"#);
    // One more: the empty label its points share (INHERITANCE-1.9).
    assert_eq!(doc.cells.len(), 13);
    assert_eq!(doc.cell("n", "value"), doc.cell("p", "x"));
    assert_eq!(doc.value("p", "x"), Some(4.0));
    let c = doc.cell("n", "value").unwrap();
    doc.set_essential(c, 7.5);
    assert_eq!(doc.value("p", "x"), Some(7.5));
}

#[test]
fn number_children_literal_reference_and_bare_text_reference() {
    let doc = load_ok(
        r#"<point name="p1" x="1" y="2"/><number name="a">3.5</number><number name="b">$p1.x</number> $p1.y <number name="c"/>"#,
    );
    assert_eq!(doc.value("a", "value"), Some(3.5));
    assert_eq!(doc.cell("b", "value"), doc.cell("p1", "x"));
    assert!(doc.value("c", "value").unwrap().is_nan());
    // The bare $p1.y became an anonymous number aliasing p1.y.
    let anon = doc
        .children(doc.root)
        .filter_map(|c| {
            if let Child::Component(i) = c {
                Some(i)
            } else {
                None
            }
        })
        .find(|&c| doc.name(c).is_none() && doc.component_type(c) == ComponentType::Number)
        .expect("anonymous number");
    // Its value aliases p1.y; its anchor, which nothing gives it, is the
    // missing value (it is in no graph).
    assert_eq!(doc.comp_cells(anon)[0], doc.cell("p1", "y").unwrap());
    // p1.x, p1.y, p1's hide and draggable, a, c, the document's two credit
    // cells, and the value the numbers' anchors share outside a graph
    // One more: the empty label its points share (INHERITANCE-1.9).
    assert_eq!(doc.cells.len(), 14);
}

#[test]
fn operators_compute_and_propagate() {
    let mut doc = load_ok(
        r#"<numberInput name="a" value="2"/><numberInput name="b" value="5"/>
           <number name="s">$a + $b</number>
           <number name="t">10 * $s</number>
           <number name="u">clamp($t, 0, 50)</number>
           <number name="v">max($a, $b)</number>
           <number name="w">$b - $a</number><number name="m">$a * $b</number>
           <number name="n">-$a</number><number name="o">$a + 1</number>
           <point name="p" x="$t" y="$u"/>"#,
    );
    // The two inputs; the point's `hide` is a constant (ADR 0018), as are the
    // literals 10, 0, 50 and 1, one pooled cell per value, so the `hide`
    // and the 0 share one (ADR 0028); and the missing value the numbers'
    // anchors share, outside a graph.
    assert_eq!(doc.n_essential, 2);
    // One more: the empty label its points share (INHERITANCE-1.9).
    assert_eq!(doc.cells.len(), 23);
    assert_eq!(doc.value("s", "value"), Some(7.0));
    assert_eq!(doc.value("t", "value"), Some(70.0));
    assert_eq!(doc.value("u", "value"), Some(50.0));
    assert_eq!(doc.value("v", "value"), Some(5.0));
    assert_eq!(doc.value("w", "value"), Some(3.0));
    assert_eq!(doc.value("m", "value"), Some(10.0));
    assert_eq!(doc.value("n", "value"), Some(-2.0));
    assert_eq!(doc.value("o", "value"), Some(3.0));
    assert_eq!(doc.cell("p", "x"), doc.cell("t", "value"));
    let a = doc.cell("a", "value").unwrap();
    doc.set_essential(a, 1.0);
    assert_eq!(doc.value("p", "x"), Some(60.0));
    assert_eq!(doc.value("p", "y"), Some(50.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn forward_references_schedule_correctly() {
    let doc = load_ok(
        r#"<number name="c">-$b</number><number name="b">-$a</number>
           <number name="a">$n + 1</number><numberInput name="n" value="1"/>"#,
    );
    assert_eq!(doc.value("c", "value"), Some(2.0));
    assert_eq!(doc.program.len(), 3);
}

#[test]
fn graph_defaults_and_tree() {
    let doc = load_ok(r#"<graph name="g" xMin="-5"><point name="p"/></graph>"#);
    assert_eq!(doc.value("g", "xmin"), Some(-5.0));
    assert_eq!(doc.value("g", "xmax"), Some(10.0));
    assert_eq!(doc.value("p", "x"), Some(0.0));
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.parent(p), doc.resolve_path("g"));
    // With the pooled constants of the graph's layout and display
    // settings, which its renderer draws (#3345).
    // One more: the empty label its points share (INHERITANCE-1.9).
    assert_eq!(doc.cells.len(), 25);
}

#[test]
fn alias_cycle_is_rejected() {
    load_cycle(r#"<point name="a" x="$b.x"/><point name="b" x="$a.x"/>"#);
}

#[test]
fn operator_cycle_is_rejected() {
    load_cycle(r#"<number name="a">-$b</number><number name="b">-$a</number>"#);
}

#[test]
fn error_cases() {
    // An element that cannot be built is an `_error` component carrying
    // its diagnostic; the rest of the document loads (ADR 0013).
    let code = |src: &str| load_error(src).0;
    // A reference that names nothing is an error at the reference (DIAGNOSTICS-2.7),
    // and the missing value (ADR 0046): the element builds, no box.
    let names_nothing = |src: &str| {
        let doc = load(src).unwrap();
        assert!(
            cells_core::CompIdx::below(doc.n_components())
                .all(|c| doc.component_type(c) != cells_core::components::ComponentType::Error),
            "{src}: a box"
        );
        doc.diagnostics()
            .iter()
            .find(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .unwrap_or_else(|| panic!("{src}: no error"))
    };
    assert_eq!(names_nothing(r#"<point x="$nope"/>"#), "doenet-w0104");
    // Two siblings with one name load; only a reference that can't tell
    // them apart is an error (NAMES-1.2).
    assert!(
        load(r#"<point name="a"/><point name="a"/>"#)
            .unwrap()
            .diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error)
    );
    // Math in an attribute lowers (ADR 0005); a constant folds to an essential.
    assert_eq!(
        load(r#"<point name="p" x="1+2"/>"#)
            .unwrap()
            .value("p", "x"),
        Some(3.0)
    );
    assert_eq!(
        code(r#"<point name="p"/><point x="$p"/>"#),
        "cells-arity-mismatch"
    );
    assert_eq!(
        code(r#"<point name="p"/><number extend="$p"/>"#),
        "doenet-e0065"
    );
    assert_eq!(
        names_nothing(r#"<point name="p"/>$p.x.y"#),
        "cells-path-too-deep"
    );
    // A bare reference to a composite is refused; to a container it is a
    // copy of it, as an extend is, and so is one to a group where its
    // owner shows its children, the document included (REFERENCES-1.2).
    assert_eq!(code(r#"<dataFrame/>"#), "doenet-e0002");
}

#[test]
fn load_reports_stages() {
    let json = cells_core::testing::test_utils::dast_json(
        r#"<numberInput name="a" value="2"/><number>-$a</number>"#,
    );
    let (doc, t) = Document::load(json.as_bytes(), Default::default()).unwrap();
    // With the missing value the number's anchor is, outside a graph.
    assert_eq!(doc.cells.len(), 8);
    assert!(t.deserialize.as_nanos() > 0);
}

#[test]
fn text_children_survive_and_whitespace_is_dropped() {
    let doc =
        load_ok("<point name=\"p\" x=\"1\"/>\nhello $p.x world\n<number name=\"n\">2</number>");
    let kids: Vec<String> = doc
        .children(doc.root)
        .map(|c| match c {
            Child::Component(i) => format!("<{}>", doc.component_type(i).tag()),
            Child::Text(t) => format!("{t:?}"),
        })
        .collect();
    assert_eq!(
        kids,
        vec![
            "<point>",
            "\"\\nhello \"",
            "<number>",
            "\" world\\n\"",
            "<number>"
        ]
    );
}

#[test]
fn binary_wire_format_rejects_garbage() {
    assert!(matches!(
        cells_core::dast::Dast::from_binary(b"CDST\x01\x00\x00\x00junk").unwrap_err(),
        Error::WireFormat(_)
    ));
    let mut good =
        cells_core::dast::Dast::from_json(&cells_core::testing::test_utils::dast_json("<point/>"))
            .unwrap()
            .to_binary();
    // Corrupt a child index.
    let n = good.len();
    good[n - 1] = 0xff;
    assert!(matches!(
        cells_core::dast::Dast::from_binary(&good).unwrap_err(),
        Error::WireFormat(_)
    ));
}

#[test]
fn boolean_input_drives_a_point_hide_as_a_zero_one_cell() {
    let mut doc = load_ok(
        r#"<booleanInput name="b" prefill="true"/><graph><point name="p" x="1" y="2" hide="$b"/></graph>"#,
    );
    assert_eq!(doc.value("b", "value"), Some(1.0));
    assert_eq!(
        doc.cell("p", "hide"),
        doc.cell("b", "value"),
        "hide aliases the boolean's cell"
    );
    doc.request(&[cells_core::Request {
        cell: doc.cell("p", "hide").unwrap(),
        value: 0.0,
    }]);
    assert_eq!(doc.value("b", "value"), Some(0.0));
    let doc = load_ok(r#"<point name="p"/>"#);
    assert_eq!(doc.value("p", "hide"), Some(0.0));
}

#[test]
fn names_resolve_through_containers_and_copies() {
    let doc = load(
        r#"<graph><point name="q">(1,2)</point></graph>
           <graph name="g"><point name="p">(3,4)</point></graph>
           <graph extend="$g" name="h"/>"#,
    )
    .unwrap();
    assert_eq!(doc.value("q", "x"), Some(1.0));
    // `p` exists in g and in its copy h; the original wins a bare lookup.
    let gp = doc.resolve_path("g.p").unwrap();
    assert_eq!(doc.resolve_path("p"), Some(gp));
    assert_eq!(
        doc.cells[(doc.prop_cells(gp, "x").unwrap()[0]).index()],
        3.0
    );
    let hp = doc.resolve_path("h.p").unwrap();
    assert_eq!(doc.prop_cells(hp, "x"), doc.prop_cells(gp, "x"));
}

#[test]
fn a_copys_own_hide_wins_over_the_inherited_one() {
    // The current core: `<text extend="$hidden" hide="false"/>` reveals.
    let doc = load_ok(
        r#"<point name="p" hide>(1,2)</point><point name="q" extend="$p" hide="false"/><point name="r" extend="$p"/><point name="s" extend="$q" hide/>"#,
    );
    assert_eq!(doc.value("p", "hide"), Some(1.0));
    assert_eq!(doc.value("q", "hide"), Some(0.0));
    assert_eq!(doc.value("r", "hide"), Some(1.0));
    assert_eq!(doc.value("s", "hide"), Some(1.0));
}

#[test]
fn a_point_list_with_nothing_has_no_points() {
    // A list of its own points (ADR 0041), none given.
    let doc = load_ok(r#"<graph><list type="point" name="ps"/></graph>"#);
    assert_eq!(doc.value("ps", "numPoints"), Some(0.0));
}

// A document keeps its literal attributes, not its DAST: what a renderer
// reads by node, across rebuilds too.
#[test]
fn literal_attributes_outlive_the_dast() {
    let doc = load_ok(
        r#"<number name="a" displayDecimals="3">1</number>
<graph><point name="p" styleNumber="2" x="$a" y="0"/></graph>"#,
    );
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.attr_text(p, "styleNumber").as_deref(), Some("2"));
    assert_eq!(doc.attr_text(p, "stylenumber").as_deref(), Some("2"));
    // A reference is state, not presentation.
    assert_eq!(doc.attr_text(p, "x"), None);
    assert_eq!(doc.attr_text(p, "hidden"), None);
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.attr_text(a, "displayDecimals").as_deref(), Some("3"));
    let attrs = doc.literal_attrs();
    let node = |c: CompIdx| doc.components.dast_node[c.index()];
    let of = |c| {
        attrs
            .iter()
            .find(|(n, _)| *n == node(c))
            .map(|(_, a)| a.clone())
    };
    // `name` aside.
    assert_eq!(
        of(p),
        Some(vec![
            ("styleNumber", "2".to_string()),
            ("y", "0".to_string())
        ])
    );
    assert_eq!(of(a), Some(vec![("displayDecimals", "3".to_string())]));
}

#[test]
fn literal_attributes_survive_a_rebuild() {
    let mut doc = load_ok(
        r#"<numberInput name="n" value="1"/>
<repeatForSequence name="r" length="$n"><point name="p" styleNumber="4"/></repeatForSequence>"#,
    );
    let cell = doc.cell("n", "value").unwrap();
    let t = doc.request(&[cells_core::Request { cell, value: 3.0 }]);
    assert!(t.rebuilt);
    let styled = CompIdx::below(doc.n_components())
        .filter(|&c| doc.attr_text(c, "styleNumber").as_deref() == Some("4"))
        .count();
    assert_eq!(styled, 3);
}
