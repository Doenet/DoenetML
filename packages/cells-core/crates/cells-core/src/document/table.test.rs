//! The text a component shows, as the current core's `text` reads it.

use crate::testing::test_utils::load;

fn text(src: &str, name: &str) -> String {
    let doc = load(src).unwrap();
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"));
    doc.rendered_text(c)
}

/// `compositeCommas.test.tsx`: a `<group asList>` lists its children, a
/// blank one no item, a block among them turning the commas off.
#[test]
fn a_group_as_list_separates_its_children_by_commas() {
    let cases = [
        (
            r#"<group asList><number>1</number><number>2</number></group>"#,
            "1, 2",
        ),
        (
            r#"<group><number>1</number><number>2</number></group>"#,
            "12",
        ),
        (
            r#"<group asList><group><number>1</number><number>2</number></group><number>3</number></group>"#,
            "12, 3",
        ),
        (
            r#"<group asList><group asList><number>1</number><number>2</number></group><group asList><number>3</number><number>4</number></group></group>"#,
            "1, 2, 3, 4",
        ),
        (
            r#"<group asList><number>1</number><sequence length="0" /><number>2</number></group>"#,
            "1, 2",
        ),
        (
            r#"<group asList><number hide>1</number><number>2</number><number>3</number></group>"#,
            "2, 3",
        ),
        (
            r#"<group asList><group><number>1</number> </group><group><number>2</number> </group></group>"#,
            "1, 2 ",
        ),
        (
            r#"<group asList><number>1</number> <number>2</number> <number>3</number></group>"#,
            "1, 2, 3",
        ),
        (
            r#"<group asList><number>1</number><number>2</number><me>x</me></group>"#,
            "12x",
        ),
        (
            r#"<group asList="false"><number>1</number><number>2</number></group>"#,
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
    let src = r#"<numberList name="nl0">1.23456789 2.34567</numberList>
<mathList name="ml0">1.23456789 x</mathList>
<mathList name="ml" displayDigits="5">3.14159265 2.718281828 <math>1.41421356</math></mathList>
<numberList name="nl" displayDecimals="1">3.14159265 2.718281828 <number>1.41421356</number></numberList>
<p name="index">$ml[1] $nl[3] $ml0[1]</p>
<numberList name="nl3" displayDigits="2">3.14159265 <number displayDigits="6">2.718281828</number> <number padZeros>1</number></numberList>
<p name="cum"><cumulativeSum displayDigits="3">1.23456 2.34567</cumulativeSum></p>"#;
    assert_eq!(text(src, "nl0"), "1.23, 2.35");
    assert_eq!(text(src, "ml0"), "1.23, x");
    assert_eq!(text(src, "ml"), "3.1416, 2.7183, 1.4142");
    assert_eq!(text(src, "nl"), "3.1, 2.7, 1.4");
    // An authored entry's own setting wins; the list's fill in the rest.
    assert_eq!(text(src, "nl3"), "3.1, 2.71828, 1.0");
    // A reference to an entry shows by the defaults: it does not reach the
    // list's settings (the current core's shows `3.1416 1.4`).
    assert_eq!(text(src, "index"), "3.14 1.41 1.23");
    assert_eq!(text(src, "cum"), "1.23, 3.58");
}

/// `listcomponents.test.ts`: a reference to a list shows it as its
/// referent's `asList` says.
#[test]
fn a_reference_to_a_list_takes_its_as_list() {
    let src = r#"<cumulativeSum name="c" asList="false">1 2 3</cumulativeSum>
<numberList name="l" asList="false">4 5</numberList>
<p name="p">$c $l</p>"#;
    assert_eq!(text(src, "p"), "136 45");
}

/// `compositeCommas.test.tsx`: a hidden value list is not in its parent's
/// text (ADR 0071).
#[test]
fn a_hidden_list_is_not_in_its_parent_s_text() {
    let src = r#"<p name="p"><numberList hide>1 2 3</numberList>after</p>
<boolean name="b">true</boolean>
<p name="q"><textList hide="$b">a b</textList>|<mathList hide="false">x y</mathList></p>"#;
    assert_eq!(text(src, "p"), "after");
    assert_eq!(text(src, "q"), "|x, y");
}
