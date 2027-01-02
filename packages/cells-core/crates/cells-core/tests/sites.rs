//! Reference sites (a core API `showReference`, ADR 0120): references
//! compiled with a document and apart from it. A document with sites
//! shows, saves and reports what it does without them.

use std::collections::HashMap;

use cells_core::testing::test_utils::dast_json;
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, LoadOptions};
use serde_json::Value;

/// A macro node's JSON, as the parser writes `written`.
fn macro_json(written: &str) -> String {
    // The normalized DAST: the root's `<document>`, the reference in it.
    let root: Value = serde_json::from_str(&dast_json(written)).unwrap();
    let node = &root["children"][0]["children"][0];
    assert_eq!(node["type"], "macro", "{written} is one reference");
    node.to_string()
}

fn load(source: &str, sites: &[(&str, Option<&str>)], variant: Option<f64>) -> Document {
    let sites = sites
        .iter()
        .map(|(r, at)| (macro_json(r), at.map(macro_json)))
        .collect();
    let (doc, _) = Document::load(
        dast_json(source).as_bytes(),
        LoadOptions {
            prune: false,
            variant,
            sites,
            ..Default::default()
        },
    )
    .unwrap();
    doc
}

fn flat(doc: &Document) -> String {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    serde_json::to_string(&view.tree(doc)).unwrap()
}

/// The document as a host sees it: its flat DAST, saved state and
/// diagnostics.
fn seen(doc: &Document) -> (String, String, String) {
    (
        flat(doc),
        doc.save_state(),
        format!("{:?}", doc.diagnostics()),
    )
}

/// Each document, loaded with `sites` and without, is the same to a host.
fn same_with_sites(source: &str, sites: &[(&str, Option<&str>)], variant: Option<f64>) {
    let (plain_doc, with_doc) = (load(source, &[], variant), load(source, sites, variant));
    // Every component of the document keeps its index: what a site makes
    // comes after (an element's html id is its component's index).
    let types = |doc: &Document, n: usize| -> Vec<&str> {
        (0..n)
            .map(|c| doc.component_type(cells_core::CompIdx::new(c as u32)).tag())
            .collect()
    };
    let n = plain_doc.n_components();
    assert_eq!(
        types(&plain_doc, n),
        types(&with_doc, n),
        "components of {source}"
    );
    let plain = seen(&plain_doc);
    let with = seen(&with_doc);
    assert_eq!(plain.0, with.0, "flat DAST of {source}");
    assert_eq!(plain.1, with.1, "saved state of {source}");
    assert_eq!(plain.2, with.2, "diagnostics of {source}");
}

#[test]
fn sites_change_nothing_the_document_shows_saves_or_reports() {
    same_with_sites(
        r#"<graph><point name="P">(1,2)</point></graph><p name="p">$P.x</p><p>$P</p>"#,
        &[
            ("$P.x", None),
            ("$P", Some("$p")),
            ("$nope", None),
            ("$P.nonexistent", None),
        ],
        None,
    );
    same_with_sites(
        r#"<section name="sec2"><number name="x">5</number></section>"#,
        &[("$x", Some("$sec2"))],
        None,
    );
    same_with_sites(
        r#"<repeatForSequence name="r" length="3" valueName="v" indexName="i"><p name="q">$v</p></repeatForSequence>"#,
        &[("$v", Some("$r[2]")), ("$i", Some("$r[2].q"))],
        None,
    );
    // A name only a site reads is unread in the document all the same.
    same_with_sites(
        r#"<repeatForSequence name="r" length="2" valueName="v" indexName="i"><p name="q">hi</p></repeatForSequence>"#,
        &[("$v", Some("$r[1]")), ("$i", Some("$r[2].q"))],
        None,
    );
    same_with_sites(
        r#"<select name="s" numToSelect="1"><option><p>a</p></option><option><p>b</p></option></select><math name="m">x+1</math>"#,
        &[("$s", None), ("$m", Some("$m"))],
        Some(2.0),
    );
    // A site reading a number sends it no style: no element writes one.
    same_with_sites(
        r#"<number name="n">5</number><repeatForSequence name="r" length="3" valueName="v"><p name="q">$v</p></repeatForSequence>"#,
        &[("$n", None), ("$v", Some("$r[2]")), ("$nope", None)],
        None,
    );
    // Nor does one reading an anchor the document never reads.
    same_with_sites(
        r#"<number name="n" anchor="(3,4)">5</number><list name="nl" type="number"><number anchor="(1,2)">5</number> 3</list><graph><point name="P" anchor="(1,1)">(2,2)</point></graph>"#,
        &[
            ("$n.anchor", None),
            ("$nl[1].anchor", None),
            ("$P.anchor", None),
        ],
        None,
    );
}

/// What site `site` makes where it stands in `at` (a path from the root;
/// none for the document): its type and its `value` cell.
fn made(doc: &Document, site: u32, at: Option<&str>) -> Option<(String, f64)> {
    let at = match at {
        Some(path) => doc.resolve_path(path)?,
        None => doc.root,
    };
    let c = doc.site_component(site, at)?;
    let value = doc
        .prop_cells(c, "value")
        .and_then(|cells| cells.first().copied())
        .map_or(f64::NAN, |k| doc.cells[k.index()]);
    Some((doc.component_type(c).tag().to_string(), value))
}

#[test]
fn a_site_makes_what_the_reference_would_where_it_stands() {
    let doc = load(
        r#"<number name="n">5</number>
           <repeatForSequence name="r" length="3" valueName="v" indexName="i">
             <p name="q">$v</p>
           </repeatForSequence>"#,
        &[("$n", None), ("$v", Some("$r[2]")), ("$i", Some("$r[3].q"))],
        None,
    );
    assert_eq!(made(&doc, 0, None), Some(("number".into(), 5.0)));
    assert_eq!(made(&doc, 1, Some("r[2]")).map(|m| m.1), Some(2.0));
    assert_eq!(made(&doc, 2, Some("r[3].q")).map(|m| m.1), Some(3.0));
    // A site that stands in an iteration stands in each, and a path into
    // one names that one's.
    assert_eq!(made(&doc, 1, Some("r[1].q")).map(|m| m.1), Some(1.0));
}

#[test]
fn a_site_reports_what_it_causes_and_the_document_does_not() {
    let doc = load(
        r#"<point name="P">(1,2)</point>"#,
        &[("$nope", None), ("$P.nonexistent", None), ("$P", None)],
        None,
    );
    let codes = |i: u32| -> Vec<String> {
        doc.site_diagnostics(i)
            .iter()
            .map(|d| d.code.to_string())
            .collect()
    };
    assert_eq!(codes(0), ["doenet-e0104"]);
    assert_eq!(codes(1).len(), 1, "{:?}", codes(1));
    assert!(codes(2).is_empty());
    assert!(doc.diagnostics().iter().all(|d| d.code != "doenet-e0104"));
}

/// A site reading an anchor the document never reads has it: an entry's
/// its source's, and a whole component's as written (LISTS, #3508).
#[test]
fn a_site_reads_an_anchor_the_document_never_reads() {
    let doc = load(
        r#"<list name="nl" type="number"><number anchor="(1,2)" draggable="false" fixed>5</number> 3</list>
<number name="n" anchor="(3,4)">5</number>
<list name="nlFixed" type="number" fixed>$n 3</list>"#,
        &[
            ("$nl[1].anchor", None),
            ("$nlFixed[1].anchor", None),
            ("$n.anchor", None),
        ],
        None,
    );
    let shown = |site| {
        let c = doc.site_component(site, doc.root).unwrap();
        doc.rendered_text(c)
    };
    assert_eq!(shown(0), "(1, 2)");
    assert_eq!(shown(1), "(3, 4)");
    assert_eq!(shown(2), "(3, 4)");
}

/// A reference shown as a list made where it stands (a derivative's
/// `derivVariables`, a list with an item hidden) is what it names as a
/// site, not a box (#5184).
#[test]
fn a_site_shown_as_a_made_list_is_no_box() {
    let source = r#"<function name="f" variables="x y">x y</function><derivative name="d" derivVariables="x x y">$f</derivative><math name="m" hide>7</math><list name="l">$m 8</list><p name="p">ok</p>"#;
    let sites = [
        ("$d.derivVariables", None),
        ("$d.derivVariables", Some("$p")),
        ("$l", None),
    ];
    same_with_sites(source, &sites, None);
    let doc = load(source, &sites, None);
    for (site, at) in [(0, None), (1, Some("p")), (2, None)] {
        let (tag, _) = made(&doc, site, at).unwrap();
        assert_ne!(tag, "_error", "site {site}");
    }
}

/// A select with an option that holds nothing may pick that, so it does not
/// stand for the one component of the option beside it: what reads a pick
/// holding such a select is told so when the document loads, whichever
/// option each variant picks, and not by a build after it.
#[test]
fn a_select_in_an_option_that_may_hold_nothing_is_refused_at_load() {
    let inner = "<select><option></option><option><math>(1,2)</math></option></select>";
    for held in [inner.to_string(), format!("<group>{inner}</group>")] {
        let source = |read: &str| {
            format!(
                r#"<select name="s"><option>{held}</option><option><math>(1,2)</math></option></select><p name="p">[{read}]</p>"#
            )
        };
        for variant in 1..=6 {
            let variant = Some(f64::from(variant));
            // Shown, it is what is picked, or nothing.
            same_with_sites(&source("$s"), &[("$s", None)], variant);
            same_with_sites(&source("$s[1]"), &[("$s", None)], variant);
            for read in [
                "<math>$s</math>",
                "<text>$s</text>",
                "<math extend=\"$s\"/>",
            ] {
                let doc = load(&source(read), &[], variant);
                let told = format!("{:?}", doc.diagnostics());
                assert!(told.contains("names a whole pick"), "{read}: {told}");
            }
        }
    }
}
