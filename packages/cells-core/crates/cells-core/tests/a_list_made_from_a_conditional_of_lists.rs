//! `<list extend="$g"/>` is `<list>$g</list>` (REFERENCES-2.2, LISTS-2.5):
//! of a conditional whose cases hold lists, or of a group of one, it has the
//! items the case shown has, and none while none is shown (#4457). It
//! counted one, whatever showed, and its second item was a blank.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn it_has_the_items_of_the_case_shown() {
    let case = r#"<case condition="$n=2"><list>1 2</list></case>"#;
    let none = "|0||0|＿|7";
    let others = "4, 5, 6|3|4, 5, 6|3|5|4, 5, 6, 7";
    for (other, first) in [("", none), ("<else><list>4 5 6</list></else>", others)] {
        for source in [
            format!(r#"<conditionalContent name="h">{case}{other}</conditionalContent>"#),
            format!(
                r#"<group name="h"><conditionalContent>{case}{other}</conditionalContent></group>"#
            ),
        ] {
            for made in [r#"extend="$h"/>"#, ">$h</list>"] {
                let mut doc = load(&format!(
                    r#"<mathInput name="n" prefill="1"/>{source}<p name="p"><list name="l" {made}|$l.numItems|$l|<count>$l</count>|$l[2]|<list>$l 7</list></p>"#
                ))
                .unwrap();
                let p = doc.resolve_path("p").unwrap();
                for (typed, shown) in [("1", first), ("2", "1, 2|2|1, 2|2|2|1, 2, 7"), ("3", first)]
                {
                    common::type_into(&mut doc, "n", typed);
                    assert_eq!(doc.rendered_text(p), shown, "{source} {made}: {typed}");
                }
            }
        }
    }
}

#[test]
fn what_is_written_to_it_is_the_cases() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><conditionalContent name="cc"><case condition="$n=2"><list>1 2</list></case><else><list>4 5 6</list></else></conditionalContent><list name="l" extend="$cc"/><mathInput name="i" bindValueTo="$l[2]"/><p name="p">$l|$cc</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    for (to, typed, shown) in [
        ("i", "8", "4, 8, 6|4, 8, 6"),
        ("n", "2", "1, 2|1, 2"),
        ("i", "9", "1, 9|1, 9"),
    ] {
        common::type_into(&mut doc, to, typed);
        assert_eq!(doc.rendered_text(p), shown, "{typed} into {to}");
    }
}

#[test]
fn what_is_written_in_it_follows_the_items_shown() {
    for case in ["<list>1 2</list>", "<math>x</math>"] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="1"/><conditionalContent name="cc"><case condition="$n=2">{case}</case><case condition="$n=3"><list>4 5 6</list></case></conditionalContent><p name="p"><list name="l" extend="$cc">9</list>|$l.numItems</p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        let two = if case.contains("list") {
            "1, 2, 9|3"
        } else {
            "x, 9|2"
        };
        for (typed, shown) in [("1", "9|1"), ("2", two), ("3", "4, 5, 6, 9|4")] {
            common::type_into(&mut doc, "n", typed);
            assert_eq!(doc.rendered_text(p), shown, "{case}: {typed}");
        }
    }
}
