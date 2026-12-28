//! Attributes the core once read when the document loaded, written as a
//! reference: each follows its value, as the spec says of an attribute
//! (ATTRIBUTES-1.2, #3010; marker-clusters.md cluster 13).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// What says how a `<matchesPattern>` matches follows a reference (#4903).
#[test]
fn a_matches_pattern_setting_follows_a_reference() {
    let mut doc = load(
        r#"<mathInput name="e" prefill="y+2x"/><booleanInput name="b" prefill="true"/>
           <p name="p"><matchesPattern name="m" pattern="()x+()" allowPermutations="$b">$e</matchesPattern>|<matchesPattern pattern="()x+()" requireNumericMatches="$b">$e</matchesPattern></p>
           <p name="q">$m.allowPermutations</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "doenet-e0090"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "true|false");
    assert_eq!(text(&doc, "q"), "true");
    doc.request(&[req(&doc, "b", "value", 0.0)]);
    assert_eq!(text(&doc, "p"), "false|true");
    assert_eq!(text(&doc, "q"), "false");
}

/// A number of picks written as a sum is read at load, as its value
/// (#5085): a select that can't make three picks of one option is an error
/// there, and one with replacement makes them.
#[test]
fn a_number_of_picks_written_as_a_sum_is_its_value() {
    let doc = load(
        r#"<p name="p">[<select numToSelect="1+2"><option>a</option></select>]</p>
           <p name="q">[<select numToSelect="1+2" withReplacement><option>a</option></select>]</p>"#,
    )
    .unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0035"], "{:?}", doc.diagnostics());
    // As three written as a number makes them.
    let three = load(
        r#"<p name="q">[<select numToSelect="3" withReplacement><option>a</option></select>]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "q"), text(&three, "q"));
    assert_eq!(text(&doc, "q"), "[aaa]");
}

/// `withReplacement` given by a boolean known at load is that boolean, on a
/// selection from a sequence and of primes, as written so (#3004).
#[test]
fn with_replacement_from_a_boolean_known_at_load() {
    let body = |b: &str| {
        format!(
            r#"<p name="z">|<selectFromSequence numToSelect="0" withReplacement={b} from="1" to="5"/>|<selectPrimeNumbers numToSelect="0" withReplacement={b} to="20"/>|</p>
               <p name="s"><selectFromSequence name="t" numToSelect="2" withReplacement={b} from="5" to="5"/></p>"#
        )
    };
    for b in ["true", "false"] {
        let by_ref = load(&format!(
            r#"<setup><boolean name="b">{b}</boolean></setup>{}"#,
            body("\"$b\"")
        ))
        .unwrap();
        let written = load(&body(&format!("\"{b}\""))).unwrap();
        let codes = |doc: &cells_core::Document| -> Vec<String> {
            doc.diagnostics()
                .iter()
                .map(|d| d.code.to_string())
                .collect()
        };
        // But for the info that a reference in it stops the count of
        // variants of one that picks some (CHOICES-2.10).
        let mut by_ref_codes = codes(&by_ref);
        by_ref_codes.retain(|c| c != "doenet-i0024");
        assert_eq!(by_ref_codes, codes(&written), "{b}");
        assert_eq!(text(&by_ref, "z"), "|||", "{b}");
        assert_eq!(text(&by_ref, "s"), text(&written, "s"), "{b}");
    }
}

/// A select's `withReplacement` given by a boolean known at load is that
/// boolean (#3004): false is no replacement, so two picks of one option
/// are an error, as written so.
#[test]
fn a_select_s_with_replacement_from_a_boolean_known_at_load() {
    for b in ["true", "false"] {
        let by_ref = load(&format!(
            r#"<setup><boolean name="b">{b}</boolean></setup><p name="p"><select numToSelect="2" withReplacement="$b"><option>a</option></select></p>"#
        ))
        .unwrap();
        let written = load(&format!(
            r#"<p name="p"><select numToSelect="2" withReplacement="{b}"><option>a</option></select></p>"#
        ))
        .unwrap();
        let codes = |doc: &cells_core::Document| -> Vec<String> {
            let mut c: Vec<String> = doc
                .diagnostics()
                .iter()
                .map(|d| d.code.to_string())
                .collect();
            c.retain(|c| c != "doenet-i0024");
            c
        };
        assert_eq!(codes(&by_ref), codes(&written), "{b}");
        assert_eq!(text(&by_ref, "p"), text(&written, "p"), "{b}");
    }
}
