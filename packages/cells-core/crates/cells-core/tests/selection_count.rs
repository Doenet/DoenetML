//! A selection's count (#2866): `numItems` is the one name for how many a
//! selection or a sampler picks (LISTS-2.3), and a selection that picks
//! one is no collection, with no count (CHOICES-1.8). The older count
//! names (`numComponents`, `numValues`) name nothing.

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::{text, type_into};

fn unknown(doc: &Document) -> bool {
    doc.diagnostics().iter().any(|d| d.code == "doenet-e0106")
}

#[test]
fn a_selection_of_several_counts_its_picks() {
    let doc = load(
        r#"<selectFromSequence name="s" from="1" to="9" numToSelect="3"/>
           <sampleRandomNumbers name="r" numSamples="4"/>
           <p name="p">$s.numItems $r.numItems</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "3 4");
}

#[test]
fn a_selection_that_picks_one_has_no_count() {
    for src in [
        r#"<selectFromSequence name="s" from="1" to="9"/><p>$s.numItems</p>"#,
        r#"<selectFromSequence name="s" from="1" to="9" numToSelect="1"/><p>$s.numItems</p>"#,
        r#"<selectRandomNumbers name="s"/><p>$s.numItems</p>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(unknown(&doc), "{src}: {:?}", doc.diagnostics());
    }
}

#[test]
fn the_older_count_names_name_nothing() {
    for src in [
        r#"<selectFromSequence name="s" from="1" to="9" numToSelect="3"/><p>$s.numComponents</p>"#,
        r#"<selectFromSequence name="s" from="1" to="9" numToSelect="3"/><p>$s.numValues</p>"#,
        r#"<sampleRandomNumbers name="s" numSamples="2"/><p>$s.numValues</p>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(unknown(&doc), "{src}: {:?}", doc.diagnostics());
    }
}

/// A sampler whose count is read from an input draws every value afresh
/// when the count changes, the same again for the same count, and a
/// reload gives the same draws (ADR 0129, amended; #3011).
#[test]
fn a_sampler_draws_afresh_when_its_count_changes() {
    let src = r#"<mathInput name="n" prefill="5"/><p name="p"><samplePrimeNumbers name="s" to="10000" numSamples="$n"/></p>"#;
    let enter = |doc: &mut cells_core::Document, s: &str| {
        let c = doc.resolve_path("n").unwrap();
        let h = doc.parse_math_latex_for(c, s).unwrap();
        let id = doc.typed_text(s);
        doc.act(c, "updateImmediateValue", &[h, id]);
        doc.act(c, "updateValue", &[]);
    };
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let mut doc = cells_core::testing::test_utils::load(src).unwrap();
    let five = shown(&doc);
    enter(&mut doc, "6");
    let six = shown(&doc);
    let firsts = |s: &str| s.split(", ").take(5).collect::<Vec<_>>().join(", ");
    assert_ne!(firsts(&six), five, "drawn afresh");
    enter(&mut doc, "5");
    assert_eq!(shown(&doc), five, "the same again for the same count");
    let saved = doc.save_state();
    let mut fresh = cells_core::testing::test_utils::load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh), five);
}

#[test]
fn a_sampler_excludes_the_entries_of_a_list_static_or_live() {
    // #3011: `exclude="$l"` excludes each entry of the list, one of a
    // static length and one whose length can change (a list input's).
    let mut doc = cells_core::testing::test_utils::load(
        r#"<mathInput list prefill="2, 3, 5" name="ex"/>
        <list type="math" name="ml">$ex.list</list>
        <list type="math" name="sl">2 3 5</list>
        <p name="r"><samplePrimeNumbers to="7" exclude="$ml" numSamples="3"/></p>
        <p name="s"><samplePrimeNumbers to="7" exclude="$sl" numSamples="3"/></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "r"), "7, 7, 7");
    assert_eq!(common::text(&doc, "s"), "7, 7, 7");
    common::type_into(&mut doc, "ex", "2, 3, 7");
    assert_eq!(common::text(&doc, "r"), "5, 5, 5");
}

#[test]
fn a_sampler_excludes_every_entry_of_a_long_list() {
    // #3847: a list input of more than 32 entries as the document loads is
    // read whole, as is one a reader makes longer, up to what a sampler can
    // be made to read.
    let to = |n: usize| {
        (1..=n)
            .map(|k| k.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut doc = cells_core::testing::test_utils::load(&format!(
        r#"<mathInput list prefill="{}" name="ex"/>
        <list type="math" name="ml">$ex.list</list>
        <p name="r"><sampleRandomNumbers name="s" type="discreteUniform" from="1" to="41" exclude="$ml" numSamples="2"/></p>
        <p name="m">$s.mean</p>"#,
        to(40)
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "r"), "41, 41");
    assert_eq!(common::text(&doc, "m"), "41");
    let tick = common::type_into(&mut doc, "ex", &format!("{}, 50", to(40)));
    assert!(tick.rebuild_error.is_none());
    assert_eq!(common::text(&doc, "m"), "41");
    let tick = common::type_into(&mut doc, "ex", &to(300));
    assert_eq!(tick.refused_rebuild().unwrap().code, "cells-too-large");
    common::type_into(&mut doc, "ex", &to(39));
    assert_eq!(common::text(&doc, "m"), "40.5");
}

#[test]
fn a_sampler_excluding_a_math_input_of_one_number_draws_and_has_its_mean() {
    // #3011: an exclude of a math input holding one number is read as a
    // math, not as a handle, and the missing entries past its end leave
    // the sampler's mean.
    let mut doc = cells_core::testing::test_utils::load(
        r#"<mathInput name="e" prefill="2"/>
        <p name="p"><sampleRandomNumbers name="b" type="discreteUniform" from="1" to="2" exclude="$e" numSamples="3"/></p>
        <p name="q">$b.mean</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "1, 1, 1");
    assert_eq!(common::text(&doc, "q"), "1");
    common::type_into(&mut doc, "e", "1");
    assert_eq!(common::text(&doc, "p"), "2, 2, 2");
    assert_eq!(common::text(&doc, "q"), "2");
}

#[test]
fn a_multivariate_sampler_reads_a_list_of_categories_by_reference_as_its_entries() {
    // #2987: `numInCategories="$g[1].list"` is the math's entries, one
    // category each, not one blank (and no core bug, #3011's exclude
    // splice aside).
    let doc = cells_core::testing::test_utils::load(
        r#"<setup><list name="g"><math>(2,3,4)</math></list><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="$g[1].list" numDraws="5"/></setup>
        <p name="a"><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="$g[1].list" numDraws="9"/></p>
        <p name="b"><boolean>$s.numItems = 3 and $s[1] + $s[2] + $s[3] = 5</boolean></p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "a"), "2, 3, 4");
    assert_eq!(common::text(&doc, "b"), "true");
}

/// A sampler draws as many as its count asks for as it grows, up to 1,000; a
/// change past that is refused. The count is
/// rounded as a written one is, and none where it is no number.
#[test]
fn a_sampler_holds_as_many_as_a_reader_asks_for() {
    let src = r#"<mathInput name="n" prefill="3"><label>n</label></mathInput><setup><sampleRandomNumbers name="s" numSamples="$n" type="discreteUniform" from="1" to="1"/></setup><p name="p">$s.numItems <sum>$s</sum> <mean>$s</mean></p>"#;
    let mut doc = load(src).unwrap();
    // The count a reader enters is DIAGNOSTICS-2.9's info, and the mean of
    // a sample it can leave empty an info at load (#4235); the sum, 0 with
    // none, says nothing.
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        ["cells-parameter-may-empty", "cells-items-may-be-none"]
    );
    assert_eq!(text(&doc, "p"), "3 3 1");
    for (typed, shown) in [
        ("100", "100 100 1"),
        ("255", "255 255 1"),
        ("256", "256 256 1"),
        ("1000", "1000 1000 1"),
        ("1001", "1000 1000 1"),
        ("2.5", "3 3 1"),
        ("-1", "0 0 ＿"),
        ("x", "0 0 ＿"),
        ("600", "600 600 1"),
    ] {
        type_into(&mut doc, "n", typed);
        assert_eq!(text(&doc, "p"), shown, "{typed}");
    }
    let doc = load(&src.replace("prefill=\"3\"", "prefill=\"200\"")).unwrap();
    assert_eq!(text(&doc, "p"), "200 200 1");
    let doc = load(&src.replace("prefill=\"3\"", "prefill=\"1200\"")).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("it reads at most 1000")),
        "{:?}",
        doc.diagnostics()
    );
}

/// A sampler of a written count draws up to 1,000, in lots that do not
/// repeat one another; one of more, or a selection of more than 255, is an
/// error saying how many it may be.
#[test]
fn a_sampler_draws_a_thousand() {
    let doc = load(
        r#"<setup><sampleRandomNumbers name="s" numSamples="1000"/></setup><p name="p">$s.numItems</p><p name="q"><max>$s</max></p><p name="v">$s</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "1000");
    let shown = text(&doc, "v");
    let values: Vec<&str> = shown.split(", ").collect();
    assert_eq!(values.len(), 1000);
    assert!(!shown.contains('＿'));
    for first in [255, 510, 765] {
        assert_ne!(values[..10], values[first..first + 10], "{first}");
    }
    for (src, says) in [
        (
            r#"<sampleRandomNumbers numSamples="1001"/>"#,
            "a `numSamples` of more than 1000",
        ),
        (
            r#"<selectRandomNumbers numToSelect="256"/>"#,
            "a `numToSelect` of more than 255",
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.message.contains(says)),
            "{:?}",
            doc.diagnostics()
        );
    }
}
