//! An entry of a list shows by what is written on it, then on the list,
//! then by what its value brings, however the entry gets there: named
//! alone, through an index into a repeat, in a list, repeat or select
//! named whole, or in a copy of the list (LISTS-1.5, #4658).

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

const REPEAT: &str =
    r#"<repeat name="r" for="1 2" valueName="v"><round numDecimals="5">$v/7</round></repeat>"#;

#[test]
fn an_entry_shows_the_digits_its_value_brings() {
    let list = r#"<list name="r"><round numDecimals="5">1/7</round><round numDecimals="5">2/7</round></list>"#;
    let select = r#"<select name="r" numToSelect="2"><option><round numDecimals="5">1/7</round></option><option><round numDecimals="5">1/7</round></option></select>"#;
    for (source, want) in [
        (REPEAT, "0.14286, 0.28571"),
        (list, "0.14286, 0.28571"),
        (select, "0.14286, 0.14286"),
    ] {
        for reader in [
            "<list>$r</list>",
            r#"<list type="number">$r</list>"#,
            "<mathList>$r</mathList>",
            r#"<list extend="$r"/>"#,
            r#"<list copy="$r"/>"#,
            "<list>$r[1] $r[2]</list>",
        ] {
            assert_eq!(
                shows(&format!(r#"{source}<p name="p">{reader}</p>"#)),
                want,
                "{reader} of {source}"
            );
        }
    }
}

#[test]
fn the_list_s_own_digits_win_over_what_a_value_brings() {
    for reader in [
        r#"<list displayDigits="2">$r</list>"#,
        r#"<list displayDigits="2">$r[1] $r[2]</list>"#,
        r#"<mathList displayDigits="2">$r</mathList>"#,
    ] {
        assert_eq!(
            shows(&format!(r#"{REPEAT}<p name="p">{reader}</p>"#)),
            "0.14, 0.29",
            "{reader}"
        );
    }
}

/// What is written on an entry stays its own in a copy of its list, over
/// what is written on the list and on the copy.
#[test]
fn a_copy_of_a_list_keeps_each_entry_s_own_digits() {
    let list = r#"<list name="r" displayDigits="5"><number displayDigits="2">1/7</number><number>2/7</number></list>"#;
    for (reader, want) in [
        ("$r", "0.14, 0.28571"),
        (r#"<list extend="$r"/>"#, "0.14, 0.28571"),
        (r#"<list copy="$r"/>"#, "0.14, 0.28571"),
        (r#"<list extend="$r" displayDigits="4"/>"#, "0.14, 0.2857"),
        (r#"<list copy="$r" displayDigits="4"/>"#, "0.14, 0.2857"),
    ] {
        assert_eq!(
            shows(&format!(r#"{list}<p name="p">{reader}</p>"#)),
            want,
            "{reader}"
        );
    }
}

/// Which entry comes from where is found among the pieces around a repeat.
#[test]
fn entries_before_and_after_a_repeat_show_by_their_own() {
    for (reader, want) in [
        (
            "<list>0.33333 $r 0.66666</list>",
            "0.333, 0.14286, 0.28571, 0.667",
        ),
        ("<list>$r $r</list>", "0.14286, 0.28571, 0.14286, 0.28571"),
        ("<list>$n $r</list>", "0.66666, 0.14286, 0.28571"),
    ] {
        let source = format!(r#"<number name="n" displayDigits="6">0.66666</number>{REPEAT}"#);
        assert_eq!(
            shows(&format!(r#"{source}<p name="p">{reader}</p>"#)),
            want,
            "{reader}"
        );
    }
}

/// One entry of a list, wherever it is shown, shows as the entry does.
#[test]
fn a_reference_to_an_entry_shows_the_entry_s_digits() {
    let list = r#"<list name="r" displayDigits="5"><number displayDigits="2">1/7</number><number>2/7</number></list>"#;
    for (reader, want) in [
        ("$r[1] $r[2]", "0.14 0.28571"),
        (r#"<number extend="$r[1]"/>"#, "0.14"),
        (r#"<number extend="$r[1]" displayDigits="4"/>"#, "0.1429"),
        ("<list>$r[1] $r[2]</list>", "0.14, 0.28571"),
        (
            r#"<list displayDigits="4">$r[1] $r[2]</list>"#,
            "0.1429, 0.2857",
        ),
        (r#"<list><number extend="$r[1]"/></list>"#, "0.14"),
    ] {
        assert_eq!(
            shows(&format!(r#"{list}<p name="p">{reader}</p>"#)),
            want,
            "{reader}"
        );
    }
}

/// A repeat before other items of a list of numbers is an error, not a
/// value that is no number.
#[test]
fn a_repeat_before_other_items_of_a_list_of_numbers_is_refused() {
    for list in [
        "<list>$r <number>6</number></list>",
        r#"<list type="number">$r 6</list>"#,
    ] {
        let doc = load(&format!("{REPEAT}<p>{list}</p>")).unwrap();
        let codes: Vec<_> = doc
            .diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect();
        assert_eq!(codes, ["cells-unsupported"], "{list}");
    }
}
