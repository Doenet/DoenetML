//! A selection's count or range written empty is read as not written, with
//! a warning at it (DIAGNOSTICS-2.8, #5400). A reference in a parameter
//! that names nothing is one error, at the reference; one that reads a
//! selection in error says nothing more (DIAGNOSTICS-2.7, CHOICES-2.5,
//! #5398).

use cells_core::testing::test_utils::load;

fn run(src: &str) -> (String, Vec<(String, Option<String>)>) {
    let doc = load(src).unwrap();
    let shown = doc.rendered_text(doc.resolve_path("p").unwrap());
    let diagnostics = doc
        .diagnostics()
        .iter()
        .map(|d| (d.code.to_string(), d.attribute.clone()))
        .collect();
    (shown, diagnostics)
}

#[test]
fn written_empty_is_not_written() {
    let (shown, d) = run(r#"<p name="p"><select numToSelect="">u u</select></p>"#);
    assert_eq!(shown, "u");
    assert_eq!(
        d,
        [("doenet-e0072".to_string(), Some("numToSelect".to_string()))]
    );
    let (shown, d) = run(
        r#"<setup><selectFromSequence name="s" from="1" to="" numToSelect="10"/><selectPrimeNumbers name="q" from="2" to="20" numToSelect=""/><selectFromSequence name="t" length="" numToSelect="10"/></setup><p name="p">$s.numItems, $q.numItems, $t.numItems</p>"#,
    );
    assert_eq!(shown, "10, 1, 10");
    assert_eq!(d.len(), 3, "{d:?}");
    assert!(d.iter().all(|(code, _)| code == "doenet-e0072"), "{d:?}");
}

#[test]
fn a_reference_that_names_nothing_is_the_error() {
    for src in [
        r#"<variantControl uniqueVariants="false"/><p name="p">[<selectFromSequence to="5" numToSelect="$n7"/>|<select numToSelect="$n9">a b</select>|<selectFromSequence type="letters" to="$n6"/>]</p>"#,
        r#"<variantControl uniqueVariants="false"/><setup><repeat for="1 2"><number name="q">3</number></repeat></setup><p name="p"><selectFromSequence from="1" to="5" exclude="$q" numToSelect="4"/></p>"#,
    ] {
        let (_, d) = run(src);
        assert!(
            !d.is_empty()
                && d.iter()
                    .all(|(code, at)| code == "doenet-e0104" && at.is_none()),
            "{d:?}"
        );
    }
}

#[test]
fn one_that_reads_a_selection_in_error_says_nothing_more() {
    let (_, d) = run(
        r#"<variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" from="5" to="6"/></setup><p name="p"><selectFromSequence name="b" extend="$a" to="7"/></p><p>A <selectFromSequence to="$b"/></p>"#,
    );
    assert_eq!(d, [("doenet-e0056".to_string(), None)]);
}

#[test]
fn one_that_reads_a_number_naming_nothing_says_nothing_more() {
    let (_, d) = run(
        r#"<variantControl uniqueVariants="false"/><setup><number name="k">$n0</number></setup><p name="p">[<selectFromSequence to="$k"/>]</p>"#,
    );
    assert_eq!(d, [("doenet-e0104".to_string(), None)]);
}
