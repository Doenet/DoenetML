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
        // Any info is at a count a reader enters, or an index past it
        // (DIAGNOSTICS-2.9).
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| ["cells-parameter-may-empty", "doenet-i0054"].contains(&d.code)),
            "{:?}",
            doc.diagnostics()
        );
        for (n, shown) in [2.0, 0.0, 40.0].into_iter().zip(shown) {
            common::set(&mut doc, "n", "value", n);
            if !shown.is_empty() {
                assert_eq!(text(&doc, "p").replace('＿', ""), shown, "{ty} {n}");
            }
            assert_eq!(cells_core::testing::reference::check(&doc), None);
        }
    }
}

/// So does a list of points: repeats written in it and named, points among
/// them, and a shape over it.
#[test]
fn a_list_of_points_of_several_repeats() {
    let repeat = |to: &str, y: &str| {
        format!(
            r#"<repeatForSequence to="{to}" valueName="v"><point x="$v" y="{y}"/></repeatForSequence>"#
        )
    };
    let named = repeat("$n", "5").replace("Sequence to", r#"Sequence name="g" to"#);
    let (a, b) = (repeat("$n", "1"), repeat("$m", "2"));
    for (inner, shown) in [
        (
            a.clone(),
            [
                "(1, 1), (2, 1)|2|＿",
                "|0|＿",
                "(1, 1), (2, 1), (3, 1)|3|＿",
            ],
        ),
        (
            format!("{a}{b}"),
            [
                "(1, 1), (2, 1), (1, 2)|3|＿",
                "(1, 2)|1|＿",
                "(1, 1), (2, 1), (3, 1), (1, 2)|4|(1, 2)",
            ],
        ),
        (
            format!("(9,9) {b} (8,8) $g (7,7)"),
            [
                "(9, 9), (1, 2), (8, 8), (1, 5), (2, 5), (7, 7)|6|(1, 5)",
                "(9, 9), (1, 2), (8, 8), (7, 7)|4|(7, 7)",
                "(9, 9), (1, 2), (8, 8), (1, 5), (2, 5), (3, 5), (7, 7)|7|(1, 5)",
            ],
        ),
        (
            format!("$g {}", repeat("2", "3")),
            [
                "(1, 5), (2, 5), (1, 3), (2, 3)|4|(2, 3)",
                "(1, 3), (2, 3)|2|＿",
                "(1, 5), (2, 5), (3, 5), (1, 3), (2, 3)|5|(1, 3)",
            ],
        ),
    ] {
        let mut doc = load(&format!(
            r#"<setup>{named}</setup><mathInput name="n" prefill="2"><label>n</label></mathInput><mathInput name="m" prefill="1"><label>m</label></mathInput>
            <p name="p"><list name="l" type="point">{inner}</list>|$l.numItems|$l[4]</p>
            <graph decorative><polyline name="s" vertices="$l"/></graph>"#,
        ))
        .unwrap();
        // Any info is at a count a reader enters, or an index past it
        // (DIAGNOSTICS-2.9).
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| ["cells-parameter-may-empty", "doenet-i0054"].contains(&d.code)),
            "{:?}",
            doc.diagnostics()
        );
        for (n, shown) in [2.0, 0.0, 3.0].into_iter().zip(shown) {
            common::set(&mut doc, "n", "value", n);
            assert_eq!(text(&doc, "p"), shown, "{inner} {n}");
            assert_eq!(cells_core::testing::reference::check(&doc), None);
        }
        for m in [40.0, 100.0] {
            common::set(&mut doc, "n", "value", m);
            common::set(&mut doc, "m", "value", m);
            let shown = text(&doc, "p");
            assert!(shown.contains(&format!("({m}, ")), "{inner} {m}: {shown}");
            assert_eq!(cells_core::testing::reference::check(&doc), None);
        }
    }
}

/// A drag of an entry moves the point of the repeat it is an item of,
/// whichever that is as the counts change.
#[test]
fn an_entry_of_a_list_of_repeats_of_points_is_dragged() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
        <graph name="G" decorative><repeatForSequence name="a" to="$n" valueName="v"><point x="$v+0" y="1"/></repeatForSequence><repeatForSequence name="b" to="3" valueName="v"><point>(1,2)</point></repeatForSequence></graph>
        <setup><list name="l" type="point">$a $b (8,8)</list><point name="D">$l[3]</point></setup>
        <p name="p">$l</p><p name="q">$b</p>"#,
    )
    .unwrap();
    // Any info is at a count a reader enters (DIAGNOSTICS-2.9).
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code == "cells-parameter-may-empty"),
        "{:?}",
        doc.diagnostics()
    );
    common::move_point(&mut doc, "D", 4.0, 7.0);
    assert_eq!(text(&doc, "q"), "(4, 7), (1, 2), (1, 2)");
    common::set(&mut doc, "n", "value", 0.0);
    common::move_point(&mut doc, "D", 5.0, 6.0);
    assert_eq!(text(&doc, "p"), "(4, 7), (1, 2), (5, 6), (8, 8)");
    assert_eq!(cells_core::testing::reference::check(&doc), None);
}

/// An item of a list over a repeat is extended as the repeat's is: the
/// load failed at any past the first.
#[test]
fn an_item_of_a_list_over_a_repeat_is_extended() {
    for list in ["type=\"point\">$b", "type=\"point\" extend=\"$b\">"] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
            <graph name="G" decorative><repeatForSequence name="b" to="$n"><point>(1,2)</point></repeatForSequence><point name="D" extend="$l[2]"/></graph>
            <list name="l" {list}</list><p name="p">$b|$D</p>"#,
        ))
        .unwrap();
        // Any info is at a count a reader enters, or an index past it
        // (DIAGNOSTICS-2.9).
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| ["cells-parameter-may-empty", "doenet-i0054"].contains(&d.code)),
            "{:?}",
            doc.diagnostics()
        );
        common::move_point(&mut doc, "D", 4.0, 7.0);
        assert_eq!(text(&doc, "p"), "(1, 2), (4, 7)|(4, 7)");
        common::set(&mut doc, "n", "value", 1.0);
        assert_eq!(text(&doc, "p"), "(1, 2)|＿");
        common::set(&mut doc, "n", "value", 3.0);
        assert_eq!(text(&doc, "p"), "(1, 2), (4, 7), (1, 2)|(4, 7)");
        assert_eq!(cells_core::testing::reference::check(&doc), None);
    }
}

/// The entries of a list the author writes are not fixed when only the run
/// knows how many it has (INHERITANCE-2.3): one extended takes a drag, and
/// one a tag generates holds itself.
#[test]
fn an_extended_entry_of_a_list_of_a_live_length_is_dragged() {
    let lists = [
        (r#"type="point">$b (8,8)</list>"#, "(1, 2), (4, 7)"),
        (r#"type="number" maxNumber="$n">1 2 3</list>"#, "1, 4"),
        (r#"extend="$w"/>"#, "1, 4"),
        (r#"type="number">$w 9</list>"#, "1, 4, 9"),
        (r#"type="number">$s 9</list>"#, "5, 6, 9"),
        (r#"extend="$s"/>"#, "5, 6"),
    ];
    for (list, after) in lists {
        let point = list.starts_with("type=\"point\"");
        let d = if point {
            r#"<point name="D" extend="$l[2]"/>"#
        } else {
            r#"<point name="D">($N, 0)</point>"#
        };
        let n = if point {
            ""
        } else {
            r#"<setup><number name="N" extend="$l[2]"/></setup>"#
        };
        let mut doc = load(&format!(
            r#"<setup><mathInput name="n" prefill="2"/><mathInput name="one" prefill="1"/><list name="w" type="number" maxNumber="$n">1 2 3</list><sequence name="s" from="5" length="$n"/></setup>
            <graph name="G" decorative><repeatForSequence name="b" to="$one"><point>(1,2)</point></repeatForSequence>{d}</graph>{n}<p name="p"><list name="l" {list}</p>"#,
        ))
        .unwrap();
        let mut asked = vec![common::req(&doc, "D", "x", 4.0)];
        if point {
            asked.push(common::req(&doc, "D", "y", 7.0));
        }
        doc.request(&asked);
        assert_eq!(text(&doc, "p"), after, "{list}");
    }
}
