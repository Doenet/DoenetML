//! Lists of a sequence whose length a value gives, read by what lists,
//! converts or reduces them: they hold the sequence's values, as many as
//! it has now (LISTS-1.1, LISTS-1.8), through a list, a conditional and a
//! select too.

mod common;
use common::{set, text};

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn at_three_and_four(made: &str, read: &str) -> [String; 2] {
    let src = format!(r#"<mathInput name="n" prefill="3"/>{made}<p name="q">{read}</p>"#);
    let mut doc: Document = load(&src).unwrap_or_else(|e| panic!("{e}: {src}"));
    let three = text(&doc, "q");
    set(&mut doc, "n", "value", 4.0);
    [three, text(&doc, "q")]
}

const READS: [(&str, &str, &str); 8] = [
    (r#"<list type="number">$a</list>"#, "1, 2, 3", "1, 2, 3, 4"),
    (r#"<list type="text">$a</list>"#, "1, 2, 3", "1, 2, 3, 4"),
    ("<list>$a 9</list>", "1, 2, 3, 9", "1, 2, 3, 4, 9"),
    ("<sort>$a</sort>", "1, 2, 3", "1, 2, 3, 4"),
    (
        "<cumulativeSum>$a</cumulativeSum>",
        "1, 3, 6",
        "1, 3, 6, 10",
    ),
    ("<sum>$a</sum>", "6", "10"),
    ("<max>$a</max>", "3", "4"),
    ("<count>$a</count>", "3", "4"),
];

#[test]
fn a_list_of_one_holds_its_values() {
    for made in [
        r#"<sequence name="s" length="$n"/><list name="a">$s</list>"#,
        r#"<sequence name="s" length="$n"/><list name="a" extend="$s"/>"#,
    ] {
        for (read, three, four) in READS {
            assert_eq!(
                at_three_and_four(made, read),
                [three, four],
                "{made} {read}"
            );
        }
    }
    let letters = r#"<sequence name="s" type="letters" length="$n"/><list name="a">$s</list>"#;
    assert_eq!(
        at_three_and_four(letters, "$a|<list type=\"text\">$a</list>|$a[2]"),
        ["a, b, c|a, b, c|b", "a, b, c, d|a, b, c, d|b"]
    );
    let beside = r#"<sequence name="s" length="$n"/><list name="a">$s 7</list>"#;
    assert_eq!(
        at_three_and_four(beside, "$a|<sum>$a</sum>"),
        ["1, 2, 3, 7|13", "1, 2, 3, 4, 7|17"]
    );
}

#[test]
fn one_in_a_case_or_an_option_holds_its_values() {
    for made in [
        r#"<sequence name="a" length="$n"/>"#,
        r#"<repeatForSequence name="a" length="$n" valueName="v"><number>$v</number></repeatForSequence>"#,
        r#"<sequence name="s" length="$n"/><list name="a" type="number">$s</list>"#,
    ] {
        for held in [
            format!(r#"<select name="c"><option>{made}</option></select>"#),
            format!(r#"<select name="c"><option>{made}</option><option>{made}</option></select>"#),
            format!(r#"<conditionalContent name="c"><else>{made}</else></conditionalContent>"#),
        ] {
            for (read, three, four) in READS {
                let read = read.replace("$a", "$c.a");
                assert_eq!(
                    at_three_and_four(&held, &read),
                    [three, four],
                    "{held} {read}"
                );
            }
        }
    }
}
