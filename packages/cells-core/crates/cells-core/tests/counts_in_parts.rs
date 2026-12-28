//! A `<tally>` with categories and a `<binCounts>` count any number of
//! items, more than one operator reads together.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn more_than_64_items_are_counted() {
    let items = vec!["1"; 60].join(" ");
    let mut doc = load(&format!(
        r#"<mathInput name="mi" prefill="1"/>
        <list type="number" name="l"><sequence from="1" to="200"/> $mi NaN</list>
        <list type="text" name="t"><repeat for="{items}"><text>a</text></repeat> a b b c a d b</list>
        <p name="p"><binCounts bins="1 51 101 200">$l</binCounts>|<binCounts bins="1 51 101 200" closed="right">$l</binCounts>|<tally categories="1 7 200 300">$l</tally></p>
        <p name="q"><tally categories="c b a">$t</tally></p>
        <p name="r"><binCounts bins="1 $mi 200">$l</binCounts></p>"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "51, 50, 100|52, 50, 99|2, 1, 1, 0");
    assert_eq!(common::text(&doc, "q"), "1, 3, 62");
    common::set(&mut doc, "mi", "value", 60.0);
    assert_eq!(common::text(&doc, "p"), "50, 51, 100|51, 51, 99|1, 1, 1, 0");
    assert_eq!(common::text(&doc, "r"), "59, 142");
    assert_eq!(cells_core::testing::reference::check(&doc), None);
}

/// A sample of more values than one operator draws: each further lot from
/// a seed of its own, all of them drawn again together.
#[test]
fn more_than_255_values_are_sampled() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="1000"/><sampleRandomNumbers name="s" type="discreteUniform" from="1" to="$mi" numSamples="600"/>
        <p name="p">$s.numItems|<binCounts bins="1 $mi">$s</binCounts>|<boolean>$s[1] = $s[256] and $s[2] = $s[257]</boolean>|<boolean>$s[256] = $s[511]</boolean></p><p name="q">$s</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "600|600|false|false");
    let first = common::text(&doc, "q");
    common::set(&mut doc, "mi", "value", 1.0);
    assert_eq!(common::text(&doc, "q"), vec!["1"; 600].join(", "));
    assert_ne!(first, common::text(&doc, "q"));
    assert_eq!(cells_core::testing::reference::check(&doc), None);
    let doc = load(r#"<sampleRandomNumbers numSamples="3000"/>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("more than 1000"))
    );
}

/// A sampler that draws one is one value (LISTS-1.3), so an `<indexOf>` or a
/// `<searchSorted>` of it is one place, which an index reads.
#[test]
fn the_place_of_one_draw_is_an_index() {
    let doc = load(
        r#"<list type="number" name="l">10 20 30</list>
        <sampleRandomNumbers name="u" type="discreteUniform" from="20" to="20" numSamples="1"/><selectFromSequence name="v" from="30" to="30"/>
        <searchSorted name="s" target="$u">$l</searchSorted><indexOf name="i" target="$v">$l</indexOf>
        <p name="p">$s $l[$s] $i $l[$i]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "2 20 3 30");
}
