//! That a selection can be made is checked over every combination of
//! the values its parameters read, not range by range (CHOICES-2.5,
//! #5395); a computed count is rounded, as the current core's `<integer>`
//! is (#5393).

use cells_core::testing::test_utils::load;

/// The errors of `src`, by code, and what `p` shows.
fn run(src: &str) -> (Vec<String>, String) {
    let doc = load(src).unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect();
    (errors, doc.rendered_text(doc.resolve_path("p").unwrap()))
}

fn picks(shown: &str) -> Vec<f64> {
    shown.split(", ").map(|v| v.parse().unwrap()).collect()
}

#[test]
fn values_that_depend_on_each_other_are_taken_together() {
    let (errors, shown) = run(
        r#"<selectFromSequence name="a" to="5"/><p name="p"><selectFromSequence from="$a" to="$a+2" numToSelect="3"/></p>"#,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(picks(&shown).len(), 3);
}

#[test]
fn a_selection_read_through_another_is_checked_over_both() {
    let (errors, _) = run(
        r#"<selectFromSequence name="b" to="5"/><selectFromSequence name="c" to="$b"/><p name="p"><selectFromSequence from="$c" to="$b"/></p>"#,
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn entries_without_replacement_are_different() {
    let (errors, shown) = run(
        r#"<selectFromSequence name="e" to="9" numToSelect="2"/><number name="f">abs($e[1]-$e[2])</number><p name="p"><selectFromSequence to="$f"/></p>"#,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert!(picks(&shown)[0] >= 1.0);
}

#[test]
fn primes_an_exclude_a_step_and_an_iteration_index() {
    for src in [
        r#"<selectPrimeNumbers name="d" from="10" to="20"/><p name="p"><selectPrimeNumbers to="$d" numToSelect="3"/></p>"#,
        r#"<selectFromSequence name="g" from="20" to="30" numToSelect="2"/><p name="p"><selectFromSequence to="3" exclude="$g"/></p>"#,
        r#"<selectFromSequence name="h" to="5" numToSelect="2"/><p name="p"><selectFromSequence to="$h[2]+1"/></p>"#,
        r#"<selectFromSequence name="i" from="1" to="2"/><p name="p"><selectFromSequence from="1" step="$i" length="5"/></p>"#,
        r#"<repeatForSequence to="3" indexName="j"><p><selectFromSequence to="$j" numToSelect="$j"/></p></repeatForSequence><p name="p"/>"#,
        r#"<list name="k" type="number">1 2</list><selectFromSequence name="l" to="2"/><p name="p"><select numToSelect="$k[$l]">u v</select></p>"#,
    ] {
        assert_eq!(run(src).0, Vec::<String>::new(), "{src}");
    }
}

#[test]
fn one_combination_that_fails_is_still_an_error() {
    for src in [
        r#"<selectFromSequence name="a" to="5"/><p name="p"><selectFromSequence from="$a" to="$a+1" numToSelect="3"/></p>"#,
        r#"<selectPrimeNumbers name="d" to="20"/><p name="p"><selectPrimeNumbers to="$d" numToSelect="3"/></p>"#,
        // An entry of a list a sequence fills is none (CHOICES-2.6).
        r#"<list name="l" type="number"><sequence from="5" to="7"/></list><selectFromSequence name="k" to="2"/><p name="p"><selectFromSequence to="$l[$k]"/></p>"#,
        // A power is no form the load analyses (CHOICES-2.6).
        r#"<selectFromSequence name="a" from="1" to="5"/><p name="p"><selectFromSequence from="1" to="$a^2+5"/></p>"#,
        r#"<selectFromSequence name="e" to="2" numToSelect="2" withReplacement/><number name="f">abs($e[1]-$e[2])</number><p name="p"><selectFromSequence to="$f"/></p>"#,
    ] {
        assert!(!run(src).0.is_empty(), "{src}");
    }
}

#[test]
fn a_computed_count_that_is_not_whole_is_rounded() {
    let (errors, shown) = run(
        r#"<selectFromSequence name="a" from="3" to="3"/><p name="p"><selectFromSequence to="9" numToSelect="$a/2"/></p>"#,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(picks(&shown).len(), 2);
}

/// What a selection avoids, `coprime` or `excludeCombinations`, is
/// checked over every combination too: one where it leaves nothing to
/// draw is an error in every variant (CHOICES-2.5, #5394).
#[test]
fn what_a_selection_avoids_is_checked_over_every_combination() {
    for src in [
        // A 0 in the sequence: no coprime draw.
        r#"<selectFromSequence name="a" from="0" to="2"/><p name="p"><selectFromSequence from="$a" to="5" numToSelect="2" coprime/></p>"#,
        // 6, 10 and 15: no coprime pair.
        r#"<p name="p"><selectFromSequence from="6" to="15" exclude="7 8 9 11 12 13 14" numToSelect="2" coprime/></p>"#,
        // Where c is 1, every draw is excluded.
        r#"<selectFromSequence name="c" from="1" to="3"/><p name="p"><selectFromSequence to="$c" numToSelect="2" withReplacement excludeCombinations="(1 1) (2 2)"/></p>"#,
    ] {
        assert_eq!(run(src).0, vec!["doenet-e0073".to_string()], "{src}");
    }
    for src in [
        r#"<selectFromSequence name="a" from="1" to="2"/><p name="p"><selectFromSequence from="$a" to="9" numToSelect="2" coprime/></p>"#,
        r#"<p name="p"><selectFromSequence from="2" to="30" numToSelect="3" coprime/></p>"#,
        r#"<selectFromSequence name="c" from="2" to="3"/><p name="p"><selectFromSequence to="$c" numToSelect="2" withReplacement excludeCombinations="(1 1) (2 2)"/></p>"#,
        r#"<p name="p"><selectFromSequence to="4" numToSelect="2" excludeCombinations="(1 2) (2 _)"/></p>"#,
    ] {
        let (errors, shown) = run(src);
        assert!(errors.is_empty(), "{src}: {errors:?}");
        assert_eq!(
            picks(&shown).len(),
            src.matches("numToSelect=\"3\"").count() + 2,
            "{src}"
        );
    }
}
