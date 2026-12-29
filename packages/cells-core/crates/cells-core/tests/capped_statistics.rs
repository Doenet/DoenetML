//! A statistic of a capped list (ADR 0129), a typed list of one repeat
//! whose count a value gives: reduced inside its live entries, as the
//! same values written out are, not refused as one cell of many (the
//! benchmark's measures-of-spread stopped loading on it).

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_median_mean_and_spread_of_a_capped_list_are_its_live_entries() {
    let capped = r#"<mathInput name="k" prefill="4"/><repeatForSequence name="xs" from="1" to="$k" indexName="j"><number>2$j</number></repeatForSequence><numberList name="vb">$xs</numberList><p name="p"><median>$vb</median> <mean>$vb</mean> <standardDeviation>$vb</standardDeviation> <variance>$vb</variance></p>"#;
    let written = r#"<numberList name="vb">2 4 6 8</numberList><p name="p"><median>$vb</median> <mean>$vb</mean> <standardDeviation>$vb</standardDeviation> <variance>$vb</variance></p>"#;
    assert_eq!(shown(capped), "5 5 2.58 6.67");
    assert_eq!(shown(capped), shown(written));
}

#[test]
fn a_median_of_a_capped_list_in_a_module_copy_loads() {
    let src = r#"<setup><module name="dp"><moduleAttributes><numberList name="values" /></moduleAttributes><setup><count name="n">$values</count><repeatForSequence name="xs" from="1" to="$n" indexName="j"><number>$values[$j]</number></repeatForSequence><numberList name="vb">$xs</numberList><number name="md"><median>$vb</median></number><number name="sd"><standardDeviation>$vb</standardDeviation></number></setup></module></setup><module copy="$dp" values="1 5 3 9"/>"#;
    load(src).unwrap();
}

/// A `<searchSorted>` of a capped list places each target among its live
/// items, as among the values written out (it was refused; the
/// benchmark's measures-of-spread boxed it).
#[test]
fn a_search_sorted_of_a_capped_list_places_among_its_live_items() {
    let capped = |body: &str| {
        format!(
            r#"<mathInput name="k" prefill="4"/><repeatForSequence name="xs" from="1" to="$k" indexName="j"><number>(5-$j)*2</number></repeatForSequence><numberList name="vb">$xs</numberList><p name="p">{body}</p>"#
        )
    };
    let written =
        |body: &str| format!(r#"<numberList name="vb">8 6 4 2</numberList><p name="p">{body}</p>"#);
    for body in [
        r#"<searchSorted allowUnsorted target="$vb">$vb</searchSorted>"#,
        r#"<searchSorted allowUnsorted target="5">$vb</searchSorted>"#,
    ] {
        assert_eq!(shown(&capped(body)), shown(&written(body)), "{body}");
    }
    assert_eq!(
        shown(&capped(
            r#"<searchSorted allowUnsorted target="$vb">$vb</searchSorted>"#
        )),
        "4, 3, 2, 1"
    );
}
