//! Each element's html id (ADR 0120, step 5): the component's root name,
//! the shortest reference to it from the document, from the core's own
//! name resolution, as the JavaScript core's `getRendererId` gives it;
//! `_id_<n>` without one, kept across a rebuild; none for a withheld
//! element, which does not count when a name is unique; an opaque id for
//! a component inside one that hides its authored order (a `<matching>`).

use std::collections::HashMap;

use cells_core::api::{Element, Tree};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, Request};

fn view(doc: &Document, flags: DisplayFlags) -> (View, Tree) {
    let mut view = View::new(doc, flags, HashMap::new());
    let root = view.tree(doc);
    (view, root)
}

/// The html id sent for the component `path` names.
fn html_id(doc: &Document, view: &View, root: &Tree, path: &str) -> Option<String> {
    let c = doc
        .resolve_path(path)
        .unwrap_or_else(|| panic!("no {path}"));
    let id = view.id_of(c)?;
    match root.elements.get(&id)? {
        Element::Component {
            html_id: data_html_id,
            ..
        } => data_html_id.clone(),
        Element::Error { .. } => None,
    }
}

/// Every html id sent, of the elements of `name`.
fn html_ids_of(root: &Tree, name: &str) -> Vec<String> {
    root.elements
        .values()
        .filter_map(|e| match e {
            Element::Component {
                component_type: n,
                html_id: data_html_id,
                ..
            } if n == name => data_html_id.clone(),
            _ => None,
        })
        .collect()
}

#[test]
fn a_name_in_two_scopes_is_reached_through_each() {
    let doc = load(
        r#"<section name="s"><p name="P">a</p></section>
<section name="t"><p name="P">b</p></section>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(html_id(&doc, &v, &root, "s.P").as_deref(), Some("s.P"));
    assert_eq!(html_id(&doc, &v, &root, "t.P").as_deref(), Some("t.P"));
    assert_eq!(html_id(&doc, &v, &root, "s").as_deref(), Some("s"));
}

/// Of two shortest paths, the one through the nearest named ancestor, as
/// the current core names it: `prob1.ol`, not `exercises.ol` around it
/// (CORE-REQUESTS row 114, #3960).
#[test]
fn a_name_is_reached_through_its_nearest_named_ancestor() {
    let doc = load(
        r#"<problem name="aProb"><ol name="ol"><li>a</li></ol></problem>
<exercises name="exercises">
  <problem name="prob1"><ol name="ol"><li>b</li></ol></problem>
  <problem extend="$aProb" name="aProbb"/>
</exercises>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(
        html_id(&doc, &v, &root, "prob1.ol").as_deref(),
        Some("prob1.ol")
    );
    assert_eq!(
        html_id(&doc, &v, &root, "aProb.ol").as_deref(),
        Some("aProb.ol")
    );
    assert_eq!(
        html_id(&doc, &v, &root, "aProbb.ol").as_deref(),
        Some("aProbb.ol")
    );
}

/// A plain `<group>` names nothing it holds, as DoenetViewer has it: a
/// number in a group `grp` in a paragraph `p1` is `p1.n1`, while a copy of
/// the group names its clones, `c2.n1` (Cypress animateFromSequence,
/// "animate sourceIndex, array notation").
#[test]
fn a_plain_group_names_nothing_it_holds_and_a_copy_of_one_does() {
    let doc = load(
        r#"<p name="p1">values: <group name="grp"><number name="n1">1</number><number name="n2">2</number></group></p>
<p name="p2"><number name="n1">3</number></p>
<p>copy: <group extend="$grp" name="c2"/></p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(html_id(&doc, &v, &root, "grp.n1").as_deref(), Some("p1.n1"));
    assert_eq!(html_id(&doc, &v, &root, "c2.n2").as_deref(), Some("c2.n2"));
}

#[test]
fn a_repeat_item_is_named_by_its_iteration_and_place() {
    let doc =
        load(r#"<repeatForSequence name="r" length="2"><p>x</p><p>y</p></repeatForSequence>"#)
            .unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    let mut ids = html_ids_of(&root, "p");
    ids.sort();
    assert_eq!(ids, ["r:1:1", "r:1:2", "r:2:1", "r:2:2"]);
}

#[test]
fn a_copy_does_not_take_its_originals_name() {
    let doc = load(
        r#"<group name="g"><p name="P">a</p></group><group name="h" extend="$g"/>
<p name="Q">b</p><p name="R">$Q</p>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    // The original is reached bare; the clone in the container copy only
    // through the copy's name.
    assert_eq!(html_id(&doc, &v, &root, "g.P").as_deref(), Some("P"));
    assert_eq!(html_id(&doc, &v, &root, "h.P").as_deref(), Some("h.P"));
    assert_eq!(html_id(&doc, &v, &root, "Q").as_deref(), Some("Q"));
    // `$Q`'s copy has no name of its own.
    let ids = html_ids_of(&root, "p");
    assert_eq!(ids.iter().filter(|id| id.as_str() == "Q").count(), 1);
}

#[test]
fn an_unnamed_element_keeps_its_id_across_a_rebuild() {
    let mut doc = load(
        r#"<numberInput name="n" prefill="2"/>
<repeatForSequence length="$n"><p>x</p></repeatForSequence>
<p>after</p>"#,
    )
    .unwrap();
    let (mut v, root) = view(&doc, DisplayFlags::default());
    // The ids of the unnamed paragraphs: the repeat's and `after`.
    let unnamed = |root: &Tree| -> Vec<String> {
        html_ids_of(root, "p")
            .into_iter()
            .filter(|id| id.starts_with("_id_"))
            .collect()
    };
    let before = unnamed(&root);
    assert!(!before.is_empty());
    let n = doc.resolve_path("n").unwrap();
    let cell = doc.prop_cells(n, "value").unwrap()[0];
    let tick = doc.request(&[Request { cell, value: 3.0 }]);
    assert!(tick.rebuilt, "a repeat's count rebuilds");
    v.after_tick(&doc, &tick);
    let root = v.tree(&doc);
    let now = unnamed(&root);
    // Every id from before is still sent, and the new iterations have ids.
    for id in &before {
        assert!(now.contains(id), "{id} kept, among {now:?}");
    }
    assert!(now.len() > before.len(), "{before:?} then {now:?}");
}

#[test]
fn a_withheld_element_has_no_id_and_does_not_take_a_name() {
    let doc = load(r#"<hint><p name="P">inside</p></hint><p name="P">outside</p>"#).unwrap();
    // Both shown: `P` names neither.
    let (_, root) = view(&doc, DisplayFlags::default());
    let ids = html_ids_of(&root, "p");
    assert!(!ids.contains(&"P".to_string()), "{ids:?}");
    // The hint withheld: the shown `P` is the only one.
    let exam = DisplayFlags {
        show_hints: false,
        ..DisplayFlags::default()
    };
    let (_, root) = view(&doc, exam);
    assert_eq!(html_ids_of(&root, "p"), ["P"]);
}

// What a repeat makes is reached only through it (NAMES-1.2): a name
// inside an unnamed repeat names no instance, and inside a named one each
// instance is named through the repeat, the first as the second.
#[test]
fn a_name_inside_a_repeat_is_reached_only_through_it() {
    let doc = load(
        r#"<repeat for="1 2" valueName="v"><p name="line">$v</p></repeat>
<repeat name="r" for="1 2" valueName="v"><p name="item">$v</p></repeat>"#,
    )
    .unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    let mut ids = html_ids_of(&root, "p");
    ids.sort();
    assert!(
        !ids.iter().any(|id| id == "line" || id == "item"),
        "{ids:?}"
    );
    assert!(ids.iter().any(|id| id == "r:1"), "{ids:?}");
    assert!(ids.iter().any(|id| id == "r:2"), "{ids:?}");
    assert_eq!(
        ids.iter().filter(|id| id.starts_with("_id_")).count(),
        2,
        "{ids:?}"
    );
}

// A name after a repeat with no index reaches nothing it makes
// (REPEATS-1.2), so an instance's id stays its iteration's however many
// iterations there are, and a rebuild to one does not rename it.
#[test]
fn an_instance_keeps_its_id_when_its_repeat_has_one_iteration() {
    let doc = load(
        r#"<repeatForSequence name="r" length="1"><math name="mi">x</math></repeatForSequence>"#,
    )
    .unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    assert_eq!(html_ids_of(&root, "math"), ["r:1"]);
}

/// What a matching's items hold has an opaque id, not one counted in the
/// order written (`m:2:1`), which would tell which premise and response
/// were written together (CORE-REQUESTS row 104); the matching keeps its
/// name.
#[test]
fn a_matchings_items_have_opaque_ids() {
    let doc = load(
        r#"<matching name="m">
<match><premise><p>one</p></premise><response><p>uno</p></response></match>
<match><premise><p>two</p></premise><response><p>dos</p></response></match>
</matching>"#,
    )
    .unwrap();
    let (v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(html_id(&doc, &v, &root, "m").as_deref(), Some("m"));
    let ids = html_ids_of(&root, "p");
    assert_eq!(ids.len(), 4, "{ids:?}");
    assert!(
        ids.iter()
            .all(|id| id.starts_with("_oid_") && id.len() == 17),
        "{ids:?}"
    );
}

/// A matching or a card sort with no name is named by an id that is the same
/// on every load, whatever the host's entropy, as its `submitted` event says
/// it (SAVING-2.5, #3349); what it holds still has opaque ids.
#[test]
fn an_unnamed_matching_has_the_same_id_on_every_load() {
    let doc = load(
        r#"<matching><match><premise><p>one</p></premise><response>uno</response></match></matching>
<cardSort><pile><card><p>a1</p></card></pile><card>c</card></cardSort>
<repeatForSequence name="r" length="2"><matching><match><premise>x</premise><response>y</response></match></matching></repeatForSequence>"#,
    )
    .unwrap();
    let ids = |salt: u64, tag: &str| {
        let mut view = View::with_salt(&doc, DisplayFlags::default(), HashMap::new(), salt);
        html_ids_of(&view.tree(&doc), tag)
    };
    for tag in ["matching", "cardSort"] {
        assert_eq!(ids(1, tag), ids(2, tag), "{tag}");
        assert!(
            ids(1, tag).iter().all(|id| !id.starts_with("_oid_")),
            "{tag}"
        );
    }
    let items = ids(1, "p");
    assert!(items.iter().all(|id| id.starts_with("_oid_")), "{items:?}");
    assert_ne!(items, ids(2, "p"));
}

/// A copy `$g` of a graph goes to its source (CORE-REQUESTS row 85): its
/// graph carries the `$g` written, and its point the original point.
#[test]
fn a_copy_carries_its_source_nodes() {
    let doc = load(r#"<graph name="g"><point name="P">(1,2)</point></graph>$g"#).unwrap();
    let (_, root) = view(&doc, DisplayFlags::default());
    let nodes = |name: &str| -> Vec<Option<u32>> {
        let mut v: Vec<Option<u32>> = root
            .elements
            .values()
            .filter_map(|e| match e {
                Element::Component {
                    component_type: n,
                    node,
                    ..
                } if n == name => Some(*node),
                _ => None,
            })
            .collect();
        v.sort();
        v
    };
    let graphs = nodes("graph");
    let points = nodes("point");
    assert_eq!(graphs.len(), 2);
    assert!(graphs.iter().all(Option::is_some), "{graphs:?}");
    assert_ne!(graphs[0], graphs[1], "the copy's graph carries the `$g`");
    assert_eq!(points.len(), 2);
    assert!(points[0].is_some() && points[0] == points[1], "{points:?}");
}

/// A choice's content is named through the choice, as the current core's
/// root names reach it, in a copy too: `m2.cc.a`, not `m2.a`, so copies
/// share no id; a group is passed through (CORE-REQUESTS row 213).
#[test]
fn a_choices_content_is_named_through_the_choice_in_a_copy_too() {
    for (src, tag, ids) in [
        (
            r#"<module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><conditionalContent condition="true" name="cc"><answer name="a">x</answer></conditionalContent></module><module copy="$m" name="m2"/>"#,
            "answer",
            ["cc.a", "m2.cc.a"],
        ),
        (
            r#"<section name="s"><conditionalContent name="cc"><case condition="true"><p name="a">x</p></case></conditionalContent></section><section copy="$s" name="s2"/>"#,
            "p",
            ["cc.a", "s2.cc.a"],
        ),
        (
            r#"<section name="s"><select name="sel"><option><p name="a">x</p></option></select></section><section copy="$s" name="s2"/>"#,
            "p",
            ["s2.sel.a", "sel.a"],
        ),
        (
            r#"<section name="s"><group name="g"><p name="a">x</p></group></section><section copy="$s" name="s2"/>"#,
            "p",
            ["a", "s2.a"],
        ),
    ] {
        let doc = load(src).unwrap();
        let (_v, root) = view(&doc, DisplayFlags::default());
        let mut got = html_ids_of(&root, tag);
        got.sort();
        assert_eq!(got, ids, "{src}");
    }
    let doc = load(
        r#"<conditionalContent condition="true" name="cc"><answer name="a">x</answer></conditionalContent>"#,
    )
    .unwrap();
    let (_v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(html_ids_of(&root, "answer"), ["cc.a"]);
}

/// Content another document gave is named from the element holding it,
/// its edge (NAMES-1.6): `gradedApplet.cc.a`, not `cc.a` (row 213).
#[test]
fn external_content_is_named_from_its_edge() {
    use cells_core::testing::dast::{document, el, load as load_dast};
    let dast = document([el("section").name("gradedApplet").child(
        el("conditionalContent")
            .name("cc")
            .attr("condition", "true")
            .source_doc(1)
            .child(el("answer").name("a").text("x").source_doc(1)),
    )]);
    let doc = load_dast(dast).unwrap();
    let (_v, root) = view(&doc, DisplayFlags::default());
    assert_eq!(html_ids_of(&root, "answer"), ["gradedApplet.cc.a"]);
}

/// An equation alone in its iteration is named in it, as on the current
/// core: a link to it goes to `#r:2.eq` (#2934). Any other component alone
/// in one is the iteration, `#Ps:2` (repeat.md), and what it holds is named
/// from there, `r:2.a`, but for what a repeat in it makes.
#[test]
fn an_equation_alone_in_its_iteration_has_its_own_name_after_it() {
    let doc = load(
        r#"<repeatForSequence name="r" length="2"><men name="eq">x</men></repeatForSequence><mdn><repeat name="q" for="1 2"><mrow name="eq">x</mrow></repeat></mdn><repeat name="t" for="1 2"><repeat name="u" for="1 2"><p name="p"/></repeat></repeat><repeat name="g" for="1 2"><group name="h"><p name="a"/></group></repeat><graph><repeat name="Ps" for="1 2" valueName="v"><point name="P">($v, 1)</point></repeat></graph>"#,
    )
    .unwrap();
    let mut v = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = v.tree(&doc);
    for (path, id) in [
        ("r[2].eq", "r:2.eq"),
        ("t[2].u[1].p", "t:2.u:1"),
        ("g[2].a", "g:2.a"),
        ("Ps[2].P", "Ps:2"),
    ] {
        assert_eq!(html_id(&doc, &v, &root, path).as_deref(), Some(id));
    }
    let row = doc.resolve_path("q[2].eq").unwrap();
    assert_eq!(v.html_id(row), Some("q:2.eq"));
}

/// Every entry of a list whose count follows an index has its id, also one
/// there only later: a list of a spreadsheet row's points, one blank while
/// the index names no row, `l:1`, `l:2` and `l:3` when it does. A cell with
/// no point is the blank among them (spreadsheet.points-in-cells, #2970).
#[test]
fn entries_a_list_gains_have_their_ids() {
    let mut doc = load(
        r#"<spreadsheet name="s" minNumRows="1" minNumColumns="3"><row><cell>(1,2)</cell><cell>B</cell><cell>(3,4)</cell></row></spreadsheet><mathInput name="n"/><p><pointList name="l" extend="$s.pointsInRows[$n]"/></p>"#,
    )
    .unwrap();
    let mut v = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let first = v.tree(&doc);
    assert_eq!(html_ids_of(&first, "point"), ["l:1"]);
    let n = doc.resolve_path("n").unwrap();
    let one = doc.parse_math_for(n, "1").unwrap();
    doc.act(n, "updateImmediateValue", &[one]);
    doc.act(n, "updateValue", &[]);
    let again = v.tree(&doc);
    let mut shown: Vec<(String, String)> = (again.elements.values())
        .filter_map(|e| match e {
            Element::Component {
                component_type,
                html_id,
                properties,
                ..
            } if component_type == "point" => Some((
                html_id.clone()?,
                properties["coordsLatex"].as_str()?.to_string(),
            )),
            _ => None,
        })
        .collect();
    shown.sort();
    let coords = |x: u8, y: u8| format!("\\left( {x}, {y} \\right)");
    let expected = [
        ("l:1", coords(1, 2)),
        ("l:2", "＿".into()),
        ("l:3", coords(3, 4)),
    ];
    assert_eq!(shown, expected.map(|(id, latex)| (id.to_string(), latex)));
}

/// A point whose coordinates are blank shows them (`( ＿, ＿ )`), also in a
/// list whose count a value gives: a cobweb's vertex computed from a blank is
/// a point, where a spreadsheet's place may hold none ("an initial point from
/// an input that is empty, a number and a point", cobwebPolyline.md).
#[test]
fn a_blank_vertex_in_a_counted_list_shows_its_coordinates() {
    let doc = load(
        r#"<setup><function name="f">x^2</function></setup><mathInput name="x0"/><graph><cobwebPolyline name="a" function="$f" initialPoint="$x0" numPoints="2" lockToSolution/></graph><p name="p">$a.vertices</p>"#,
    )
    .unwrap();
    let mut v = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let mut shown: Vec<String> = (v.tree(&doc).elements.values())
        .filter_map(|e| match e {
            Element::Component {
                component_type,
                properties,
                ..
            } if component_type == "point" => Some(properties["coordsLatex"].as_str()?.to_string()),
            _ => None,
        })
        .collect();
    shown.sort();
    let pair = |x: &str| format!("\\left( ＿, {x} \\right)");
    assert_eq!(shown, [pair("0"), pair("＿")]);
}

/// So does one in a list of a count the DoenetML gives; an entry that names
/// nothing is one blank there (LISTS-1.2).
#[test]
fn a_blank_vertex_in_a_list_of_a_written_count_shows_its_coordinates() {
    let doc = load(
        r#"<setup><function name="f">x^2</function><point name="P">(<math/>,<math/>)</point></setup><mathInput name="x0"/><graph><cobwebPolyline name="a" function="$f" initialPoint="$x0" numPoints="2" lockToSolution/></graph><p name="p"><list name="l" type="point">$a.vertices[2] $P</list><list name="k" type="point">$l[3]</list></p>"#,
    )
    .unwrap();
    let mut v = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = v.tree(&doc);
    let mut shown: Vec<(String, String)> = (tree.elements.iter())
        .filter_map(|(id, e)| match e {
            Element::Component {
                component_type,
                properties,
                ..
            } if component_type == "point" => Some((
                id.to_string(),
                properties["coordsLatex"].as_str()?.to_string(),
            )),
            _ => None,
        })
        .collect();
    shown.sort();
    let shown: Vec<&str> = shown.iter().map(|(_, latex)| latex.as_str()).collect();
    let pair = "\\left( ＿, ＿ \\right)";
    assert_eq!(shown, [pair, pair, "＿"]);
}
