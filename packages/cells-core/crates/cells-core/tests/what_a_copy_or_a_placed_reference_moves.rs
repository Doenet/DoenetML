//! What a drag of a copy, or of what a reference puts in a fixed graph,
//! moves (COPIES-1.5, INHERITANCE-1.6, INHERITANCE-1.7).

use cells_core::testing::{request_prop, test_utils::load};
use cells_core::{Child, CompIdx, Document};

fn points_in(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
    let mut out = Vec::new();
    if doc.component_type(c).tag() == "point" {
        out.push(c);
    }
    for k in doc.children(c) {
        if let Child::Component(k) = k {
            out.extend(points_in(doc, k));
        }
    }
    out
}

/// Whether each point in graph `h` is held, and its drag refused.
fn held_in_h(src: &str) -> Vec<bool> {
    held_in(&load(src).unwrap(), src)
}

/// [`held_in_h`] of `doc`, loaded from `src`.
fn held_in(doc: &Document, src: &str) -> Vec<bool> {
    let h = doc.resolve_path("h").unwrap();
    (points_in(doc, h).into_iter())
        .map(|p| {
            let refused = doc.is_drag_refused(p, "coords", false, true)
                || doc
                    .prop_cells(p, "x")
                    .unwrap()
                    .iter()
                    .all(|&c| doc.is_held(c));
            assert_eq!(refused, !doc.movable(p), "{src}");
            refused
        })
        .collect()
}

const GATHERED: &str = r#"<graph name="g"><point name="A">(3,1)</point><point>(4,1)</point></graph><collect name="c" componentType="point" from="$g"/>"#;

/// #5802: all a collect gathers, drawn by a reference to the collect.
#[test]
fn a_whole_collection_a_fixed_graph_draws_is_held() {
    let held = |graph: &str| held_in_h(&format!("{GATHERED}{graph}"));
    assert_eq!(held(r#"<graph name="h" fixed>$c</graph>"#), [true, true]);
    assert_eq!(
        held(r#"<graph name="h" fixLocation>$c</graph>"#),
        [true, true]
    );
    assert_eq!(
        held(r#"<graph name="h"><group fixed>$c</group></graph>"#),
        [true, true]
    );
    assert_eq!(held(r#"<graph name="h">$c</graph>"#), [false, false]);
}

/// What a graph or a group draws by reference is held while the value its
/// `fixed` or `fixLocation` is read from holds it (INHERITANCE-1.5, #5802).
#[test]
fn a_reference_is_held_while_a_value_holds_its_graph() {
    for graph in [
        r#"<graph name="h" fixed="$b">$A $c[2]</graph>"#,
        r#"<graph name="h" fixLocation="$b">$A $c[2]</graph>"#,
        r#"<graph name="h" fixed="$b">$c</graph>"#,
        r#"<graph name="h" fixed="$b" fixLocation="$b">$c</graph>"#,
        r#"<graph name="h" fixLocation="$b"><group fixed="$b">$A $c[2]</group></graph>"#,
        r#"<graph name="h"><group fixed="$b">$A $l[1]</group></graph>"#,
    ] {
        let src = format!(
            r#"{GATHERED}<setup><list name="l" type="point">$A</list></setup><booleanInput name="b" prefill="true"/>{graph}"#
        );
        let mut doc = load(&src).unwrap();
        assert_eq!(held_in(&doc, &src), [true, true], "{src}");
        request_prop(&mut doc, "b.value", 0.0);
        assert_eq!(held_in(&doc, &src), [false, false], "{src}");
    }
}

/// A copy takes what its source writes, not what holds the source, through
/// an extend too; an extend is held (INHERITANCE-1.6, INHERITANCE-1.7).
#[test]
fn a_copy_of_an_extend_of_a_point_in_a_fixed_graph_moves() {
    let held = |made: &str| {
        held_in_h(&format!(
            r#"<graph fixed><point name="U">(5,1)</point></graph><graph><point name="W" fixed>(5,2)</point></graph><setup><point name="V" extend="$U"/><point name="X" extend="$W"/></setup><graph name="h">{made}</graph>"#
        ))
    };
    assert_eq!(
        held(r#"<point copy="$V"/><point copy="$U"/>"#),
        [false, false]
    );
    assert_eq!(
        held(r#"<point extend="$V"/><point copy="$X"/>"#),
        [true, true]
    );
}

/// `h1`, `K` and `pl` once `K`, made from `pl[1]`, is dragged to 8.
fn dragged(list: &str, tag: &str) -> String {
    let mut doc = load(&format!(
        r#"<setup><math name="h1">5</math><point name="Q">($h1,1)</point>{list}</setup><graph>{tag}</graph><p name="p">$h1 $K $pl</p>"#
    ))
    .unwrap();
    request_prop(&mut doc, "K.x", 8.0);
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// A copy of a list's entry holds the entry's value (COPIES-1.5): its drag
/// reaches no math the entry was written with (DIAGNOSTICS-2.7).
#[test]
fn a_drag_of_a_copy_of_a_lists_entry_changes_only_the_copy() {
    for content in [
        "($h1,1)",
        "<point>($h1,1)</point>",
        "<point>(<math>$h1</math>,1)</point>",
        r#"<point x="$h1" y="1"/>"#,
        r#"<point extend="$Q"/>"#,
        "$Q",
        "<point>(5,1)</point>",
    ] {
        let list = format!(r#"<list name="pl" type="point">{content}</list>"#);
        assert_eq!(
            dragged(&list, r#"<point name="K" copy="$pl[1]"/>"#),
            "5 (8, 1) (5, 1)",
            "{content}"
        );
        let through = format!(r#"{list}<list name="pm" type="point">$pl</list>"#);
        assert_eq!(
            dragged(&through, r#"<point name="K" copy="$pm[1]"/>"#),
            "5 (8, 1) (5, 1)",
            "{content}"
        );
    }
    for content in ["($h1,1)", "<vector>($h1,1)</vector>"] {
        let list = format!(r#"<list name="pl" type="vector">{content}</list>"#);
        assert_eq!(
            dragged(&list, r#"<vector name="K" copy="$pl[1]"/>"#),
            "5 (8, 1) (5, 1)",
            "{content}"
        );
    }
    // An extend is the entry itself.
    let list = r#"<list name="pl" type="point">($h1,1)</list>"#;
    assert_eq!(
        dragged(list, r#"<point name="K" extend="$pl[1]"/>"#),
        "8 (8, 1) (8, 1)"
    );
}

/// A point or a vector in error is not drawn in a graph that shows it: the
/// error is the one thing said (DIAGNOSTICS-2.5, #5833). It stopped the load.
#[test]
fn one_in_error_shown_in_a_graph_is_one_error() {
    for (tag, graph) in [
        ("point", "<graph decorative>$P</graph>"),
        ("vector", "<graph decorative>$P</graph>"),
        ("point", r#"<graph decorative fixed="$b">$P</graph>"#),
    ] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><{tag} name="P">1, 2</{tag}>{graph}"#
        ))
        .unwrap();
        let codes: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        assert_eq!(codes, ["doenet-e0098"], "{tag} {graph}");
    }
}
