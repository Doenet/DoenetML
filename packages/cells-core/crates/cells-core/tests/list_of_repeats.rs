//! Several repeats (or collects, or sequences) in one typed list: its
//! entries are the items of each in turn, as their counts change
//! (LISTS-2.4).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_typed_list_of_several_repeats() {
    let repeat = |to: &str, v: &str| {
        format!(r#"<repeatForSequence to="{to}" valueName="v">{v}</repeatForSequence>"#)
    };
    let number = "<number>$v</number>";
    let long: Vec<String> = (1..=40).map(|i| i.to_string()).collect();
    let long = long.join(", ");
    for (ty, inner, shown) in [
        (
            "number",
            format!("8 {} 9 {} 10", repeat("$n", number), repeat("$n", number)),
            [
                "8, 1, 2, 9, 1, 2, 10|7|9",
                "8, 9, 10|3|",
                &format!("8, {long}, 9, {long}, 10|83|3"),
            ],
        ),
        (
            "number",
            "<sequence to='$n'/>$g".into(),
            ["1, 2, 1, 2|4|2", "|0|", &format!("{long}, {long}|80|4")],
        ),
        (
            "math",
            format!(
                "x {} {}",
                repeat("$n", "<math>$v x</math>"),
                repeat("2", number)
            ),
            ["x, 1 x, 2 x, 1, 2|5|1", "x, 1, 2|3|", ""],
        ),
        (
            "text",
            format!(
                "{} c {}",
                repeat("$n", "<text>a$v</text>"),
                repeat("$n", "<text>b$v</text>")
            ),
            ["a1, a2, c, b1, b2|5|b1", "c|1|", ""],
        ),
        (
            "boolean",
            repeat("$n", "<boolean>$v=1</boolean>") + &repeat("$n", "<boolean>$v=2</boolean>"),
            ["true, false, false, true|4|true", "|0|", ""],
        ),
    ] {
        let mut doc = load(&format!(
            r#"<setup>{}</setup><mathInput name="n" prefill="2"><label>n</label></mathInput>
            <p name="p"><list name="l" type="{ty}">{inner}</list>|$l.numItems|$l[4]</p>"#,
            repeat("$n", number).replace("<repeatForSequence", r#"<repeatForSequence name="g""#)
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        for (n, shown) in [2.0, 0.0, 40.0].into_iter().zip(shown) {
            common::set(&mut doc, "n", "value", n);
            if !shown.is_empty() {
                assert_eq!(text(&doc, "p").replace('＿', ""), shown, "{ty} {n}");
            }
            assert_eq!(cells_core::testing::reference::check(&doc), None);
        }
    }
}
