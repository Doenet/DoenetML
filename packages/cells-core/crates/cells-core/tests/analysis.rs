//! An analysis (ADR 0120, Decision 7): a source's names resolved as a
//! document resolves them, from a source node, without evaluating
//! anything, and its name-level diagnostics.

use std::collections::BTreeSet;

use cells_core::api::{AnalysisResolution, FlatPathPart};
use cells_core::dast::{NodeId, NodeKind};
use cells_core::testing::test_utils::{dast_json, repo_root};
use cells_core::{Analysis, DiagnosticKind, diagnose};

fn analyze(src: &str) -> Analysis {
    Analysis::new(cells_core::dast::load(dast_json(src).as_bytes()).unwrap())
}

/// The node of the element named `name`.
fn named(a: &Analysis, name: &str) -> u32 {
    let d = a.dast();
    (0..d.len() as u32)
        .map(NodeId::new)
        .find(|&n| {
            d.kind(n) == NodeKind::Element
                && d.attr(n, "name").is_some_and(|attr| {
                    d.attr_children(attr)
                        .iter()
                        .any(|&c| d.kind(c) == NodeKind::Text && d.str(c).trim() == name)
                })
        })
        .unwrap_or_else(|| panic!("no element named {name}"))
        .get()
}

/// `a.b[2].c` as the language server writes it.
fn path(text: &str) -> Vec<FlatPathPart> {
    text.split('.')
        .map(|part| {
            let mut pieces = part.split('[');
            let name = pieces.next().unwrap().to_string();
            let index = pieces
                .map(|i| i.trim_end_matches(']').to_string())
                .collect();
            FlatPathPart { name, index }
        })
        .collect()
}

fn resolve(a: &Analysis, p: &str, origin: u32) -> AnalysisResolution {
    a.resolve_path(&path(p), origin, false)
}

fn resolved(node: u32, unresolved: &str) -> AnalysisResolution {
    AnalysisResolution::Resolved {
        node,
        unresolved: if unresolved.is_empty() {
            Vec::new()
        } else {
            path(unresolved)
        },
    }
}

const DOC: &str = r#"
<section name="s"><point name="P">(1,2)</point><math name="m">x</math></section>
<section name="t"><point name="P">(3,4)</point><p name="inT"/></section>
<graph name="g"><line name="l" through="(0,0) (1,1)"/></graph>
<p name="q">$s.P</p>
"#;

#[test]
fn a_name_resolves_from_its_origin_outward() {
    let a = analyze(DOC);
    let q = named(&a, "q");
    assert_eq!(resolve(&a, "s", q), resolved(named(&a, "s"), ""));
    assert_eq!(resolve(&a, "m", q), resolved(named(&a, "m"), ""));
    assert_eq!(resolve(&a, "g.l", q), resolved(named(&a, "l"), ""));
    // Inside `t`, its own `P` is the nearest.
    let p_of_t = resolve(&a, "P", named(&a, "inT"));
    assert_ne!(p_of_t, resolved(named(&a, "P"), ""));
    assert!(
        matches!(p_of_t, AnalysisResolution::Resolved { ref unresolved, .. } if unresolved.is_empty())
    );
}

#[test]
fn a_name_no_element_has_is_not_found() {
    let a = analyze(DOC);
    let q = named(&a, "q");
    assert_eq!(resolve(&a, "nothing", q), AnalysisResolution::NotFound);
    assert_eq!(resolve(&a, "", q), AnalysisResolution::NotFound);
    // A node the source does not have.
    assert_eq!(
        a.resolve_path(&path("s"), 1_000_000, false),
        AnalysisResolution::NotFound
    );
}

#[test]
fn a_name_several_elements_answer_is_not_unique() {
    let a = analyze(DOC);
    let q = named(&a, "q");
    assert_eq!(resolve(&a, "P", q), AnalysisResolution::NotUnique);
    let b =
        analyze(r#"<group name="h"><math name="x"/><p><math name="x"/></p></group><p name="q"/>"#);
    assert_eq!(
        resolve(&b, "h.x", named(&b, "q")),
        AnalysisResolution::NotUnique
    );
}

#[test]
fn the_rest_of_a_path_after_a_component_is_left_unresolved() {
    let a = analyze(DOC);
    let q = named(&a, "q");
    let p = named(&a, "P");
    assert_eq!(resolve(&a, "s.P.x", q), resolved(p, "x"));
    assert_eq!(resolve(&a, "s.P.x.y", q), resolved(p, "x.y"));
    // An index that steps into no repeat or select stays with the rest.
    let g = named(&a, "g");
    assert_eq!(
        resolve(&a, "g[2].l", q),
        AnalysisResolution::Resolved {
            node: g,
            unresolved: vec![
                FlatPathPart {
                    name: String::new(),
                    index: vec!["2".into()],
                },
                FlatPathPart {
                    name: "l".into(),
                    index: vec![],
                },
            ],
        }
    );
    // An index below 1 never names anything; one that is no integer is
    // rounded (NAMES-1.3), so `0.4` is below 1.
    assert_eq!(resolve(&a, "g[0]", q), AnalysisResolution::NotFound);
    let half = [FlatPathPart {
        name: "g".into(),
        index: vec!["0.4".into()],
    }];
    assert_eq!(
        a.resolve_path(&half, q, false),
        AnalysisResolution::NotFound
    );
}

#[test]
fn skipping_the_parent_search_looks_only_under_the_origin() {
    let a = analyze(DOC);
    let s = named(&a, "s");
    let q = named(&a, "q");
    assert_eq!(
        a.resolve_path(&path("P"), s, true),
        resolved(named(&a, "P"), "")
    );
    // `m` is not under `q`: the whole path is left, as a prop of `q`.
    assert_eq!(a.resolve_path(&path("m"), q, true), resolved(q, "m"));
    // Without the flag, `s` is found outward from itself: its own name.
    assert_eq!(resolve(&a, "s", s), resolved(s, ""));
}

const REPEAT: &str = r#"
<repeat name="rep" for="1 2" valueName="v" indexName="i">
  <math name="inside">$v</math><p name="para">$i</p>
</repeat>
<p name="q"/>
"#;

#[test]
fn names_behind_a_repeat_are_not_reachable_from_outside() {
    let a = analyze(REPEAT);
    let q = named(&a, "q");
    let rep = named(&a, "rep");
    let inside = named(&a, "inside");
    assert_eq!(resolve(&a, "inside", q), AnalysisResolution::NotFound);
    // A name after the repeat itself is its own, not an iteration's.
    assert_eq!(resolve(&a, "rep.inside", q), resolved(rep, "inside"));
    // After an index, the iteration's.
    assert_eq!(resolve(&a, "rep[2].inside", q), resolved(inside, ""));
    assert_eq!(resolve(&a, "rep[$n].inside", q), resolved(inside, ""));
    assert_eq!(
        resolve(&a, "rep[2]", q),
        AnalysisResolution::Resolved {
            node: rep,
            unresolved: vec![FlatPathPart {
                name: String::new(),
                index: vec!["2".into()],
            }],
        }
    );
    assert_eq!(
        resolve(&a, "rep[2].nothing", q),
        AnalysisResolution::NotFound
    );
    // Inside, the iteration's names and its value's, which the repeat
    // stands for.
    let para = named(&a, "para");
    assert_eq!(resolve(&a, "inside", para), resolved(inside, ""));
    assert_eq!(resolve(&a, "v", para), resolved(rep, ""));
    assert_eq!(resolve(&a, "i", inside), resolved(rep, ""));
}

const CHOICES: &str = r#"
<conditionalContent name="cc">
  <case condition="true"><math name="x">1</math></case>
  <else><math name="x">2</math></else>
</conditionalContent>
<conditionalContent name="one" condition="true"><math name="y">3</math></conditionalContent>
<select name="s"><option><math name="z">1</math></option><option><math name="z">2</math></option></select>
<p name="q"/>
"#;

#[test]
fn a_name_a_chosen_branch_holds_stops_at_the_choice() {
    let a = analyze(CHOICES);
    let q = named(&a, "q");
    // Which branch holds it is the document's to decide: the path stops at
    // the choice, the rest unresolved, for the language server to walk the
    // branches (`namesUnder` gives their names).
    assert_eq!(resolve(&a, "cc.x", q), resolved(named(&a, "cc"), "x"));
    assert_eq!(resolve(&a, "s.z", q), resolved(named(&a, "s"), "z"));
    assert!(matches!(
        resolve(&a, "s[1].z", q),
        AnalysisResolution::Resolved { node, ref unresolved }
            if node == named(&a, "s") && !unresolved.is_empty()
    ));
    // A name every branch declares is visible outside the choice
    // (CHOICES-1.5): bare, it stops at the choice as `cc.x` does.
    assert_eq!(resolve(&a, "x", q), resolved(named(&a, "cc"), "x"));
    assert_eq!(resolve(&a, "cc.w", q), AnalysisResolution::NotFound);
    // With one branch, its element.
    assert_eq!(resolve(&a, "one.y", q), resolved(named(&a, "y"), ""));
    // Inside a branch, its own names.
    let x = resolve(&a, "x", named(&a, "x"));
    assert!(
        matches!(x, AnalysisResolution::Resolved { ref unresolved, .. } if unresolved.is_empty())
    );
}

#[test]
fn names_under_a_node_are_those_a_step_after_it_reaches() {
    let a = analyze(DOC);
    assert_eq!(a.names_under(named(&a, "s")), ["P", "m"]);
    assert_eq!(a.names_under(named(&a, "g")), ["l"]);
    assert!(a.names_under(named(&a, "q")).is_empty());
    // From the root, each unique name once; `P` is two elements' and no
    // one's.
    let root = a.names_under(0);
    assert!(root.contains(&"s".to_string()) && root.contains(&"m".to_string()));
    assert!(!root.contains(&"P".to_string()));
    let b = analyze(REPEAT);
    assert!(b.names_under(named(&b, "rep")).is_empty());
    let c = analyze(CHOICES);
    assert_eq!(c.names_under(named(&c, "cc")), ["x"]);
    assert_eq!(c.names_under(named(&c, "s")), ["z"]);
}

#[test]
fn a_reference_that_names_nothing_is_a_diagnostic() {
    let a = analyze(
        r#"<p name="p">$nothing and $p</p><math>$alsoNothing + 1</math><point x="$gone"/>"#,
    );
    let marked: Vec<String> = a
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    // `$p` inside `p` is a cycle, reported (NAMES-1.7, #3668).
    assert_eq!(marked.len(), 4, "{:?}", a.diagnostics());
    for name in ["nothing", "alsoNothing", "gone", "Circular dependency"] {
        assert!(marked.iter().any(|m| m.contains(name)), "{marked:?}");
    }
}

/// Every name-level diagnostic of an analysis is one the whole compile
/// reports, at the same node, on every golden document.
#[test]
fn an_analysis_reports_what_the_compile_does() {
    let root = repo_root();
    let mut sources: Vec<_> = std::fs::read_dir(root.join("crates/cells-bench/golden"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "doenet"))
        .collect();
    sources.sort();
    sources.push(root.join("fixtures/sir.doenet"));
    let mut extra: Vec<String> = sources
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    extra.push(DOC.into());
    extra.push(REPEAT.into());
    extra.push(CHOICES.into());
    extra.push(r#"<p>$nothing</p><section name="a"><math name="b"/></section><math>$a.c + $b</math><bogus name="z"/><p name="z"/>"#.into());
    for src in extra {
        let dast = cells_core::dast::load(dast_json(&src).as_bytes()).unwrap();
        let whole: BTreeSet<_> = diagnose(&dast)
            .into_iter()
            .map(|d| (d.code, d.node))
            .collect();
        let a = Analysis::new(dast);
        for d in a.diagnostics() {
            assert!(
                whole.contains(&(d.code, d.node)),
                "{d:?} is not the compile's: {whole:?}\n{src}"
            );
        }
        // No node, as an origin, fails a resolution.
        for n in 0..a.dast().len() as u32 {
            let _ = a.names_under(n);
            let _ = a.resolve_path(&path("x.y[1].z"), n, n % 2 == 0);
        }
    }
}
