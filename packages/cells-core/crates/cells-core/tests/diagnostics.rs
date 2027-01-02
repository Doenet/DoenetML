//! Diagnostics: the list `diagnose` returns is a function of the DAST
//! alone, covers every option of a select and every repeat body whatever
//! the seed or the counts, and a load reports the same errors. A tick never
//! adds one.

use cells_core::CompIdx;
use std::collections::BTreeSet;

use cells_core::build::Repeat;
use cells_core::components::ComponentType;
use cells_core::dast::NodeId;
use cells_core::testing::test_utils::{
    dast_json, golden_paths, load, load_with_seed, repo_root, stem,
};
use cells_core::{Diagnostic, DiagnosticKind, Document, LoadOptions, Request, diagnose};

fn diagnose_src(src: &str) -> Vec<Diagnostic> {
    let dast = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
    diagnose(&dast)
}

fn errors(list: &[Diagnostic]) -> Vec<&Diagnostic> {
    list.iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .collect()
}

/// (kind, code, node) of each entry: what two lists are compared on.
fn keys(list: &[Diagnostic]) -> BTreeSet<(DiagnosticKind, &'static str, Option<NodeId>)> {
    list.iter().map(|d| (d.kind, d.code, d.node)).collect()
}

#[test]
fn an_element_that_fails_becomes_an_error_component_and_the_rest_loads() {
    let doc =
        load(r#"<boolean name="f">true</boolean><p name="p"><point name="q" x="1" draggable="$f $f"/></p><number name="n">3</number>"#).unwrap();
    assert_eq!(doc.value("n", "value"), Some(3.0));
    let errs = errors(doc.diagnostics());
    assert_eq!(errs.len(), 1, "{:?}", doc.diagnostics());
    assert_eq!(errs[0].code, "cells-banned");
    // The box stands where the point was, carrying its diagnostic's index.
    let boxes: Vec<_> = CompIdx::below(doc.n_components())
        .filter(|&c| doc.component_type(c) == ComponentType::Error)
        .collect();
    assert_eq!(boxes.len(), 1);
    let b = boxes[0];
    assert_eq!(
        doc.components.parent[b.index()],
        doc.resolve_path("p").unwrap()
    );
    // Its node names its diagnostic; it has no cells of its own.
    assert_eq!(doc.components.dast_node[b.index()], errs[0].node.unwrap());
    assert!(doc.comp_cells(b).is_empty());
    // A box keeps its name (ADR 0027).
    assert_eq!(doc.resolve_path("q"), Some(b));
}

/// A reference to a box resolves, and reads as undefined with no
/// diagnostic of its own.
#[test]
fn a_reference_to_a_boxed_element_reads_undefined() {
    let doc = load(r#"<boolean name="f">true</boolean><number name="a" hide="$f )">1</number><number name="b">$a + 1</number><number name="c">2</number>"#).unwrap();
    assert_eq!(doc.value("c", "value"), Some(2.0));
    assert!(doc.value("b", "value").unwrap().is_nan());
    let errs = errors(doc.diagnostics());
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(errs[0].message.contains("$f )"), "{}", errs[0].message);
}

/// One wrong element is one error: what names it, through a prop or
/// through another element, is not reported unknown.
#[test]
fn a_box_does_not_cascade() {
    let src = r#"<text name="s">a</text><point name="P" extend="$s"/><number name="n">$P.x</number><p name="t">$n</p>"#;
    let doc = load(src).unwrap();
    let errs = errors(doc.diagnostics());
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert_eq!(errs[0].code, "doenet-e0065");
    assert!(doc.value("n", "value").unwrap().is_nan());
    assert_eq!(keys(&diagnose_src(src)), keys(doc.diagnostics()));
}

/// An extend of a box is planned from nothing, so it is boxed in turn,
/// reporting nothing of its own: the referent's error is reported once
/// (DIAGNOSTICS-2.4).
#[test]
fn an_extend_of_a_box_is_boxed_and_reports_nothing_more() {
    let doc =
        load(r#"<text name="s">a</text><graph><point name="P" extend="$s"/><point name="Q" extend="$P" x="2"/></graph>"#)
            .unwrap();
    let errs = errors(doc.diagnostics());
    assert_eq!(errs.len(), 1, "{errs:?}");
    let q = doc.resolve_path("Q").unwrap();
    assert_eq!(doc.component_type(q), ComponentType::Error);
}

#[test]
fn an_unchosen_option_is_still_diagnosed() {
    // The bad reference resolves at expand, so only a build of the option
    // finds it: the load's check builds every option, whatever is drawn.
    let src = r#"<point name="p"/>
      <select name="s">
        <option><number name="a">1</number></option>
        <option><number name="a">$p+1</number></option>
      </select>"#;
    let list = diagnose_src(src);
    assert_eq!(errors(&list).len(), 1, "{list:?}");
    assert_eq!(errors(&list)[0].code, "cells-bad-math");
    // Every seed reports it, whichever option it draws: the load's check
    // builds every option (ADR 0014), so its list is `diagnose`'s.
    for seed in 0..8 {
        let doc = load_with_seed(src, seed).unwrap();
        assert_eq!(keys(doc.diagnostics()), keys(&list), "seed {seed}");
    }
}

#[test]
fn a_repeat_body_at_count_zero_is_still_diagnosed() {
    // The cycle check's abstract build stamps the body once at load, so the
    // load boxes it too; `diagnose` reports the same.
    let src = r#"<point name="p"/><repeatForSequence name="r" length="0"><number name="x">$p+1</number></repeatForSequence>"#;
    let doc = load(src).unwrap();
    let list = diagnose_src(src);
    assert_eq!(errors(&list).len(), 1, "{list:?}");
    assert_eq!(keys(doc.diagnostics()), keys(&list));
    assert_eq!(doc.structure.repeats[0].iterations, 0);
}

/// An attribute nothing in the core reads is an error, and its element is
/// made without it (DIAGNOSTICS-2.8); the error names the attribute, and
/// `diagnose` reports the same one.
#[test]
fn an_attribute_nothing_reads_is_an_error_and_the_tag_is_made_without_it() {
    let src = r#"<point name="p" x="1" bogus="false"/><number name="n">3</number>"#;
    let doc = load(src).unwrap();
    assert_eq!(doc.value("n", "value"), Some(3.0));
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(
        doc.component_type(p),
        ComponentType::Point,
        "the point is made"
    );
    assert_eq!(doc.value("p", "x"), Some(1.0));
    let errs = errors(doc.diagnostics());
    assert_eq!(errs.len(), 1, "{:?}", doc.diagnostics());
    assert_eq!(errs[0].code, "doenet-e0004");
    assert!(
        errs[0].message.contains("'bogus'") && errs[0].message.contains("<point>"),
        "{}",
        errs[0].message
    );
    assert_eq!(keys(&diagnose_src(src)), keys(doc.diagnostics()));
}

/// An author's `<document>` with such an attribute: the attribute is an
/// error and ignored (DIAGNOSTICS-2.8, DIAGNOSTICS-2.5), and the document loads with
/// its content (once a panic in the check's and the build's aggregates).
#[test]
fn a_document_with_an_attribute_nothing_reads_loads() {
    let src = r#"<document bogus="es"><table name="t"/><answer>x</answer></document>"#;
    let doc = load(src).unwrap();
    assert_eq!(
        errors(doc.diagnostics()).len(),
        1,
        "{:?}",
        doc.diagnostics()
    );
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "doenet-e0004" && d.message.contains("'bogus'")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(keys(&diagnose_src(src)), keys(doc.diagnostics()));
}

/// Every element with such an attribute is reported in one load, each on
/// its own node, and each element, its content included, is made.
#[test]
fn every_unread_attribute_is_reported_at_once() {
    let src = r#"<number name="a" simplify>1</number>
        <p name="p" fixAxes><number name="b" simplify>2</number></p>
        <number name="c">3</number>"#;
    let doc = load(src).unwrap();
    assert_eq!(doc.value("c", "value"), Some(3.0));
    assert_eq!(doc.value("b", "value"), Some(2.0));
    let errs = errors(doc.diagnostics());
    let mut messages: Vec<_> = errs.iter().map(|d| d.message.as_str()).collect();
    messages.sort();
    assert_eq!(errs.len(), 3, "{messages:?}");
    assert!(messages[0].contains("'fixAxes'") && messages[0].contains("<p>"));
    assert!(messages[1].contains("'simplify'") && messages[1].contains("<number>"));
    assert!(messages[2].contains("'simplify'") && messages[2].contains("<number>"));
}

/// An attribute a renderer reads is not refused: one every type may carry
/// (`styleNumber`, `displayDecimals`) or one a type declares as its
/// renderer's (`to` on a `<ref>`), in any case. Nor is anything inside the
/// normalizer's own elements, such as a repeat's `indexName`.
#[test]
fn presentation_attributes_and_the_normalizers_elements_are_not_refused() {
    let src = r#"<graph><point name="p" x="1" styleNumber="2" DISPLAYDECIMALS="1"/></graph>
        <p><ref to="https://doenet.org">Doenet</ref></p>
        <repeatForSequence name="r" from="1" to="2" indexName="i"><number name="k">$i</number></repeatForSequence>"#;
    let doc = load(src).unwrap();
    assert!(
        errors(doc.diagnostics()).is_empty(),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.value("p", "x"), Some(1.0));
    assert_eq!(doc.value("r[2].k", "value"), Some(2.0));
}

#[test]
fn a_cycle_is_reported_on_the_component_it_names_and_the_rest_renders() {
    let src = r#"<point name="a" x="$b.x"/><point name="b" x="$a.x"/><number name="ok">3</number>"#;
    let doc = load(src).expect("a cycle boxes, not fails");
    assert_eq!(doc.value("ok", "value"), Some(3.0));
    let list = diagnose_src(src);
    let cycle = list
        .iter()
        .find(|d| d.code == "doenet-e0005")
        .unwrap_or_else(|| panic!("{list:?}"));
    assert!(cycle.node.is_some(), "{cycle:?}");
}

#[test]
fn accessibility_findings_are_structural() {
    let list = diagnose_src(
        r#"<graph name="g1"/>
           <graph name="g2"><shortDescription>A graph</shortDescription></graph>
           <graph name="g3" decorative/>
           <mathInput name="m1"/>
           <mathInput name="m2"><shortDescription>first</shortDescription></mathInput>
           <mathInput name="m3" labelIsName/>
           <numberInput name="n1"><label>n</label></numberInput>"#,
    );
    let a11y: Vec<_> = list
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Accessibility)
        .collect();
    assert_eq!(a11y.len(), 2, "{list:?}");
    assert_eq!(a11y[0].code, "doenet-a0001");
    assert_eq!(a11y[0].level, Some(1));
    assert_eq!(
        a11y[0]
            .args
            .get("component")
            .map(ToString::to_string)
            .as_deref(),
        Some("graph")
    );
    assert!(a11y[0].message.contains("`<graph>`"));
    assert_eq!(a11y[1].code, "doenet-a0003");
    assert!(
        a11y[1].message.contains("`<mathInput>`"),
        "{}",
        a11y[1].message
    );
    // The same list from a load: the elements all stamp.
    let doc = load(r#"<graph name="g1"/>"#).unwrap();
    assert_eq!(doc.diagnostics().len(), 1);
    assert_eq!(doc.diagnostics()[0].code, "doenet-a0001");
}

/// Lint may run before the compile: an attribute only lint looks up is
/// still unread, and still refused where nothing else reads it.
#[test]
fn lint_records_no_read() {
    let dast = cells_core::dast::load(
        dast_json(r#"<graph decorative/><mathInput label="x" labelIsName/>"#).as_bytes(),
    )
    .unwrap();
    assert!(cells_core::lint(&dast).is_empty());
    let n_attrs: u32 = NodeId::below(dast.len())
        .map(|n| dast.attrs(n).len() as u32)
        .sum();
    assert!(n_attrs >= 3);
    for n in NodeId::below(dast.len()) {
        for a in dast.attrs(n) {
            assert!(!dast.attr_read(a), "{} read", dast.attr_name(a));
        }
    }
}

#[test]
fn a_rebuild_keeps_the_boxes_and_adds_nothing() {
    let mut doc = load(
        r#"<numberInput name="n" value="1"/>
           <boolean name="f">true</boolean><point name="q" x="1" draggable="$f $f"/>
           <repeatForSequence name="r" length="$n"><number name="x">1</number></repeatForSequence>"#,
    )
    .unwrap();
    let before = doc.diagnostics().to_vec();
    assert_eq!(errors(&before).len(), 1);
    let cell = doc.cell("n", "value").unwrap();
    let out = doc.request(&[Request { cell, value: 3.0 }]);
    assert!(out.rebuilt && out.rebuild_error.is_none(), "{out:?}");
    assert_eq!(doc.diagnostics(), &before[..]);
}

/// The list alone, which an editor shows, is a load's in every way (ADR
/// 0013): what can never work is an error in both (VALUES-1.4).
#[test]
fn the_list_alone_is_the_one_a_load_has() {
    let mix = r#"<setup><point name="P" xs="1 2"/></setup><math>$P.xs + 1</math>"#;
    for src in [
        mix,
        r#"<textInput name="t"/><answer><mathInput/><award>$t</award></answer>"#,
        r#"<choiceInput name="c"><choice><math>(1,2)</math></choice><choice>cat</choice></choiceInput><point extend="$c.selectedValue"/>"#,
        r#"<div name="q">Q<point>(1,2)<label>$c[1]</label></point></div><collect name="c" from="$w" componentType="div"/><section name="w"><div>$q</div></section>"#,
        r#"<number name="n">0</number><graph fixed><point name="P" styleNumber="$n"/></graph>"#,
        r#"<boolean name="b">false</boolean><section name="s" weight="3" aggregateScores="$b"><answer>x</answer></section>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(!doc.diagnostics().is_empty(), "{src}: nothing to compare");
        assert_eq!(diagnose_src(src), doc.diagnostics(), "{src}");
    }
    let list = diagnose_src(mix);
    let told = list.iter().find(|d| d.code == "doenet-w0203").unwrap();
    assert_eq!(told.kind, DiagnosticKind::Error);
}

/// Every golden document and fixture: `diagnose` is the same list however
/// many times it runs, and what each load at any seed reports, before and
/// after its counts move, is within it.
#[test]
fn every_load_reports_within_the_exhaustive_list() {
    let docs = documents();
    assert!(docs.len() >= 10, "the golden set is missing");
    for (name, bytes) in &docs {
        let dast = cells_core::dast::load(bytes).unwrap();
        let list = diagnose(&dast);
        assert_eq!(list, diagnose(&dast), "{name}: diagnose is not stable");
        let all = keys(&list);
        for seed in 0..4u64 {
            let Ok((mut doc, _)) = Document::load(
                bytes,
                LoadOptions {
                    seed,
                    ..Default::default()
                },
            ) else {
                // A load fails only for what has no element to box (a
                // cycle), which the list carries without a node.
                assert!(list.iter().any(|d| d.node.is_none()), "{name} seed {seed}");
                continue;
            };
            let own = keys(doc.diagnostics());
            assert!(
                own.is_subset(&all),
                "{name} seed {seed}: {:?} not in {:?}",
                own.difference(&all),
                all
            );
            for count in [0.0, 3.0] {
                let requests: Vec<Request> = doc
                    .structure
                    .repeats
                    .clone()
                    .iter()
                    .map(|r| Request {
                        cell: count_cell(&doc, r),
                        value: count,
                    })
                    .collect();
                if requests.is_empty() {
                    break;
                }
                // A count is no input's prop: moving it is unchecked.
                let out = cells_core::testing::request_unchecked(&mut doc, &requests);
                assert!(
                    out.rebuild_error.is_none(),
                    "{name} seed {seed} count {count}: {out:?}"
                );
                let own = keys(doc.diagnostics());
                assert!(
                    own.is_subset(&all),
                    "{name} seed {seed} count {count}: {own:?}"
                );
            }
        }
    }
}

fn count_cell(doc: &Document, r: &Repeat) -> cells_core::CellIdx {
    let pi = doc.component_type(r.comp).count_prop().unwrap();
    doc.comp_cells(r.comp)[pi]
}

/// (name, DAST bytes) of every golden document, `sir`, and every
/// generated fixture present.
fn documents() -> Vec<(String, Vec<u8>)> {
    let root = repo_root();
    let mut out: Vec<(String, Vec<u8>)> = golden_paths()
        .iter()
        .filter(|p| p.exists())
        .map(|p| {
            let src = std::fs::read_to_string(p).unwrap();
            (stem(p), dast_json(&src).into_bytes())
        })
        .collect();
    let mut generated: Vec<_> = std::fs::read_dir(root.join("fixtures"))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    generated.retain(|p| p.extension().is_some_and(|x| x == "json"));
    generated.sort();
    for p in generated {
        out.push((stem(&p), std::fs::read(&p).unwrap()));
    }
    out
}

/// Errors planning finds are boxed where they arise, so a document with
/// several independent ones plans once, not once per error.
#[test]
fn independent_errors_plan_once() {
    let dast = cells_core::dast::load(
        dast_json(
            r#"<boolean name="f">true</boolean><point name="a" x="1" draggable="$f $f"/><number name="b" hide="$f )">2</number>
               <bogusTag name="c"/><p><otherBogusTag/> and $b</p><number name="d">4</number>"#,
        )
        .as_bytes(),
    )
    .unwrap();
    cells_core::trace::start();
    let list = diagnose(&dast);
    let plans = cells_core::trace::finish()
        .iter()
        .filter(|s| s.name == "plan")
        .count();
    assert_eq!(errors(&list).len(), 4, "{list:?}");
    assert_eq!(plans, 1);
}

/// An element boxed where it fails takes what is under it along: its
/// children and its repeat's body are not built or diagnosed, and a
/// reference to them reads as undefined.
#[test]
fn what_is_under_a_box_is_not_built() {
    let src = r#"<text name="sz">small</text><graph name="g" size="$sz $sz"><point name="A" x="2+"/></graph>
        <repeatForSequence name="r" length="3+"><number name="x">4+</number></repeatForSequence>
        <number name="n">$A.x</number><number name="m">$r[1].x</number><number name="k">5</number>"#;
    let doc = load(src).unwrap();
    let errs = errors(doc.diagnostics());
    assert_eq!(errs.len(), 2, "{errs:?}");
    assert!(
        errs.iter()
            .all(|e| e.message.contains("size") || e.message.contains("3+")),
        "{errs:?}"
    );
    assert!(doc.value("n", "value").unwrap().is_nan());
    assert!(doc.value("m", "value").unwrap().is_nan());
    assert_eq!(doc.value("k", "value"), Some(5.0));
    assert_eq!(keys(&diagnose_src(src)), keys(doc.diagnostics()));
}

/// Outlining settles a `<math>`'s type from its own text, each `$ref` one
/// token, and its planner plans it as that type.
#[test]
fn a_maths_type_is_settled_from_its_text() {
    // Every `<math>` is a math, a tuple holding its entries (ADR 0064 §1).
    let src = r#"<number name="n">2</number>
        <math name="a">($n, 2)</math><math name="b">(1, $n, 3)</math>
        <math name="d">($n)</math><math name="e">x + $n</math><math name="g"/>
        <number name="ax">$a.x</number>"#;
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for name in ["a", "b", "d", "e", "g"] {
        assert_eq!(
            doc.component_type(doc.resolve_path(name).unwrap()),
            ComponentType::Math,
            "{name}"
        );
    }
    assert_eq!(
        (doc.value("ax", "value"), doc.value("d", "value")),
        (Some(2.0), Some(2.0))
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("b").unwrap()),
        "(1, 2, 3)"
    );
}

/// An extend of an element that fails while planning is boxed when linking,
/// reporting nothing of its own, whichever is written first.
#[test]
fn an_extend_of_an_element_boxed_while_planning_is_boxed_in_any_order() {
    let p = r#"<point name="P" x="1" y="1" draggable="$f $f"/>"#;
    let q = r#"<point name="Q" extend="$P" x="2"/>"#;
    let r = r#"<point name="R" extend="$Q"/>"#;
    for src in [
        format!(r#"<boolean name="f">true</boolean><graph>{p}{q}{r}</graph>"#),
        format!(r#"<boolean name="f">true</boolean><graph>{r}{q}{p}</graph>"#),
    ] {
        let doc = load(&src).unwrap();
        let mut codes: Vec<_> = errors(doc.diagnostics()).iter().map(|d| d.code).collect();
        codes.sort();
        assert_eq!(codes, ["cells-banned"], "{src}");
        assert_eq!(keys(&diagnose_src(&src)), keys(doc.diagnostics()), "{src}");
    }
}

/// An element that fails after a container copy cloned what is under it
/// is boxed in place, and the copy is boxed with its clones when linking:
/// the document compiles once.
#[test]
fn a_failure_under_a_cloned_subtree_compiles_once() {
    for (src, plans_wanted, cause) in [
        // Fails while planning.
        (
            r#"<graph name="C" extend="$X"/><graph name="A" size="$sz $sz"><graph name="X"><point name="p" x="1"/></graph></graph><text name="sz">small</text><boolean name="f">true</boolean><number name="k" hide="$f )">2</number>"#,
            1,
            "size",
        ),
        // An extend of what holds a select of a point: it once failed as
        // making the select anew, and now links the select to its
        // original's (#3868), so the cloned subtree holds no failure of its
        // own. The unread attribute is boxed in place and takes no plan of
        // its own (ADR 0030): still one plan.
        (
            r#"<graph name="R"><point name="q"/><select><option><point/></option></select></graph><graph name="C" extend="$X"/><graph name="A" extend="$R"><graph name="X"><point name="p" x="1"/></graph></graph><number name="n" bogus="1">2</number><boolean name="f">true</boolean><number name="k" hide="$f )">2</number>"#,
            1,
            "attribute 'bogus'",
        ),
    ] {
        let dast = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
        cells_core::trace::start();
        let list = diagnose(&dast);
        let plans = cells_core::trace::finish()
            .iter()
            .filter(|s| s.name == "plan")
            .count();
        let messages: Vec<_> = errors(&list).iter().map(|d| d.message.clone()).collect();
        // The extend of the box reports nothing of its own (DIAGNOSTICS-2.4).
        assert!(!messages.iter().any(|m| m.contains("'$X'")), "{messages:?}");
        assert!(messages[0].contains(cause), "{messages:?}");
        assert!(messages.last().unwrap().contains("$f )"), "{messages:?}");
        assert_eq!(plans, plans_wanted, "{src}");
        let doc = load(src).unwrap();
        assert_eq!(keys(&diagnose_src(src)), keys(doc.diagnostics()), "{src}");
    }
}

/// A clone reads its original: an original boxed for its own error after
/// it was cloned takes its clone along silently, the original's error the
/// only diagnostic; the copy itself stands, and a reference to the clone
/// reads as undefined.
#[test]
fn a_clone_of_an_element_boxed_later_is_boxed_silently() {
    let src = r#"<boolean name="f">true</boolean><graph name="X"><point name="p" x="1" draggable="$f $f"/><point name="q" x="2"/></graph>
        <graph name="C" extend="$X"/><number name="n">$C.p.x</number><number name="m">$C.q.x</number>"#;
    let dast = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
    cells_core::trace::start();
    let list = diagnose(&dast);
    let plans = cells_core::trace::finish()
        .iter()
        .filter(|s| s.name == "plan")
        .count();
    assert_eq!(plans, 1);
    let errs = errors(&list);
    assert_eq!(errs.len(), 1, "{list:?}");
    assert!(errs[0].message.contains("'draggable'"), "{errs:?}");
    let doc = load(src).unwrap();
    assert!(doc.value("n", "value").unwrap().is_nan());
    assert_eq!(doc.value("m", "value"), Some(2.0));
    assert_eq!(
        doc.component_type(doc.resolve_path("C").unwrap()),
        ComponentType::Graph
    );
    assert_eq!(keys(&list), keys(doc.diagnostics()));
}

/// An element with an attribute nothing read is made without it, found
/// when linking, so the document plans once. A point that is a box under
/// it is one error; a reference into it reads undefined, and an extend of
/// it is boxed with it as the cause.
#[test]
fn an_unread_attribute_boxes_nothing_and_plans_once() {
    let src = r#"<boolean name="f">true</boolean><graph name="g" bogus="1"><point name="A" x="1" draggable="$f $f"/></graph>
        <number name="n">$A.x</number><point name="Q" extend="$A"/>
        <number name="k">5</number>"#;
    let dast = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
    cells_core::trace::start();
    let list = diagnose(&dast);
    let plans = cells_core::trace::finish()
        .iter()
        .filter(|s| s.name == "plan")
        .count();
    assert_eq!(plans, 1);
    let mut codes: Vec<_> = errors(&list).iter().map(|d| d.code).collect();
    codes.sort();
    assert_eq!(codes, ["cells-banned", "doenet-e0004"], "{list:?}");
    let doc = load(src).unwrap();
    assert_eq!(
        doc.component_type(doc.resolve_path("g").unwrap()),
        ComponentType::Graph
    );
    assert!(doc.value("n", "value").unwrap().is_nan());
    assert_eq!(doc.value("k", "value"), Some(5.0));
    assert_eq!(keys(&list), keys(doc.diagnostics()));
}

/// A reference through an element boxed while planning, and a copy of
/// what is under it, plan the same whichever is planned first.
#[test]
fn what_reads_a_box_made_while_planning_does_not_depend_on_order() {
    let g = r#"<text name="sz">small</text><graph name="g" size="$sz $sz"><point name="A" x="1"/></graph>"#;
    let n = r#"<number name="n">$g.A.x</number>"#;
    let q = r#"<point name="Q" extend="$g.A"/>"#;
    let k = r#"<number name="k">5</number>"#;
    let mut seen = None;
    for src in [format!("{g}{n}{q}{k}"), format!("{n}{q}{k}{g}")] {
        let doc = load(&src).unwrap();
        assert!(doc.value("n", "value").unwrap().is_nan(), "{src}");
        assert_eq!(doc.value("k", "value"), Some(5.0), "{src}");
        let mut codes: Vec<_> = errors(doc.diagnostics()).iter().map(|d| d.code).collect();
        codes.sort();
        assert_eq!(codes, ["cells-unsupported"], "{src}");
        assert_eq!(keys(&diagnose_src(&src)), keys(doc.diagnostics()), "{src}");
        let count = errors(doc.diagnostics()).len();
        assert_eq!(*seen.get_or_insert(count), count);
    }
}

/// The codes of a list's errors, sorted, and how often the document was
/// planned to find them.
fn error_codes_and_plans(src: &str) -> (Vec<&'static str>, usize) {
    let dast = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
    cells_core::trace::start();
    let list = diagnose(&dast);
    let plans = cells_core::trace::finish()
        .iter()
        .filter(|s| s.name == "plan")
        .count();
    let mut codes: Vec<_> = errors(&list).iter().map(|d| d.code).collect();
    codes.sort();
    (codes, plans)
}

/// What an element reads of the graph it sits in is read of an ancestor,
/// so the tree holds the dependency (ADR 0050, decision 2): a graph that
/// is boxed while planning takes what is in it with it, in one compile,
/// and a reference from outside to what is in it is a reference to a box.
#[test]
fn what_sits_in_a_boxed_graph_is_boxed_with_it() {
    let src = r#"<text name="sz">small</text><graph name="g" size="$sz $sz"><parabola name="p"/></graph>
            <number name="n" extend="$p.vertex.x"/><number name="k">5</number>"#;
    let (codes, plans) = error_codes_and_plans(src);
    assert_eq!(codes, ["cells-unsupported"]);
    assert_eq!(plans, 1);
    let doc = load(src).unwrap();
    assert_eq!(doc.value("k", "value"), Some(5.0));
    assert_eq!(keys(&diagnose_src(src)), keys(doc.diagnostics()));
}

/// The same for the nearest container whose `fixed` an element inherits
/// (ADR 0022): the container is an ancestor, and its box is the
/// element's. Boxed when sealing, the container is outlined as a box when
/// compiling again, so what was under it is gone: a reference to it names
/// nothing (DIAGNOSTICS-2.7).
#[test]
fn what_inherits_a_boxed_containers_fixed_is_boxed_with_it() {
    let src = r#"<point name="f"/>
        <group name="c" fixed="$f"><point name="P" x="1"/></group>
        <point name="Q" extend="$P"/><number name="k">5</number>"#;
    let (codes, plans) = error_codes_and_plans(src);
    assert_eq!(codes, ["cells-arity-mismatch", "doenet-e0104"]);
    assert_eq!(plans, 2);
    let doc = load(src).unwrap();
    assert_eq!(doc.value("k", "value"), Some(5.0));
    assert_eq!(keys(&diagnose_src(src)), keys(doc.diagnostics()));
}

/// Sealing's type checks run once every type is settled, so every element
/// that fails one is reported by one pass and they are boxed together:
/// a document with several compiles twice, not once more per failure
/// (ADR 0050, decision 4). What reads one of them reads a box, and what
/// is under one reports nothing.
#[test]
fn several_type_failures_compile_twice() {
    let bad = r#"<point x="$p"/>"#;
    let src = format!(
        r#"<point name="p"/>{}<number name="k">5</number>
        <group name="g"><point name="A" x="$p"/><number name="m">$A.x</number></group>
        <graph name="s" xMin="$p"><point x="$p"/></graph>"#,
        bad.repeat(5)
    );
    let (codes, plans) = error_codes_and_plans(&src);
    // The five, `A`, and the graph; not the point in the graph.
    assert_eq!(codes, ["cells-arity-mismatch"; 7], "{codes:?}");
    assert_eq!(plans, 2);
    let doc = load(&src).unwrap();
    assert_eq!(doc.value("k", "value"), Some(5.0));
    assert!(doc.value("m", "value").unwrap().is_nan());
    assert_eq!(keys(&diagnose_src(&src)), keys(doc.diagnostics()));
}

/// A line's equation inlines a `<math>` it names, so the reference is in
/// no source of its plan: the read is recorded, and a math that is a box
/// boxes the line with the math as its cause (ADR 0050, decision 2),
/// whichever is written first, directly or through a math between them.
#[test]
fn a_line_that_inlines_a_boxed_math_is_boxed_with_it() {
    let line = r#"<graph><line name="l">y = $b</line></graph>"#;
    for maths in [
        r#"<text name="p"/><math name="b" simplify="$p a">2x + 1</math>"#,
        r#"<text name="p"/><math name="a" simplify="$p a">x</math><math name="b">2$a + x - x + 1</math>"#,
    ] {
        for src in [format!("{maths}{line}"), format!("{line}{maths}")] {
            let (codes, plans) = error_codes_and_plans(&src);
            assert_eq!(codes, ["cells-unsupported"], "{src}");
            assert_eq!(plans, 1, "{src}");
            let doc = load(&src).unwrap();
            assert_eq!(doc.value("l", "slope"), None, "{src}");
            assert_eq!(keys(&diagnose_src(&src)), keys(doc.diagnostics()));
        }
    }
}

/// A tag placed where no parent uses it does nothing: a warning
/// (`doenet-w0107`) at the parent that holds it, past a group, and the rest
/// renders (DIAGNOSTICS-2.1). An award outside an answer gets none
/// (ANSWERS-2.2).
#[test]
fn a_tag_placed_where_no_parent_uses_it_is_a_warning_at_the_parent() {
    for (src, parent) in [
        (
            r#"<section><constrainToGrid/></section><p name="p">a</p>"#,
            "section",
        ),
        (
            r#"<section><group><constrainToGrid/></group></section><p name="p">a</p>"#,
            "section",
        ),
    ] {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "a", "{src}");
        let found: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| !d.code.starts_with("doenet-a"))
            .collect();
        assert_eq!(found.len(), 1, "{src}: {found:?}");
        assert_eq!(found[0].code, "doenet-w0107", "{src}");
        assert_eq!(found[0].kind, DiagnosticKind::Warning, "{src}");
        assert!(
            found[0].message.contains(&format!("`<{parent}>`")),
            "{src}: {}",
            found[0].message
        );
    }
}

/// An award outside an answer does nothing and gets no warning: a copy may
/// write it into one (ANSWERS-2.2).
#[test]
fn an_award_outside_an_answer_gets_no_warning() {
    let doc =
        cells_core::testing::test_utils::load(r#"<p name="p"><award>1</award>a</p>"#).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "a");
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

/// DIAGNOSTICS-2.3: an error about an attribute names it, so a viewer
/// marks the attribute, not its element: one read as written that holds a
/// reference (`doenet-e0090`), and a `<variantControl>`'s (CHOICES-2.9).
#[test]
fn an_error_about_an_attribute_names_it() {
    for (src, code, attribute) in [
        (
            r#"<text name="p">x</text><sort sortByProp="$p"><point>(2,1)</point><point>(1,2)</point></sort>"#,
            "doenet-e0090",
            "sortByProp",
        ),
        (
            r#"<text name="t">text</text><select type="$t">a b</select>"#,
            "doenet-e0090",
            "type",
        ),
        (
            r#"<variantControl numVariants="3" variantsToInclude=""/><p>hi</p>"#,
            "doenet-e0072",
            "variantsToInclude",
        ),
        (
            r#"<variantControl numVariants="3" variantNames="a b a"/><p>hi</p>"#,
            "doenet-e0086",
            "variantNames",
        ),
        (
            r#"<variantControl numVariants="$n"/><number name="n">3</number><p>hi</p>"#,
            "doenet-e0085",
            "numVariants",
        ),
    ] {
        let doc = load(src).unwrap();
        let found: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| (d.code, d.attribute.as_deref()))
            .collect();
        assert_eq!(found, [(code, Some(attribute))], "{src}");
    }
}

/// A list a coded message names is sent as a list, which the caller joins
/// and counts in its own language, never joined in English here
/// (CORE-REQUESTS row 94).
#[test]
fn a_list_in_a_coded_message_is_sent_as_a_list() {
    let doc = load(r#"<graph><point x="1" y="2">(3,4)</point></graph>"#).unwrap();
    let d = doc
        .diagnostics()
        .iter()
        .find(|d| d.code == "doenet-w0202")
        .expect("content not used");
    assert_eq!(
        d.args.get("attributes"),
        Some(&cells_core::DiagnosticArg::List(vec![
            "`x`".to_string(),
            "`y`".to_string()
        ]))
    );
    assert!(!d.args.contains_key("attributesCount"));
    let json = serde_json::to_value(d).unwrap();
    assert_eq!(
        json["args"]["attributes"],
        serde_json::json!(["`x`", "`y`"])
    );
}

/// A cycle through copies written as `$ref` children is `doenet-e0005`,
/// never a silent box (DIAGNOSTICS-2.5, NAMES-1.7, #3668).
#[test]
fn a_cycle_through_ref_copies_is_reported() {
    // Marked at each reference on the loop (NAMES-1.7).
    for (src, marks) in [
        (
            r#"<group name="g">$h</group><group name="h">$g</group><p>c</p>"#,
            2,
        ),
        (r#"<p name="g">$h</p><p name="h">$g</p>"#, 2),
        (r#"<group name="g">$g</group>"#, 1),
    ] {
        let doc = load(src).unwrap();
        let cycles = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-e0005")
            .count();
        assert_eq!(cycles, marks, "{src}: {:?}", doc.diagnostics());
    }
}

/// A graphical object's `styleNumber` given by a reference to a 0 the
/// DoenetML decides is a warning at the attribute; a 0 something writes,
/// or one an input gives, is none (ADR 0126, decision 5).
#[test]
fn a_style_0_the_doenetml_decides_through_a_reference_is_a_warning() {
    let at = |src: &str| {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        doc.diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-i0048")
            .map(|d| (d.kind, d.attribute.clone()))
            .collect::<Vec<_>>()
    };
    let graph = |n: &str| {
        format!(
            r#"{n}<graph fixed><shortDescription>g</shortDescription><point name="P" styleNumber="$n"/></graph>"#
        )
    };
    assert_eq!(
        at(&graph(r#"<number name="n">0</number>"#)),
        vec![(DiagnosticKind::Warning, Some("styleNumber".to_string()))]
    );
    assert!(at(&graph(r#"<number name="n">2</number>"#)).is_empty());
    // One a reader enters is an info at load, whatever its value then
    // (INHERITANCE-1.5, DIAGNOSTICS-2.9).
    assert_eq!(
        at(&graph(
            r#"<mathInput name="n" prefill="0"><label>n</label></mathInput>"#
        )),
        vec![(DiagnosticKind::Info, Some("styleNumber".to_string()))]
    );
    assert!(
        at(&graph(
            r#"<number name="n">0</number><mathInput bindValueTo="$n"><label>n</label></mathInput>"#
        ))
        .is_empty()
    );
}

/// A button draws in a style's colors, as a graphical object does
/// (INHERITANCE-1.5): its style is 1 with none written, and a 0 the
/// DoenetML decides through a reference is a warning at the attribute,
/// read as not written (#2983).
#[test]
fn a_button_draws_in_style_1_and_a_style_0_on_it_is_read_as_not_written() {
    let doc = load(
        r#"<number name="n">0</number><number name="m">1</number><updateValue name="uv" target="$m" newValue="2" styleNumber="$n"/><updateValue name="uw" target="$m" newValue="3"/><p name="p">$uv.styleNumber $uw.styleNumber</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1 1");
    let warnings: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0048")
        .map(|d| d.attribute.clone())
        .collect();
    assert_eq!(warnings, vec![Some("styleNumber".to_string())]);
}

/// A size that can't be read is an error at the attribute, read as not
/// written: the input is drawn at its default (#2995), and the error is
/// boxed after it, as every error is (DIAGNOSTICS-1.2, #2825).
#[test]
fn a_size_that_cant_be_read_is_an_error_with_a_box() {
    let doc = load(
        r#"<p><mathInput minWidth="abc"><label>a</label></mathInput><textInput width="-20px"><label>t</label></textInput></p>"#,
    )
    .unwrap();
    let sizes = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-bad-size")
        .count();
    assert_eq!(sizes, 2);
    assert_eq!(doc.error_boxes().len(), 2);
}

/// The error boxes a view of `doc` draws.
fn drawn_boxes(doc: &cells_core::Document) -> usize {
    let mut view = cells_core::view::View::new(
        doc,
        cells_core::view::DisplayFlags::default(),
        std::collections::HashMap::new(),
    );
    let root = serde_json::to_value(view.tree(doc)).unwrap();
    root["elements"]
        .as_object()
        .unwrap()
        .values()
        .filter(|e| e["kind"] == "error")
        .count()
}

/// One error is one box (DIAGNOSTICS-1.2): a reference in a cycle is boxed
/// in its group, and not again after it, nor for the award's copy of what
/// holds it; each iteration of a repeat shows its own.
#[test]
fn an_error_is_one_box_where_it_is_shown() {
    let doc = load(
        r#"<group name="g">$h</group><group name="h">$g</group><answer><award>$g</award></answer>"#,
    )
    .unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-e0005")
        .count();
    assert_eq!(errors, 2);
    assert_eq!(drawn_boxes(&doc), 2);

    let doc = load(r#"<repeatForSequence length="2"><p>$nothing</p></repeatForSequence>"#).unwrap();
    assert_eq!(drawn_boxes(&doc), 2);
}

/// An error at a reference names the reference as written, so an author
/// finds it (#3045): an index after a conditional, which names only the
/// conditional in its own words.
#[test]
fn an_error_at_a_reference_quotes_it_as_written() {
    let doc = load(
        r#"<boolean name="b">true</boolean>
<conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><text>a</text></else></conditionalContent>
<p>$cc.nope $cc.x.y[2]</p>"#,
    )
    .unwrap();
    let errors = errors(doc.diagnostics());
    assert!(!errors.is_empty(), "{:?}", doc.diagnostics());
    for e in errors {
        assert!(
            e.message.contains("$cc.nope") || e.message.contains("$cc.x.y[2]"),
            "{}",
            e.message
        );
    }
}

/// A style's contrast diagnostic marks the attribute that sets the color
/// judged: of a text color and a background color, the one written later,
/// in one element as across elements (#4611).
#[test]
fn a_contrast_diagnostic_marks_the_attribute_that_sets_the_color() {
    let marked = |src: &str| -> Vec<String> {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        doc.diagnostics()
            .iter()
            .filter(|d| d.code.starts_with("doenet-a000"))
            .map(|d| d.attribute.clone().unwrap_or_default())
            .collect()
    };
    assert_eq!(
        marked(r##"<styleDefinition styleNumber="1" textColor="#ff9900"/>"##),
        ["textColor"]
    );
    assert_eq!(
        marked(
            r##"<styleDefinition styleNumber="15" textColor="#777777" backgroundColor="#c8c8c8"/>"##
        ),
        ["backgroundColor"]
    );
    assert_eq!(
        marked(
            r##"<styleDefinition styleNumber="15" backgroundColor="#c8c8c8" textColor="#777777"/>"##
        ),
        ["textColor"]
    );
    assert_eq!(
        marked(
            r##"<styleDefinition styleNumber="21" textColor="#777777"/><styleDefinition styleNumber="21" backgroundColor="#c8c8c8"/>"##
        ),
        ["backgroundColor"]
    );
    assert_eq!(
        marked(r##"<styleDefinition styleNumber="13" lineOpacity="0.1"/>"##),
        ["lineOpacity", "lineOpacity"]
    );
}

/// A tag made from a name a `<conditionalContent>` with no `<else>`
/// declares is missing while no case is shown: an info at the tag, decided
/// at load (VALUES-1.2, `doenet-i0055`); with an `<else>`, none.
#[test]
fn a_tag_from_a_name_in_a_conditional_with_no_else_is_an_info() {
    let infos = |src: &str| -> Vec<String> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-i0055")
            .map(|d| d.message.clone())
            .collect()
    };
    let without = infos(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="m">x</math><number name="n">2</number></case></conditionalContent>
<math extend="$cc.m"/><number extend="$cc.n.value"/>"#,
    );
    assert_eq!(without.len(), 2, "{without:?}");
    assert!(
        without[0].contains("$cc.m") && without[0].contains("<else>"),
        "{without:?}"
    );
    let with = infos(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="m">x</math></case><else><math name="m">y</math></else></conditionalContent>
<math extend="$cc.m"/>"#,
    );
    assert!(with.is_empty(), "{with:?}");
    // A last case written `true` is shown whenever no case before it is.
    let always = infos(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><integer name="x">1</integer></case><case condition="true"><number name="x">2.5</number></case></conditionalContent>
<number extend="$x.value"/>"#,
    );
    assert!(always.is_empty(), "{always:?}");
}

/// A component with no value a value tag reads, named or written there (a
/// `<line>`, an `<ion>`), is the blank with an error at it, since it can
/// never work (VALUES-1.3, VALUES-1.4, #4513, #3311); in a math, a line, an
/// atom or an ion stands in as what it shows, its own to decide.
#[test]
fn a_component_with_no_value_in_a_value_tag_is_a_blank_with_an_error() {
    let src = r#"<setup><line name="l" through="(0,0) (1,1)"/><ion name="i" symbol="Na"/><graph name="g"/></setup>
        <p name="n"><number>$l</number>|<number><line through="(0,0) (1,1)"/></number>|<number>$i</number></p>
        <p name="m"><math>$g</math></p>"#;
    let doc = load(src).unwrap();
    let mismatches: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0203")
        .collect();
    assert_eq!(mismatches.len(), 4, "{:?}", doc.diagnostics());
    assert_eq!(
        errors(doc.diagnostics()).len(),
        4,
        "{:?}",
        doc.diagnostics()
    );
    let text = |name| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(text("n"), "＿|＿|＿");
    assert_eq!(text("m"), "＿");
}

#[test]
fn an_entry_read_by_its_deprecated_name_is_read_with_a_warning() {
    // PROPERTIES-1.5, #3448: each name made for an entry by rule warns,
    // once, at its reference; the index forms, a point's `x`, and a name
    // a tag defines on purpose (a line's `coeffVar1`) do not.
    let doc = load(
        r#"<point name="P">(2,3)</point>
        <graph>
          <triangle name="t" vertices="(1,2) (3,4) (5,0)"/>
          <lineSegment name="l" endpoints="(-5,9) (1,2)"/>
          <line name="ln" through="(0,0) (1,1)"/>
        </graph>
        <vector name="v" tail="(1,5)" head="(7,3)"/>
        <setup><math name="m">(a,b,c,d)</math></setup>
        <p name="old">$P.x1 $t.vertexX1_2 $l.endpoint2 $v.headX1 $m.x4</p>
        <p name="new">$P.x $P[2] $P.xs[1] $t.vertices[1] $v.head $m[4] $ln.coeffVar1</p>"#,
    )
    .unwrap();
    let warned: Vec<&str> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-entry-name")
        .map(|d| {
            assert_eq!(d.kind, DiagnosticKind::Warning);
            d.message.split('`').nth(1).unwrap()
        })
        .collect();
    assert_eq!(
        warned,
        [
            "$P.x1",
            "$t.vertexX1_2",
            "$l.endpoint2",
            "$v.headX1",
            "$m.x4"
        ]
    );
    let text = |n| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(text("old"), "2 2 (1, 2) 7 d");
    assert_eq!(text("new"), "2 3 2 (1, 2) (7, 3) d -1");
}

/// A number of a text written as text no number reads (a word, a spelling
/// math doesn't read as a number, only spaces) is missing, with
/// `doenet-i0053` at the number; one that reads as a number is it, with
/// none (REFERENCES-2.2, VALUES-2.8, #3075).
#[test]
fn a_number_of_a_text_that_is_no_number_is_missing_with_an_info() {
    let doc = load(
        r#"<setup><text name="a">hello</text><text name="b">   </text><text name="c">0x10</text><text name="d">pi/2</text></setup><p name="p"><number extend="$a"/>|<number extend="$b"/>|<number extend="$c"/>|<number extend="$d"/></p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-i0053"; 3], "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "＿|＿|＿|1.57"
    );
}

/// A sampler's parameters that describe no distribution send the values
/// its code's message is filled with, a parameter not written as
/// `not-set`, as the current core sends them (#4042).
#[test]
fn unusable_parameters_send_their_values() {
    let arg = |src: &str, code: &str| -> Vec<(String, String)> {
        let list = diagnose_src(src);
        let d = list
            .iter()
            .find(|d| d.code == code)
            .unwrap_or_else(|| panic!("no {code}: {list:?}"));
        d.args
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    let pairs = |p: &[(&str, &str)]| -> Vec<(String, String)> {
        p.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    assert_eq!(
        arg(
            r#"<sampleRandomNumbers type="hypergeometric" numTotal="10" numDraws="4"/>"#,
            "doenet-w0127"
        ),
        pairs(&[
            ("numDraws", "4"),
            ("numSuccesses", "not-set"),
            ("numTotal", "10")
        ])
    );
    assert_eq!(
        arg(
            r#"<sampleRandomNumbers type="gaussian" mean="0" standardDeviation="-1"/>"#,
            "doenet-w0126"
        ),
        pairs(&[("mean", "0"), ("standardDeviation", "-1")])
    );
    assert_eq!(
        arg(
            r#"<sampleRandomNumbers type="normalMixture" weights="1 2"/>"#,
            "doenet-w0166"
        ),
        pairs(&[
            ("means", "not-set"),
            ("standardDeviations", "1"),
            ("weights", "1, 2")
        ])
    );
}

/// `type` on an extend of a list says where `type` can be written: on
/// the `<list>` the extend names, when that is a `<list>` written as one
/// (`sourceIsList`), else nowhere but a `copy` (doenet-e0056).
#[test]
fn a_type_on_a_lists_extend_says_whether_the_source_takes_one() {
    let source_is_list = |src: &str| -> Option<String> {
        let list = diagnose_src(src);
        let d = list
            .iter()
            .find(|d| d.code == "doenet-e0056")
            .unwrap_or_else(|| panic!("no doenet-e0056: {list:?}"));
        d.args
            .iter()
            .find(|(k, _)| k.to_string() == "sourceIsList")
            .map(|(_, v)| v.to_string())
    };
    assert_eq!(
        source_is_list(
            r#"<list name="ml" type="math"><math>1</math></list><list name="e" extend="$ml" type="math">3</list>"#
        )
        .as_deref(),
        Some("yes")
    );
    assert_eq!(
        source_is_list(
            r#"<list name="ml" type="math"><math>1</math></list><list name="m2" extend="$ml"/><list extend="$m2" type="math"/>"#
        )
        .as_deref(),
        Some("no")
    );
}

/// Messages no spec case reaches send the values their entry reads.
#[test]
fn rarely_seen_messages_send_their_values() {
    let args = |src: &str, code: &str| -> Vec<(String, String)> {
        let list = diagnose_src(src);
        let d = list
            .iter()
            .find(|d| d.code == code)
            .unwrap_or_else(|| panic!("no {code}: {list:?}"));
        d.args
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    // The other field is named only where the function suits it.
    for (field, found, alternative) in [("(y, -x)", "2", "vectorField"), ("(x, y, 1)", "3", "none")]
    {
        assert_eq!(
            args(
                &format!("<graph><slopeField>{field}</slopeField></graph>"),
                "doenet-w0122"
            ),
            pairs(&[
                ("alternative", alternative),
                ("component", "slopeField"),
                ("expected", "1"),
                ("found", found)
            ])
        );
    }
    assert_eq!(
        args(
            r#"<section name="s"/><repeat for="1 2" valueName="v"><callAction target="$s" actionName="addChildren"><p>b</p></callAction></repeat>"#,
            "cells-action-unsupported"
        ),
        pairs(&[("action", "addChildren")])
    );
    assert_eq!(
        args("<number>@</number>", "cells-bad-math"),
        pairs(&[("reason", "other"), ("text", "@")])
    );
    // What this core refuses in its own words says at least what is refused:
    // the attribute, the reference, the copy, or the tag.
    for (src, code, values) in [
        (
            r#"<problem renameTo="A" />"#,
            "cells-unsupported",
            &[
                ("attribute", "renameTo"),
                ("componentType", "problem"),
                ("reason", "renameTo"),
            ][..],
        ),
        // What describes a tag that takes it as a child, not an attribute.
        (
            r#"<graph shortdescription="a"/>"#,
            "cells-unsupported-attribute",
            &[
                ("attribute", "shortdescription"),
                ("child", "shortDescription"),
                ("componentType", "graph"),
                ("reason", "child"),
            ],
        ),
        (
            r#"<section title="a"><p>q</p></section>"#,
            "cells-unsupported-attribute",
            &[
                ("attribute", "title"),
                ("child", "title"),
                ("componentType", "section"),
                ("reason", "child"),
            ],
        ),
        (
            r#"<mathInput name="k" prefill="2"/><section displayDigits="$k"><p>q</p></section>"#,
            "cells-unsupported-attribute",
            &[
                ("attribute", "displayDigits"),
                ("componentType", "section"),
                ("reason", "other"),
            ],
        ),
        // One the tag doesn't have (#3080), suggesting it in its case.
        (
            r#"<p shortDescription="a">q</p>"#,
            "doenet-e0004",
            &[
                ("attribute", "shortDescription"),
                ("componentType", "p"),
                ("hasSuggestion", "false"),
            ],
        ),
        (
            r#"<p name="a" NAME="b">q</p>"#,
            "doenet-e0004",
            &[
                ("attribute", "NAME"),
                ("componentType", "p"),
                ("hasSuggestion", "true"),
                ("suggestion", "name"),
            ],
        ),
        (
            r#"<mathInput bindValueTo="3" />"#,
            "cells-bad-attribute-value",
            &[
                ("attribute", "bindValueTo"),
                ("value", "3"),
                ("wanted", "reference"),
            ],
        ),
        (
            r#"<spreadsheet name="s"><cell>3</cell></spreadsheet><p>$s.cells</p>"#,
            "cells-unsupported",
            &[("reason", "cells"), ("reference", "$s.cells")],
        ),
        (
            r#"<select name="s" numToSelect="2"><option><math>x</math></option><option><math>y</math></option></select><math extend="$s" />"#,
            "doenet-e0064",
            &[
                ("componentType", "math"),
                ("indexSelectsOne", "true"),
                ("itemsFit", "true"),
                ("reason", "anyNumber"),
                ("source", "$s"),
                ("sourceType", "select"),
            ],
        ),
        (
            r#"<text name="t">x</text><math copy="$t" />"#,
            "cells-unsupported",
            &[
                ("componentType", "math"),
                ("reason", "copy"),
                ("reference", "$t"),
            ],
        ),
        (
            "<select />",
            "cells-unsupported",
            &[("componentType", "select"), ("reason", "noOptions")],
        ),
        (
            r#"<select numToSelect="3"><option>a</option><option>b</option></select>"#,
            "doenet-e0035",
            &[("numOptions", "2"), ("numToSelect", "3")],
        ),
        (
            "<answer />",
            "cells-unsupported",
            &[("componentType", "answer"), ("reason", "nothingToCheck")],
        ),
    ] {
        assert_eq!(args(src, code), pairs(values), "{src}");
    }
}

/// Names after a name the branches declare: the one nearest the start that a
/// branch lacks is the error, whatever another branch lacks after it (#4602).
/// One every branch has, whose component has no such property, stays that.
#[test]
fn the_nearest_name_a_branch_lacks_is_reported() {
    let codes = |case: &str, other: &str, read: &str| -> Vec<(String, String)> {
        diagnose_src(&format!(
            r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b">{case}</case><else>{other}</else></conditionalContent><p>[{read}]</p>"#
        ))
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| {
            let name = d.args.get("name").map(|n| n.to_string());
            (d.code.to_string(), name.unwrap_or_default())
        })
        .collect()
    };
    let nested = r#"<group name="h"><group name="x"><math name="z">1</math></group></group>"#;
    let shallow = r#"<group name="h"><math name="w">3</math></group>"#;
    let lacks = |name: &str| vec![("doenet-e0093".to_string(), name.to_string())];
    assert_eq!(codes(nested, shallow, "$h.x.y"), lacks("h.x"));
    assert_eq!(codes(shallow, nested, "$h.x.y"), lacks("h.x"));
    let no_prop = codes(nested, nested, "$h.x.y");
    assert_eq!(no_prop.len(), 1, "{no_prop:?}");
    assert_eq!(no_prop[0].0, "doenet-e0106");
    assert_eq!(codes(nested, nested, "$h.x.z"), []);
}

/// An index that is text and not math (`$l[)]`) is no expression: the
/// document loads, and the reference has its error, or, naming something,
/// the index is refused where it is read (#5082).
#[test]
fn an_index_that_is_not_math_does_not_stop_the_document() {
    for (src, code) in [
        (r#"<p>[$(f[)])]</p><p name="p">c</p>"#, "doenet-e0104"),
        (
            r#"<group><math name="F">x</math><math name="F">x^2</math></group><p>[$(F[)])]</p>"#,
            "doenet-e0105",
        ),
        (r#"<math name="g">1</math><p>[$(g[)])]</p>"#, "doenet-w0163"),
    ] {
        let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, [code], "{src}");
    }
}

/// A module attribute written on a `copyWithState` that reaches a select
/// inside, directly, through a value that reads it, in a repeat or in a
/// copy of a select, is `doenet-w0186`, and the select keeps its source's
/// count (COPIES-1.3, #4941).
#[test]
fn a_module_attribute_reaching_a_kept_select_is_a_warning_and_the_count_stays() {
    let module = |body: &str| {
        format!(
            r#"<variantControl uniqueVariants="false"/><p><select name="s0" type="number">0 1 2 3 4 5 6 7 8 9</select></p><setup><module name="a"><moduleAttributes><integer name="k">1</integer></moduleAttributes>{body}</module></setup><module name="a1" copy="$a"/><module name="aw" copyWithState="$a1" k="3"/>"#
        )
    };
    for body in [
        r#"<p name="p"><select name="s" numToSelect="$k" type="number">0 1 2 3 4 5 6 7 8 9</select></p><p name="q">$s.numItems</p>"#,
        r#"<integer name="n">$k+1</integer><p name="p"><select name="s" numToSelect="$n" type="number">0 1 2 3 4 5 6 7 8 9</select></p><p name="q">$s.numItems</p>"#,
        r#"<p name="p"><repeatForSequence length="2"><select numToSelect="$k" type="number">0 1 2 3 4 5 6 7 8 9</select></repeatForSequence></p>"#,
        r#"<p name="p"><select name="s" copy="$s0" numToSelect="$k"/></p><p name="q">$s.numItems</p>"#,
        r#"<list name="ns" type="number">2 3</list><p name="p"><select name="s" numToSelect="$ns[$k]" type="number">0 1 2 3 4 5 6 7 8 9</select></p><p name="q">$s.numItems</p>"#,
    ] {
        let src = module(body);
        let doc = load(&src).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-w0186"], "{body}");
        if let (Some(q1), Some(qw)) = (doc.resolve_path("a1.q"), doc.resolve_path("aw.q")) {
            assert_eq!(doc.rendered_text(q1), doc.rendered_text(qw), "{body}");
        }
    }
}

/// A `copyWithState` of a select that writes `numToSelect` or
/// `withReplacement` would pick again: an error at it, and a copy takes
/// them (COPIES-1.3, #4941).
#[test]
fn a_copy_with_state_of_a_select_cannot_give_what_decides_its_picks() {
    let doc = load(
        r#"<p><select name="s" type="text" numToSelect="2">a b c</select></p>
           <p name="p"><select copyWithState="$s" numToSelect="3"/>|<select copyWithState="$s" withReplacement/></p>
           <p name="c"><select copy="$s" numToSelect="3"/></p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0068", "doenet-e0068"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("c").unwrap()).len(), 3);
}

/// A number sequence's parameter from an input is an info at it, said at
/// the load whatever the input holds (DIAGNOSTICS-2.9, ADR 0013, #3798):
/// in the current core's words where the input starts invalid (empty, or a
/// prefill that is no number); a copy says nothing, its source does.
#[test]
fn a_sequence_parameter_from_an_input_is_an_info() {
    let infos = |src: &str| -> Vec<(&'static str, Option<String>)> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Info)
            .map(|d| (d.code, d.attribute.clone()))
            .collect()
    };
    assert_eq!(
        infos(r#"<mathInput name="n"/><p><sequence from="2" to="$n"/></p>"#),
        [("doenet-i0014", Some("to".to_string()))]
    );
    assert_eq!(
        infos(
            r#"<mathInput name="k"/><mathInput name="st" prefill="x"/><p><sequence from="2" length="$k" step="$st"/></p>"#
        ),
        [
            ("doenet-i0012", Some("length".to_string())),
            ("doenet-i0013", Some("step".to_string()))
        ]
    );
    assert_eq!(
        infos(r#"<mathInput name="n" prefill="3"/><p><sequence to="$n"/></p>"#),
        [("cells-parameter-may-empty", Some("to".to_string()))]
    );
    assert_eq!(
        infos(
            r#"<section name="a"><mathInput name="n" prefill="1"/><repeatForSequence valueName="v" length="$n">$v</repeatForSequence></section><section copy="$a"/>"#
        ),
        [("cells-parameter-may-empty", Some("length".to_string()))]
    );
}

/// Content of a point or a vector from a math input, whose value can give
/// one coordinate, is an info naming every coordinate attribute written,
/// where `x` would override that one (VALUES-2.6, DIAGNOSTICS-2.2, #4608,
/// #4853); with `z` written, a `y` the value doesn't give is 0.
#[test]
fn content_from_an_input_that_x_can_override_is_an_info_and_y_is_0() {
    let doc = load(
        r#"<mathInput name="m" prefill="5"/><graph><point name="P" x="3">$m</point><point name="Z" x="3" z="7">$m</point><vector name="V" x="3" z="7">$m</vector></graph><p name="p">[$P] [$Z] [$V]</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "[3] [(3, 0, 7)] [(3, 0, 7)]"
    );
    let infos: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0202")
        .map(|d| (d.kind, d.message.contains("`x` and `z`")))
        .collect();
    assert_eq!(
        infos,
        [
            (DiagnosticKind::Info, false),
            (DiagnosticKind::Info, true),
            (DiagnosticKind::Info, true)
        ]
    );
}

/// An index into a list past its fixed entries, where a sequence among
/// them reads its length from an input, is an info at load; one within
/// them, or into a list of fixed entries, is none (DIAGNOSTICS-2.9,
/// #3798).
#[test]
fn an_index_past_a_lists_fixed_entries_beside_a_sequence_from_an_input_is_an_info() {
    let doc = load(
        r#"<mathInput name="k" prefill="2"/><p><list name="s" type="number"><number>1</number><sequence length="$k"/><number>9</number></list></p><p><list name="m"><math>1</math><list><math>2</math><math>3</math></list></list></p><p>$s[2] $s[3] $m[3]</p>"#,
    )
    .unwrap();
    let marked: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0054")
        .map(|d| d.message.split('\'').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(marked, ["$s[3]"]);
}

/// A list a reader can empty, alone in round, square or angle brackets,
/// is the i0064 info at load: a sequence whose length is an input's, and a
/// collect of a repeat over one; in braces, or beside another entry, none
/// (LISTS-2.9, DIAGNOSTICS-2.9, #3798).
#[test]
fn a_list_a_reader_can_empty_alone_in_brackets_is_an_info() {
    let doc = load(
        r#"<mathInput name="n" prefill="3"/><setup><sequence name="l" length="$n"/><group name="g"><repeat for="$l" valueName="v"><math>2$v</math></repeat></group><collect name="c" from="$g" componentType="math"/></setup><p><math>($l)</math><math>{$l}</math><math>($l, 7)</math><math>[$c]</math></p>"#,
    )
    .unwrap();
    let marked: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0064")
        .map(|d| d.message.split('`').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(marked, ["$l", "$c"]);
}

/// An anchor read from a math input, which a reader can make no point, is
/// an info at the attribute at load; one from a point, or written, none
/// (DIAGNOSTICS-2.9, #3488).
#[test]
fn an_anchor_from_a_math_input_is_an_info_at_load() {
    let doc = load(
        r#"<graph><math anchor="$ai">x^2</math><point name="P"/><text anchor="$P">b</text><text anchor="(1,2)">c</text></graph><mathInput name="ai" prefill="(1,2)"/>"#,
    )
    .unwrap();
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.kind, d.code, d.attribute.clone()))
        .collect();
    assert_eq!(
        found,
        [(
            DiagnosticKind::Info,
            "cells-anchor-may-be-no-point",
            Some("anchor".to_string())
        )]
    );
}

/// No info at a parameter read from a `<slider>` whose literal range gives
/// only values the parameter takes: the DoenetML shows no reader can make
/// it invalid (DIAGNOSTICS-2.9). A range that reaches an invalid value, or
/// a slider whose range is read from elsewhere, has the info.
#[test]
fn a_parameter_from_a_slider_that_keeps_it_valid_has_no_info() {
    let infos = |src: &str| -> Vec<(&'static str, Option<String>)> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Info && d.code == "cells-parameter-may-empty")
            .map(|d| (d.code, d.attribute.clone()))
            .collect()
    };
    let may_empty = |attr: &str| vec![("cells-parameter-may-empty", Some(attr.to_string()))];
    assert!(
        infos(r#"<slider name="n" from="1" to="5"/><p><sequence length="$n"/></p>"#).is_empty()
    );
    assert!(
        infos(
            r#"<slider name="n" from="0" to="3" step="0.5"/><p><sequence from="$n" to="9"/></p>"#
        )
        .is_empty()
    );
    assert!(
        infos(r#"<slider name="n" from="1" to="4"/><p><samplePrimeNumbers to="20" numSamples="$n"/></p>"#)
            .is_empty()
    );
    assert_eq!(
        infos(
            r#"<slider name="n" from="-2" to="5" initialValue="3"/><p><sequence length="$n"/></p>"#
        ),
        may_empty("length")
    );
    // One that starts at a value the parameter refuses: the current
    // core's words.
    let codes = |src: &str| -> Vec<&'static str> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .map(|d| d.code)
            .filter(|c| !c.starts_with("doenet-a"))
            .collect()
    };
    assert_eq!(
        codes(r#"<slider name="n" from="-2" to="5"/><p><sequence length="$n"/></p>"#),
        ["doenet-i0012"]
    );
    assert!(
        codes(r#"<slider name="n" from="2" to="5"/><p><sequence length="$n"/></p>"#).is_empty()
    );
    assert_eq!(
        infos(
            r#"<slider name="n" from="-1" to="3" initialValue="1"/><p><repeatForSequence length="$n" valueName="v">$v</repeatForSequence></p>"#
        ),
        may_empty("length")
    );
    assert_eq!(
        infos(
            r#"<number name="k">5</number><slider name="n" from="1" to="$k"/><p><sequence length="$n"/></p>"#
        ),
        may_empty("length")
    );
    assert_eq!(
        infos(r#"<slider name="n" from="1" to="5"/><p><sequence length="$n+1"/></p>"#),
        may_empty("length")
    );
}

/// An index into a collect past the entries its group holds whatever a
/// reader enters, where a repeat, a sequence or a conditional in it is
/// counted by an input, is an info at load; one within them none (#3798).
#[test]
fn an_index_past_a_collects_fixed_entries_is_an_info() {
    let doc = load(
        r#"<mathInput name="n" prefill="2"/><group name="g"><number>10</number><repeatForSequence from="1" to="$n" valueName="v"><number>$v</number></repeatForSequence><conditionalContent condition="$n > 2"><number>100</number></conditionalContent></group><collect componentType="number" from="$g" name="c"/><p>$c[1] $c[3]</p><group name="h"><number>1</number><list type="number">5 $n 7</list><sequence to="$n"/></group><collect componentType="number" from="$h" name="d"/><p>$d[4] $d[6]</p>"#,
    )
    .unwrap();
    let marked: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0054")
        .map(|d| d.message.split('\'').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(marked, ["$c[3]", "$d[6]"]);
}

/// An index a value the load fixes gives, past the end of a list whose
/// count the DoenetML fixes, is a warning at the reference; within it, or
/// read from an input, none (DIAGNOSTICS-2.2, #5214).
#[test]
fn an_index_a_fixed_value_gives_past_a_fixed_end_is_a_warning() {
    let warned = |src: &str| -> Vec<String> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Warning)
            .map(|d| format!("{}: {}", d.code, d.message))
            .collect()
    };
    assert_eq!(
        warned(
            r#"<list name="l">1 2</list><number name="five">5</number><p><sort>$l[$five] 3 1</sort></p>"#
        ),
        ["cells-no-entry: '$l[$five]' names nothing: the index is past the end"]
    );
    // Of a repeat, a collect and a list of components too.
    assert_eq!(
        warned(
            r#"<repeat name="r" for="1 2"><text name="k">k</text></repeat><group name="g"><text>a</text></group><collect name="c" from="$g" componentType="text"/><list name="l"><text>b</text><text>c</text></list><number name="n">3</number><number name="m">1</number><p>$r[$n] $r[$n].k $c[$n] $l[$n] $r[$m] $c[$m] $l[$m]</p>"#
        ),
        ["$r[$n]", "$r[$n].k", "$c[$n]", "$l[$n]"]
            .map(|r| format!("cells-no-entry: '{r}' names nothing: the index is past the end"))
    );
    assert!(
        warned(r#"<list name="l">1 2</list><number name="two">2</number><p>$l[$two]</p>"#)
            .is_empty()
    );
    let entered = r#"<mathInput name="k" prefill="5"/><list name="l">1 2</list><p>$l[$k]</p>"#;
    assert!(warned(entered).is_empty(), "{:?}", warned(entered));
}

/// A sampler whose distribution's parameters read what a reader enters is
/// an info at the tag, in the words a literal that describes no
/// distribution gives; with literal parameters, none (DIAGNOSTICS-2.9,
/// #5180).
#[test]
fn a_samplers_parameter_from_an_input_is_an_info_at_the_tag() {
    let infos = |src: &str| -> Vec<(&'static str, Option<String>)> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Info)
            .map(|d| (d.code, d.attribute.clone()))
            .collect()
    };
    let input = r#"<mathInput name="m" prefill="1"><label>m</label></mathInput>"#;
    for (sampler, code) in [
        (r#"type="logNormal" logMean="$m""#, "doenet-w0165"),
        (r#"type="binomial" numTrials="$m""#, "doenet-w0129"),
        (r#"type="poisson" mean="$m""#, "doenet-w0131"),
        (r#"type="normalMixture" means="0 $m""#, "doenet-w0166"),
        (
            r#"type="hypergeometric" numTotal="$m" numSuccesses="1" numDraws="1""#,
            "doenet-w0127",
        ),
    ] {
        assert_eq!(
            infos(&format!(
                r#"{input}<p><sampleRandomNumbers {sampler} numSamples="2"/></p>"#
            )),
            [(code, None)],
            "{sampler}"
        );
    }
    assert!(
        infos(r#"<p><sampleRandomNumbers type="binomial" numTrials="4" numSamples="2"/></p>"#)
            .is_empty()
    );
}

/// An index into what an iteration holds, a sequence whose length is an
/// input's, is an info at load; into one of a written length, none
/// (#4642, #3798).
#[test]
fn an_index_into_an_iterations_sequence_from_an_input_is_an_info() {
    let doc = load(
        r#"<mathInput name="n" prefill="1"/><setup><sequence name="s" length="$n"/><sequence name="f" length="3"/></setup><repeatForSequence name="r" length="1">$s</repeatForSequence><repeatForSequence name="q" length="1">$f</repeatForSequence><p>$r[1][2] $q[1][2]</p>"#,
    )
    .unwrap();
    let marked: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0054")
        .map(|d| d.message.split('\'').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(marked, ["$r[1][2]"]);
}

/// An index into a repeat that is a copy, or inside a copy of the section
/// holding it, follows the source's count: an info at load where that is
/// read from an input (#3798).
#[test]
fn an_index_into_a_copy_of_a_repeat_counted_by_an_input_is_an_info() {
    let doc = load(
        r#"<section name="sec1"><mathInput name="n" prefill="1"/><setup><sequence name="s" length="$n"/></setup><repeat for="$s" valueName="v" name="r"><math name="m">2$v</math></repeat></section><section name="sec2"><repeat copy="$sec1.r" name="r"/></section><section name="sec3" copy="$sec1"/><p>$sec1.r[1].m $sec2.r[1].m $sec3.r[1].m</p>"#,
    )
    .unwrap();
    let marked: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0054")
        .map(|d| d.message.split('\'').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(marked, ["$sec1.r[1].m", "$sec2.r[1].m", "$sec3.r[1].m"]);
}

/// A sampler's count read from what a reader enters is an info at
/// `numSamples` (DIAGNOSTICS-2.9, #5180).
#[test]
fn a_samplers_count_from_an_input_is_an_info_at_it() {
    let doc = load(
        r#"<mathInput name="n" prefill="2"/><mathInput name="m" prefill="10"/>
        <p>|<sampleRandomNumbers name="s" to="$m" numSamples="$n"/>|</p>
        <p>$s.numItems <boolean><min>$s</min> >= 0 and <max>$s</max> < $m</boolean></p>"#,
    )
    .unwrap();
    let found: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.code, d.attribute.clone()))
        .collect();
    assert!(found.contains(&("cells-parameter-may-empty", Some("numSamples".to_string()))));
}

/// A list operator over a list a reader can empty, alone in brackets, is
/// the i0064 info at load; one over lists the DoenetML fixes, none
/// (LISTS-2.9, DIAGNOSTICS-2.9, #3798).
#[test]
fn a_list_operator_over_a_list_a_reader_can_empty_in_brackets_is_an_info() {
    let doc = load(
        r#"<mathInput name="n" prefill="3"/><setup><list name="pop">30 45 12 60</list><cumulativeSum name="cum">$pop</cumulativeSum><sequence name="draws" from="40" step="40" length="$n"/><searchSorted name="which" target="$draws">$cum</searchSorted><sortIndices name="perm">$pop</sortIndices></setup><p><math>($which)</math><math>($perm)</math><math>($cum)</math></p>"#,
    )
    .unwrap();
    let marked: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0064")
        .map(|d| d.message.split('`').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(marked, ["$which"]);
}
