//! A `<repeat for>` over more values than a vector operator holds in its
//! own array: up to 254, past which it is refused.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn numbers(n: usize) -> String {
    (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_repeat_over_a_hundred_written_values() {
    for (what, value) in [
        ("", "$v"),
        (r#"type="text""#, "$v"),
        (r#"type="math""#, "$v"),
    ] {
        let doc = load(&format!(
            r#"<p name="p"><repeat for="{}" valueName="v" {what}><text>{value}</text></repeat></p>"#,
            numbers(254)
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(text(&doc, "p"), numbers(254).replace(' ', ", "));
    }
    let doc = load(&format!(
        r#"<repeat for="{}" valueName="v"><text>$v</text></repeat>"#,
        numbers(255)
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("more than 254 values"))
    );
}

/// A sampler's draws, a list whose length changes, and values beside them.
#[test]
fn a_repeat_over_a_long_list_and_values_beside_it() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="70"/><setup><sequence name="l" to="$k"/><sampleRandomNumbers name="s" numSamples="100" type="discreteUniform" from="3" to="3"/></setup>
        <p name="p"><repeat for="$s 5" valueName="v"><text>$v</text></repeat></p>
        <p name="q"><repeat name="r" for="0 $l 5" valueName="v"><number>$v</number></repeat></p><p name="n">$r.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), format!("{}5", "3, ".repeat(100)));
    for k in [70, 120, 2] {
        common::set(&mut doc, "k", "value", k as f64);
        let shown = format!("0 {} 5", numbers(k)).replace(' ', ", ");
        assert_eq!(text(&doc, "q"), shown);
        assert_eq!(text(&doc, "n"), (k + 2).to_string());
    }
    assert_eq!(cells_core::testing::reference::check(&doc), None);
}

/// A late value that changes.
#[test]
fn a_late_value_that_changes() {
    let mut doc = load(&format!(
        r#"<mathInput name="n" prefill="7"><label>n</label></mathInput><p name="p"><repeat name="r" for="{} $n" valueName="v"><number name="w">$v+1</number></repeat></p><p name="q">$r[101].w</p>"#,
        numbers(100)
    ))
    .unwrap();
    assert_eq!(text(&doc, "q"), "8");
    common::set(&mut doc, "n", "value", 9.0);
    assert_eq!(text(&doc, "q"), "10");
    assert_eq!(cells_core::testing::reference::check(&doc), None);
}

/// A sequence of written numbers is read whole.
#[test]
fn a_long_sequence_with_a_value_left_out() {
    let doc = load(r#"<p name="p"><repeatForSequence type="number" from="1" to="100" exclude="50" valueName="v"><text>$v</text></repeatForSequence></p>"#).unwrap();
    assert_eq!(
        text(&doc, "p"),
        numbers(100).replace(" 50 ", " ").replace(' ', ", ")
    );
}
