//! `NaN` has no numerical value, so among numbers it goes after every one,
//! and it equals nothing, another `NaN` included; a blank equals nothing
//! and is passed over (LISTS-2.5, #4342, #4624).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::{text, type_into};

const VALUES: &str =
    r#"<setup><number name="n">x</number><math name="e"/><number name="m">$e</number></setup>"#;

#[test]
fn nan_and_a_blank_equal_nothing() {
    for (written, shown) in [
        (
            r#"<indexOf target="$n">1 $n</indexOf>|<indexOf target="$m">1 $m</indexOf>|<indexOf target="$n">$n y</indexOf>"#,
            "0|0|0",
        ),
        (
            r#"<argMin>$n 1</argMin>|<argMax>$n 1</argMax>|<argMin>$m 1</argMin>|<argMax>$m 1</argMax>|<argMax>$n x 1</argMax>"#,
            "2|1|2|2|2",
        ),
        (
            r#"<searchSorted target="$n">1 $n</searchSorted>|<searchSorted target="$n" side="right">1 $n</searchSorted>|<searchSorted target="$n">1 2</searchSorted>|<searchSorted target="2">1 $n</searchSorted>"#,
            "2|3|0|2",
        ),
        (
            r#"<tally>$n $n 1</tally>|<tally>$m $n 1</tally>|<tally categories="$n 1">$n $n 1</tally>|<tally categories="NaN">$n 1</tally>"#,
            "1|1|0, 1|0",
        ),
    ] {
        let src = format!(r#"{VALUES}<p name="z">{written}</p>"#);
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "z"), shown, "{written}");
        }
    }
}

#[test]
fn a_value_that_becomes_nan_is_counted_as_none() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="2"/><number name="n">$i</number><p name="z"><tally>$n 1 2</tally>|<indexOf target="$n">1 $n</indexOf></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "z"), "1, 2|2");
    type_into(&mut doc, "i", "x");
    assert_eq!(text(&doc, "z"), "1, 1|0");
}

#[test]
fn an_item_that_matches_no_category_named_is_told() {
    let codes = |written: &str| {
        let doc = load(&format!(r#"{VALUES}<p>{written}</p>"#)).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        codes
    };
    for outside in [
        r#"<tally categories="$n">$n 1</tally>"#,
        r#"<tally categories="$e">x $e</tally>"#,
        r#"<tally categories="x $e">x $e</tally>"#,
        r#"<tally categories="$n 1">$n 1</tally>"#,
        r#"<tally categories="NaN 1">$n 1</tally>"#,
    ] {
        assert_eq!(codes(outside), ["doenet-i0050"], "{outside}");
    }
    for inside in [
        r#"<tally categories="$m 1">$m 1</tally>"#,
    ] {
        assert_eq!(codes(inside), [""; 0], "{inside}");
    }
}
