//! `<selectFromSequence>` of letters or math whose parameters, or whose
//! count, another selection or an index gives (CHOICES-2.6, #5396).

use cells_core::testing::test_utils::load_with_seed;

/// What the `<p name="p">` of `doc` shows, and the codes of its errors.
fn shown(doc: &str, seed: u64) -> (String, Vec<&'static str>) {
    let doc = load_with_seed(doc, seed).unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), errors)
}

#[test]
fn letters_are_drawn_from_what_a_pick_gives() {
    for seed in 0..12 {
        // Up to a letter picked: all of them, sorted, with that one last.
        let (s, errors) = shown(
            r#"<setup><selectFromSequence name="a" type="letters" from="c" to="e"/></setup><p name="p"><selectFromSequence type="letters" from="$a" length="3" numToSelect="3" sort/> $a</p>"#,
            seed,
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert!(
            ["c, d, e c", "d, e, f d", "e, f, g e"].contains(&s.as_str()),
            "{s}"
        );
        // In the case of the text picked.
        let (s, errors) = shown(
            r#"<setup><select name="a" type="text">b D</select></setup><p name="p"><selectFromSequence type="letters" from="$a" to="E" numToSelect="2" sort/></p>"#,
            seed,
        );
        assert!(errors.is_empty(), "{errors:?}");
        let letters: Vec<&str> = s.split(", ").collect();
        assert_eq!(letters.len(), 2);
        assert!(s == "D, E" || s == s.to_lowercase(), "{s}");
        // As many as an index says.
        let (s, errors) = shown(
            r#"<p name="p"><repeatForSequence to="3" indexName="i"><selectFromSequence type="letters" to="z" length="$i" numToSelect="$i" sort/>;</repeatForSequence></p>"#,
            seed,
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(s, "z;, y, z;, x, y, z;");
    }
}

#[test]
fn maths_are_drawn_from_what_a_pick_gives() {
    for seed in 0..12 {
        let (s, errors) = shown(
            r#"<setup><selectFromSequence name="a" from="4" to="6"/></setup><p name="p"><selectFromSequence type="math" from="$a/3" step="1/3" length="1"/> $a</p>"#,
            seed,
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert!(["4/3 4", "5/3 5", "6/3 6"].contains(&s.as_str()), "{s}");
        // With a `to` alone, down from it to 1.
        let (s, errors) = shown(
            r#"<setup><selectFromSequence name="a" from="2" to="3"/></setup><p name="p"><selectFromSequence type="math" to="$a" numToSelect="$a"/> $a</p>"#,
            seed,
        );
        assert!(errors.is_empty(), "{errors:?}");
        let mut drawn: Vec<&str> = s[..s.len() - 2].split(", ").collect();
        drawn.sort_unstable();
        assert!(drawn == ["1", "2"] || drawn == ["1", "2", "3"], "{s}");
        // A value left out twice is one.
        let (s, errors) = shown(
            r#"<setup><selectFromSequence name="a" from="3" to="4"/></setup><p name="p"><selectFromSequence type="math" from="x" length="$a" exclude="x+1 x+1" numToSelect="2"/></p>"#,
            seed,
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert!(!s.contains("x + 1") && s.contains(", "), "{s}");
    }
}

#[test]
fn a_draw_some_pick_leaves_too_little_for_is_an_error() {
    for (doc, code) in [
        (
            r#"<setup><selectFromSequence name="a" type="letters" from="a" to="c"/></setup><p name="p"><selectFromSequence type="letters" from="a" to="$a" numToSelect="2"/></p>"#,
            "doenet-e0073",
        ),
        // Letters below `a`.
        (
            r#"<setup><selectFromSequence name="a" from="2" to="3"/></setup><p name="p"><selectFromSequence type="letters" from="b" step="-$a" length="2"/></p>"#,
            "doenet-e0073",
        ),
        // A text that is no letters.
        (
            r#"<setup><select name="a" type="text">b %</select></setup><p name="p"><selectFromSequence type="letters" from="$a"/></p>"#,
            "doenet-e0073",
        ),
        // What a reader can change.
        (
            r#"<textInput name="a" prefill="c"><label>a</label></textInput><p name="p"><selectFromSequence type="letters" to="$a"/></p>"#,
            "doenet-e0070",
        ),
    ] {
        for seed in 0..4 {
            assert_eq!(shown(doc, seed).1, [code], "{doc}");
        }
    }
}

#[test]
fn math_is_as_written_or_worked_out_exactly() {
    for (doc, expected) in [
        (
            r#"<p name="p"><selectFromSequence type="math" from="sqrt(2)" step="1/2" length="1"/></p>"#,
            "sqrt(2)",
        ),
        (
            r#"<p name="p"><selectFromSequence type="math" from="6/3" length="1"/></p>"#,
            "6/3",
        ),
        (
            r#"<p name="p"><sequence type="math" from="-7/3" step="1/3" length="3"/></p>"#,
            "-7/3, -2, -5/3",
        ),
    ] {
        assert_eq!(shown(doc, 0), (expected.to_string(), vec![]), "{doc}");
    }
}

#[test]
fn the_parameter_that_reads_a_value_is_the_one_not_known() {
    // Not the `from` written as a letter or a number. One that only some
    // pick makes no number is the selection's error.
    for from in [r#"type="letters" from="a""#, r#"from="1""#] {
        let source = format!(
            r#"<setup><select name="a" type="math">x y</select></setup><p name="p"><selectFromSequence {from} step="$a" length="3"/></p>"#
        );
        let doc = load_with_seed(&source, 0).unwrap();
        let messages: Vec<String> = doc
            .diagnostics()
            .iter()
            .map(|d| d.message.clone())
            .collect();
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].starts_with("`step` of"), "{messages:?}");
    }
}
