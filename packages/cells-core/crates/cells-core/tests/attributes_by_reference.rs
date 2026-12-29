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

/// A math's `simplify` that is a reference follows the text it names (#3010).
#[test]
fn a_math_s_simplify_follows_a_reference() {
    let mut doc = load(
        r#"<textInput name="sim" prefill="full"/><p name="p"><math name="m">x+x</math>|<math extend="$m" simplify="$sim" name="e"/>|<math name="t" simplify="$sim">x+x+x</math>|<math name="n" simplify="$sim">2+3</math></p>"#,
    )
    .unwrap();
    let codes: Vec<String> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(!codes.iter().any(|c| c == "doenet-e0090"), "{codes:?}");
    assert_eq!(text(&doc, "p"), "x + x|2 x|3 x|5");
    let id = doc.typed_text("none");
    doc.request(&[req(&doc, "sim", "value", id)]);
    assert_eq!(text(&doc, "p"), "x + x|x + x|x + x + x|2 + 3");
}

/// A math's `simplify` that reads the math is an error at the reference.
#[test]
fn a_math_s_simplify_that_reads_the_math_is_an_error_there() {
    let doc = load(r#"<math name="m" simplify="$m">1</math><p name="end">end</p>"#).unwrap();
    let codes: Vec<String> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(!codes.iter().any(|c| c == "doenet-e0090"), "{codes:?}");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.level == Some(0) || format!("{:?}", d.kind) == "Error"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "end"), "end");
}

/// A copy's and an extend's own `simplify`, a reference, is theirs, as a
/// button doubles each value (copies.md, #3010).
#[test]
fn a_copy_s_and_an_extend_s_simplify_from_an_input_is_their_own() {
    let mut doc = load(
        r#"<p name="s"><textInput name="s1" prefill="full"/><textInput name="s2" prefill="none"/></p>
    <p name="p"><math name="m" simplify="$s1">x+x</math>|<math name="c" copy="$m" simplify="$s2"/>|<math name="e" extend="$m" simplify="$s2"/></p>
    <updateValue name="um" target="$m" newValue="2$m"/><updateValue name="uc" target="$c" newValue="2$c"/><updateValue name="ue" target="$e" newValue="2$e"/>"#,
    )
    .unwrap();
    let typed = |doc: &mut cells_core::Document, name: &str, s: &str| {
        let id = doc.typed_text(s);
        doc.request(&[req(doc, name, "value", id)]);
    };
    let click = |doc: &mut cells_core::Document, name: &str| {
        let u = doc.resolve_path(name).unwrap();
        doc.act(u, "updateValue", &[]);
    };
    let mut got = vec![text(&doc, "p")];
    typed(&mut doc, "s2", "full");
    got.push(text(&doc, "p"));
    typed(&mut doc, "s1", "none");
    got.push(text(&doc, "p"));
    click(&mut doc, "um");
    got.push(text(&doc, "p"));
    click(&mut doc, "uc");
    got.push(text(&doc, "p"));
    click(&mut doc, "ue");
    got.push(text(&doc, "p"));
    typed(&mut doc, "s2", "none");
    got.push(text(&doc, "p"));
    assert_eq!(
        got,
        [
            "2 x|x + x|x + x",
            "2 x|2 x|2 x",
            "x + x|2 x|2 x",
            "2 (x + x)|2 x|4 x",
            "2 (x + x)|4 x|4 x",
            // A product of numbers as this text shows one unsimplified.
            "2 * 4 x|4 x|8 x",
            "2 * 4 x|2 * 2 x|2 * 4 x",
        ]
    );
}

/// A math's `simplify` that is a reference reads back as the text it names.
#[test]
fn a_math_s_simplify_from_a_reference_reads_back_as_it() {
    let doc = load(
        r#"<text name="s">full</text><math name="m" simplify="$s">x+x</math><p name="p">$m.simplify</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "full");
}

/// A copy of a math's value with content of its own simplifies it as the
/// math does, its simplify a literal or a reference read where the math
/// is (COPIES-1.6).
#[test]
fn a_copy_of_a_math_s_value_with_content_keeps_the_math_s_simplify() {
    for simplify in [r#"simplify="full""#, r#"simplify="$A.s""#] {
        let doc = load(&format!(
            r#"<section name="A"><setup><text name="s">full</text></setup><math name="m" {simplify}>x+x</math></section>
<section name="T"><setup><text name="s">none</text></setup><p name="p"><math copy="$A.m.value"/>|<math copy="$A.m.value">y+y</math></p></section>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "T.p"), "2 x|2 y", "{simplify}");
    }
}
