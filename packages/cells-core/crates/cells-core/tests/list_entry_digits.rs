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

/// A repeat before other items of a list of numbers gives each its
/// iterations hold, counted and summed as such.
#[test]
fn a_repeat_before_other_items_of_a_list_of_numbers_joins_it() {
    for list in [
        r#"<list name="w">$r <number>6</number></list>"#,
        r#"<list name="w" type="number">$r 6</list>"#,
    ] {
        let source = format!(r#"{REPEAT}<p name="p">{list}|$w.numItems|$w[3]</p>"#);
        assert_eq!(shows(&source), "0.14286, 0.28571, 6|3|6", "{list}");
    }
}

/// So does a list an input writes, by its own settings.
#[test]
fn entries_joined_from_a_list_written_whole_show_by_its_settings() {
    let source = r#"<list name="e" type="number" displayDigits="5">0.14285714 0.28571428</list><mathInput list>$e</mathInput>"#;
    assert_eq!(
        shows(&format!(
            r#"{source}<p name="p"><list>$e 0.66666</list></p>"#
        )),
        "0.14286, 0.28571, 0.667"
    );
}

/// An entry of a sort or a shuffle shows by the settings of the operand it
/// is, as the order changes; the sort's own win over a reference's, and one
/// written in it keeps its own (LISTS-1.4, #3857).
#[test]
fn a_sorted_entry_shows_by_its_operand_s_settings() {
    for (body, want) in [
        (
            r#"<sort><number>3</number><math>2.5</math><number displayDigits="1">1.23</number></sort>"#,
            "1, 2.5, 3",
        ),
        (
            r#"<sort><list type="number" displayDigits="5"><number>sqrt(2)</number> 10 -3</list><math>e</math></sort>"#,
            "-3, 1.4142, e, 10",
        ),
        (
            r#"<sort displayDigits="3">$n <number displayDigits="5">2.718281828</number> 1.41421356</sort>"#,
            "1.41, 2.7183, 3.14",
        ),
        (r#"<shuffle>$n</shuffle>"#, "3.1416"),
        ("$s", "1.41, 3.1416"),
        ("$s[2]", "3.1416"),
        ("<list>$s</list>", "1.41, 3.1416"),
        (r#"<list extend="$s"/>"#, "1.41, 3.1416"),
    ] {
        let src = format!(
            r#"<number name="n" displayDigits="5">3.14159265</number><sort name="s">$n 1.41421356</sort><p name="p">{body}</p>"#
        );
        assert_eq!(shows(&src), want, "{body}");
    }
    let mut doc = load(
        r#"<mathInput name="i" prefill="1.234"/><number name="a" displayDigits="1">$i</number><number name="b" displayDigits="3">2.345</number><p name="p"><sort>$a $b</sort></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1, 2.35");
    let cell = doc.cell("a", "value").unwrap();
    doc.request(&[cells_core::Request { cell, value: 5.678 }]);
    assert_eq!(doc.rendered_text(p), "2.35, 6");
}

/// The value of a repeat over a list, and an entry by an index, show by the
/// entry's settings and its list's (LISTS-1.4, #3810).
#[test]
fn a_repeat_s_value_and_an_index_show_by_the_entry_s_settings() {
    let maths = r#"<list name="l"><math displayDigits="2">1.23456</math><math displayDigits="5">1.23456</math></list>"#;
    let numbers = r#"<list name="l" type="number" displayDigits="2">0.12345 1.2345</list>"#;
    let tuples = r#"<list name="l"><math displayDecimals="1">(1.23456, 2.34567)</math><math>(1.23456, 2.34567)</math></list>"#;
    for (list, body, want) in [
        (
            maths,
            r#"<repeat for="$l" valueName="x"><math>$x</math></repeat>"#,
            "1.2, 1.2346",
        ),
        (
            maths,
            r#"<repeat for="$l" valueName="x">$x</repeat>"#,
            "1.2, 1.2346",
        ),
        (
            maths,
            r#"<repeat for="$l" valueName="x"><math displayDecimals="1">$x</math></repeat>"#,
            "1.2, 1.2",
        ),
        (
            maths,
            r#"<repeatForSequence length="2" indexName="i"><math>$l[$i]</math></repeatForSequence>"#,
            "1.2, 1.2346",
        ),
        (maths, "<math>$l[1]</math>", "1.2"),
        (
            numbers,
            r#"<repeat for="$l" valueName="x"><number>$x</number></repeat>"#,
            "0.12, 1.2",
        ),
        (
            numbers,
            r#"<repeat for="$l" valueName="x"><number displayDigits="4">$x</number></repeat>"#,
            "0.1235, 1.235",
        ),
        (
            tuples,
            r#"<repeat for="$l" valueName="x"><math>$x[2]</math></repeat>"#,
            "2.3, 2.35",
        ),
        (tuples, "<math>$l[1][2]</math>", "2.3"),
    ] {
        assert_eq!(
            shows(&format!(r#"{list}<p name="p">{body}</p>"#)),
            want,
            "{body} of {list}"
        );
    }
}

/// The items a list input gives show by the settings the input writes, else
/// by its type's own 10 digits, which a value brings with it (LISTS-1.5
/// item 5, decided on #4658), and those after it by what gives them.
#[test]
fn entries_after_a_list_input_show_by_their_own_settings() {
    let m = r#"<math name="h" displayDigits="2">5.4321</math>"#;
    for (attrs, entries) in [
        ("", "9.87654, 1.23456, 5.4"),
        (r#"displayDigits="2""#, "9.9, 1.2, 5.4"),
    ] {
        let source = format!(
            r#"<mathInput list name="m" {attrs} prefill="9.87654,1.23456"/>{m}<p name="p"><list type="number">$m $h</list></p>"#
        );
        assert_eq!(shows(&source), entries, "{attrs}");
    }
}

/// What is written on an item comes before the list's own settings
/// (LISTS-1.5), of a `<math>` in a list of numbers too (#4277); what a
/// named value brings comes after.
#[test]
fn a_math_written_in_a_list_of_numbers_shows_by_its_own_digits() {
    let doc = load(
        r#"<math name="m" displayDigits="5">1.234567</math>
<list name="l" type="number" displayDigits="2"><math displayDigits="5">1.234567</math> 1.234567 $m</list>
<p name="p">$l|$l[1]|$l[2]</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "1.2346, 1.2, 1.2|1.2346|1.2"
    );
}

/// What a collect gathers, named by its place, shows by its own settings
/// ahead of its container's, and a `<text>` of the collect joins numbers
/// and maths as they show (LISTS-1.5, INHERITANCE-1.8).
#[test]
fn what_a_collect_gathers_reads_with_its_own_digits() {
    let src = r#"<section name="g" displayDigits="3"><number displayDigits="2">1.2345</number><math>1.23456x</math><number>1/3</number></section>
<collect name="d" componentType="number" from="$g"/><collect name="m" componentType="math" from="$g"/><collect name="f" componentType="number" from="$g" displayDigits="4"/>
<p name="a"><text>$d</text>|<text>$m[2]</text>|<text>$m</text>|<text>$d[1]</text>|<text>-$d-</text></p><p name="b"><number>$d[1]</number>|<number>$f[2]</number>|<text>$f</text></p>"#;
    let doc = load(src).unwrap();
    let shows = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(
        shows("a"),
        "1.2, 0.333|1.23 x|1.2, 1.23 x, 0.333|1.2|-1.2, 0.333-"
    );
    assert_eq!(shows("b"), "1.2|0.3333|1.235, 0.3333");
}
