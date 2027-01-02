//! What an index operator looks through, or a tally counts, read from
//! what a reader enters: an info at it, at load, where they could leave it
//! no items, out of order or in no category, and none where the DoenetML
//! shows they can't (DIAGNOSTICS-2.9, #4179, #4180).

use cells_core::testing::test_utils::load;

fn infos(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    let mut codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Info)
        .map(|d| d.code.to_string())
        .collect();
    codes.sort();
    codes
}

const NONE: &str = "cells-items-may-be-none";
const UNSORTED: &str = "cells-items-may-be-unsorted";
const UNCOUNTED: &str = "cells-tally-item-may-be-uncounted";
const REPEATED: &str = "cells-tally-category-may-repeat";

#[test]
fn what_a_reader_could_leave() {
    for (src, want) in [
        (
            r#"<mathInput name="m" list/><p><indexOf target="2">$m</indexOf></p>"#,
            vec![NONE],
        ),
        (
            r#"<mathInput name="m" list/><p><searchSorted target="2">$m</searchSorted></p>"#,
            vec![NONE],
        ),
        (
            r#"<mathInput name="m"/><p><searchSorted target="2">1 $m 5</searchSorted></p>"#,
            vec![UNSORTED],
        ),
        (
            r#"<slider name="m" from="0" to="9"/><p><searchSorted target="2">1 $m 5</searchSorted></p>"#,
            vec![UNSORTED],
        ),
        (
            r#"<mathInput name="m"/><p><tally categories="1 2">1 $m</tally></p>"#,
            vec![UNCOUNTED],
        ),
        (
            r#"<slider name="m" from="0" to="9"/><p><tally categories="1 2">1 $m</tally></p>"#,
            vec![UNCOUNTED],
        ),
        (
            r#"<mathInput name="m"/><p><tally categories="1 $m">1 1</tally></p>"#,
            vec![REPEATED],
        ),
        // How many there are, not what each is (`tally.md`): the info at
        // `to` alone.
        (
            r#"<mathInput name="n" prefill="3"/><setup><list name="v" type="number"><repeatForSequence from="1" to="$n" valueName="i"><number>mod($i, 3)</number></repeatForSequence></list></setup><p><tally categories="0 1 2">$v</tally></p>"#,
            vec!["cells-parameter-may-empty"],
        ),
    ] {
        assert_eq!(infos(src), want, "{src}");
    }
}

#[test]
fn what_no_reader_can() {
    for src in [
        r#"<slider name="m" from="2" to="4"/><p><searchSorted target="2">1 $m 5</searchSorted></p>"#,
        r#"<mathInput name="m"/><p><searchSorted target="2" allowUnsorted>1 $m 5</searchSorted></p>"#,
        r#"<mathInput name="m"/><p><searchSorted target="$m">1 3 5</searchSorted></p>"#,
        r#"<mathInput name="m"/><p><indexOf target="2">1 $m 5</indexOf></p>"#,
        r#"<slider name="m" from="1" to="2"/><p><tally categories="1 2">1 $m</tally></p>"#,
        r#"<mathInput name="m"/><p><tally>1 $m</tally></p>"#,
    ] {
        assert!(infos(src).is_empty(), "{src}: {:?}", infos(src));
    }
}
