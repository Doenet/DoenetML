//! The text a component shows, as the current core's `text` reads it.

use crate::testing::test_utils::load;

fn text(src: &str, name: &str) -> String {
    let doc = load(src).unwrap();
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"));
    doc.rendered_text(c)
}

/// `compositeCommas.test.tsx`: a `<group displayWithCommas>` lists its children, a
/// blank one no item, a block among them turning the commas off.
#[test]
fn a_group_as_list_separates_its_children_by_commas() {
    let cases = [
        (
            r#"<group displayWithCommas><number>1</number><number>2</number></group>"#,
            "1, 2",
        ),
        (
            r#"<group><number>1</number><number>2</number></group>"#,
            "12",
        ),
        (
            r#"<group displayWithCommas><group><number>1</number><number>2</number></group><number>3</number></group>"#,
            "12, 3",
        ),
        (
            r#"<group displayWithCommas><group displayWithCommas><number>1</number><number>2</number></group><group displayWithCommas><number>3</number><number>4</number></group></group>"#,
            "1, 2, 3, 4",
        ),
        (
            r#"<group displayWithCommas><number>1</number><sequence length="0" /><number>2</number></group>"#,
            "1, 2",
        ),
        (
            r#"<group displayWithCommas><number hide>1</number><number>2</number><number>3</number></group>"#,
            "2, 3",
        ),
        (
            r#"<group displayWithCommas><group><number>1</number> </group><group><number>2</number> </group></group>"#,
            "1, 2 ",
        ),
        (
            r#"<group displayWithCommas><number>1</number> <number>2</number> <number>3</number></group>"#,
            "1, 2, 3",
        ),
        (
            r#"<group displayWithCommas><number>1</number><number>2</number><me>x</me></group>"#,
            "12x",
        ),
        (
            r#"<group displayWithCommas="false"><number>1</number><number>2</number></group>"#,
            "12",
        ),
    ];
    for (body, expected) in cases {
        let src = format!(r#"<p name="p">{body}</p>"#);
        assert_eq!(text(&src, "p"), expected, "{body}");
    }
}

/// `listcomponentvaluelists.test.ts`: a list's entries show rounded by
/// their settings, the list's filling in what an authored entry does not
/// write; by default as a number or a math does (ADR 0071).
#[test]
fn a_list_s_entries_show_rounded_by_its_settings_and_their_own() {
    let src = r#"<list type="number" name="nl0">1.23456789 2.34567</list>
<list name="ml0">1.23456789 x</list>
<list name="ml" displayDigits="5">3.14159265 2.718281828 <math>1.41421356</math></list>
<list type="number" name="nl" displayDecimals="1">3.14159265 2.718281828 <number>1.41421356</number></list>
<p name="index">$ml[1] $nl[3] $ml0[1]</p>
<list type="number" name="nl3" displayDigits="2">3.14159265 <number displayDigits="6">2.718281828</number> <number padZeros>1</number></list>
<p name="cum"><cumulativeSum displayDigits="3">1.23456 2.34567</cumulativeSum></p>"#;
    assert_eq!(text(src, "nl0"), "1.23, 2.35");
    assert_eq!(text(src, "ml0"), "1.23, x");
    assert_eq!(text(src, "ml"), "3.1416, 2.7183, 1.4142");
    assert_eq!(text(src, "nl"), "3.1, 2.7, 1.4");
    // An authored entry's own setting wins; the list's fill in the rest.
    assert_eq!(text(src, "nl3"), "3.1, 2.71828, 1.0");
    // A reference to an entry shows by the list's settings, as the
    // current core's does (ADR 0107).
    assert_eq!(text(src, "index"), "3.1416 1.4 1.23");
    assert_eq!(text(src, "cum"), "1.23, 3.58");
}

/// `listcomponents.test.ts`: a reference to a list shows it as its
/// referent's `asList` says.
#[test]
fn a_reference_to_a_list_takes_its_as_list() {
    let src = r#"<cumulativeSum name="c" displayWithCommas="false">1 2 3</cumulativeSum>
<list type="number" name="l" displayWithCommas="false">4 5</list>
<p name="p">$c $l</p>"#;
    assert_eq!(text(src, "p"), "136 45");
}

/// `compositeCommas.test.tsx`: a hidden value list is not in its parent's
/// text (ADR 0071).
#[test]
fn a_hidden_list_is_not_in_its_parent_s_text() {
    let src = r#"<p name="p"><list type="number" hide>1 2 3</list>after</p>
<boolean name="b">true</boolean>
<p name="q"><list type="text" hide="$b">a b</list>|<list hide="false">x y</list></p>"#;
    assert_eq!(text(src, "p"), "after");
    assert_eq!(text(src, "q"), "|x, y");
}
